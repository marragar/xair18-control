//! Spec 065: medir la sala.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{MasterEq, MixerPort, RoomEq};
use xair_domain::{ChannelId, GeqBand, Param, Setting};
use xair_infra_fake::FakeMixer;

async fn get(fake: &FakeMixer, param: Param) -> f32 {
    fake.get_param(ChannelId::main(), param)
        .await
        .unwrap()
        .value()
}

#[tokio::test]
async fn the_master_eq_can_be_read_bypassed_and_put_back() {
    let fake = Arc::new(FakeMixer::new());
    let first = GeqBand::all().next().unwrap();
    for (param, value) in [(Param::EqOn, 1.0), (Param::GeqGain(first), -4.5)] {
        fake.set_param(ChannelId::main(), Setting::new(param, value).unwrap())
            .await
            .unwrap();
    }
    let room = RoomEq::new(Arc::clone(&fake));

    let before = room.read().await.unwrap();
    assert_eq!(before.gains.len(), 31);
    assert_eq!(before.gains[0], -4.5);
    assert!(before.on);

    room.switch(false).await.unwrap();
    assert_eq!(get(&fake, Param::EqOn).await, 0.0);

    let mut gains = vec![0.0; 31];
    gains[17] = -6.0;
    room.write_all(&MasterEq {
        on: true,
        mode: 1,
        gains,
    })
    .await
    .unwrap();
    assert_eq!(get(&fake, Param::EqMode).await, 1.0);
    assert_eq!(get(&fake, Param::GeqGain(first)).await, 0.0);

    room.write_all(&before).await.unwrap();
    assert_eq!(room.read().await.unwrap(), before);
}

#[tokio::test]
async fn a_short_list_of_gains_is_rejected() {
    let room = RoomEq::new(Arc::new(FakeMixer::new()));
    let short = MasterEq {
        on: true,
        mode: 1,
        gains: vec![0.0; 3],
    };
    assert!(room.write_all(&short).await.is_err());
}
