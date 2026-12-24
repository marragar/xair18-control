//! Spec 064: reconocer un acople en el espectro de la mesa. Un acople es un pico
//! estrecho, muy por encima de lo que tiene alrededor, que no se va.

use crate::meter::RTA_BANDS;
use crate::GeqBand;

/// Lo que tiene que sonar para contar, en dB.
const FLOOR_DB: f32 = -45.0;
/// Cuanto tiene que sobresalir de sus alrededores.
const PROMINENCE_DB: f32 = 12.0;
/// Bandas a cada lado con las que se compara, sin contar las pegadas.
const AROUND: usize = 6;
/// Tramas seguidas (una cada 50 ms) para darlo por acople.
const PERSISTENT: u16 = 30;
/// Tramas que puede faltar sin olvidarlo.
const PATIENCE: u16 = 3;
/// Lo que sube desde que aparecio para decir que va a mas.
const GROWTH_DB: f32 = 6.0;
/// Desde este nivel no hace falta esperar a ver si sube.
const LOUD_DB: f32 = -15.0;

/// Hz de una banda del analizador: se supone que las 100 van de 20 Hz a 20 kHz
/// repartidas por igual en escala logaritmica.
pub fn rta_frequency(band: usize) -> f32 {
    20.0 * 1000_f32.powf(band as f32 / f32::from(RTA_BANDS as u16 - 1))
}

impl GeqBand {
    /// La banda del ecualizador grafico mas cercana a `hz`.
    pub fn nearest(hz: f32) -> Self {
        let number = (3.0 * (hz / 20.0).log2()).round() + 1.0;
        Self::all()
            .find(|band| f32::from(band.number()) >= number)
            .unwrap_or_else(Self::last)
    }
}

/// Un acople que se esta oyendo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Howl {
    pub hz: f32,
    pub level_db: f32,
    /// Si va a mas; si no, solo destaca.
    pub growing: bool,
}

impl Howl {
    /// Si hay que actuar ya. Una nota larga tambien destaca, pero ni sube sin
    /// parar ni suele sonar tan fuerte en el analizador.
    pub fn urgent(&self) -> bool {
        self.growing || self.level_db >= LOUD_DB
    }
}

#[derive(Debug, Clone, Copy)]
struct Peak {
    band: usize,
    frames: u16,
    missed: u16,
    first_db: f32,
    level_db: f32,
}

/// Sigue los picos de una trama a otra.
#[derive(Debug, Default)]
pub struct FeedbackDetector {
    peaks: Vec<Peak>,
}

fn stands_out(levels: &[f32], band: usize) -> bool {
    let level = levels[band];
    let neighbour = |by: isize| {
        band.checked_add_signed(by)
            .and_then(|i| levels.get(i))
            .is_some_and(|other| *other > level)
    };
    if level < FLOOR_DB || neighbour(-1) || neighbour(1) {
        return false;
    }
    let mut around: Vec<f32> = levels
        .iter()
        .enumerate()
        .filter(|(i, _)| (2..=AROUND).contains(&i.abs_diff(band)))
        .map(|(_, db)| *db)
        .collect();
    around.sort_by(f32::total_cmp);
    around
        .get(around.len() / 2)
        .is_some_and(|median| level - median >= PROMINENCE_DB)
}

impl FeedbackDetector {
    /// Una trama del analizador, en dB. Devuelve los acoples que suenan ahora.
    pub fn push(&mut self, levels: &[f32]) -> Vec<Howl> {
        for peak in &mut self.peaks {
            peak.missed += 1;
        }
        for band in (0..levels.len()).filter(|&band| stands_out(levels, band)) {
            let level_db = levels[band];
            // La frecuencia puede bailar de una banda a la de al lado.
            match self.peaks.iter_mut().find(|p| p.band.abs_diff(band) <= 1) {
                Some(peak) => {
                    peak.band = band;
                    peak.level_db = level_db;
                    peak.frames = peak.frames.saturating_add(1);
                    peak.missed = 0;
                }
                None => self.peaks.push(Peak {
                    band,
                    frames: 1,
                    missed: 0,
                    first_db: level_db,
                    level_db,
                }),
            }
        }
        self.peaks.retain(|p| p.missed <= PATIENCE);
        self.peaks
            .iter()
            .filter(|p| p.frames >= PERSISTENT)
            .map(|p| Howl {
                hz: rta_frequency(p.band),
                level_db: p.level_db,
                growing: p.level_db - p.first_db >= GROWTH_DB,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ruido de fondo con un pico en `band`.
    fn frame(band: usize, db: f32) -> Vec<f32> {
        let mut levels = vec![-60.0; RTA_BANDS];
        levels[band] = db;
        levels
    }

    fn run(detector: &mut FeedbackDetector, levels: &[f32], frames: u16) -> Vec<Howl> {
        (0..frames).fold(Vec::new(), |_, _| detector.push(levels))
    }

    #[test]
    fn a_narrow_peak_that_stays_is_a_howl() {
        let mut detector = FeedbackDetector::default();
        assert!(run(&mut detector, &frame(60, -20.0), PERSISTENT - 1).is_empty());

        let howls = detector.push(&frame(61, -20.0));

        assert_eq!(howls.len(), 1);
        assert_eq!(howls[0].hz, rta_frequency(61));
        assert!(!howls[0].growing);
    }

    #[test]
    fn one_that_keeps_rising_says_so() {
        let mut detector = FeedbackDetector::default();
        let howls = (0..PERSISTENT).fold(Vec::new(), |_, i| {
            detector.push(&frame(40, -30.0 + f32::from(i) * 0.5))
        });
        assert!(howls[0].growing);
    }

    #[test]
    fn short_quiet_or_wide_sounds_are_not() {
        let mut detector = FeedbackDetector::default();
        run(&mut detector, &frame(60, -20.0), 10);
        assert!(run(&mut detector, &frame(10, -90.0), PATIENCE + 1).is_empty());
        assert!(run(&mut detector, &frame(60, -20.0), PERSISTENT - 1).is_empty());

        let mut detector = FeedbackDetector::default();
        assert!(run(&mut detector, &frame(60, -50.0), 40).is_empty());

        // Toda una zona alta no es un pico.
        let mut wide = vec![-60.0; RTA_BANDS];
        wide[50..70].fill(-20.0);
        assert!(run(&mut detector, &wide, 40).is_empty());
    }

    #[test]
    fn the_ends_of_the_spectrum_do_not_break() {
        let mut detector = FeedbackDetector::default();
        assert_eq!(run(&mut detector, &frame(0, -10.0), 40).len(), 1);
        assert_eq!(run(&mut detector, &frame(99, -10.0), 40).len(), 1);
    }

    #[test]
    fn frequencies_go_to_the_nearest_graphic_band() {
        assert_eq!(GeqBand::nearest(20.0).number(), 1);
        assert_eq!(GeqBand::nearest(1000.0).number(), 18);
        assert_eq!(GeqBand::nearest(2510.0).number(), 22);
        assert_eq!(GeqBand::nearest(20_000.0).number(), 31);
        assert_eq!(GeqBand::nearest(5.0).number(), 1);
        assert_eq!(GeqBand::nearest(40_000.0).number(), 31);
    }
}
