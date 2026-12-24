//! Spec 064: detector de acoples.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use xair_application::{CutOutcome, FeedbackCut, FeedbackWatch, MixerPort, Refusal};
use xair_domain::{
    ChannelId, EqBand, GeqBand, MeterBlock, MeterFrame, MeterLevel, Param, ParamBlock, Setting,
};
use xair_infra_fake::FakeMixer;

fn bus() -> ChannelId {
    ChannelId::bus(1).unwrap()
}

async fn set(fake: &FakeMixer, channel: ChannelId, param: Param, value: f32) {
    fake.set_param(channel, Setting::new(param, value).unwrap())
        .await
        .unwrap();
}

async fn get(fake: &FakeMixer, channel: ChannelId, param: Param) -> f32 {
    fake.get_param(channel, param).await.unwrap().value()
}

/// El ecualizador puesto, plano.
async fn flat(fake: &FakeMixer, channel: ChannelId) {
    set(fake, channel, Param::EqOn, 1.0).await;
    for param in Param::in_block(channel, ParamBlock::Eq) {
        match param {
            Param::EqType(_) => set(fake, channel, param, 2.0).await,
            Param::EqGain(_) => set(fake, channel, param, 0.0).await,
            Param::EqFrequency(_) => set(fake, channel, param, 100.0).await,
            _ => {}
        }
    }
}

fn gain_of(outcome: CutOutcome) -> (Param, f32) {
    let CutOutcome::Done(cut) = outcome else {
        panic!("{outcome:?}");
    };
    (cut.gain, cut.after_db)
}

#[tokio::test]
async fn a_free_band_becomes_a_narrow_cut_and_deepens_up_to_the_limit() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(3).unwrap();
    flat(&fake, ch).await;
    let cut = FeedbackCut::new(Arc::clone(&fake));

    let (gain, db) = gain_of(cut.execute(ch, 2500.0, 6.0).await.unwrap());
    let Param::EqGain(band) = gain else {
        panic!("{gain:?}");
    };
    assert_eq!(db, -3.0);
    let hz = get(&fake, ch, Param::EqFrequency(band)).await;
    assert!((2400.0..2600.0).contains(&hz), "{hz}");
    assert!(get(&fake, ch, Param::EqQ(band)).await > 9.0);

    // El mismo acople vuelve a la misma banda.
    assert_eq!(
        gain_of(cut.execute(ch, 2510.0, 6.0).await.unwrap()),
        (gain, -6.0)
    );
    assert_eq!(
        cut.execute(ch, 2500.0, 6.0).await.unwrap(),
        CutOutcome::Refused(Refusal::AtLimit)
    );
}

#[tokio::test]
async fn bands_in_use_are_left_alone() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(1).unwrap();
    flat(&fake, ch).await;
    let cut = FeedbackCut::new(Arc::clone(&fake));
    // Las entradas tienen cuatro bandas.
    for n in 0..4 {
        let (gain, _) = gain_of(
            cut.execute(ch, 200.0 * (n as f32 * 2.0 + 1.0), 9.0)
                .await
                .unwrap(),
        );
        assert!(matches!(gain, Param::EqGain(_)));
    }
    assert_eq!(
        cut.execute(ch, 8000.0, 9.0).await.unwrap(),
        CutOutcome::Refused(Refusal::NoFreeBand)
    );
}

#[tokio::test]
async fn a_bus_with_the_graphic_eq_is_cut_there() {
    let fake = Arc::new(FakeMixer::new());
    set(&fake, bus(), Param::EqOn, 1.0).await;
    set(&fake, bus(), Param::EqMode, 1.0).await;
    let band = GeqBand::nearest(1000.0);
    set(&fake, bus(), Param::GeqGain(band), 0.0).await;
    let cut = FeedbackCut::new(Arc::clone(&fake));

    let (gain, db) = gain_of(cut.execute(bus(), 1000.0, 9.0).await.unwrap());

    assert_eq!(gain, Param::GeqGain(band));
    assert_eq!(db, -3.0);
    assert_eq!(get(&fake, bus(), Param::GeqGain(band)).await, -3.0);
}

#[tokio::test]
async fn a_switched_off_eq_is_only_turned_on_if_nothing_else_would_change() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(2).unwrap();
    flat(&fake, ch).await;
    set(&fake, ch, Param::EqOn, 0.0).await;
    let cut = FeedbackCut::new(Arc::clone(&fake));
    let low = EqBand::ALL[0];
    set(&fake, ch, Param::EqGain(low), 4.0).await;

    assert_eq!(
        cut.execute(ch, 3000.0, 6.0).await.unwrap(),
        CutOutcome::Refused(Refusal::EqOff)
    );

    set(&fake, ch, Param::EqGain(low), 0.0).await;
    gain_of(cut.execute(ch, 3000.0, 6.0).await.unwrap());
    assert_eq!(get(&fake, ch, Param::EqOn).await, 1.0);
}

fn rta(band: usize) -> MeterFrame {
    let mut levels = vec![MeterLevel::from_raw(-70 * 256); 100];
    levels[band] = MeterLevel::from_raw(-20 * 256);
    MeterFrame::new(MeterBlock::Rta, &levels).unwrap()
}

#[tokio::test]
async fn it_hears_only_the_source_it_listens_to() {
    let fake = Arc::new(FakeMixer::new());
    let watch = FeedbackWatch::new(Arc::clone(&fake));
    assert!(watch.hear(&rta(50)).is_none());

    watch.listen(Some(bus())).await.unwrap();
    let heard = (0..40).filter_map(|_| watch.hear(&rta(50))).last().unwrap();
    assert_eq!(heard.0, bus());
    assert_eq!(heard.1.len(), 1);

    watch.listen(None).await.unwrap();
    assert!(watch.hear(&rta(50)).is_none());
}
