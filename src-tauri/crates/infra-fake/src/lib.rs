//! Adaptadores en memoria. Implementan los puertos de `xair-application`
//! sin red, para tests y para desarrollar la UI sin mezclador.

mod discovery;
mod mixer;

pub use discovery::{sample_mixer, FakeDiscovery};
pub use mixer::FakeMixer;
