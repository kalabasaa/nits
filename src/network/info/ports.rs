// `nits ports`: lists the TCP and UDP ports this machine is listening on, with the owning process
use netstat2::{
    get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState,
};

use crate::core::error::{NitsError, Result};
use crate::core::output::Ui;

use super::{process_label, process_names, table_header, table_row, title};

// One row of the ports table
struct Entry {
    proto: &'static str,
    address: String,
    port: u16,
    pid: String,
    process: String,
}

pub fn run() -> Result<()> {
    let ui = Ui::detect();

    // Ask the operating system for every IPv4 and IPv6 TCP and UDP socket
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )
    .map_err(|err| NitsError::Network(err.to_string()))?;

    // Process names are looked up once and reused for every row
    let names = process_names();

    // Keep listening TCP sockets and all UDP sockets, dropping active TCP connections
    let mut entries: Vec<Entry> = sockets
        .into_iter()
        .filter_map(|socket| {
            let (proto, address, port) = match socket.protocol_socket_info {
                ProtocolSocketInfo::Tcp(tcp) if matches!(tcp.state, TcpState::Listen) => {
                    ("TCP", tcp.local_addr.to_string(), tcp.local_port)
                }
                ProtocolSocketInfo::Udp(udp) => ("UDP", udp.local_addr.to_string(), udp.local_port),
                _ => return None,
            };
            let (pid, process) = process_label(&names, &socket.associated_pids);
            Some(Entry {
                proto,
                address,
                port,
                pid,
                process,
            })
        })
        .collect();

    // Sort by port number, then remove duplicate rows (the same port can appear twice)
    entries.sort_by(|a, b| {
        a.port
            .cmp(&b.port)
            .then(a.proto.cmp(b.proto))
            .then_with(|| a.address.cmp(&b.address))
    });
    entries.dedup_by(|a, b| {
        a.proto == b.proto && a.port == b.port && a.address == b.address && a.pid == b.pid
    });

    title(&ui, "Open Ports");

    // Nothing is listening: say so and stop
    if entries.is_empty() {
        table_row(&ui, "No open ports found");
        println!();
        return Ok(());
    }

    // The address column is as wide as the longest address so the table stays aligned
    let width = entries
        .iter()
        .map(|entry| entry.address.len())
        .max()
        .unwrap_or(7)
        .max(7)
        + 2;

    // Print the header and then one row per listening port
    table_header(
        &ui,
        &format!("{:<7}{:<width$}{:<8}{:<9}{}", "PROTO", "ADDRESS", "PORT", "PID", "PROCESS"),
    );
    for entry in &entries {
        table_row(
            &ui,
            &format!(
                "{:<7}{:<width$}{:<8}{:<9}{}",
                entry.proto, entry.address, entry.port, entry.pid, entry.process
            ),
        );
    }
    println!();

    Ok(())
}