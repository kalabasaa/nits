// `nits ip`: shows the local IPv4, IPv6 and gateway addresses of each active interface
use crate::core::error::Result;
use crate::core::output::Ui;

use super::{field, join, title};

pub fn run() -> Result<()> {
    let ui = Ui::detect();

    // Keep only interfaces that are up and have at least one address
    let mut interfaces: Vec<_> = netdev::get_interfaces()
        .into_iter()
        .filter(|iface| iface.is_up() && (!iface.ipv4.is_empty() || !iface.ipv6.is_empty()))
        .collect();

    // Real interfaces first, loopback last, then alphabetical order
    interfaces.sort_by(|a, b| {
        a.is_loopback()
            .cmp(&b.is_loopback())
            .then_with(|| a.name.cmp(&b.name))
    });

    title(&ui, "IP Addresses");

    // Print one block per interface
    for iface in &interfaces {
        // The gateway is the router address, only available on interfaces that route out
        let gateway = iface
            .gateway
            .as_ref()
            .and_then(|gateway| gateway.ipv4.first())
            .map(|addr| addr.to_string())
            .unwrap_or_else(|| "-".to_string());

        field(&ui, "Interface", &iface.name);
        field(&ui, "IPv4", &join(&iface.ipv4));
        field(&ui, "IPv6", &join(&iface.ipv6));
        field(&ui, "Gateway", &gateway);
        println!();
    }

    Ok(())
}