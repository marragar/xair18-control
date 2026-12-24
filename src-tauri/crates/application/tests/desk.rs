//! Leer y recuperar la mesa entera contra el adaptador en memoria.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use xair_application::{AppError, Applied, ApplyDesk, CompareDesk, MixerPort, PortError, ReadDesk};
use xair_domain::{
    BusId, ChannelId, ChannelName, Control, DeskGroup, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, Mute, Output, OutputKind, Param, ParamValue, Route, SendTap, Setting,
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

#[tokio::test]
async fn differences_are_listed_and_restored_by_strip() {
    let mixer = Arc::new(FakeMixer::new());
    let compare = CompareDesk::new(Arc::clone(&mixer));
    let without = compare.differences().await;
    assert!(matches!(without, Err(AppError::InvalidInput(_))));

    assert_eq!(compare.remember().await, Ok(0));
    assert_eq!(compare.differences().await, Ok(Vec::new()));
    let threshold = Setting::new(Param::CompThreshold, -12.0).unwrap();
    mixer.set_param(ch(1), threshold).await.unwrap();
    mixer.set_fader(ch(1), Fader::UNITY).await.unwrap();
    mixer.set_mute(ch(2), Mute::MUTED).await.unwrap();
    assert_eq!(compare.differences().await.unwrap().len(), 3);

    let done = compare.restore(vec![DeskGroup::Strip(ch(1))]).await;
    assert_eq!(
        done,
        Ok(Applied {
            changed: 2,
            failed: 0
        })
    );
    let left = compare.differences().await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].channel, ch(2));
}

#[tokio::test]
async fn a_failed_reading_leaves_no_reference() {
    let mixer = Arc::new(FakeMixer::new());
    let compare = CompareDesk::new(Arc::clone(&mixer));
    compare.remember().await.unwrap();
    mixer.set_offline(true);
    assert!(compare.remember().await.is_err());
    mixer.set_offline(false);
    let result = compare.differences().await;
    assert!(matches!(result, Err(AppError::InvalidInput(_))));
}

#[tokio::test]
async fn effects_sends_inserts_links_and_outputs_come_back_too() {
    let mixer = Arc::new(FakeMixer::new());
    let fx = FxId::new(1).unwrap();
    let param = FxParam::new(2).unwrap();
    let delay = EffectType::new(10).unwrap();
    let aux = Output::new(OutputKind::Aux, 1).unwrap();
    let level = ParamValue::Level(0.8);
    mixer.set_effect_type(fx, delay).await.unwrap();
    mixer.set_effect_param(fx, param, level).await.unwrap();
    let saved = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    assert_eq!(saved.missing, 0);
    let route = mixer.get_route(aux).await.unwrap();

    // Otro algoritmo, y todo lo demas tocado.
    mixer
        .set_effect_type(fx, EffectType::new(0).unwrap())
        .await
        .unwrap();
    mixer
        .set_fx_send_level(ch(1), fx, Fader::UNITY)
        .await
        .unwrap();
    mixer
        .set_insert_slot(ch(2), InsertSlot::new(1).unwrap())
        .await
        .unwrap();
    mixer.set_insert_on(ch(2), true).await.unwrap();
    mixer.set_stereo_link(ch(3), true).await.unwrap();
    mixer.set_route(Route::new(aux, 0).unwrap()).await.unwrap();

    let done = ApplyDesk::new(Arc::clone(&mixer))
        .execute(&saved.desk)
        .await
        .unwrap();
    assert_eq!(done.failed, 0);
    assert_eq!(mixer.get_effect_type(fx).await, Ok(delay));
    assert_eq!(mixer.get_effect_param(fx, param).await, Ok(level));
    assert_eq!(mixer.get_fx_send_level(ch(1), fx).await, Ok(Fader::MIN));
    assert_eq!(mixer.get_insert_on(ch(2)).await, Ok(false));
    assert_eq!(mixer.get_stereo_link(ch(3)).await, Ok(false));
    assert_eq!(mixer.get_route(aux).await, Ok(route));
    let again = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    assert_eq!(again, saved);
}

#[tokio::test]
async fn what_linking_copies_over_is_put_back() {
    let mixer = Arc::new(FakeMixer::new());
    mixer.simulate_link_copy();
    mixer.set_stereo_link(ch(1), true).await.unwrap();
    mixer.set_fader(ch(2), Fader::UNITY).await.unwrap();
    let saved = ReadDesk::new(Arc::clone(&mixer)).execute().await.unwrap();
    mixer.set_stereo_link(ch(1), false).await.unwrap();
    mixer.set_fader(ch(1), Fader::MIN).await.unwrap();
    // Al volver a enlazar, la par toma el fader de la impar.
    mixer.set_fader(ch(2), Fader::UNITY).await.unwrap();

    let done = ApplyDesk::new(Arc::clone(&mixer))
        .execute(&saved.desk)
        .await
        .unwrap();
    assert_eq!(done.failed, 0);
    assert_eq!(mixer.get_fader(ch(2)).await, Ok(Fader::UNITY));
}

#[tokio::test]
async fn outputs_are_restored_apart_from_the_main_strip() {
    let mixer = Arc::new(FakeMixer::new());
    let compare = CompareDesk::new(Arc::clone(&mixer));
    assert_eq!(compare.remember().await, Ok(0));
    let aux = Output::new(OutputKind::Aux, 2).unwrap();
    mixer.set_route(Route::new(aux, 3).unwrap()).await.unwrap();
    let main = ChannelId::main();
    mixer.set_fader(main, Fader::UNITY).await.unwrap();
    let found = compare.differences().await.unwrap();
    assert_eq!(found.len(), 2);

    compare.restore(vec![DeskGroup::Outputs]).await.unwrap();
    let left = compare.differences().await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].group(), DeskGroup::Strip(main));
    assert_eq!(mixer.get_fader(main).await, Ok(Fader::UNITY));
}

#[tokio::test]
async fn restoring_the_link_puts_the_other_strip_back_too() {
    let mixer = Arc::new(FakeMixer::new());
    mixer.simulate_link_copy();
    mixer.set_stereo_link(ch(1), true).await.unwrap();
    mixer.set_fader(ch(2), Fader::UNITY).await.unwrap();
    let compare = CompareDesk::new(Arc::clone(&mixer));
    compare.remember().await.unwrap();
    mixer.set_stereo_link(ch(1), false).await.unwrap();

    // Solo se pide el 1, pero al enlazar su fader pasa al 2.
    let done = compare.restore(vec![DeskGroup::Strip(ch(1))]).await;
    assert_eq!(done.unwrap().failed, 0);
    assert_eq!(mixer.get_fader(ch(2)).await, Ok(Fader::UNITY));
    assert_eq!(compare.differences().await, Ok(Vec::new()));
}
