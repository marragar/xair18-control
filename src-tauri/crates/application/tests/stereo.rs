#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use xair_application::{MixerPort, SetStereoLink};
use xair_domain::ChannelId;
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

#[tokio::test]
async fn linking_a_strip_links_its_pair_only() {
    let mixer = Arc::new(FakeMixer::new());
    let link = SetStereoLink::new(Arc::clone(&mixer));
    link.execute(input(4), true).await.unwrap();
    assert!(mixer.get_stereo_link(input(3)).await.unwrap());
    assert!(mixer.get_stereo_link(input(4)).await.unwrap());
    assert!(!mixer.get_stereo_link(input(5)).await.unwrap());
    assert!(!mixer
        .get_stereo_link(ChannelId::bus(3).unwrap())
        .await
        .unwrap());
    link.execute(input(3), false).await.unwrap();
    assert!(!mixer.get_stereo_link(input(4)).await.unwrap());
}

#[tokio::test]
async fn strips_without_a_pair_are_rejected() {
    let link = SetStereoLink::new(Arc::new(FakeMixer::new()));
    assert!(link.execute(ChannelId::main(), true).await.is_err());
    assert!(link.execute(ChannelId::aux_return(), true).await.is_err());
}
