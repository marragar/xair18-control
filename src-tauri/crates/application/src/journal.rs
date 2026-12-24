//! Quien ha cambiado que (spec 086).

use std::collections::VecDeque;

use xair_domain::{BusId, ChannelId, FxId, Output, Param, ParamBlock, SnapshotId};

use crate::MixerEvent;

/// Quien ha hecho un cambio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    /// Quien usa esta app.
    App,
    /// Un movil, con la escucha que lleva.
    Phone(BusId),
    /// Otra app conectada a la mesa: no dice cual.
    Other,
}

/// Lo que se ha tocado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touched {
    Fader(ChannelId),
    Mute(ChannelId),
    Name(ChannelId),
    Color(ChannelId),
    Pan(ChannelId),
    Gain(ChannelId),
    Phantom(ChannelId),
    Link(ChannelId),
    /// Lo que sale por una salida.
    Route(Output),
    Insert(ChannelId),
    Send(ChannelId, BusId),
    SendTap(ChannelId, BusId),
    FxSend(ChannelId, FxId),
    Block(ChannelId, ParamBlock),
    Fx(FxId),
    /// Desde otra app no se distingue de guardarla.
    SceneLoaded(SnapshotId),
    SceneSaved(SnapshotId),
    CopyRestored,
    /// Tiras devueltas a como estaban en la escena.
    Returned(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    /// Milisegundos desde 1970.
    pub at: u64,
    pub author: Author,
    pub touched: Touched,
}

/// El registro, lo mas nuevo al principio.
#[derive(Debug, Default)]
pub struct Journal {
    records: VecDeque<Record>,
    /// Hasta cuando lo que llegue de la mesa es de una escena recien cargada.
    settling: u64,
}

impl Journal {
    pub const CAPACITY: usize = 500;
    /// Cambios del mismo control mas juntos que esto son uno.
    const SAME_GESTURE: u64 = 5_000;
    /// Entre cuantas lineas se busca: al mover varios a la vez se alternan.
    const RECENT: usize = 8;
    /// Lo que tarda la mesa en contar una escena cargada, sin medir.
    const SCENE_AFTER: u64 = 3_000;
    /// Y lo que puede haber llegado antes que el aviso.
    const SCENE_BEFORE: u64 = 1_000;

    pub fn event(&mut self, at: u64, author: Author, event: &MixerEvent) {
        if let MixerEvent::SnapshotChanged { id } = *event {
            self.scene(at, author, id);
            return;
        }
        if author == Author::Other && at < self.settling {
            return;
        }
        if let Some(touched) = touched(event) {
            self.note(at, author, touched);
        }
    }

    /// Apunta una linea, juntandola con la de un momento antes si es lo mismo.
    pub fn note(&mut self, at: u64, author: Author, touched: Touched) {
        let same = self.records.iter().take(Self::RECENT).position(|r| {
            r.author == author
                && r.touched == touched
                && at.saturating_sub(r.at) <= Self::SAME_GESTURE
        });
        if let Some(same) = same {
            self.records.remove(same);
        }
        self.records.push_front(Record {
            at,
            author,
            touched,
        });
        self.records.truncate(Self::CAPACITY);
    }

    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.records.iter()
    }

    fn scene(&mut self, at: u64, author: Author, id: SnapshotId) {
        // La mesa puede repetir el aviso de la que acaba de cargar esta app.
        let repeated = author == Author::Other
            && self.records.iter().take(Self::RECENT).any(|r| {
                r.touched == Touched::SceneLoaded(id)
                    && at.saturating_sub(r.at) <= Self::SCENE_AFTER
            });
        if repeated {
            return;
        }
        let from = at.saturating_sub(Self::SCENE_BEFORE);
        self.records
            .retain(|r| r.author != Author::Other || r.at < from);
        self.settling = at + Self::SCENE_AFTER;
        self.note(at, author, Touched::SceneLoaded(id));
    }
}

/// `None` para lo que no cambia la mezcla.
fn touched(event: &MixerEvent) -> Option<Touched> {
    Some(match *event {
        MixerEvent::FaderChanged { channel, .. } => Touched::Fader(channel),
        MixerEvent::MuteChanged { channel, .. } => Touched::Mute(channel),
        MixerEvent::NameChanged { channel, .. } => Touched::Name(channel),
        MixerEvent::ColorChanged { channel, .. } => Touched::Color(channel),
        MixerEvent::PanChanged { channel, .. } => Touched::Pan(channel),
        MixerEvent::GainChanged { channel, .. } => Touched::Gain(channel),
        MixerEvent::PhantomChanged { channel, .. } => Touched::Phantom(channel),
        MixerEvent::StereoLinkChanged { channel, .. } => Touched::Link(channel),
        MixerEvent::RouteChanged { route } => Touched::Route(route.output()),
        MixerEvent::InsertSlotChanged { channel, .. }
        | MixerEvent::InsertOnChanged { channel, .. } => Touched::Insert(channel),
        MixerEvent::SendLevelChanged { channel, bus, .. } => Touched::Send(channel, bus),
        MixerEvent::SendTapChanged { channel, bus, .. } => Touched::SendTap(channel, bus),
        MixerEvent::FxSendLevelChanged { channel, fx, .. }
        | MixerEvent::FxSendTapChanged { channel, fx, .. } => Touched::FxSend(channel, fx),
        MixerEvent::ParamChanged { channel, setting } => {
            Touched::Block(channel, block(channel, setting.param())?)
        }
        MixerEvent::FxTypeChanged { fx, .. } | MixerEvent::FxParamChanged { fx, .. } => {
            Touched::Fx(fx)
        }
        // El solo es de escucha; las escenas se apuntan aparte.
        MixerEvent::SoloChanged { .. }
        | MixerEvent::SnapshotChanged { .. }
        | MixerEvent::SnapshotRenamed { .. } => return None,
    })
}

fn block(channel: ChannelId, param: Param) -> Option<ParamBlock> {
    ParamBlock::ALL
        .into_iter()
        .find(|&block| Param::in_block(channel, block).contains(&param))
}
