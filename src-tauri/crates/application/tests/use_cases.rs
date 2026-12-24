//! Tests de casos de uso contra el adaptador en memoria.
//! Van en tests/ (no en src/) por el ciclo de dev-dependency con infra-fake.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;

use xair_application::{
    AppError, ChannelSnapshot, ClearSolos, DeleteSnapshot, DiscoverMixers, FindMixer,
    GetChannelState, GetCurrentSnapshot, GetParams, GetRecallScope, GetSends, GetSnapshots,
    GetStrips, LoadSnapshot, MixerEvent, MixerPort, NextMeters, NextMixerEvent, PortError, Preamp,
    RenameSnapshot, SaveSnapshot, ScopeEdit, SetChannelColor, SetChannelFader, SetChannelName,
    SetChannelPan, SetGain, SetParam, SetPhantom, SetRecallScope, SetSendLevel, SetSendTap,
    SetSolo, ToggleMute, WatchMeters,
};
use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, Fader, Gain, MeterBlock, MeterFrame, MeterLevel,
    MixerInfo, Mute, Pan, Param, ParamBlock, RecallScope, ScopeItem, ScopePreset, SendTap, Setting,
    SnapshotId, SnapshotName,
};
use xair_infra_fake::{FakeDiscovery, FakeMixer};

fn mixer_at(last_octet: u8, name: &str) -> MixerInfo {
    MixerInfo::new(
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, last_octet)),
        name,
        "XR18",
        "1.17",
    )
}

#[tokio::test]
async fn discover_returns_sorted_unique_mixers() {
    let fake = FakeDiscovery::new(vec![
        mixer_at(20, "B"),
        mixer_at(10, "A"),
        mixer_at(20, "B"),
    ]);
    let use_case = DiscoverMixers::new(Arc::new(fake));

    let found = use_case.execute(Duration::from_millis(100)).await.unwrap();

    assert_eq!(found, vec![mixer_at(10, "A"), mixer_at(20, "B")]);
}

#[tokio::test]
async fn discover_with_no_mixers_is_empty_not_error() {
    let use_case = DiscoverMixers::new(Arc::new(FakeDiscovery::default()));
    let found = use_case.execute(Duration::from_millis(100)).await.unwrap();
    assert!(found.is_empty());
}

#[tokio::test]
async fn discover_rejects_zero_timeout() {
    let use_case = DiscoverMixers::new(Arc::new(FakeDiscovery::default()));
    let result = use_case.execute(Duration::ZERO).await;
    assert!(matches!(result, Err(AppError::InvalidInput(_))));
}

#[tokio::test]
async fn discover_propagates_port_errors() {
    let fake = FakeDiscovery::default();
    fake.set_offline(true);
    let use_case = DiscoverMixers::new(Arc::new(fake));
    let result = use_case.execute(Duration::from_millis(100)).await;
    assert_eq!(result, Err(AppError::Port(PortError::NotConnected)));
}

#[tokio::test]
async fn set_fader_updates_mixer() {
    let mixer = Arc::new(FakeMixer::new());
    let channel = ChannelId::input(1).unwrap();
    let use_case = SetChannelFader::new(Arc::clone(&mixer));

    use_case.execute(channel, Fader::UNITY).await.unwrap();

    assert_eq!(mixer.fader(channel), Fader::UNITY);
}

#[tokio::test]
async fn set_fader_db_applies_curve() {
    let mixer = Arc::new(FakeMixer::new());
    let channel = ChannelId::input(2).unwrap();
    let use_case = SetChannelFader::new(Arc::clone(&mixer));

    let fader = use_case.execute_db(channel, -10.0).await.unwrap();

    assert!((fader.value() - 0.5).abs() < 1e-4);
    assert_eq!(mixer.fader(channel), fader);
}

#[tokio::test]
async fn set_fader_fails_when_offline() {
    let mixer = Arc::new(FakeMixer::new());
    mixer.set_offline(true);
    let use_case = SetChannelFader::new(Arc::clone(&mixer));

    let result = use_case
        .execute(ChannelId::input(1).unwrap(), Fader::MAX)
        .await;

    assert_eq!(result, Err(AppError::Port(PortError::NotConnected)));
}

