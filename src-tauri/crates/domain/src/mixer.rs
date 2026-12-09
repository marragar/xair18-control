use std::fmt;
use std::net::IpAddr;

/// Datos de un mezclador descubierto en la red (respuesta a `/xinfo`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MixerInfo {
    ip: IpAddr,
    name: String,
    model: String,
    firmware: String,
}

impl MixerInfo {
    pub fn new(
        ip: IpAddr,
        name: impl Into<String>,
        model: impl Into<String>,
        firmware: impl Into<String>,
    ) -> Self {
        Self {
            ip,
            name: name.into(),
            model: model.into(),
            firmware: firmware.into(),
        }
    }

    pub fn ip(&self) -> IpAddr {
        self.ip
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn firmware(&self) -> &str {
        &self.firmware
    }
}

impl fmt::Display for MixerInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} '{}' ({}) fw {}",
            self.model, self.name, self.ip, self.firmware
        )
    }
}
