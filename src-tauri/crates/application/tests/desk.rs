//! Leer y recuperar la mesa entera contra el adaptador en memoria.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{AppError, Applied, ApplyDesk, MixerPort, PortError, ReadDesk};
use xair_domain::{
    BusId, ChannelId, ChannelName, Control, Fader, Gain, Mute, Param, SendTap, Setting,
};
use xair_infra_fake::FakeMixer;

fn ch(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

#[tokio::test]
async fn a_desk_comes_back_after_touching_everything() {
    let mixer = Arc::new(FakeMixer::new());
    let bus = BusId::new(2).unwrap();
    mixer.set_fader(ch(1), Fader::UNITY).await.unwrap();
    mixer
        .set_name(ch(1), ChannelName::new("Bombo").unwrap())
        .await
        .unwrap();
    let reading = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    assert_eq!(reading.missing, 0);

    let on = Setting::new(Param::CompOn, 1.0).unwrap();
    mixer.set_fader(ch(1), Fader::MIN).await.unwrap();
    mixer.set_mute(ch(2), Mute::MUTED).await.unwrap();
    mixer
        .set_name(ch(1), ChannelName::new("x").unwrap())
        .await
        .unwrap();
    mixer
        .set_gain(ch(3), Gain::from_db(30.0).unwrap())
        .await
        .unwrap();
    mixer.set_phantom(ch(3), true).await.unwrap();
    mixer
        .set_send_level(ch(4), bus, Fader::UNITY)
        .await
        .unwrap();
    mixer
        .set_send_tap(ch(4), bus, SendTap::Input)
        .await
        .unwrap();
    mixer.set_param(ch(5), on).await.unwrap();

    let apply = ApplyDesk::new(Arc::clone(&mixer));
    let done = apply.execute(&reading.desk).await;
    assert_eq!(
        done,
        Ok(Applied {
            changed: 8,
            failed: 0
        })
    );
    let again = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    assert_eq!(again, reading);
    assert_eq!(apply.execute(&reading.desk).await, Ok(Applied::default()));
}

#[tokio::test]
async fn a_strip_with_another_source_keeps_its_preamp_untouched() {
    let mixer = Arc::new(FakeMixer::new());
    let saved = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    mixer.set_phantom(ch(1), true).await.unwrap();
    mixer.simulate_input_source(ch(1), 5);
    let done = ApplyDesk::new(Arc::clone(&mixer))
        .execute(&saved.desk)
        .await;
    assert_eq!(
        done,
        Ok(Applied {
            changed: 0,
            failed: 2
        })
    );
    assert_eq!(mixer.get_phantom(ch(1)).await, Ok(true));
}

#[tokio::test]
async fn what_the_mixer_does_not_answer_is_counted() {
    let mixer = Arc::new(FakeMixer::new());
    mixer.simulate_missing_param(Param::GateMode);
    let reading = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    assert_eq!(reading.missing, 16);
    let has = |c| reading.desk.values().iter().any(|(_, v)| v.control() == c);
    assert!(has(Control::Param(Param::GateOn)));
    assert!(!has(Control::Param(Param::GateMode)));
}

#[tokio::test]
async fn without_connection_nothing_is_read() {
    let mixer = Arc::new(FakeMixer::new());
    mixer.set_offline(true);
    let result = ReadDesk::new(mixer).execute().await;
    assert_eq!(result, Err(AppError::Port(PortError::NotConnected)));
}