#[tokio::test]
async fn toggle_mute_flips_state_each_call() {
    let mixer = Arc::new(FakeMixer::new());
    let channel = ChannelId::aux_return();
    let use_case = ToggleMute::new(Arc::clone(&mixer));

    assert_eq!(use_case.execute(channel).await.unwrap(), Mute::MUTED);
    assert_eq!(mixer.mute(channel), Mute::MUTED);
    assert_eq!(use_case.execute(channel).await.unwrap(), Mute::UNMUTED);
    assert_eq!(mixer.mute(channel), Mute::UNMUTED);
}

#[tokio::test]
async fn get_channel_state_reads_fader_and_mute() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(5).unwrap();
    let fader = Fader::new(0.3).unwrap();
    SetChannelFader::new(Arc::clone(&fake))
        .execute(ch, fader)
        .await
        .unwrap();
    ToggleMute::new(Arc::clone(&fake))
        .execute(ch)
        .await
        .unwrap();

    let snapshot = GetChannelState::new(Arc::clone(&fake))
        .execute(ch)
        .await
        .unwrap();

    assert_eq!(
        snapshot,
        ChannelSnapshot {
            fader,
            mute: fake.mute(ch),
            name: ChannelName::new("").unwrap(),
            color: ChannelColor::default(),
            pan: Some(Pan::CENTER),
            solo: Some(false),
            linked: false,
            preamp: Some(Preamp {
                gain: Gain::from_db(0.0).unwrap(),
                phantom: false,
            }),
        }
    );
}

#[tokio::test]
async fn get_channel_state_fails_when_offline() {
    let fake = Arc::new(FakeMixer::new());
    fake.set_offline(true);
    let err = GetChannelState::new(fake)
        .execute(ChannelId::input(1).unwrap())
        .await
        .unwrap_err();
    assert!(matches!(err, AppError::Port(_)));
}

#[tokio::test]
async fn next_mixer_event_returns_remote_changes() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(2).unwrap();
    let fader = Fader::new(0.5).unwrap();
    fake.simulate_remote_fader(ch, fader);

    let event = NextMixerEvent::new(Arc::clone(&fake))
        .execute()
        .await
        .unwrap();

    assert_eq!(event, MixerEvent::FaderChanged { channel: ch, fader });
}

#[tokio::test]
async fn next_mixer_event_without_events_is_timeout_in_fake() {
    let event = NextMixerEvent::new(Arc::new(FakeMixer::new()))
        .execute()
        .await;
    assert_eq!(event, Err(AppError::Port(PortError::Timeout)));
}

#[tokio::test]
async fn find_mixer_returns_the_one_at_that_ip() {
    let fake = FakeDiscovery::new(vec![mixer_at(10, "A"), mixer_at(20, "B")]);
    let use_case = FindMixer::new(Arc::new(fake));

    let found = use_case
        .execute(mixer_at(20, "B").ip(), Duration::from_millis(100))
        .await
        .unwrap();

    assert_eq!(found, Some(mixer_at(20, "B")));
}

#[tokio::test]
async fn find_mixer_is_none_when_nobody_answers() {
    let use_case = FindMixer::new(Arc::new(FakeDiscovery::default()));
    let found = use_case
        .execute(mixer_at(20, "B").ip(), Duration::from_millis(100))
        .await
        .unwrap();
    assert_eq!(found, None);
}

#[tokio::test]
async fn find_mixer_rejects_zero_timeout_and_propagates_port_errors() {
    let fake = FakeDiscovery::default();
    fake.set_offline(true);
    let use_case = FindMixer::new(Arc::new(fake));
    let ip = mixer_at(20, "B").ip();

    let zero = use_case.execute(ip, Duration::ZERO).await;
    let offline = use_case.execute(ip, Duration::from_millis(100)).await;

    assert!(matches!(zero, Err(AppError::InvalidInput(_))));
    assert_eq!(offline, Err(AppError::Port(PortError::NotConnected)));
}

