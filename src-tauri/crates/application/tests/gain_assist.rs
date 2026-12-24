//! Spec 059: cambiar la ganancia sin alterar la mezcla.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use xair_application::{AssistedGain, MixerEvent, MixerPort, Observed};
use xair_domain::{BusId, ChannelId, Fader, FxId, Gain, Param, SendTap, Setting};
use xair_infra_fake::FakeMixer;

fn input() -> ChannelId {
    ChannelId::input(1).unwrap()
}

fn bus(n: u8) -> BusId {
    BusId::new(n).unwrap()
}

fn level(db: f32) -> Fader {
    Fader::from_db(db).unwrap()
}

/// dB con un decimal; -99 si esta apagado.
fn db(fader: Fader) -> f32 {
    let value = fader.to_db();
    if value.is_finite() {
        (value * 10.0).round() / 10.0
    } else {
        -99.0
    }
}

struct Rig {
    fake: Arc<FakeMixer>,
    assist: AssistedGain<Observed<FakeMixer>>,
    written: Arc<Mutex<Vec<MixerEvent>>>,
}

fn rig() -> Rig {
    let fake = Arc::new(FakeMixer::new());
    let written = Arc::new(Mutex::new(Vec::new()));
    let observe = || {
        let written = Arc::clone(&written);
        Arc::new(Observed::new(Arc::clone(&fake), move |event| {
            written.lock().unwrap().push(event);
        }))
    };
    let assist = AssistedGain::new(observe(), observe());
    Rig {
        fake,
        assist,
        written,
    }
}

impl Rig {
    async fn set(&self, param: Param, value: f32) {
        let setting = Setting::new(param, value).unwrap();
        self.fake.set_param(input(), setting).await.unwrap();
    }

    async fn get(&self, param: Param) -> f32 {
        self.fake.get_param(input(), param).await.unwrap().value()
    }

    /// Envio al bus `n` a `value` dB saliendo de `tap`.
    async fn send(&self, n: u8, tap: SendTap, value: f32) {
        self.fake.set_send_tap(input(), bus(n), tap).await.unwrap();
        self.fake
            .set_send_level(input(), bus(n), level(value))
            .await
            .unwrap();
    }

    fn send_db(&self, n: u8) -> f32 {
        db(self.fake.send_level(input(), bus(n)))
    }

    async fn gain(&self, value: f32) -> bool {
        self.assist.execute(input(), value).await.unwrap().short
    }
}

#[tokio::test]
async fn thresholds_fader_and_pre_sends_make_up_for_the_gain() {
    let rig = rig();
    rig.set(Param::GateThreshold, -50.0).await;
    rig.set(Param::CompThreshold, -20.0).await;
    rig.fake.set_fader(input(), level(0.0)).await.unwrap();
    rig.send(1, SendTap::PreFader, -10.0).await;
    rig.send(2, SendTap::PostFader, -10.0).await;
    let fx = FxId::new(1).unwrap();
    rig.fake
        .set_fx_send_tap(input(), fx, SendTap::PostEq)
        .await
        .unwrap();
    rig.fake
        .set_fx_send_level(input(), fx, level(-5.0))
        .await
        .unwrap();

    assert!(!rig.gain(6.0).await);

    assert_eq!(
        rig.fake.get_gain(input()).await,
        Ok(Gain::from_db(6.0).unwrap())
    );
    assert_eq!(rig.get(Param::GateThreshold).await, -44.0);
    assert_eq!(rig.get(Param::CompThreshold).await, -14.0);
    assert_eq!(db(rig.fake.fader(input())), -6.0);
    assert_eq!(rig.send_db(1), -16.0);
    // Ya va compensado con el fader.
    assert_eq!(rig.send_db(2), -10.0);
    assert_eq!(
        db(rig.fake.get_fx_send_level(input(), fx).await.unwrap()),
        -11.0
    );
}

