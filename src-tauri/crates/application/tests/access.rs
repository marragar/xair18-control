//! Spec 076: el limite de un musico y el reparto de avisos.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use xair_application::{Grant, MixerEvent, MixerPort, MusicianMix, Observed};
use xair_domain::{BusId, ChannelId, EffectType, Fader, FxId, Mute, SendTap};
use xair_infra_fake::FakeMixer;

fn bus(n: u8) -> BusId {
    BusId::new(n).unwrap()
}

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn fader(v: f32) -> Fader {
    Fader::new(v).unwrap()
}

#[tokio::test]
async fn a_musician_only_writes_to_their_bus() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant::full(bus(2));

    mix.set_send(&grant, input(1), fader(0.5)).await.unwrap();
    mix.set_master(&grant, fader(0.25)).await.unwrap();

    assert_eq!(fake.send_level(input(1), bus(2)), fader(0.5));
    assert_eq!(fake.send_level(input(1), bus(1)), Fader::MIN);
    assert_eq!(fake.fader(ChannelId::bus(2).unwrap()), fader(0.25));
    assert!(mix
        .set_send(&grant, ChannelId::main(), fader(0.5))
        .await
        .is_err());
}

#[tokio::test]
async fn the_ceiling_stops_raising_but_not_lowering() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant {
        ceiling: fader(0.5),
        ..Grant::full(bus(1))
    };

    let set = mix.set_send(&grant, input(1), fader(0.9)).await.unwrap();
    assert_eq!(set, fader(0.5));

    // El tecnico lo habia dejado por encima del tope.
    fake.set_send_level(input(2), bus(1), fader(0.8))
        .await
        .unwrap();
    let up = mix.set_send(&grant, input(2), fader(0.9)).await.unwrap();
    assert_eq!(up, fader(0.8));
    let down = mix.set_send(&grant, input(2), fader(0.7)).await.unwrap();
    assert_eq!(down, fader(0.7));
}

#[tokio::test]
async fn without_permission_the_bus_volume_is_not_touched() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant {
        master: false,
        ..Grant::full(bus(1))
    };

    assert!(mix.set_master(&grant, fader(0.5)).await.is_err());
    assert!(mix.toggle_master_mute(&grant).await.is_err());
    assert_eq!(fake.mute(ChannelId::bus(1).unwrap()), Mute::UNMUTED);
}

#[tokio::test]
async fn a_musician_sees_their_sources_and_bus_and_nothing_else() {
    let grant = Grant::full(bus(3));
    let mix = MusicianMix::new(Arc::new(FakeMixer::new()));
    let strips = mix.strips(&grant).await.unwrap();

    assert_eq!(strips.len(), 16 + 1 + 4 + 1);
    assert_eq!(strips.iter().filter(|s| s.fader.is_some()).count(), 1);
    assert_eq!(mix.sends(&grant).await.unwrap().len(), 21);

    let send = |b| MixerEvent::SendLevelChanged {
        channel: input(1),
        bus: bus(b),
        level: Fader::UNITY,
    };
    let moved = |channel| MixerEvent::FaderChanged {
        channel,
        fader: Fader::UNITY,
    };
    assert!(grant.sees(&send(3)));
    assert!(!grant.sees(&send(4)));
    assert!(grant.sees(&moved(ChannelId::bus(3).unwrap())));
    assert!(!grant.sees(&moved(input(1))));
    assert!(!grant.sees(&moved(ChannelId::main())));
    // Los envios a efectos son cosa del tecnico (spec 028).
    let fx = FxId::new(1).unwrap();
    assert!(!grant.sees(&MixerEvent::FxSendLevelChanged {
        channel: input(1),
        fx,
        level: Fader::MAX,
    }));
    assert!(!grant.sees(&MixerEvent::FxSendTapChanged {
        channel: input(1),
        fx,
        tap: SendTap::PreFader,
    }));
    assert!(!grant.sees(&MixerEvent::FxTypeChanged {
        fx,
        effect: EffectType::default(),
    }));
    assert!(!grant.sees(&MixerEvent::PhantomChanged {
        channel: input(1),
        on: true
    }));
}

#[tokio::test]
async fn writes_are_announced_and_reads_are_not() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let mixer = Observed::new(Arc::new(FakeMixer::new()), move |e| {
        log.lock().unwrap().push(e);
    });

    mixer.get_fader(input(1)).await.unwrap();
    mixer.set_fader(input(1), Fader::UNITY).await.unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        [MixerEvent::FaderChanged {
            channel: input(1),
            fader: Fader::UNITY
        }]
    );
}

