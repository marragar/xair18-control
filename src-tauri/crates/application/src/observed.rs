//! Envoltorio de [`MixerPort`] que avisa de cada escritura que sale bien.
//!
//! La mesa no devuelve eco a quien envia el cambio. Cuando varios usan la app
//! a la vez a traves de un mismo cliente (el ordenador y los moviles de los
//! musicos, spec 076), el aviso a los demas tiene que salir de aqui.

use std::fmt;
use std::sync::Arc;

use xair_domain::{
    BusId, ChannelColor, ChannelId, ChannelName, EffectType, Fader, FxId, FxParam, Gain,
    InsertSlot, MeterBlock, MeterFrame, Mute, Output, Pan, Param, ParamValue, RecallScope, Route,
    SendTap, Setting, SnapshotId, SnapshotName, INPUT_CHANNELS,
};

use crate::{MixerEvent, MixerPort, PortError};

type Notify = Box<dyn Fn(MixerEvent) + Send + Sync>;

/// Un puerto que, ademas, cuenta a `notify` lo que se escribe por el.
pub struct Observed<M> {
    inner: Arc<M>,
    notify: Notify,
}

impl<M> Observed<M> {
    pub fn new(inner: Arc<M>, notify: impl Fn(MixerEvent) + Send + Sync + 'static) -> Self {
        Self {
            inner,
            notify: Box::new(notify),
        }
    }
}

impl<M> fmt::Debug for Observed<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Observed").finish_non_exhaustive()
    }
}

impl<M: MixerPort> Observed<M> {
    fn done(&self, result: Result<(), PortError>, event: MixerEvent) -> Result<(), PortError> {
        if result.is_ok() {
            (self.notify)(event);
        }
        result
    }
}

impl<M: MixerPort> MixerPort for Observed<M> {
    async fn set_fader(&self, channel: ChannelId, fader: Fader) -> Result<(), PortError> {
        let result = self.inner.set_fader(channel, fader).await;
        self.done(result, MixerEvent::FaderChanged { channel, fader })
    }

    async fn get_fader(&self, channel: ChannelId) -> Result<Fader, PortError> {
        self.inner.get_fader(channel).await
    }

    async fn set_mute(&self, channel: ChannelId, mute: Mute) -> Result<(), PortError> {
        let result = self.inner.set_mute(channel, mute).await;
        self.done(result, MixerEvent::MuteChanged { channel, mute })
    }

    async fn get_mute(&self, channel: ChannelId) -> Result<Mute, PortError> {
        self.inner.get_mute(channel).await
    }

    async fn set_name(&self, channel: ChannelId, name: ChannelName) -> Result<(), PortError> {
        let result = self.inner.set_name(channel, name.clone()).await;
        self.done(result, MixerEvent::NameChanged { channel, name })
    }

    async fn get_name(&self, channel: ChannelId) -> Result<ChannelName, PortError> {
        self.inner.get_name(channel).await
    }

    async fn set_color(&self, channel: ChannelId, color: ChannelColor) -> Result<(), PortError> {
        let result = self.inner.set_color(channel, color).await;
        self.done(result, MixerEvent::ColorChanged { channel, color })
    }

    async fn get_color(&self, channel: ChannelId) -> Result<ChannelColor, PortError> {
        self.inner.get_color(channel).await
    }

    async fn set_pan(&self, channel: ChannelId, pan: Pan) -> Result<(), PortError> {
        let result = self.inner.set_pan(channel, pan).await;
        self.done(result, MixerEvent::PanChanged { channel, pan })
    }

    async fn get_pan(&self, channel: ChannelId) -> Result<Pan, PortError> {
        self.inner.get_pan(channel).await
    }

    async fn set_solo(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let result = self.inner.set_solo(channel, on).await;
        self.done(result, MixerEvent::SoloChanged { channel, on })
    }

    async fn get_solo(&self, channel: ChannelId) -> Result<bool, PortError> {
        self.inner.get_solo(channel).await
    }

    async fn clear_solos(&self) -> Result<(), PortError> {
        self.inner.clear_solos().await?;
        for channel in (1..=INPUT_CHANNELS).filter_map(|n| ChannelId::input(n).ok()) {
            (self.notify)(MixerEvent::SoloChanged { channel, on: false });
        }
        Ok(())
    }