#[tokio::test]
async fn name_and_color_are_validated_and_stored() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(2).unwrap();
    let set_name = SetChannelName::new(Arc::clone(&fake));
    let set_color = SetChannelColor::new(Arc::clone(&fake));

    set_name.execute(ch, "Bombo").await.unwrap();
    set_color.execute(ch, 3).await.unwrap();
    assert!(set_name
        .execute(ch, "Nombre demasiado largo")
        .await
        .is_err());
    assert!(set_color.execute(ch, 16).await.is_err());

    let snapshot = GetChannelState::new(fake).execute(ch).await.unwrap();
    assert_eq!(snapshot.name.as_str(), "Bombo");
    assert_eq!(snapshot.color.index(), 3);
}

#[tokio::test]
async fn pan_is_validated_and_stored() {
    let fake = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(3).unwrap();
    let set_pan = SetChannelPan::new(Arc::clone(&fake));

    set_pan.execute(ch, 0.2).await.unwrap();
    assert!(set_pan.execute(ch, 1.5).await.is_err());

    assert_eq!(fake.get_pan(ch).await.unwrap(), Pan::new(0.2).unwrap());
}

#[tokio::test]
async fn solo_only_on_inputs_and_can_be_cleared() {
    let fake = Arc::new(FakeMixer::new());
    let set_solo = SetSolo::new(Arc::clone(&fake));
    let one = ChannelId::input(1).unwrap();
    let two = ChannelId::input(2).unwrap();

    set_solo.execute(one, true).await.unwrap();
    set_solo.execute(two, true).await.unwrap();
    assert!(set_solo
        .execute(ChannelId::aux_return(), true)
        .await
        .is_err());
    ClearSolos::new(Arc::clone(&fake)).execute().await.unwrap();

    assert!(!fake.get_solo(one).await.unwrap());
    assert!(!fake.get_solo(two).await.unwrap());
}

#[tokio::test]
async fn strips_include_the_inputs_and_the_main_without_pan() {
    let strips = GetStrips::new(Arc::new(FakeMixer::new()))
        .execute()
        .await
        .unwrap();

    assert_eq!(strips[0].0, ChannelId::input(1).unwrap());
    let (_, main) = strips
        .iter()
        .find(|(id, _)| *id == ChannelId::main())
        .unwrap();
    assert_eq!(main.pan, None);
    assert_eq!(main.solo, None);
}

#[tokio::test]
async fn strips_include_six_buses_with_their_link() {
    let fake = Arc::new(FakeMixer::new());
    fake.simulate_stereo_link(ChannelId::bus(1).unwrap());

    let strips = GetStrips::new(fake).execute().await.unwrap();

    let linked: Vec<bool> = strips
        .iter()
        .filter(|(id, _)| (1..=6).any(|n| *id == ChannelId::bus(n).unwrap()))
        .map(|(_, s)| s.linked)
        .collect();
    // La pareja comparte el enlace.
    assert_eq!(linked, [true, true, false, false, false, false]);
}

#[tokio::test]
async fn strips_include_aux_in_and_the_four_fx_returns() {
    let strips = GetStrips::new(Arc::new(FakeMixer::new()))
        .execute()
        .await
        .unwrap();
    let ids: Vec<ChannelId> = strips.iter().map(|(id, _)| *id).collect();

    assert!(ids.contains(&ChannelId::aux_return()));
    for n in 1..=4 {
        assert!(ids.contains(&ChannelId::fx_return(n).unwrap()));
    }
    assert_eq!(ids.len(), 16 + 1 + 4 + 6 + 1);
}

#[tokio::test]
async fn preamp_is_only_touched_with_the_default_routing() {
    let fake = Arc::new(FakeMixer::new());
    let one = ChannelId::input(1).unwrap();
    let two = ChannelId::input(2).unwrap();
    // La tira 2 se alimenta de la entrada fisica 8.
    fake.simulate_input_source(two, 7);
    let set_gain = SetGain::new(Arc::clone(&fake));
    let set_phantom = SetPhantom::new(Arc::clone(&fake));

    assert_eq!(set_gain.execute(one, 20.2).await.unwrap().db(), 20.0);
    set_phantom.execute(one, true).await.unwrap();
    assert!(set_gain.execute(two, 20.0).await.is_err());
    assert!(set_phantom.execute(two, true).await.is_err());
    assert!(set_phantom
        .execute(ChannelId::aux_return(), true)
        .await
        .is_err());

    assert!(fake.get_phantom(one).await.unwrap());
    assert!(!fake.get_phantom(two).await.unwrap());
    let state = GetChannelState::new(fake);
    assert!(state.execute(one).await.unwrap().preamp.unwrap().phantom);
    assert_eq!(state.execute(two).await.unwrap().preamp, None);
}

