//! Direcciones de este equipo que ofrecer a los moviles.

use std::net::{IpAddr, Ipv4Addr};

/// Interfaces que casi nunca son la red de la mesa.
const VIRTUAL: [&str; 10] = [
    "tun",
    "utun",
    "tap",
    "tailscale",
    "docker",
    "br-",
    "veth",
    "virbr",
    "wg",
    "zt",
];

/// Cuanto menor, antes se ofrece.
fn rank(name: &str, ip: Ipv4Addr, route: Option<IpAddr>, mixer: Option<IpAddr>) -> u8 {
    let same_net = |other: Option<IpAddr>| matches!(other, Some(IpAddr::V4(o)) if o.octets()[..3] == ip.octets()[..3]);
    // Una VPN o un puente de contenedores no llevan al movil, respondiera por
    // donde respondiera la mesa.
    // En Windows los nombres llevan mayusculas ("Tailscale").
    let name = name.to_ascii_lowercase();
    if VIRTUAL.iter().any(|v| name.starts_with(v)) {
        3
    } else if same_net(mixer) {
        0
    } else if route == Some(IpAddr::V4(ip)) {
        1
    } else {
        2
    }
}

/// Las IPv4 por las que puede entrar un movil, la mas probable primero.
/// `route` es la IP local con la que se habla con la mesa y `mixer`, la suya.
pub fn local_addresses(route: Option<IpAddr>, mixer: Option<IpAddr>) -> Vec<String> {
    let mut found: Vec<(u8, Ipv4Addr)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_link_local() => {
                Some((rank(&i.name, ip, route, mixer), ip))
            }
            _ => None,
        })
        .collect();
    found.sort_unstable();
    found.dedup_by_key(|(_, ip)| *ip);
    found.iter().map(|(_, ip)| ip.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mixer_network_goes_first_and_virtual_ones_last() {
        let mixer = Some(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1)));
        let wifi = rank("wlan0", Ipv4Addr::new(192, 168, 1, 45), None, mixer);
        let wired = rank("eth0", Ipv4Addr::new(10, 0, 0, 2), None, mixer);
        let vpn = rank("tun0", Ipv4Addr::new(10, 8, 0, 10), None, mixer);
        assert!(wifi < wired && wired < vpn);
        let route = Some(IpAddr::V4(Ipv4Addr::new(10, 8, 0, 10)));
        assert!(wifi < rank("tun0", Ipv4Addr::new(10, 8, 0, 10), route, mixer));
        for name in ["utun3", "Tailscale"] {
            let ip = Ipv4Addr::new(100, 64, 0, 1);
            assert!(wired < rank(name, ip, None, mixer), "{name}");
        }
    }
}
