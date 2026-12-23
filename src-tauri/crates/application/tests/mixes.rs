//! Spec 060: copiar, reiniciar y enlazar escuchas.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{Grant, Link, LinkMode, Links, MixSource, MusicianMix, TechnicianMix};
use xair_application::{MixerPort, Observed};
use xair_domain::{BusId, ChannelId, Fader, Mute};
use xair_infra_fake::FakeMixer;

fn bus(n: u8) -> BusId {
    BusId::new(n).unwrap()
}

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn db(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

struct Rig {
    fake: Arc<FakeMixer>,
    links: Arc<Links>,
    mix: TechnicianMix<FakeMixer>,
}

fn rig() -> Rig {
    let fake = Arc::new(FakeMixer::new());
    let links = Arc::new(Links::default());
    let mix = TechnicianMix::new(Arc::clone(&fake), Arc::clone(&fake), Arc::clone(&links));
    Rig { fake, links, mix }
}

impl Rig {
    async fn put(&self, channel: ChannelId, to: u8, value: f32) {
        self.fake
            .set_send_level(channel, bus(to), db(value))
            .await
            .unwrap();
    }

    /// dB de un envio, con un decimal; -99 si esta apagado.
    fn at(&self, channel: ChannelId, to: u8) -> f32 {
        let value = self.fake.send_level(channel, bus(to)).to_db();
        if value.is_finite() {
            (value * 10.0).round() / 10.0
        } else {
            -99.0
        }
    }

    fn link(&self, to: u8, from: MixSource, mode: LinkMode) {
        self.links
            .replace(&[Link {
                bus: bus(to),
                from,
                mode,
            }])
            .unwrap();
    }
}

#[tokio::test]
async fn copying_a_mix_leaves_the_destinations_muted() {
    let rig = rig();
    rig.put(input(1), 1, -10.0).await;
    rig.put(input(2), 1, -20.0).await;
    rig.put(input(3), 2, 0.0).await;

    rig.mix
        .copy(MixSource::Bus(bus(1)), &[bus(2), bus(3)], true)
        .await
        .unwrap();

    for to in [2, 3] {
        assert_eq!(rig.at(input(1), to), -10.0);
        assert_eq!(rig.at(input(2), to), -20.0);
        assert_eq!(rig.at(input(3), to), -99.0);
        let channel = ChannelId::bus(to).unwrap();
        assert_eq!(rig.fake.mute(channel), Mute::MUTED);
    }
    assert_eq!(rig.at(input(1), 1), -10.0);
    assert_eq!(rig.fake.mute(ChannelId::bus(1).unwrap()), Mute::UNMUTED);
    assert_eq!(rig.at(input(1), 4), -99.0);
}

#[tokio::test]
async fn the_main_mix_can_be_copied_too() {
    let rig = rig();
    rig.fake.set_fader(input(5), db(-5.0)).await.unwrap();
    rig.mix
        .copy(MixSource::Main, &[bus(4)], false)
        .await
        .unwrap();
    assert_eq!(rig.at(input(5), 4), -5.0);
    assert_eq!(rig.fake.mute(ChannelId::bus(4).unwrap()), Mute::UNMUTED);
}

#[tokio::test]
async fn a_mix_is_not_copied_onto_itself() {
    let rig = rig();
    assert!(rig
        .mix
        .copy(MixSource::Bus(bus(1)), &[bus(1)], true)
        .await
        .is_err());
    assert!(rig.mix.copy(MixSource::Main, &[], true).await.is_err());
}

#[tokio::test]
async fn resetting_a_mix_switches_every_send_off() {
    let rig = rig();
    rig.put(input(1), 2, -10.0).await;
    rig.put(ChannelId::aux_return(), 2, 0.0).await;
    rig.put(input(1), 3, -10.0).await;
    rig.mix.reset(&[bus(2)]).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -99.0);
    assert_eq!(rig.at(ChannelId::aux_return(), 2), -99.0);
    assert_eq!(rig.at(input(1), 3), -10.0);
}

#[tokio::test]
async fn a_bus_cannot_lead_and_follow_at_once() {
    let links = Links::default();
    let link = |to: u8, from: MixSource| Link {
        bus: bus(to),
        from,
        mode: LinkMode::Exact,
    };
    let from = |n: u8| MixSource::Bus(bus(n));
    assert!(links.replace(&[link(1, from(1))]).is_err());
    assert!(links
        .replace(&[link(2, from(1)), link(3, from(2))])
        .is_err());
    assert!(links
        .replace(&[link(2, from(1)), link(2, from(3))])
        .is_err());
    assert!(links.replace(&[link(2, from(1)), link(3, from(1))]).is_ok());
}