#[tokio::test]
async fn sends_are_written_and_read_per_strip_and_per_bus() {
    let fake = Arc::new(FakeMixer::new());
    let one = ChannelId::input(1).unwrap();
    let bus = BusId::new(2).unwrap();
    SetSendLevel::new(Arc::clone(&fake))
        .execute(one, bus, Fader::UNITY)
        .await
        .unwrap();
    SetSendTap::new(Arc::clone(&fake))
        .execute(one, bus, 3)
        .await
        .unwrap();

    let sends = GetSends::new(fake);
    let of_channel = sends.of_channel(one).await.unwrap();
    assert_eq!(of_channel.len(), 6);
    assert_eq!(of_channel[1].level, Fader::UNITY);
    assert_eq!(of_channel[1].tap, SendTap::PreFader);
    assert_eq!(of_channel[0].level, Fader::MIN);

    let to_bus = sends.to_bus(bus).await.unwrap();
    // 16 entradas, aux in y 4 retornos.
    assert_eq!(to_bus.len(), 21);
    assert_eq!(to_bus[0].level, Fader::UNITY);
}

#[tokio::test]
async fn buses_and_master_have_no_sends() {
    let fake = Arc::new(FakeMixer::new());
    let bus = BusId::new(1).unwrap();
    let set = SetSendLevel::new(Arc::clone(&fake));

    assert!(set
        .execute(ChannelId::bus(1).unwrap(), bus, Fader::UNITY)
        .await
        .is_err());
    assert!(set
        .execute(ChannelId::main(), bus, Fader::UNITY)
        .await
        .is_err());
    assert!(GetSends::new(Arc::clone(&fake))
        .of_channel(ChannelId::main())
        .await
        .is_err());
    assert!(SetSendTap::new(fake)
        .execute(ChannelId::input(1).unwrap(), bus, 6)
        .await
        .is_err());
}

#[tokio::test]
async fn meters_arrive_only_while_watched() {
    let mixer = Arc::new(FakeMixer::new());
    let watch = WatchMeters::new(Arc::clone(&mixer));
    let next = NextMeters::new(Arc::clone(&mixer));
    let values = [MeterLevel::from_raw(-2560); 40];
    let frame = MeterFrame::new(MeterBlock::Strips, &values).unwrap();

    mixer.simulate_meters(frame.clone());
    assert_eq!(
        next.execute().await,
        Err(AppError::Port(PortError::Timeout))
    );

    watch
        .execute(vec![MeterBlock::Strips, MeterBlock::Strips])
        .await
        .unwrap();
    assert_eq!(mixer.watched_meters(), [MeterBlock::Strips]);
    mixer.simulate_meters(frame.clone());
    assert_eq!(next.execute().await, Ok(frame));

    watch.execute(vec![]).await.unwrap();
    assert!(mixer.watched_meters().is_empty());
}

#[tokio::test]
async fn params_are_written_and_read_by_block() {
    let mixer = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(3).unwrap();
    let freq = Setting::new(Param::LowCutFrequency, 80.0).unwrap();

    SetParam::new(Arc::clone(&mixer))
        .execute(ch, freq)
        .await
        .unwrap();
    let read = GetParams::new(mixer)
        .execute(ch, ParamBlock::Preamp)
        .await
        .unwrap();

    assert_eq!(read.len(), 5);
    assert!(read.contains(&freq));
}

#[tokio::test]
async fn a_strip_without_the_param_rejects_it() {
    let mixer = Arc::new(FakeMixer::new());
    let on = Setting::new(Param::LowCutOn, 1.0).unwrap();
    let result = SetParam::new(mixer).execute(ChannelId::main(), on).await;
    assert!(matches!(result, Err(AppError::InvalidInput(_))));
}