#[tokio::test]
async fn a_threshold_that_listens_to_another_strip_is_left_alone() {
    let rig = rig();
    rig.set(Param::GateThreshold, -50.0).await;
    rig.set(Param::GateKeySource, 2.0).await;
    rig.set(Param::CompThreshold, -20.0).await;

    rig.gain(6.0).await;

    assert_eq!(rig.get(Param::GateThreshold).await, -50.0);
    assert_eq!(rig.get(Param::CompThreshold).await, -14.0);
}

#[tokio::test]
async fn with_the_usb_as_source_only_the_gain_changes() {
    let rig = rig();
    rig.set(Param::UsbInput, 1.0).await;
    rig.set(Param::CompThreshold, -20.0).await;
    rig.fake.set_fader(input(), level(0.0)).await.unwrap();

    rig.gain(6.0).await;

    assert_eq!(rig.get(Param::CompThreshold).await, -20.0);
    assert_eq!(db(rig.fake.fader(input())), 0.0);
}

#[tokio::test]
async fn what_does_not_fit_comes_back_when_the_gain_returns() {
    let rig = rig();
    rig.set(Param::CompThreshold, -2.0).await;
    rig.fake.set_fader(input(), level(8.0)).await.unwrap();

    // Bajando, el fader pediria +14; subiendo, el umbral +4.
    for (away, fader, threshold) in [(-6.0, 10.0, -8.0), (6.0, 2.0, 0.0)] {
        rig.gain(away).await;
        assert_eq!(db(rig.fake.fader(input())), fader);
        assert_eq!(rig.get(Param::CompThreshold).await, threshold);

        rig.gain(0.0).await;
        assert_eq!(db(rig.fake.fader(input())), 8.0);
        assert_eq!(rig.get(Param::CompThreshold).await, -2.0);
    }
}

#[tokio::test]
async fn what_does_not_fit_is_reported() {
    let rig = rig();
    rig.fake.set_fader(input(), level(8.0)).await.unwrap();
    assert!(rig.gain(-6.0).await);
}

#[tokio::test]
async fn many_small_steps_leave_no_drift() {
    let rig = rig();
    rig.send(1, SendTap::PreFader, -45.0).await;
    let before = rig.fake.send_level(input(), bus(1));

    for step in (1..=20).chain((0..20).rev()) {
        rig.gain(f32::from(step as u8) * 0.5).await;
    }

    assert!((rig.fake.send_level(input(), bus(1)).value() - before.value()).abs() < 1e-4);
}

#[tokio::test]
async fn what_is_off_stays_off() {
    let rig = rig();
    rig.send(1, SendTap::PreFader, -200.0).await;

    rig.gain(-12.0).await;

    assert_eq!(rig.fake.fader(input()), Fader::MIN);
    assert_eq!(rig.send_db(1), -99.0);
}

#[tokio::test]
async fn going_up_lowers_the_levels_first() {
    let rig = rig();
    rig.fake.set_fader(input(), level(0.0)).await.unwrap();
    let kind = |event: &MixerEvent| match event {
        MixerEvent::GainChanged { .. } => "gain",
        MixerEvent::FaderChanged { .. } => "fader",
        _ => "other",
    };
    let order = |rig: &Rig| {
        let mut written = rig.written.lock().unwrap();
        written
            .drain(..)
            .map(|e| kind(&e))
            .filter(|k| *k != "other")
            .collect::<Vec<_>>()
    };

    rig.gain(6.0).await;
    assert_eq!(order(&rig), ["fader", "gain"]);
    rig.gain(0.0).await;
    assert_eq!(order(&rig), ["gain", "fader"]);
}

#[tokio::test]
async fn a_strip_without_its_own_preamp_is_not_touched() {
    let rig = rig();
    rig.fake.simulate_input_source(input(), 3);

    assert!(rig.assist.execute(input(), 6.0).await.is_err());
    assert!(rig.written.lock().unwrap().is_empty());
}