#[tokio::test]
async fn an_exact_copy_follows_and_cannot_be_touched() {
    let rig = rig();
    rig.link(2, MixSource::Bus(bus(1)), LinkMode::Exact);

    rig.mix.set_send(input(1), bus(1), db(-6.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 1), -6.0);
    assert_eq!(rig.at(input(1), 2), -6.0);
    assert_eq!(rig.at(input(1), 3), -99.0);

    assert!(rig.mix.set_send(input(1), bus(2), db(0.0)).await.is_err());
    assert!(rig.mix.reset(&[bus(2)]).await.is_err());
    assert!(rig
        .mix
        .copy(MixSource::Bus(bus(3)), &[bus(2)], true)
        .await
        .is_err());
    assert_eq!(rig.at(input(1), 2), -6.0);
    // Ponerla igual que la suya si se puede: es lo que se hace al enlazar.
    rig.put(input(4), 1, -3.0).await;
    rig.mix
        .copy(MixSource::Bus(bus(1)), &[bus(2)], false)
        .await
        .unwrap();
    assert_eq!(rig.at(input(4), 2), -3.0);
}

#[tokio::test]
async fn keeping_the_difference_moves_by_the_same_decibels() {
    let rig = rig();
    rig.put(input(1), 1, -10.0).await;
    rig.put(input(1), 2, -16.0).await;
    rig.link(2, MixSource::Bus(bus(1)), LinkMode::Relative);

    rig.mix.set_send(input(1), bus(1), db(-7.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -13.0);

    // Se puede retocar la diferencia, y se respeta.
    rig.mix.set_send(input(1), bus(2), db(-9.0)).await.unwrap();
    rig.mix.set_send(input(1), bus(1), db(-10.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -12.0);

    // Lo que cambia el musico en la suya tambien.
    rig.put(input(1), 2, -5.0).await;
    rig.mix.set_send(input(1), bus(1), db(-8.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -3.0);
}

#[tokio::test]
async fn the_difference_survives_taking_the_source_all_the_way_down() {
    let rig = rig();
    rig.put(input(1), 1, -10.0).await;
    rig.put(input(1), 2, -16.0).await;
    rig.link(2, MixSource::Bus(bus(1)), LinkMode::Relative);

    rig.mix
        .set_send(input(1), bus(1), Fader::MIN)
        .await
        .unwrap();
    assert_eq!(rig.at(input(1), 2), -99.0);
    rig.mix.set_send(input(1), bus(1), db(-10.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -16.0);
}

#[tokio::test]
async fn what_was_off_stays_off_when_keeping_the_difference() {
    let rig = rig();
    rig.put(input(1), 1, -10.0).await;
    rig.link(2, MixSource::Bus(bus(1)), LinkMode::Relative);
    rig.mix.set_send(input(1), bus(1), db(0.0)).await.unwrap();
    assert_eq!(rig.at(input(1), 2), -99.0);
}

#[tokio::test]
async fn a_mix_can_follow_the_main_faders() {
    let rig = rig();
    rig.link(3, MixSource::Main, LinkMode::Exact);
    rig.mix.set_fader(input(2), db(-4.0)).await.unwrap();
    assert_eq!(rig.fake.fader(input(2)), db(-4.0));
    assert_eq!(rig.at(input(2), 3), -4.0);
    // El fader de un bus no es un envio de nadie.
    let master = ChannelId::bus(1).unwrap();
    rig.mix.set_fader(master, db(-4.0)).await.unwrap();
    assert_eq!(rig.fake.fader(master), db(-4.0));
}

#[tokio::test]
async fn a_musician_cannot_touch_a_mix_led_by_the_technician() {
    let mix = MusicianMix::new(Arc::new(FakeMixer::new()));
    let grant = Grant {
        locked: true,
        ..Grant::full(bus(2))
    };
    assert!(mix.set_send(&grant, input(1), db(0.0)).await.is_err());
    assert!(mix.more_of_me(&grant, &[input(1)], true).await.is_err());
    // Su volumen general sigue siendo suyo.
    assert!(mix.set_master(&grant, db(0.0)).await.is_ok());
}

#[tokio::test]
async fn followers_are_written_through_their_own_port() {
    let fake = Arc::new(FakeMixer::new());
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let watched = |origin: u8| {
        let seen = Arc::clone(&seen);
        Arc::new(Observed::new(Arc::clone(&fake), move |_| {
            seen.lock().unwrap().push(origin);
        }))
    };
    let links = Arc::new(Links::default());
    links
        .replace(&[Link {
            bus: bus(2),
            from: MixSource::Bus(bus(1)),
            mode: LinkMode::Exact,
        }])
        .unwrap();
    let mix = TechnicianMix::new(watched(1), watched(2), links);
    mix.set_send(input(1), bus(1), db(0.0)).await.unwrap();
    // La ventana tiene que enterarse de lo que no ha movido ella.
    assert_eq!(*seen.lock().unwrap(), [1, 2]);
}
