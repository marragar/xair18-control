//! Spec 061: grupos de canales y «elegir varios».
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{Group, GroupedMix, Groups, Linked, Links, MixerPort, TechnicianMix};
use xair_domain::{BusId, ChannelId, Fader, Mute, Pan, Param, Setting};
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn bus(n: u8) -> BusId {
    BusId::new(n).unwrap()
}

fn level(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

/// dB con un decimal; -99 si esta cerrado.
fn db(fader: Fader) -> f32 {
    if fader == Fader::MIN {
        -99.0
    } else {
        (fader.to_db() * 10.0).round() / 10.0
    }
}

struct Rig {
    fake: Arc<FakeMixer>,
    groups: Arc<Groups>,
    mix: GroupedMix<FakeMixer>,
}

/// Los canales 1, 2 y 3 en un grupo que comparte `linked`.
fn rig(linked: &[Linked]) -> Rig {
    let fake = Arc::new(FakeMixer::new());
    let links = Arc::new(Links::default());
    let groups = Arc::new(Groups::default());
    groups.replace(vec![Group {
        members: vec![input(1), input(2), input(3)],
        linked: linked.to_vec(),
    }]);
    let technician = || TechnicianMix::new(Arc::clone(&fake), Arc::clone(&fake), links.clone());
    let mix = GroupedMix::new(
        technician(),
        technician(),
        Arc::clone(&fake),
        Arc::clone(&fake),
        Arc::clone(&groups),
    );
    Rig { fake, groups, mix }
}

impl Rig {
    async fn put(&self, n: u8, value: f32) {
        self.fake.set_fader(input(n), level(value)).await.unwrap();
    }

    fn at(&self, n: u8) -> f32 {
        db(self.fake.fader(input(n)))
    }

    async fn move_one(&self, value: f32, gesture: u32) {
        self.mix
            .set_fader(input(1), level(value), gesture)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn faders_move_together_keeping_the_difference() {
    let rig = rig(&[Linked::Fader]);
    rig.put(1, 0.0).await;
    rig.put(2, -10.0).await;
    rig.put(3, -20.0).await;

    rig.move_one(-5.0, 1).await;

    assert_eq!((rig.at(2), rig.at(3)), (-15.0, -25.0));
}

#[tokio::test]
async fn what_hits_the_top_comes_back() {
    let rig = rig(&[Linked::Fader]);
    rig.put(1, 0.0).await;
    rig.put(2, 5.0).await;

    rig.move_one(10.0, 1).await;
    assert_eq!(rig.at(2), 10.0);
    rig.move_one(0.0, 1).await;
    assert_eq!(rig.at(2), 5.0);
}

#[tokio::test]
async fn closed_channels_stay_closed() {
    let rig = rig(&[Linked::Fader]);
    rig.put(1, 0.0).await;

    rig.move_one(5.0, 1).await;

    assert_eq!(rig.at(2), -99.0);
}

#[tokio::test]
async fn a_closed_leader_drags_nobody() {
    let rig = rig(&[Linked::Fader]);
    rig.put(2, -10.0).await;

    // Un arrastre desde abajo, en varios pasos.
    for value in [-70.0, -30.0, 0.0] {
        rig.move_one(value, 7).await;
    }

    assert_eq!(rig.at(2), -10.0);
}

#[tokio::test]
async fn going_down_to_the_bottom_and_back_restores() {
    let rig = rig(&[Linked::Fader]);
    rig.put(1, 0.0).await;
    rig.put(2, -10.0).await;

    rig.move_one(-200.0, 1).await;
    assert!(rig.at(2) < -70.0);
    // Aunque sea otro arrastre: lo que se cerro con este mando vuelve.
    rig.move_one(0.0, 2).await;
    assert_eq!(rig.at(2), -10.0);
}

#[tokio::test]
async fn sends_are_linked_apart_from_the_fader() {
    let rig = rig(&[Linked::Sends]);
    rig.put(1, 0.0).await;
    rig.put(2, 0.0).await;
    for (n, value) in [(1, 0.0), (2, -6.0)] {
        rig.fake
            .set_send_level(input(n), bus(1), level(value))
            .await
            .unwrap();
    }

    rig.move_one(-5.0, 1).await;
    rig.mix
        .set_send(input(1), bus(1), level(-10.0), 2)
        .await
        .unwrap();

    assert_eq!(rig.at(2), 0.0);
    assert_eq!(db(rig.fake.send_level(input(2), bus(1))), -16.0);
}

#[tokio::test]
async fn mute_pan_and_processing_follow_only_if_linked() {
    let rig = rig(&[Linked::Mute, Linked::Pan, Linked::Comp]);
    let threshold = Setting::new(Param::CompThreshold, -12.0).unwrap();
    let gate = Setting::new(Param::GateThreshold, -12.0).unwrap();

    rig.mix.follow_mute(input(1), Mute::MUTED).await.unwrap();
    rig.mix
        .set_pan(input(1), Pan::new(0.7).unwrap())
        .await
        .unwrap();
    rig.mix.follow_param(input(1), threshold).await.unwrap();
    rig.mix.follow_param(input(1), gate).await.unwrap();

    assert_eq!(rig.fake.mute(input(2)), Mute::MUTED);
    let pan = rig.fake.get_pan(input(3)).await.unwrap().value();
    assert!((pan - 0.7).abs() < 1e-4);
    let read = |param| rig.fake.get_param(input(2), param);
    assert_eq!(read(Param::CompThreshold).await.unwrap(), threshold);
    assert_ne!(read(Param::GateThreshold).await.unwrap(), gate);
}

#[tokio::test]
async fn the_group_fader_moves_every_member() {
    let rig = rig(&[]);
    rig.put(1, 0.0).await;
    rig.put(2, -10.0).await;

    rig.mix
        .move_group(
            1,
            &[input(1), input(2), input(3)],
            level(0.0),
            level(-3.0),
            1,
        )
        .await
        .unwrap();

    assert_eq!((rig.at(1), rig.at(2), rig.at(3)), (-3.0, -13.0, -99.0));
}

#[tokio::test]
async fn a_channel_in_two_groups_is_dragged_once() {
    let rig = rig(&[Linked::Fader]);
    let group = |members: Vec<ChannelId>| Group {
        members,
        linked: vec![Linked::Fader],
    };
    rig.groups.replace(vec![
        group(vec![input(1), input(2)]),
        group(vec![input(2), input(1), input(3)]),
    ]);

    assert_eq!(
        rig.groups.followers(input(1), Linked::Fader),
        vec![input(2), input(3)]
    );
    assert!(rig.groups.followers(input(1), Linked::Mute).is_empty());
}
