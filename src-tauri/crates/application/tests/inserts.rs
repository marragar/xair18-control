#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use xair_application::{Inserts, MixerPort};
use xair_domain::{ChannelId, InsertSlot};
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

#[tokio::test]
async fn lists_inputs_buses_and_main_but_not_returns() {
    let inserts = Inserts::new(Arc::new(FakeMixer::new()));
    let all = inserts.all().await.unwrap();
    assert_eq!(all.len(), 16 + 6 + 1);
    assert!(all.iter().all(|i| i.channel.insert_slots() > 0));
    assert!(all.iter().all(|i| i.slot == InsertSlot::NONE && !i.on));
}

#[tokio::test]
async fn assigning_touches_only_that_strip() {
    let mixer = Arc::new(FakeMixer::new());
    let inserts = Inserts::new(Arc::clone(&mixer));
    inserts.assign(input(3), 8).await.unwrap();
    inserts.set_on(input(3), true).await.unwrap();
    assert_eq!(mixer.get_insert_slot(input(3)).await.unwrap().index(), 8);
    assert!(mixer.get_insert_on(input(3)).await.unwrap());
    assert_eq!(
        mixer.get_insert_slot(input(4)).await.unwrap(),
        InsertSlot::NONE
    );
}

#[tokio::test]
async fn impossible_slots_are_rejected() {
    let inserts = Inserts::new(Arc::new(FakeMixer::new()));
    assert!(inserts.assign(ChannelId::main(), 4).await.is_ok());
    assert!(inserts.assign(ChannelId::main(), 5).await.is_err());
    assert!(inserts.assign(input(1), 9).await.is_err());
    assert!(inserts.assign(ChannelId::aux_return(), 1).await.is_err());
    assert!(inserts
        .set_on(ChannelId::fx_return(1).unwrap(), true)
        .await
        .is_err());
}
