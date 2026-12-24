//! Panorama 4.0 con dos buses estereo (spec 066): cuanto va a las cajas de
//! delante y cuanto a las de detras.

use std::f32::consts::FRAC_PI_2;

use crate::{DomainError, Fader};

/// Donde esta un canal entre delante y detras.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Depth {
    /// dB que sumaria todo en una sola de las dos parejas.
    pub level_db: f32,
    /// 0 = solo detras, 0.5 = en medio, 1 = solo delante.
    pub front: f32,
}

fn amplitude(level: Fader) -> f32 {
    10_f32.powf(level.to_db() / 20.0)
}

impl Depth {
    /// Lo que dicen los dos envios. `None` si los dos estan cerrados: no hay
    /// nada que repartir.
    pub fn of(front: Fader, rear: Fader) -> Option<Self> {
        let (front, rear) = (amplitude(front), amplitude(rear));
        let level = front.hypot(rear);
        (level > 0.0).then(|| Self {
            level_db: 20.0 * level.log10(),
            front: front.atan2(rear) / FRAC_PI_2,
        })
    }

    /// Los envios de delante y de detras, repartidos a potencia constante: al
    /// moverlo no cambia cuanto se oye en la sala.
    pub fn sends(self) -> Result<(Fader, Fader), DomainError> {
        let angle = self.front.clamp(0.0, 1.0) * FRAC_PI_2;
        // En los extremos el redondeo puede dar un poco menos de cero.
        let level = |part: f32| Fader::from_db(self.level_db + 20.0 * part.max(0.0).log10());
        Ok((level(angle.sin())?, level(angle.cos())?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db(value: f32) -> Fader {
        Fader::from_db(value).unwrap()
    }

    #[test]
    fn closed_sends_have_no_position() {
        assert_eq!(Depth::of(Fader::MIN, Fader::MIN), None);
    }

    #[test]
    fn the_ends_leave_the_other_pair_closed() {
        let depth = |front| Depth {
            level_db: 0.0,
            front,
        };
        assert_eq!(depth(1.0).sends().unwrap(), (Fader::UNITY, Fader::MIN));
        assert_eq!(depth(0.0).sends().unwrap(), (Fader::MIN, Fader::UNITY));
    }

    #[test]
    fn the_middle_is_three_db_down_and_round_trips() {
        let (front, rear) = Depth {
            level_db: 0.0,
            front: 0.5,
        }
        .sends()
        .unwrap();
        assert!((front.to_db() + 3.01).abs() < 0.1, "{}", front.to_db());
        assert_eq!(front, rear);
        let back = Depth::of(front, rear).unwrap();
        assert!(back.level_db.abs() < 0.1);
        assert!((back.front - 0.5).abs() < 0.01);
    }

    #[test]
    fn a_position_read_back_is_the_same() {
        let back = Depth::of(db(-4.0), db(-12.0)).unwrap();
        let (front, rear) = back.sends().unwrap();
        assert!((front.to_db() + 4.0).abs() < 0.1);
        assert!((rear.to_db() + 12.0).abs() < 0.1);
    }
}
