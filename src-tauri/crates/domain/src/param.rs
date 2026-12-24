//! Parametros de procesado de una tira (specs 022 a 026 y 080): cuales hay, en que
//! rango y con que escala. Ver `docs/knowledge/protocol/channel-processing.md`
//! y `docs/adr/0007-parametros-genericos.md`.

use crate::{ChannelId, ChannelKind, DomainError, BUSES, INPUT_CHANNELS};

/// Como se reparte el recorrido `0.0..=1.0` de la mesa entre los valores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scale {
    /// `step` es el paso de la mesa: los valores se redondean a el.
    Linear { min: f32, max: f32, step: f32 },
    /// Logaritmica de `from` (posicion 0) a `to` (posicion 1). Puede ir al reves.
    /// `steps` son los pasos de la mesa, que se queda en el de abajo si se le pide uno
    /// intermedio: por eso se redondea antes de escribir.
    Log { from: f32, to: f32, steps: f32 },
    /// Una opcion de una lista: `0..count`.
    Choice { count: u8 },
    /// 0 o 1.
    Switch,
}

impl Scale {
    pub fn min(self) -> f32 {
        match self {
            Self::Linear { min, .. } => min,
            Self::Log { from, to, .. } => from.min(to),
            Self::Choice { .. } | Self::Switch => 0.0,
        }
    }

    pub fn max(self) -> f32 {
        match self {
            Self::Linear { max, .. } => max,
            Self::Log { from, to, .. } => from.max(to),
            Self::Choice { count } => f32::from(count.saturating_sub(1)),
            Self::Switch => 1.0,
        }
    }

    /// Si el valor viaja como entero (opciones e interruptores).
    pub const fn is_discrete(self) -> bool {
        matches!(self, Self::Choice { .. } | Self::Switch)
    }

    fn value_at(self, position: f32) -> f32 {
        match self {
            Self::Log { from, to, .. } => from * (to / from).powf(position),
            _ => self.min() + (self.max() - self.min()) * position,
        }
    }

    fn position_of(self, value: f32) -> f32 {
        let position = match self {
            Self::Log { from, to, steps } => {
                // Exacta: una pizca por debajo del paso ya seria el anterior.
                ((value / from).ln() / (to / from).ln() * steps).round() / steps
            }
            _ => (value - self.min()) / (self.max() - self.min()),
        };
        position.clamp(0.0, 1.0)
    }

    fn rounded(self, value: f32) -> f32 {
        match self {
            Self::Linear { min, step, .. } => min + ((value - min) / step).round() * step,
            Self::Log { .. } => self
                .value_at(self.position_of(value))
                .clamp(self.min(), self.max()),
            Self::Choice { .. } | Self::Switch => value.round(),
        }
    }
}

/// Grupo de parametros que se ve y se lee junto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParamBlock {
    /// Fuente (analogica o USB), low-cut, trim de USB y polaridad. La ganancia va aparte ([`crate::Gain`]):
    /// es del previo fisico, no de la tira.
    Preamp,
    Gate,
    Comp,
    Eq,
    /// Ecualizador grafico de buses y LR.
    Geq,
    /// Mezclador automatico de la mesa (spec 080): cada entrada y, en el LR,
    /// el interruptor general.
    Automix,
}

/// Banda del EQ parametrico: 1 a 6. Las entradas y los retornos tienen las cuatro
/// primeras; los buses y el LR, las seis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EqBand(u8);

impl EqBand {
    pub const ALL: [Self; 6] = [Self(1), Self(2), Self(3), Self(4), Self(5), Self(6)];
    /// Las de una entrada o un retorno.
    const STRIP: usize = 4;

    pub const fn number(self) -> u8 {
        self.0
    }
}

/// Banda del ecualizador grafico: 1 (20 Hz) a 31 (20 kHz), por tercios de octava.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GeqBand(u8);

