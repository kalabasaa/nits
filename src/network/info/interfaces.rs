// `nits interfaces`: lists every network interface with its type, status, MAC and IPs
use crate::core::error::Result;
use crate::core::output::Ui;

use super::{field, join, title};

pub fn run() -> Result<()> {
    let ui = Ui::detect();

    // Collect all interfaces, with active ones first and then alphabetical order
    let mut interfaces = netdev::get_interfaces();
    interfaces.sort_by(|a, b| {
        b.is_up()
            .cmp(&a.is_up())
            .then_with(|| a.name.cmp(&b.name))
    });

    title(&ui, "Network Interfaces");

    // Print one block of fields per interface
    for iface in &interfaces {
        field(&ui, "Name", &iface.name);

        // Windows gives adapters a readable label, other systems may not
        if let Some(friendly) = &iface.friendly_name {
            field(&ui, "Label", friendly);
        }

        field(&ui, "Type", &format!("{:?}", iface.if_type));
        field(&ui, "Status", if iface.is_up() { "up" } else { "down" });

        // Virtual and loopback interfaces may have no MAC address
        field(
            &ui,
            "MAC",
            &iface
                .mac_addr
                .as_ref()
                .map(|mac| mac.to_string())
                .unwrap_or_else(|| "-".to_string()),
        );

        field(&ui, "IPv4", &join(&iface.ipv4));
        field(&ui, "IPv6", &join(&iface.ipv6));
        println!();
    }

    Ok(())
}