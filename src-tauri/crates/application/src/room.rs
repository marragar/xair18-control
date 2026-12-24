//! Spec 065: el ecualizador del principal al medir la sala.

use std::sync::Arc;

use xair_domain::{ChannelId, GeqBand, Param, Setting};

use crate::{AppError, MixerPort};

/// Lo que se cambia al medir y al aplicar, para poder volver atras.
#[derive(Debug, Clone, PartialEq)]
pub struct MasterEq {
    pub on: bool,
    /// Como `Param::EqMode`.
    pub mode: u8,
    /// Las 31 bandas del grafico, en dB.
    pub gains: Vec<f32>,
}

#[derive(Debug)]
pub struct RoomEq<M> {
    mixer: Arc<M>,
}

impl<M: MixerPort> RoomEq<M> {
    /// `mixer` debe avisar a la ventana: no es ella quien escribe banda a banda.
    pub fn new(mixer: Arc<M>) -> Self {
        Self { mixer }
    }

    async fn value(&self, param: Param) -> Result<f32, AppError> {
        Ok(self
            .mixer
            .get_param(ChannelId::main(), param)
            .await?
            .value())
    }

    async fn write(&self, param: Param, value: f32) -> Result<(), AppError> {
        let setting = Setting::new(param, value)?;
        self.mixer.set_param(ChannelId::main(), setting).await?;
        Ok(())
    }

    pub async fn read(&self) -> Result<MasterEq, AppError> {
        let mut gains = Vec::new();
        for band in GeqBand::all() {
            gains.push(self.value(Param::GeqGain(band)).await?);
        }
        Ok(MasterEq {
            on: self.value(Param::EqOn).await? >= 0.5,
            mode: self.value(Param::EqMode).await?.round() as u8,
            gains,
        })
    }

    /// Se quita para medir sin el, y luego se vuelve a poner como estaba.
    pub async fn switch(&self, on: bool) -> Result<(), AppError> {
        self.write(Param::EqOn, f32::from(u8::from(on))).await
    }

    /// Las bandas antes de encenderlo, para que no suene a medias.
    pub async fn write_all(&self, eq: &MasterEq) -> Result<(), AppError> {
        if eq.gains.len() != usize::from(GeqBand::COUNT) {
            return Err(AppError::InvalidInput("the graphic EQ has 31 bands"));
        }
        for (band, &gain) in GeqBand::all().zip(&eq.gains) {
            self.write(Param::GeqGain(band), gain).await?;
        }
        self.write(Param::EqMode, f32::from(eq.mode)).await?;
        self.write(Param::EqOn, f32::from(u8::from(eq.on))).await
    }
}
