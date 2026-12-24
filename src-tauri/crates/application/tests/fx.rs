#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use xair_application::{FxRack, FxSends, MixerPort};
use xair_domain::{ChannelId, EffectType, Fader, FxId, FxParam, ParamValue, SendTap};
use xair_infra_fake::FakeMixer;

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn fx(n: u8) -> FxId {
    FxId::new(n).unwrap()
}

#[tokio::test]
async fn moving_one_send_touches_only_that_one() {
    let mixer = Arc::new(FakeMixer::new());
    let sends = FxSends::new(Arc::clone(&mixer));
    let level = Fader::new(0.5).unwrap();

    sends.set_level(input(3), fx(2), level).await.unwrap();

    let read = sends.of_channel(input(3)).await.unwrap();
    assert_eq!(read.len(), 4);
    for send in read {
        let expected = if send.fx == fx(2) { level } else { Fader::MIN };
        assert_eq!(send.level, expected);
    }
}

#[tokio::test]
async fn an_effect_lists_inputs_and_aux() {
    let sends = FxSends::new(Arc::new(FakeMixer::new()));

    let read = sends.to_fx(fx(1)).await.unwrap();

    assert_eq!(read.len(), 17);
    assert_eq!(read.last().unwrap().channel, ChannelId::aux_return());
}

#[tokio::test]
async fn returns_and_buses_have_no_effect_sends() {
    let sends = FxSends::new(Arc::new(FakeMixer::new()));
    for channel in [
        ChannelId::fx_return(1).unwrap(),
        ChannelId::bus(1).unwrap(),
        ChannelId::main(),
    ] {
        assert!(sends.of_channel(channel).await.is_err());
        assert!(sends.set_level(channel, fx(1), Fader::MAX).await.is_err());
        assert!(sends.set_tap(channel, fx(1), 3).await.is_err());
    }
}

#[tokio::test]
async fn the_tap_is_validated_and_written() {
    let mixer = Arc::new(FakeMixer::new());
    let sends = FxSends::new(Arc::clone(&mixer));

    sends.set_tap(input(1), fx(4), 3).await.unwrap();
    assert!(sends.set_tap(input(1), fx(4), 6).await.is_err());

    let tap = mixer.get_fx_send_tap(input(1), fx(4)).await.unwrap();
    assert_eq!(tap, SendTap::PreFader);
}

#[tokio::test]
async fn loading_an_effect_changes_only_that_processor() {
    let rack = FxRack::new(Arc::new(FakeMixer::new()));

    rack.load(fx(2), 10).await.unwrap();
    assert!(rack.load(fx(2), 61).await.is_err());

    let loaded: Vec<u8> = rack
        .effects()
        .await
        .unwrap()
        .iter()
        .map(|(_, effect)| effect.index())
        .collect();
    assert_eq!(loaded, [0, 10, 0, 0]);
}

#[tokio::test]
async fn params_follow_the_loaded_effect() {
    let mixer = Arc::new(FakeMixer::new());
    let rack = FxRack::new(Arc::clone(&mixer));
    // Sin cargar nada hay un Hall: 12 parametros.
    assert_eq!(rack.params(fx(1)).await.unwrap().len(), 12);
    rack.load(fx(1), 10).await.unwrap();
    rack.load(fx(2), 27).await.unwrap();
    assert_eq!(rack.params(fx(1)).await.unwrap().len(), 12);
    assert_eq!(rack.params(fx(2)).await.unwrap().len(), 64);
    assert_eq!(EffectType::new(33).unwrap().param_count(), 11);
}

#[tokio::test]
async fn writing_a_param_touches_only_that_one() {
    let mixer = Arc::new(FakeMixer::new());
    let rack = FxRack::new(Arc::clone(&mixer));
    rack.set_param(fx(3), 2, ParamValue::Level(0.25))
        .await
        .unwrap();
    rack.set_param(fx(3), 4, ParamValue::Choice(2))
        .await
        .unwrap();
    let params = rack.params(fx(3)).await.unwrap();
    assert_eq!(params[0].1, ParamValue::Level(0.5));
    assert_eq!(
        params[1],
        (FxParam::new(2).unwrap(), ParamValue::Level(0.25))
    );
    assert_eq!(params[3].1, ParamValue::Choice(2));
    let other = mixer
        .get_effect_param(fx(4), FxParam::new(2).unwrap())
        .await
        .unwrap();
    assert_eq!(other, ParamValue::Level(0.5));
}

#[tokio::test]
async fn bad_params_are_rejected_and_loading_resets_them() {
    let mixer = Arc::new(FakeMixer::new());
    let rack = FxRack::new(Arc::clone(&mixer));
    assert!(rack
        .set_param(fx(1), 0, ParamValue::Choice(0))
        .await
        .is_err());
    assert!(rack
        .set_param(fx(1), 65, ParamValue::Choice(0))
        .await
        .is_err());
    assert!(rack
        .set_param(fx(1), 1, ParamValue::Level(1.5))
        .await
        .is_err());
    rack.set_param(fx(1), 1, ParamValue::Level(1.0))
        .await
        .unwrap();
    rack.load(fx(1), 5).await.unwrap();
    assert_eq!(
        rack.params(fx(1)).await.unwrap()[0].1,
        ParamValue::Level(0.5)
    );
}