fn db(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

/// dB de un envio, con un decimal.
fn level(fake: &FakeMixer, channel: ChannelId) -> f32 {
    (fake.send_level(channel, bus(1)).to_db() * 10.0).round() / 10.0
}

async fn put(fake: &FakeMixer, channel: ChannelId, value: f32) {
    fake.set_send_level(channel, bus(1), db(value))
        .await
        .unwrap();
}

#[tokio::test]
async fn more_of_me_raises_what_is_mine_and_lowers_the_rest() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant::full(bus(1));
    put(&fake, input(1), -10.0).await;
    put(&fake, input(2), -10.0).await;

    let up = mix.more_of_me(&grant, &[input(1)], true).await.unwrap();
    assert!(!up.at_ceiling);
    assert_eq!(up.sends.len(), 2);
    assert_eq!(level(&fake, input(1)), -8.0);
    assert_eq!(level(&fake, input(2)), -11.0);
    // Lo que no se oia sigue sin oirse, y las demas mezclas no se tocan.
    assert_eq!(fake.send_level(input(3), bus(1)), Fader::MIN);
    assert_eq!(fake.send_level(input(1), bus(2)), Fader::MIN);

    mix.more_of_me(&grant, &[input(1)], false).await.unwrap();
    assert_eq!(level(&fake, input(1)), -10.0);
    assert_eq!(level(&fake, input(2)), -10.0);
}

#[tokio::test]
async fn at_the_ceiling_more_of_me_only_lowers_the_rest() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant {
        ceiling: Fader::UNITY,
        ..Grant::full(bus(1))
    };
    put(&fake, input(1), -1.0).await;
    put(&fake, input(2), -10.0).await;

    // Sube hasta el tope y no mas.
    let up = mix.more_of_me(&grant, &[input(1)], true).await.unwrap();
    assert!(!up.at_ceiling);
    assert_eq!(level(&fake, input(1)), 0.0);

    let again = mix.more_of_me(&grant, &[input(1)], true).await.unwrap();
    assert!(again.at_ceiling);
    assert_eq!(level(&fake, input(1)), 0.0);
    assert_eq!(level(&fake, input(2)), -12.0);
}

#[tokio::test]
async fn less_of_me_respects_the_ceiling_for_the_rest() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant {
        ceiling: Fader::UNITY,
        ..Grant::full(bus(1))
    };
    put(&fake, input(1), -10.0).await;
    put(&fake, input(2), -0.5).await;
    // Puesto por el tecnico por encima del tope: ni sube ni se le recorta.
    put(&fake, input(3), 5.0).await;

    mix.more_of_me(&grant, &[input(1)], false).await.unwrap();
    assert_eq!(level(&fake, input(1)), -12.0);
    assert_eq!(level(&fake, input(2)), 0.0);
    assert_eq!(level(&fake, input(3)), 5.0);
}

#[tokio::test]
async fn more_of_me_brings_back_a_channel_that_was_off() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant::full(bus(1));

    mix.more_of_me(&grant, &[input(1)], true).await.unwrap();
    assert_eq!(level(&fake, input(1)), -30.0);
    // Y al reves no la enciende.
    mix.more_of_me(&grant, &[input(2)], false).await.unwrap();
    assert_eq!(fake.send_level(input(2), bus(1)), Fader::MIN);
}

#[tokio::test]
async fn more_of_me_never_switches_anything_off() {
    let fake = Arc::new(FakeMixer::new());
    let mix = MusicianMix::new(Arc::clone(&fake));
    let grant = Grant::full(bus(1));
    put(&fake, input(1), -10.0).await;
    put(&fake, input(2), -89.5).await;

    mix.more_of_me(&grant, &[input(1)], true).await.unwrap();
    assert!(fake.send_level(input(2), bus(1)).value() > 0.0);
}

#[tokio::test]
async fn more_of_me_needs_to_know_what_is_mine() {
    let mix = MusicianMix::new(Arc::new(FakeMixer::new()));
    let grant = Grant::full(bus(1));
    assert!(mix.more_of_me(&grant, &[], true).await.is_err());
    assert!(mix
        .more_of_me(&grant, &[ChannelId::main()], true)
        .await
        .is_err());
}