    async fn set_route(&self, route: Route) -> Result<(), PortError> {
        let result = self.inner.set_route(route).await;
        self.done(result, MixerEvent::RouteChanged { route })
    }

    async fn get_route(&self, output: Output) -> Result<Route, PortError> {
        self.inner.get_route(output).await
    }

    async fn set_stereo_link(&self, channel: ChannelId, linked: bool) -> Result<(), PortError> {
        let result = self.inner.set_stereo_link(channel, linked).await;
        let channel = channel.stereo_pair().map_or(channel, |(odd, _)| odd);
        self.done(result, MixerEvent::StereoLinkChanged { channel, linked })
    }

    async fn get_stereo_link(&self, channel: ChannelId) -> Result<bool, PortError> {
        self.inner.get_stereo_link(channel).await
    }

    async fn get_input_source(&self, channel: ChannelId) -> Result<u8, PortError> {
        self.inner.get_input_source(channel).await
    }

    async fn set_gain(&self, channel: ChannelId, gain: Gain) -> Result<(), PortError> {
        let result = self.inner.set_gain(channel, gain).await;
        self.done(result, MixerEvent::GainChanged { channel, gain })
    }

    async fn get_gain(&self, channel: ChannelId) -> Result<Gain, PortError> {
        self.inner.get_gain(channel).await
    }

    async fn set_phantom(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let result = self.inner.set_phantom(channel, on).await;
        self.done(result, MixerEvent::PhantomChanged { channel, on })
    }

    async fn get_phantom(&self, channel: ChannelId) -> Result<bool, PortError> {
        self.inner.get_phantom(channel).await
    }

    async fn set_send_level(
        &self,
        channel: ChannelId,
        bus: BusId,
        level: Fader,
    ) -> Result<(), PortError> {
        let result = self.inner.set_send_level(channel, bus, level).await;
        self.done(
            result,
            MixerEvent::SendLevelChanged {
                channel,
                bus,
                level,
            },
        )
    }

    async fn get_send_level(&self, channel: ChannelId, bus: BusId) -> Result<Fader, PortError> {
        self.inner.get_send_level(channel, bus).await
    }

    // Nadie mas lo ensena: no hay aviso que dar.
    async fn set_send_pan(
        &self,
        channel: ChannelId,
        bus: BusId,
        pan: Pan,
    ) -> Result<(), PortError> {
        self.inner.set_send_pan(channel, bus, pan).await
    }

    async fn get_send_pan(&self, channel: ChannelId, bus: BusId) -> Result<Pan, PortError> {
        self.inner.get_send_pan(channel, bus).await
    }

    async fn set_send_tap(
        &self,
        channel: ChannelId,
        bus: BusId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let result = self.inner.set_send_tap(channel, bus, tap).await;
        self.done(result, MixerEvent::SendTapChanged { channel, bus, tap })
    }

    async fn get_send_tap(&self, channel: ChannelId, bus: BusId) -> Result<SendTap, PortError> {
        self.inner.get_send_tap(channel, bus).await
    }

    async fn set_fx_send_level(
        &self,
        channel: ChannelId,
        fx: FxId,
        level: Fader,
    ) -> Result<(), PortError> {
        let result = self.inner.set_fx_send_level(channel, fx, level).await;
        self.done(
            result,
            MixerEvent::FxSendLevelChanged { channel, fx, level },
        )
    }

    async fn get_fx_send_level(&self, channel: ChannelId, fx: FxId) -> Result<Fader, PortError> {
        self.inner.get_fx_send_level(channel, fx).await
    }

    async fn set_fx_send_tap(
        &self,
        channel: ChannelId,
        fx: FxId,
        tap: SendTap,
    ) -> Result<(), PortError> {
        let result = self.inner.set_fx_send_tap(channel, fx, tap).await;
        self.done(result, MixerEvent::FxSendTapChanged { channel, fx, tap })
    }

    async fn get_fx_send_tap(&self, channel: ChannelId, fx: FxId) -> Result<SendTap, PortError> {
        self.inner.get_fx_send_tap(channel, fx).await
    }

