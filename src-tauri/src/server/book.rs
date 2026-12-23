//! Quien puede entrar: un codigo de invitacion por bus. Vive en memoria, asi
//! que al cerrar la app dejan de valer.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xair_application::Grant;
use xair_domain::{BusId, BUSES};

#[derive(Debug, Default)]
pub struct Book {
    invites: Mutex<HashMap<BusId, String>>,
}

/// 128 bits al azar en hexadecimal.
fn new_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

impl Book {
    fn lock(&self) -> MutexGuard<'_, HashMap<BusId, String>> {
        self.invites.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// El codigo de cada bus, creando los que falten.
    pub fn invites(&self) -> Result<Vec<(BusId, String)>, getrandom::Error> {
        let mut invites = self.lock();
        let mut out = Vec::new();
        for bus in (1..=BUSES).filter_map(|n| BusId::new(n).ok()) {
            let token = match invites.get(&bus) {
                Some(token) => token.clone(),
                None => {
                    let token = new_token()?;
                    invites.insert(bus, token.clone());
                    token
                }
            };
            out.push((bus, token));
        }
        Ok(out)
    }

    /// Lo que puede hacer quien presenta `token`.
    pub fn grant_for(&self, token: &str) -> Option<Grant> {
        self.lock()
            .iter()
            .find(|(_, t)| *t == token)
            .map(|(bus, _)| Grant::full(*bus))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn each_bus_has_its_own_stable_code() {
        let book = Book::default();
        let first = book.invites().unwrap();
        assert_eq!(first.len(), 6);
        assert_eq!(book.invites().unwrap(), first);
        assert!(first.iter().all(|(_, t)| t.len() == 32));
        assert_eq!(book.grant_for(&first[2].1).unwrap().bus, first[2].0);
        assert!(book.grant_for("").is_none());
        assert!(book.grant_for("0").is_none());
    }
}
