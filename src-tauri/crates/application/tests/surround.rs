//! Spec 066: panorama surround con dos parejas de buses.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{GroupedMix, Groups, Links, MixerPort, Speakers, Surround, TechnicianMix};
use xair_domain::{BusId, ChannelId, Depth, Fader, Pan};
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn bus(n: u8) -> BusId {
    BusId::new(n).unwrap()
}

fn db(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

struct Rig {
    fake: Arc<FakeMixer>,
    mix: GroupedMix<FakeMixer>,
    surround: Surround<FakeMixer>,
}

fn rig() -> Rig {
    let fake = Arc::new(FakeMixer::new());
    let links = Arc::new(Links::default());
    let technician = || TechnicianMix::new(Arc::clone(&fake), Arc::clone(&fake), links.clone());
    let mix = GroupedMix::new(
        technician(),
        technician(),
        Arc::clone(&fake),
        Arc::clone(&fake),
        Arc::new(Groups::default()),
    );
    let surround = Surround::new(Arc::clone(&fake));
    Rig {
        fake,
        mix,
        surround,
    }
}

fn speakers() -> Speakers {
    Speakers::new(bus(1), bus(3)).unwrap()
}

#[test]
fn speakers_are_two_different_pairs() {
    assert!(Speakers::new(bus(2), bus(3)).is_err());
    assert!(Speakers::new(bus(3), bus(3)).is_err());
    assert!(Speakers::new(bus(5), bus(1)).is_ok());
}

#[tokio::test]
async fn reads_where_the_channel_is_and_if_the_pairs_are_linked() {
    let rig = rig();
    rig.fake.simulate_stereo_link(bus(1).channel().unwrap());
    rig.fake
        .set_send_level(input(1), bus(1), db(0.0))
        .await
        .unwrap();

    let state = rig.surround.read(input(1), speakers()).await.unwrap();

    assert_eq!(state.x, Pan::CENTER);
    assert!(state.front_linked);
    assert!(!state.rear_linked);
    let depth = state.depth.unwrap();
    assert!((depth.front - 1.0).abs() < 0.001);
    assert!(depth.level_db.abs() < 0.1);
}

#[tokio::test]
async fn a_closed_channel_has_no_depth() {
    let rig = rig();
    let state = rig.surround.read(input(1), speakers()).await.unwrap();
    assert_eq!(state.depth, None);
}

#[tokio::test]
async fn placing_writes_the_four_sends_and_the_two_pans() {
    let rig = rig();
    let x = Pan::new(0.2).unwrap();
    let depth = Depth {
        level_db: 0.0,
        front: 0.0,
    };

    let written = rig
        .surround
        .place(&rig.mix, input(1), speakers(), x, depth, 1)
        .await
        .unwrap();

    assert_eq!(written.len(), 4);
    for n in [1, 2] {
        assert_eq!(rig.fake.send_level(input(1), bus(n)), Fader::MIN);
    }
    for n in [3, 4] {
        assert_eq!(rig.fake.send_level(input(1), bus(n)), Fader::UNITY);
    }
    for n in [1, 3] {
        assert_eq!(rig.fake.get_send_pan(input(1), bus(n)).await.unwrap(), x);
    }
}

#[tokio::test]
async fn a_strip_without_sends_cannot_be_placed() {
    let rig = rig();
    assert!(rig
        .surround
        .read(ChannelId::main(), speakers())
        .await
        .is_err());
}
