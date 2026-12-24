//! Spec 065: de la medida de la sala con ruido rosa a un ecualizador grafico.
//! Con ruido rosa, un equipo plano da lo mismo en todas las bandas del
//! analizador.

use crate::meter::RTA_BANDS;
use crate::{rta_frequency, GeqBand};

/// Curva a la que se quiere llegar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetCurve {
    Flat,
    /// Algo mas de graves y agudos en ligera caida, como se suele preferir.
    Warm,
}

impl TargetCurve {
    /// dB sobre los medios en `hz`.
    fn at(self, hz: f32) -> f32 {
        match self {
            Self::Flat => 0.0,
            Self::Warm => {
                let bass = 4.0 * ((200.0 / hz).log2() / (200.0_f32 / 80.0).log2()).clamp(0.0, 1.0);
                let treble = -0.75 * (hz / 1000.0).log2().max(0.0);
                bass + treble
            }
        }
    }
}

/// Lo que el ruido tiene que pasar del fondo para fiarse de una banda, en dB.
const ABOVE_FLOOR_DB: f32 = 6.0;
/// Se recorta mucho antes que se realza: un hueco de la sala no se llena.
const MAX_CUT_DB: f32 = 9.0;
const MAX_BOOST_DB: f32 = 3.0;
/// Fuera de aqui no se toca: ni los altavoces ni el micro son de fiar.
const LOWEST_HZ: f32 = 39.0;
const HIGHEST_HZ: f32 = 16_500.0;
/// Entre estas frecuencias se toma el nivel de referencia.
const MIDS: std::ops::RangeInclusive<f32> = 99.0..=10_100.0;

#[derive(Debug, Clone, PartialEq)]
pub struct RoomProposal {
    /// dB para cada banda del grafico.
    pub gains: [f32; GeqBand::COUNT as usize],
    /// Lo medido respecto a la curva, en dB; `None` donde no se oye el ruido.
    pub response: [Option<f32>; GeqBand::COUNT as usize],
}

/// dB de una banda del grafico: la media en potencia de lo que cae en ella.
fn third(levels: &[f32], center: f32) -> f32 {
    let inside: Vec<f32> = levels
        .iter()
        .enumerate()
        .filter(|(i, _)| (rta_frequency(*i) / center).log2().abs() <= 1.0 / 6.0)
        .map(|(_, db)| 10_f32.powf(db / 10.0))
        .collect();
    if inside.is_empty() {
        return f32::NEG_INFINITY;
    }
    10.0 * (inside.iter().sum::<f32>() / inside.len() as f32).log10()
}

/// `floor` es el analizador en silencio y `noise` con el ruido sonando. `None`
/// si el ruido no se oye por encima del fondo en la mitad de los medios.
pub fn room_proposal(floor: &[f32], noise: &[f32], target: TargetCurve) -> Option<RoomProposal> {
    if floor.len() != RTA_BANDS || noise.len() != RTA_BANDS {
        return None;
    }
    let mut over_target = [None; GeqBand::COUNT as usize];
    let mut mids = Vec::new();
    let mut expected = 0;
    for (i, band) in GeqBand::all().enumerate() {
        let hz = band.frequency();
        let level = third(noise, hz);
        if MIDS.contains(&hz) {
            expected += 1;
        }
        if level - third(floor, hz) >= ABOVE_FLOOR_DB {
            let over = level - target.at(hz);
            over_target[i] = Some(over);
            if MIDS.contains(&hz) {
                mids.push(over);
            }
        }
    }
    if mids.len() * 2 < expected {
        return None;
    }
    mids.sort_by(f32::total_cmp);
    let reference = mids[mids.len() / 2];

    let response = over_target.map(|over| over.map(|db| db - reference));
    let mut gains = [0.0; GeqBand::COUNT as usize];
    for (i, band) in GeqBand::all().enumerate() {
        if !(LOWEST_HZ..=HIGHEST_HZ).contains(&band.frequency()) {
            continue;
        }
        if let Some(over) = response[i] {
            let gain = (-over).clamp(-MAX_CUT_DB, MAX_BOOST_DB);
            gains[i] = (gain * 2.0).round() / 2.0;
        }
    }
    Some(RoomProposal { gains, response })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: [f32; RTA_BANDS] = [-90.0; RTA_BANDS];

    fn band(hz: f32) -> usize {
        usize::from(GeqBand::nearest(hz).number()) - 1
    }

    /// Ruido plano con lo que haya entre `from` y `to` subido `by` dB.
    fn noise(from: f32, to: f32, by: f32) -> Vec<f32> {
        (0..RTA_BANDS)
            .map(|i| {
                let hz = rta_frequency(i);
                if (from..to).contains(&hz) {
                    -30.0 + by
                } else {
                    -30.0
                }
            })
            .collect()
    }

    #[test]
    fn a_flat_room_needs_nothing() {
        let out = room_proposal(&FLOOR, &noise(0.0, 0.0, 0.0), TargetCurve::Flat).unwrap();
        assert!(out.gains.iter().all(|g| *g == 0.0));
    }

    #[test]
    fn bumps_are_cut_and_holes_only_partly_filled() {
        let out = room_proposal(&FLOOR, &noise(200.0, 320.0, 6.0), TargetCurve::Flat).unwrap();
        assert_eq!(out.gains[band(250.0)], -6.0);
        assert_eq!(out.gains[band(1000.0)], 0.0);

        let out = room_proposal(&FLOOR, &noise(1800.0, 2900.0, -12.0), TargetCurve::Flat).unwrap();
        assert_eq!(out.gains[band(2000.0)], MAX_BOOST_DB);
    }

    #[test]
    fn the_extremes_are_left_alone() {
        let out = room_proposal(&FLOOR, &noise(0.0, 35.0, 12.0), TargetCurve::Flat).unwrap();
        assert_eq!(out.gains[band(25.0)], 0.0);
    }

    #[test]
    fn the_warm_curve_keeps_some_bass() {
        let out = room_proposal(&FLOOR, &noise(0.0, 0.0, 0.0), TargetCurve::Warm).unwrap();
        assert_eq!(out.gains[band(63.0)], 3.0);
        assert!(out.gains[band(8000.0)] < 0.0);
        assert_eq!(out.gains[band(500.0)], 0.0);
    }

    #[test]
    fn without_noise_there_is_no_proposal() {
        let quiet = vec![-88.0; RTA_BANDS];
        assert!(room_proposal(&FLOOR, &quiet, TargetCurve::Flat).is_none());
        assert!(room_proposal(&FLOOR, &quiet[..10], TargetCurve::Flat).is_none());
    }
}
