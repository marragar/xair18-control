//! Medidores de nivel (spec 030). Que puntos trae cada bloque de la mesa y en
//! que orden. Ver `docs/knowledge/protocol/meters.md`.

use crate::{ChannelId, ChannelKind, INPUT_CHANNELS};

/// Numero de procesadores de efectos del X Air 18, con un envio cada uno.
const EFFECTS: u8 = 4;
/// Canales de audio USB en cada sentido.
const USB_CHANNELS: u8 = 18;
const AUX_OUTPUTS: u8 = 6;
const P16_CHANNELS: u8 = 16;
/// Bandas del analizador de la mesa (spec 075).
pub(crate) const RTA_BANDS: usize = 100;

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
    /// Salida auxiliar `1..=6`.
    AuxOutput(u8),
    MainOutput,
    /// Canal de Ultranet `1..=16`.
    P16Output(u8),
    /// Lo que recibe el ordenador, `1..=18`.
    UsbOutput(u8),
    Phones,
    /// Entrada del procesador de efectos `1..=4`.
    EffectInput(u8),
    /// Diez valores que el documento llama "fx return", sin explicar.
    EffectDetail(u8),
    EffectOutput(u8),
    /// Lo que baja el gate de una entrada, no un nivel.
    Gate(ChannelId),
    /// Lo que baja el compresor de una entrada, un bus o el master.
    Comp(ChannelId),
    /// Las bandas del analizador, de grave a agudo, de la senal que tenga elegida.
    Spectrum,
}

/// Grupo de medidores que la mesa manda junto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MeterBlock {
    /// Todas las tiras.
    Strips,
    /// Lo que entra en la mesa.
    Inputs,
    /// Lo que sale por cada conector.
    Outputs,
    /// Entrada y salida de los procesadores de efectos.
    Effects,
    /// Lo que bajan gates y compresores.
    Dynamics,
    /// El analizador de espectro.
    Rta,
}

impl MeterBlock {
    pub const ALL: [Self; 6] = [
        Self::Strips,
        Self::Inputs,
        Self::Outputs,
        Self::Effects,
        Self::Dynamics,
        Self::Rta,
    ];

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
                .chain((1..=EFFECTS).map(|n| (MeterPoint::FxSend(n), 1)))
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
            Self::Outputs => (1..=AUX_OUTPUTS)
                .map(|n| (MeterPoint::AuxOutput(n), 1))
                .chain([(MeterPoint::MainOutput, 2)])
                .chain((1..=P16_CHANNELS).map(|n| (MeterPoint::P16Output(n), 1)))
                .chain((1..=USB_CHANNELS).map(|n| (MeterPoint::UsbOutput(n), 1)))
                .chain([(MeterPoint::Phones, 2)])
                .collect(),
            Self::Effects => (1..=EFFECTS)
                .flat_map(|n| {
                    [
                        (MeterPoint::EffectInput(n), 2),
                        (MeterPoint::EffectDetail(n), 10),
                        (MeterPoint::EffectOutput(n), 2),
                    ]
                })
                .collect(),
            Self::Dynamics => {
                let strips = |wanted: fn(ChannelKind) -> bool| {
                    ChannelId::strips().filter(move |c| wanted(c.kind()))
                };
                let inputs = || strips(|kind| matches!(kind, ChannelKind::Input(_)));
                inputs()
                    .map(MeterPoint::Gate)
                    .chain(inputs().map(MeterPoint::Comp))
                    .chain(strips(|kind| matches!(kind, ChannelKind::Bus(_))).map(MeterPoint::Comp))
                    .chain([MeterPoint::Comp(ChannelId::main())])
                    .map(|point| (point, 1))
                    .collect()
            }
            Self::Rta => vec![(MeterPoint::Spectrum, RTA_BANDS)],
        }
    }

    /// Cuantos valores trae el bloque.
    pub fn value_count(self) -> usize {
        self.points().iter().map(|(_, width)| width).sum()
    }
}

/// Nivel de un punto: uno o dos valores, salvo `EffectDetail`.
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
        assert_eq!(MeterBlock::Outputs.value_count(), 44);
        assert_eq!(MeterBlock::Effects.value_count(), 56);
        assert_eq!(MeterBlock::Dynamics.value_count(), 39);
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
    fn outputs_follow_the_documented_order() {
        let frame = MeterFrame::new(MeterBlock::Outputs, &levels(44)).unwrap();
        assert_eq!(at(&frame, MeterPoint::AuxOutput(6)), [-5.0]);
        assert_eq!(at(&frame, MeterPoint::MainOutput), [-6.0, -7.0]);
        assert_eq!(at(&frame, MeterPoint::P16Output(1)), [-8.0]);
        assert_eq!(at(&frame, MeterPoint::UsbOutput(18)), [-41.0]);
        assert_eq!(at(&frame, MeterPoint::Phones), [-42.0, -43.0]);
    }

    #[test]
    fn each_effect_has_input_and_output() {
        let frame = MeterFrame::new(MeterBlock::Effects, &levels(56)).unwrap();
        assert_eq!(at(&frame, MeterPoint::EffectInput(1)), [0.0, -1.0]);
        assert_eq!(at(&frame, MeterPoint::EffectOutput(1)), [-12.0, -13.0]);
        assert_eq!(at(&frame, MeterPoint::EffectInput(4)), [-42.0, -43.0]);
        assert_eq!(at(&frame, MeterPoint::EffectOutput(4)), [-54.0, -55.0]);
    }

    #[test]
    fn dynamics_go_gates_first() {
        let frame = MeterFrame::new(MeterBlock::Dynamics, &levels(39)).unwrap();
        let input = |n| ChannelId::input(n).unwrap();
        assert_eq!(at(&frame, MeterPoint::Gate(input(16))), [-15.0]);
        assert_eq!(at(&frame, MeterPoint::Comp(input(1))), [-16.0]);
        let bus = ChannelId::bus(1).unwrap();
        assert_eq!(at(&frame, MeterPoint::Comp(bus)), [-32.0]);
        assert_eq!(at(&frame, MeterPoint::Comp(ChannelId::main())), [-38.0]);
    }

    #[test]
    fn short_blocks_are_rejected() {
        assert_eq!(MeterFrame::new(MeterBlock::Strips, &levels(39)), None);
        assert!(MeterFrame::new(MeterBlock::Strips, &levels(41)).is_some());
    }

    #[test]
    fn the_analyzer_is_one_reading_of_a_hundred_bands() {
        let frame = MeterFrame::new(MeterBlock::Rta, &levels(100)).unwrap();
        assert_eq!(at(&frame, MeterPoint::Spectrum).len(), 100);
        assert_eq!(at(&frame, MeterPoint::Spectrum)[99], -99.0);
        assert!(MeterFrame::new(MeterBlock::Rta, &levels(99)).is_none());
    }
}
