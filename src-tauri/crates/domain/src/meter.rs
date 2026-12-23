//! Medidores de nivel (spec 030). Que puntos trae cada bloque de la mesa y en
//! que orden. Ver `docs/knowledge/protocol/meters.md`.

use crate::{ChannelId, ChannelKind, INPUT_CHANNELS};

/// Numero de envios a efectos del X Air 18.
const FX_SENDS: u8 = 4;
/// Canales de audio USB en cada sentido.
const USB_CHANNELS: u8 = 18;

/// Nivel en dB (0 = fondo de escala).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct MeterLevel(f32);

impl MeterLevel {
    /// Desde el entero de la mesa: pasos de 1/256 dB.
    pub fn from_raw(raw: i16) -> Self {
        Self(f32::from(raw) / 256.0)
    }

    pub const fn db(self) -> f32 {
        self.0
    }
}

/// Donde se mide un nivel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MeterPoint {
    /// Una tira. Antes del fader, salvo el master, que va despues.
    Strip(ChannelId),
    /// Envio a efectos `1..=4`.
    FxSend(u8),
    Monitor,
    /// Entrada fisica `1..=16`, este o no asignada al canal de su numero.
    Input(u8),
    AuxInput,
    /// Lo que manda el ordenador, `1..=18`.
    UsbInput(u8),
}

/// Grupo de medidores que la mesa manda junto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MeterBlock {
    /// Todas las tiras.
    Strips,
    /// Lo que entra en la mesa.
    Inputs,
}

impl MeterBlock {
    pub const ALL: [Self; 2] = [Self::Strips, Self::Inputs];

    /// Los puntos del bloque, en el orden de la mesa, y cuantos valores seguidos
    /// tiene cada uno (1 = mono, 2 = izquierda y derecha).
    pub fn points(self) -> Vec<(MeterPoint, usize)> {
        match self {
            // Falta confirmar con la mesa que el aux va antes que los retornos:
            // `ChannelId::strips` da ese orden.
            Self::Strips => {
                let strips = |wanted: fn(ChannelKind) -> Option<usize>| {
                    ChannelId::strips()
                        .filter_map(move |c| Some((MeterPoint::Strip(c), wanted(c.kind())?)))
                };
                strips(|kind| match kind {
                    ChannelKind::Input(_) | ChannelKind::Bus(_) => Some(1),
                    ChannelKind::AuxReturn | ChannelKind::FxReturn(_) => Some(2),
                    ChannelKind::Main => None,
                })
                .chain((1..=FX_SENDS).map(|n| (MeterPoint::FxSend(n), 1)))
                .chain([
                    (MeterPoint::Strip(ChannelId::main()), 2),
                    (MeterPoint::Monitor, 2),
                ])
                .collect()
            }
            Self::Inputs => (1..=INPUT_CHANNELS)
                .map(|n| (MeterPoint::Input(n), 1))
                .chain([(MeterPoint::AuxInput, 2)])
                .chain((1..=USB_CHANNELS).map(|n| (MeterPoint::UsbInput(n), 1)))
                .collect(),
        }
    }

    /// Cuantos valores trae el bloque.
    pub fn value_count(self) -> usize {
        self.points().iter().map(|(_, width)| width).sum()
    }
}

/// Nivel de un punto; uno o dos valores.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterReading {
    pub point: MeterPoint,
    pub levels: Vec<MeterLevel>,
}

/// Una lectura de todos los puntos de un bloque.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterFrame {
    pub block: MeterBlock,
    pub readings: Vec<MeterReading>,
}

impl MeterFrame {
    /// Reparte los valores entre los puntos. `None` si faltan valores; si sobran,
    /// se ignoran.
    pub fn new(block: MeterBlock, values: &[MeterLevel]) -> Option<Self> {
        let mut rest = values;
        let mut readings = Vec::new();
        for (point, width) in block.points() {
            if rest.len() < width {
                return None;
            }
            let (levels, tail) = rest.split_at(width);
            rest = tail;
            readings.push(MeterReading {
                point,
                levels: levels.to_vec(),
            });
        }
        Some(Self { block, readings })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(count: usize) -> Vec<MeterLevel> {
        (0..count).map(|i| MeterLevel(-(i as f32))).collect()
    }

    fn at(frame: &MeterFrame, point: MeterPoint) -> Vec<f32> {
        let reading = frame.readings.iter().find(|r| r.point == point).unwrap();
        reading.levels.iter().map(|l| l.db()).collect()
    }

    #[test]
    fn raw_steps_are_a_256th_of_a_db() {
        assert_eq!(MeterLevel::from_raw(0).db(), 0.0);
        assert_eq!(MeterLevel::from_raw(-5120).db(), -20.0);
        assert_eq!(MeterLevel::from_raw(i16::MIN).db(), -128.0);
    }

    #[test]
    fn blocks_have_the_documented_size() {
        assert_eq!(MeterBlock::Strips.value_count(), 40);
        assert_eq!(MeterBlock::Inputs.value_count(), 36);
    }

    #[test]
    fn each_strip_gets_its_own_values() {
        let frame = MeterFrame::new(MeterBlock::Strips, &levels(40)).unwrap();
        let strip = |c| at(&frame, MeterPoint::Strip(c));
        assert_eq!(strip(ChannelId::input(1).unwrap()), [0.0]);
        assert_eq!(strip(ChannelId::input(16).unwrap()), [-15.0]);
        assert_eq!(strip(ChannelId::aux_return()), [-16.0, -17.0]);
        assert_eq!(strip(ChannelId::fx_return(4).unwrap()), [-24.0, -25.0]);
        assert_eq!(strip(ChannelId::bus(1).unwrap()), [-26.0]);
        assert_eq!(at(&frame, MeterPoint::FxSend(4)), [-35.0]);
        assert_eq!(strip(ChannelId::main()), [-36.0, -37.0]);
        assert_eq!(at(&frame, MeterPoint::Monitor), [-38.0, -39.0]);
    }

    #[test]
    fn usb_goes_after_mics_and_aux() {
        let frame = MeterFrame::new(MeterBlock::Inputs, &levels(36)).unwrap();
        assert_eq!(at(&frame, MeterPoint::Input(16)), [-15.0]);
        assert_eq!(at(&frame, MeterPoint::AuxInput), [-16.0, -17.0]);
        assert_eq!(at(&frame, MeterPoint::UsbInput(1)), [-18.0]);
        assert_eq!(at(&frame, MeterPoint::UsbInput(18)), [-35.0]);
    }

    #[test]
    fn short_blocks_are_rejected() {
        assert_eq!(MeterFrame::new(MeterBlock::Strips, &levels(39)), None);
        assert!(MeterFrame::new(MeterBlock::Strips, &levels(41)).is_some());
    }
}