    async fn set_effect_type(&self, fx: FxId, effect: EffectType) -> Result<(), PortError> {
        let result = self.inner.set_effect_type(fx, effect).await;
        self.done(result, MixerEvent::FxTypeChanged { fx, effect })
    }

    async fn get_effect_type(&self, fx: FxId) -> Result<EffectType, PortError> {
        self.inner.get_effect_type(fx).await
    }

    async fn set_effect_param(
        &self,
        fx: FxId,
        param: FxParam,
        value: ParamValue,
    ) -> Result<(), PortError> {
        let result = self.inner.set_effect_param(fx, param, value).await;
        self.done(result, MixerEvent::FxParamChanged { fx, param, value })
    }

    async fn get_effect_param(&self, fx: FxId, param: FxParam) -> Result<ParamValue, PortError> {
        self.inner.get_effect_param(fx, param).await
    }

    async fn set_insert_slot(&self, channel: ChannelId, slot: InsertSlot) -> Result<(), PortError> {
        let result = self.inner.set_insert_slot(channel, slot).await;
        self.done(result, MixerEvent::InsertSlotChanged { channel, slot })
    }

    async fn get_insert_slot(&self, channel: ChannelId) -> Result<InsertSlot, PortError> {
        self.inner.get_insert_slot(channel).await
    }

    async fn set_insert_on(&self, channel: ChannelId, on: bool) -> Result<(), PortError> {
        let result = self.inner.set_insert_on(channel, on).await;
        self.done(result, MixerEvent::InsertOnChanged { channel, on })
    }

    async fn get_insert_on(&self, channel: ChannelId) -> Result<bool, PortError> {
        self.inner.get_insert_on(channel).await
    }

    async fn set_param(&self, channel: ChannelId, setting: Setting) -> Result<(), PortError> {
        let result = self.inner.set_param(channel, setting).await;
        self.done(result, MixerEvent::ParamChanged { channel, setting })
    }

    async fn get_param(&self, channel: ChannelId, param: Param) -> Result<Setting, PortError> {
        self.inner.get_param(channel, param).await
    }

    async fn get_snapshot_name(&self, id: SnapshotId) -> Result<SnapshotName, PortError> {
        self.inner.get_snapshot_name(id).await
    }

    async fn get_current_snapshot(&self) -> Result<Option<SnapshotId>, PortError> {
        self.inner.get_current_snapshot().await
    }

    async fn get_recall_scope(&self, id: SnapshotId) -> Result<Option<RecallScope>, PortError> {
        self.inner.get_recall_scope(id).await
    }

    /// Sin aviso: no cambia nada de lo que suena.
    async fn set_recall_scope(&self, id: SnapshotId, scope: RecallScope) -> Result<(), PortError> {
        self.inner.set_recall_scope(id, scope).await
    }

    async fn load_snapshot(&self, id: SnapshotId) -> Result<(), PortError> {
        let result = self.inner.load_snapshot(id).await;
        self.done(result, MixerEvent::SnapshotChanged { id })
    }

    /// Sin aviso: guardar no cambia nada de lo que ven los demas.
    async fn save_snapshot(&self, id: SnapshotId, name: SnapshotName) -> Result<(), PortError> {
        self.inner.save_snapshot(id, name).await
    }

    async fn rename_snapshot(&self, id: SnapshotId, name: SnapshotName) -> Result<(), PortError> {
        let result = self.inner.rename_snapshot(id, name.clone()).await;
        self.done(result, MixerEvent::SnapshotRenamed { id, name })
    }

    async fn delete_snapshot(&self, id: SnapshotId) -> Result<(), PortError> {
        self.inner.delete_snapshot(id).await
    }

    async fn watch_meters(&self, blocks: Vec<MeterBlock>) -> Result<(), PortError> {
        self.inner.watch_meters(blocks).await
    }

    async fn set_analyzer(&self, channel: ChannelId) -> Result<(), PortError> {
        self.inner.set_analyzer(channel).await
    }

    async fn next_meters(&self) -> Result<MeterFrame, PortError> {
        self.inner.next_meters().await
    }

    async fn keepalive(&self) -> Result<(), PortError> {
        self.inner.keepalive().await
    }

    async fn next_event(&self) -> Result<MixerEvent, PortError> {
        self.inner.next_event().await
    }
}