#[tokio::test]
async fn params_without_answer_are_skipped() {
    let mixer = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(1).unwrap();
    let get = GetParams::new(Arc::clone(&mixer));

    mixer.simulate_missing_param(Param::UsbTrim);
    let read = get.execute(ch, ParamBlock::Preamp).await.unwrap();
    assert_eq!(read.len(), 4);

    for param in Param::in_block(ch, ParamBlock::Preamp) {
        mixer.simulate_missing_param(param);
    }
    let result = get.execute(ch, ParamBlock::Preamp).await;
    assert_eq!(result, Err(AppError::Port(PortError::Timeout)));
}

#[tokio::test]
async fn a_saved_snapshot_can_be_loaded_back() {
    let mixer = Arc::new(FakeMixer::new());
    let ch = ChannelId::input(1).unwrap();
    let id = SnapshotId::new(3).unwrap();
    let name = SnapshotName::new("Teloneros").unwrap();
    let current = GetCurrentSnapshot::new(Arc::clone(&mixer));
    assert_eq!(current.execute().await, Ok(None));

    mixer.set_fader(ch, Fader::UNITY).await.unwrap();
    let saved = SaveSnapshot::new(Arc::clone(&mixer))
        .execute(id, name.clone())
        .await;
    assert_eq!(saved.as_ref(), Ok(&name));
    mixer.set_fader(ch, Fader::MIN).await.unwrap();

    LoadSnapshot::new(Arc::clone(&mixer))
        .execute(id)
        .await
        .unwrap();
    assert_eq!(mixer.get_fader(ch).await, Ok(Fader::UNITY));
    assert_eq!(current.execute().await.unwrap().unwrap().name, name);

    let all = GetSnapshots::new(mixer).execute().await.unwrap();
    assert_eq!(all.len(), 64);
    assert_eq!(all.iter().filter(|s| !s.name.is_empty()).count(), 1);
}

#[tokio::test]
async fn empty_snapshots_are_not_loaded_nor_saved_without_name() {
    let mixer = Arc::new(FakeMixer::new());
    let id = SnapshotId::new(1).unwrap();
    let load = LoadSnapshot::new(Arc::clone(&mixer)).execute(id).await;
    assert!(matches!(load, Err(AppError::InvalidInput(_))));
    let blank = SnapshotName::new(" ").unwrap();
    let save = SaveSnapshot::new(mixer).execute(id, blank).await;
    assert!(matches!(save, Err(AppError::InvalidInput(_))));
}

#[tokio::test]
async fn snapshots_are_renamed_and_deleted() {
    let mixer = Arc::new(FakeMixer::new());
    let id = SnapshotId::new(5).unwrap();
    let name = |text| SnapshotName::new(text).unwrap();
    let rename = RenameSnapshot::new(Arc::clone(&mixer));
    let empty = rename.execute(id, name("Bis")).await;
    assert!(matches!(empty, Err(AppError::InvalidInput(_))));

    mixer.save_snapshot(id, name("Grupo")).await.unwrap();
    assert_eq!(rename.execute(id, name("Bis")).await, Ok(name("Bis")));
    let deleted = DeleteSnapshot::new(mixer).execute(id).await;
    assert_eq!(deleted, Ok(name("")));
}

#[tokio::test]
async fn the_recall_scope_is_changed_item_by_item_or_by_preset() {
    let mixer = Arc::new(FakeMixer::new());
    let id = SnapshotId::new(2).unwrap();
    let set = SetRecallScope::new(Arc::clone(&mixer));
    let off = ScopeEdit::Item(ScopeItem::Mutes, false);
    let (wanted, left) = set.execute(id, off).await.unwrap();
    assert_eq!(left, Some(wanted));
    let mut expected = RecallScope::preset(ScopePreset::Everything);
    expected.set(ScopeItem::Mutes, false);
    assert_eq!(wanted, expected);
    let get = GetRecallScope::new(mixer);
    assert_eq!(get.execute(id).await, Ok(Some(expected)));
    // El de al lado no cambia.
    let other = get.execute(SnapshotId::new(3).unwrap()).await.unwrap();
    assert_eq!(other, Some(RecallScope::preset(ScopePreset::Everything)));

    let preset = ScopeEdit::Preset(ScopePreset::LevelsOnly);
    let (_, left) = set.execute(id, preset).await.unwrap();
    assert_eq!(left, Some(RecallScope::preset(ScopePreset::LevelsOnly)));
}
