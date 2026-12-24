//! Registro de cambios (spec 086).
#![allow(clippy::unwrap_used)]

use xair_application::{Author, Journal, MixerEvent, Touched};
use xair_domain::{BusId, ChannelId, Fader, Mute, Param, Setting, SnapshotId};

fn input(n: u8) -> ChannelId {
    ChannelId::input(n).unwrap()
}

fn fader(channel: ChannelId) -> MixerEvent {
    MixerEvent::FaderChanged {
        channel,
        fader: Fader::UNITY,
    }
}

fn touched(journal: &Journal) -> Vec<(u64, Author, Touched)> {
    journal
        .records()
        .map(|r| (r.at, r.author, r.touched))
        .collect()
}

#[test]
fn one_gesture_is_one_line() {
    let mut journal = Journal::default();
    for at in 0..50 {
        journal.event(at * 100, Author::App, &fader(input(1)));
        journal.event(at * 100 + 1, Author::App, &fader(input(2)));
    }
    assert_eq!(journal.records().count(), 2);
    // Otro autor, o mucho despues, es otra linea.
    journal.event(4_950, Author::Other, &fader(input(1)));
    journal.event(20_000, Author::App, &fader(input(1)));
    assert_eq!(journal.records().count(), 4);
    assert_eq!(
        touched(&journal)[0],
        (20_000, Author::App, Touched::Fader(input(1)))
    );
}

#[test]
fn a_loaded_scene_is_one_line() {
    let mut journal = Journal::default();
    let id = SnapshotId::new(3).unwrap();
    let mute = |n| MixerEvent::MuteChanged {
        channel: input(n),
        mute: Mute::MUTED,
    };
    journal.event(10_000, Author::Other, &mute(1));
    // Desde otra app: los valores pueden llegar antes y despues del aviso.
    journal.event(20_000, Author::Other, &mute(2));
    journal.event(20_100, Author::Other, &MixerEvent::SnapshotChanged { id });
    journal.event(20_200, Author::Other, &mute(3));
    journal.event(20_300, Author::Other, &MixerEvent::SnapshotChanged { id });
    let lines: Vec<_> = journal.records().map(|r| r.touched).collect();
    assert_eq!(lines, [Touched::SceneLoaded(id), Touched::Mute(input(1))]);
    // Lo que hace quien usa la app si se apunta; y la mesa, pasado un rato.
    journal.event(20_400, Author::App, &mute(4));
    journal.event(30_000, Author::Other, &mute(5));
    assert_eq!(journal.records().count(), 4);
}

#[test]
fn processing_is_grouped_by_block_and_solo_is_not_logged() {
    let mut journal = Journal::default();
    let channel = input(1);
    for param in [Param::GateOn, Param::GateRange] {
        let setting = Setting::at(param, 0.0).unwrap();
        journal.event(
            0,
            Author::App,
            &MixerEvent::ParamChanged { channel, setting },
        );
    }
    journal.event(
        0,
        Author::App,
        &MixerEvent::SoloChanged { channel, on: true },
    );
    assert_eq!(journal.records().count(), 1);
}

#[test]
fn only_the_last_ones_are_kept() {
    let mut journal = Journal::default();
    let bus = BusId::new(1).unwrap();
    for at in 0..600 {
        journal.note(at * 10_000, Author::Phone(bus), Touched::Returned(1));
    }
    assert_eq!(journal.records().count(), Journal::CAPACITY);
}
