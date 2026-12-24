//! Spec 063: macros.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{Level, Links, Macros, MixerPort, Step, TechnicianMix};
use xair_domain::{BusId, ChannelId, Fader, Mute};
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn db(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

fn rig() -> (Arc<FakeMixer>, Macros<FakeMixer>) {
    let fake = Arc::new(FakeMixer::new());
    let mix = TechnicianMix::new(
        Arc::clone(&fake),
        Arc::clone(&fake),
        Arc::new(Links::default()),
    );
    (Arc::clone(&fake), Macros::new(mix, fake))
}

#[tokio::test]
async fn steps_run_in_order_and_can_be_put_back() {
    let (fake, macros) = rig();
    let bus = BusId::new(2).unwrap();
    fake.set_fader(input(1), db(-6.0)).await.unwrap();
    fake.set_send_level(input(1), bus, db(-10.0)).await.unwrap();

    let ran = macros
        .run(&[
            Step::Mute {
                channel: input(2),
                mute: Mute::MUTED,
            },
            Step::Fader {
                channel: input(1),
                level: Level::By(3.0),
            },
            Step::Send {
                channel: input(1),
                bus,
                level: Level::To(db(0.0)),
            },
        ])
        .await;

    assert!(ran.failed.is_none());
    assert_eq!(fake.mute(input(2)), Mute::MUTED);
    assert!((fake.fader(input(1)).to_db() + 3.0).abs() < 0.1);
    assert_eq!(fake.send_level(input(1), bus), db(0.0));

    let back: Vec<Step> = ran.done.iter().map(|d| d.before).collect();
    macros.run(&back).await;

    assert_eq!(fake.mute(input(2)), Mute::UNMUTED);
    assert!((fake.fader(input(1)).to_db() + 6.0).abs() < 0.1);
    assert!((fake.send_level(input(1), bus).to_db() + 10.0).abs() < 0.1);
}

#[tokio::test]
async fn what_is_already_so_is_not_reported_and_closed_stays_closed() {
    let (fake, macros) = rig();

    let ran = macros
        .run(&[
            Step::Mute {
                channel: input(1),
                mute: Mute::UNMUTED,
            },
            Step::Fader {
                channel: input(1),
                level: Level::By(6.0),
            },
        ])
        .await;

    assert!(ran.done.is_empty());
    assert_eq!(fake.fader(input(1)), Fader::MIN);
}

#[tokio::test]
async fn a_failing_step_stops_but_keeps_what_was_done() {
    let (fake, macros) = rig();

    let ran = macros
        .run(&[
            Step::Mute {
                channel: input(1),
                mute: Mute::MUTED,
            },
            Step::Send {
                channel: ChannelId::main(),
                bus: BusId::new(1).unwrap(),
                level: Level::By(1.0),
            },
            Step::Mute {
                channel: input(2),
                mute: Mute::MUTED,
            },
        ])
        .await;

    assert!(ran.failed.is_some());
    assert_eq!(ran.done.len(), 1);
    assert_eq!(fake.mute(input(2)), Mute::UNMUTED);
}