impl GeqBand {
    pub const COUNT: u8 = 31;

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=Self::COUNT).map(Self)
    }

    pub const fn number(self) -> u8 {
        self.0
    }

    /// Hz de la banda, por tercios de octava desde 20.
    pub fn frequency(self) -> f32 {
        20.0 * 2_f32.powf(f32::from(self.0 - 1) / 3.0)
    }

    /// La mas aguda.
    pub const fn last() -> Self {
        Self(Self::COUNT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Param {
    /// Si la tira escucha su canal USB en vez de su conector (spec 054).
    UsbInput,
    LowCutOn,
    /// Hz.
    LowCutFrequency,
    /// dB. Solo actua si la tira escucha el USB.
    UsbTrim,
    PolarityInverted,
    GateOn,
    /// 0..2 expansor 2:1, 3:1 y 4:1, 3 gate (el de fabrica), 4 ducker.
    GateMode,
    /// dB.
    GateThreshold,
    /// dB que baja como mucho.
    GateRange,
    /// ms.
    GateAttack,
    /// ms.
    GateHold,
    /// ms.
    GateRelease,
    /// Que senal lo abre: 0 la propia, 1..16 canales, 17..22 buses.
    GateKeySource,
    GateFilterOn,
    /// Ver la lista de tipos en el concepto.
    GateFilterType,
    /// Hz.
    GateFilterFrequency,
    CompOn,
    /// 0 compresor, 1 expansor.
    CompMode,
    /// 0 pico, 1 RMS.
    CompDetector,
    /// 0 lineal, 1 logaritmica.
    CompEnvelope,
    /// dB.
    CompThreshold,
    /// Indice de la lista de ratios.
    CompRatio,
    CompKnee,
    /// dB.
    CompMakeup,
    /// ms.
    CompAttack,
    /// ms.
    CompHold,
    /// ms.
    CompRelease,
    CompAuto,
    /// %.
    CompMix,
    /// Como `GateKeySource`.
    CompKeySource,
    CompFilterOn,
    CompFilterType,
    /// Hz.
    CompFilterFrequency,
    EqOn,
    /// 0 corte de graves, 1 shelf de graves, 2 campana, 3 campana vintage,
    /// 4 shelf de agudos, 5 corte de agudos.
    EqType(EqBand),
    /// Hz.
    EqFrequency(EqBand),
    /// dB.
    EqGain(EqBand),
    EqQ(EqBand),
    /// Que ecualizador actua en un bus o en el LR: 0 parametrico, 1 grafico,
    /// 2 True EQ (el grafico corregido).
    EqMode,
    /// dB.
    GeqGain(GeqBand),
    /// Si el automix del grupo X actua. Es de la mesa: va con el LR.
    AutomixOn,
    /// 0 fuera, 1 grupo X, 2 grupo Y.
    AutomixGroup,
    /// dB de prioridad.
    AutomixWeight,
}

/// Fuentes de key: la propia tira, los canales y los buses.
const KEY_SOURCES: u8 = 1 + INPUT_CHANNELS + BUSES;
const KEY_FILTER_TYPES: u8 = 9;
const AUDIBLE: Scale = Scale::Log {
    from: 20.0,
    to: 20_000.0,
    steps: 200.0,
};

const fn linear(min: f32, max: f32, step: f32) -> Scale {
    Scale::Linear { min, max, step }
}

impl Param {
    pub const fn scale(self) -> Scale {
        match self {
            Self::UsbInput
            | Self::LowCutOn
            | Self::PolarityInverted
            | Self::GateOn
            | Self::GateFilterOn
            | Self::CompOn
            | Self::CompAuto
            | Self::CompFilterOn
            | Self::EqOn
            | Self::AutomixOn => Scale::Switch,
            Self::LowCutFrequency => Scale::Log {
                from: 20.0,
                to: 400.0,
                steps: 100.0,
            },
            Self::UsbTrim => linear(-18.0, 18.0, 0.25),
            Self::GateMode => Scale::Choice { count: 5 },
            Self::GateThreshold => linear(-80.0, 0.0, 0.5),
            Self::GateRange => linear(3.0, 60.0, 1.0),
            Self::GateAttack | Self::CompAttack => linear(0.0, 120.0, 1.0),
            Self::GateHold | Self::CompHold => Scale::Log {
                from: 0.02,
                to: 2000.0,
                steps: 100.0,
            },
            Self::GateRelease | Self::CompRelease => Scale::Log {
                from: 5.0,
                to: 4000.0,
                steps: 100.0,
            },
            Self::GateKeySource | Self::CompKeySource => Scale::Choice { count: KEY_SOURCES },
            Self::GateFilterType | Self::CompFilterType => Scale::Choice {
                count: KEY_FILTER_TYPES,
            },
            Self::GateFilterFrequency | Self::CompFilterFrequency | Self::EqFrequency(_) => AUDIBLE,
            Self::CompMode | Self::CompDetector | Self::CompEnvelope => Scale::Choice { count: 2 },
            Self::CompThreshold => linear(-60.0, 0.0, 0.5),
            Self::CompRatio => Scale::Choice { count: 12 },
            Self::CompKnee => linear(0.0, 5.0, 1.0),
            Self::CompMakeup => linear(0.0, 24.0, 0.5),
            Self::CompMix => linear(0.0, 100.0, 5.0),
            Self::EqType(_) => Scale::Choice { count: 6 },
            Self::EqGain(_) => linear(-15.0, 15.0, 0.25),
            Self::EqMode | Self::AutomixGroup => Scale::Choice { count: 3 },
            Self::AutomixWeight => linear(-12.0, 12.0, 0.5),
            Self::GeqGain(_) => linear(-15.0, 15.0, 0.5),
            // Al reves: en la posicion 0 esta el mas estrecho.
            Self::EqQ(_) => Scale::Log {
                from: 10.0,
                to: 0.3,
                steps: 71.0,
            },
        }
    }

    /// Los parametros de `block` que tiene la tira. Vacio si no tiene el bloque.
    pub fn in_block(channel: ChannelId, block: ParamBlock) -> Vec<Self> {
        match (block, channel.kind()) {
            (ParamBlock::Preamp, ChannelKind::Input(_)) => vec![
                Self::UsbInput,
                Self::LowCutOn,
                Self::LowCutFrequency,
                Self::UsbTrim,
                Self::PolarityInverted,
            ],
            (ParamBlock::Gate, ChannelKind::Input(_)) => vec![
                Self::GateOn,
                Self::GateMode,
                Self::GateThreshold,
                Self::GateRange,
                Self::GateAttack,
                Self::GateHold,
                Self::GateRelease,
                Self::GateKeySource,
                Self::GateFilterOn,
                Self::GateFilterType,
                Self::GateFilterFrequency,
            ],
            (ParamBlock::Comp, ChannelKind::Input(_) | ChannelKind::Bus(_)) => Self::comp(),
            // El LR no puede escuchar a otra tira.
            (ParamBlock::Comp, ChannelKind::Main) => Self::comp()
                .into_iter()
                .filter(|p| *p != Self::CompKeySource)
                .collect(),
            (
                ParamBlock::Eq,
                ChannelKind::Input(_) | ChannelKind::AuxReturn | ChannelKind::FxReturn(_),
            ) => std::iter::once(Self::EqOn)
                .chain(Self::eq_bands(EqBand::STRIP))
                .collect(),
            (ParamBlock::Eq, ChannelKind::Bus(_) | ChannelKind::Main) => [Self::EqOn, Self::EqMode]
                .into_iter()
                .chain(Self::eq_bands(EqBand::ALL.len()))
                .collect(),
            (ParamBlock::Geq, ChannelKind::Bus(_) | ChannelKind::Main) => {
                GeqBand::all().map(Self::GeqGain).collect()
            }
            (ParamBlock::Automix, ChannelKind::Input(_)) => {
                vec![Self::AutomixGroup, Self::AutomixWeight]
            }
            (ParamBlock::Automix, ChannelKind::Main) => vec![Self::AutomixOn],
            (
                ParamBlock::Preamp
                | ParamBlock::Gate
                | ParamBlock::Comp
                | ParamBlock::Geq
                | ParamBlock::Automix,
                _,
            ) => Vec::new(),
        }
    }

    fn comp() -> Vec<Self> {
        vec![
            Self::CompOn,
            Self::CompMode,
            Self::CompDetector,
            Self::CompEnvelope,
            Self::CompThreshold,
            Self::CompRatio,
            Self::CompKnee,
            Self::CompMakeup,
            Self::CompAttack,
            Self::CompHold,
            Self::CompRelease,
            Self::CompAuto,
            Self::CompMix,
            Self::CompKeySource,
            Self::CompFilterOn,
            Self::CompFilterType,
            Self::CompFilterFrequency,
        ]
    }

    /// Los de las primeras `count` bandas del EQ parametrico.
    fn eq_bands(count: usize) -> impl Iterator<Item = Self> {
        EqBand::ALL.into_iter().take(count).flat_map(|band| {
            [
                Self::EqType(band),
                Self::EqFrequency(band),
                Self::EqGain(band),
                Self::EqQ(band),
            ]
        })
    }

    /// Todos los de la tira.
    pub fn all(channel: ChannelId) -> Vec<Self> {
        ParamBlock::ALL
            .into_iter()
            .flat_map(|block| Self::in_block(channel, block))
            .collect()
    }
}

impl ParamBlock {
    pub const ALL: [Self; 6] = [
        Self::Preamp,
        Self::Gate,
        Self::Comp,
        Self::Eq,
        Self::Geq,
        Self::Automix,
    ];
}

/// Un parametro con un valor valido, en su unidad (dB, Hz, ms, indice...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setting {
    param: Param,
    value: f32,
}

impl Setting {
    /// Redondea al paso de la mesa. Fuera de rango o NaN es error.
    pub fn new(param: Param, value: f32) -> Result<Self, DomainError> {
        let scale = param.scale();
        if (scale.min()..=scale.max()).contains(&value) {
            Ok(Self {
                param,
                value: scale.rounded(value),
            })
        } else {
            Err(DomainError::InvalidParam(value))
        }
    }

    /// Desde la posicion `0.0..=1.0` del recorrido.
    pub fn at(param: Param, position: f32) -> Result<Self, DomainError> {
        if !(0.0..=1.0).contains(&position) {
            return Err(DomainError::InvalidParam(position));
        }
        let scale = param.scale();
        // Los extremos de una escala logaritmica pueden salirse por redondeo.
        let value = scale.value_at(position).clamp(scale.min(), scale.max());
        Self::new(param, value)
    }

    pub const fn param(self) -> Param {
        self.param
    }

    pub const fn value(self) -> f32 {
        self.value
    }

    pub fn position(self) -> f32 {
        self.param.scale().position_of(self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(param: Param, position: f32) -> f32 {
        Setting::at(param, position).unwrap().value()
    }

    #[test]
    fn low_cut_matches_what_was_read_from_the_mixer() {
        // 0.53 se veia como 98-100 Hz en Mixing Station.
        let hz = value(Param::LowCutFrequency, 0.53);
        assert!((97.0..101.0).contains(&hz), "{hz}");
        assert_eq!(value(Param::LowCutFrequency, 0.0), 20.0);
        assert_eq!(value(Param::LowCutFrequency, 1.0), 400.0);
    }

    #[test]
    fn half_way_of_the_trim_is_zero() {
        assert_eq!(value(Param::UsbTrim, 0.5), 0.0);
        assert_eq!(Setting::new(Param::UsbTrim, 1.13).unwrap().value(), 1.25);
    }

    #[test]
    fn every_param_round_trips_and_rejects_bad_values() {
        let input = Param::all(ChannelId::input(1).unwrap());
        for param in input.into_iter().chain(Param::all(ChannelId::main())) {
            for position in [0.0, 0.25, 0.5, 1.0] {
                let setting = Setting::at(param, position).unwrap();
                let again = Setting::at(param, setting.position()).unwrap();
                let error = (again.value() - setting.value()).abs();
                assert!(error <= setting.value().abs() * 1e-4, "{param:?}");
            }
            assert!(Setting::at(param, 1.1).is_err());
            assert!(Setting::at(param, f32::NAN).is_err());
            assert!(Setting::new(param, f32::NAN).is_err());
            assert!(Setting::new(param, param.scale().max() + 1.0).is_err());
        }
    }

    #[test]
    fn log_scales_land_on_the_steps_of_the_desk() {
        // Leido en la mesa el 2026-12-24: 71 pasos.
        let q = Setting::new(Param::EqQ(EqBand::ALL[0]), 6.4966).unwrap();
        assert_eq!(q.position(), 9.0 / 71.0);
        for param in Param::all(ChannelId::input(1).unwrap()) {
            if let Scale::Log { steps, .. } = param.scale() {
                for step in 0..=steps as u16 {
                    let position = f32::from(step) / steps;
                    assert_eq!(Setting::at(param, position).unwrap().position(), position);
                }
            }
        }
    }

    #[test]
    fn q_goes_backwards() {
        let q = Param::EqQ(EqBand::ALL[0]);
        assert_eq!(value(q, 0.0), 10.0);
        assert_eq!(value(q, 1.0), 0.3);
        assert_eq!((q.scale().min(), q.scale().max()), (0.3, 10.0));
    }

    #[test]
    fn inputs_and_returns_have_a_four_band_eq() {
        let of = |channel| Param::in_block(channel, ParamBlock::Eq).len();
        assert_eq!(of(ChannelId::input(1).unwrap()), 17);
        assert_eq!(of(ChannelId::aux_return()), 17);
    }

    #[test]
    fn buses_and_main_have_six_bands_and_a_graphic_eq() {
        for channel in [ChannelId::bus(1).unwrap(), ChannelId::main()] {
            let of = |block| Param::in_block(channel, block).len();
            // Puesto, modo y seis bandas.
            assert_eq!(of(ParamBlock::Eq), 26);
            assert_eq!(of(ParamBlock::Geq), 31);
            assert_eq!(of(ParamBlock::Gate), 0);
        }
        let input = ChannelId::input(1).unwrap();
        assert!(Param::in_block(input, ParamBlock::Geq).is_empty());
    }

    #[test]
    fn the_main_compressor_cannot_listen_to_another_strip() {
        let has_key =
            |channel| Param::in_block(channel, ParamBlock::Comp).contains(&Param::CompKeySource);
        assert!(has_key(ChannelId::bus(6).unwrap()));
        assert!(!has_key(ChannelId::main()));
    }

    #[test]
    fn automix_is_set_per_input_and_switched_on_the_main() {
        let of = |channel| Param::in_block(channel, ParamBlock::Automix);
        assert_eq!(
            of(ChannelId::input(16).unwrap()),
            [Param::AutomixGroup, Param::AutomixWeight]
        );
        assert_eq!(of(ChannelId::main()), [Param::AutomixOn]);
        assert!(of(ChannelId::bus(1).unwrap()).is_empty());
        assert_eq!(value(Param::AutomixWeight, 0.5), 0.0);
    }

    #[test]
    fn only_inputs_have_preamp_params() {
        let of = |channel| Param::in_block(channel, ParamBlock::Preamp).len();
        assert_eq!(of(ChannelId::input(1).unwrap()), 5);
        assert_eq!(of(ChannelId::main()), 0);
    }
}
