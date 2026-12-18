// `nits show`: lists active TCP connections with the remote address, state and owning process
use netstat2::{
    get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState,
};

use crate::core::error::{NitsError, Result};
use crate::core::output::Ui;

use super::{endpoint, process_label, process_names, table_header, table_row, title};

// One row of the connections table
struct Entry {
    local: String,
    remote: String,
    state: String,
    pid: String,
    process: String,
}

pub fn run() -> Result<()> {
    let ui = Ui::detect();

    // Ask the operating system for every IPv4 and IPv6 TCP socket
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    )
    .map_err(|err| NitsError::Network(err.to_string()))?;

    // Process names are looked up once and reused for every row
    let names = process_names();

    // Keep real connections only, skipping sockets that are just waiting for one
    let mut entries: Vec<Entry> = sockets
        .into_iter()
        .filter_map(|socket| {
            let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info else {
                return None;
            };
            if matches!(tcp.state, TcpState::Listen) {
                return None;
            }
            let (pid, process) = process_label(&names, &socket.associated_pids);
            Some(Entry {
                local: endpoint(tcp.local_addr, tcp.local_port),
                remote: endpoint(tcp.remote_addr, tcp.remote_port),
                state: format!("{:?}", tcp.state).to_uppercase(),
                pid,
                process,
            })
        })
        .collect();

    // Show ESTABLISHED connections first, then group the rest by remote address
    entries.sort_by(|a, b| {
        (a.state != "ESTABLISHED")
            .cmp(&(b.state != "ESTABLISHED"))
            .then_with(|| a.remote.cmp(&b.remote))
    });

    title(&ui, "Active Connections");

    // No connections: say so and stop
    if entries.is_empty() {
        table_row(&ui, "No active connections");
        println!();
        return Ok(());
    }

    // Size the local and remote columns to the longest value so the table stays aligned
    let local_width = entries
        .iter()
        .map(|entry| entry.local.len())
        .max()
        .unwrap_or(5)
        .max(5)
        + 2;
    let remote_width = entries
        .iter()
        .map(|entry| entry.remote.len())
        .max()
        .unwrap_or(6)
        .max(6)
        + 2;

    // Print the header and then one row per connection
    table_header(
        &ui,
        &format!(
            "{:<local_width$}{:<remote_width$}{:<14}{:<9}{}",
            "LOCAL", "REMOTE", "STATE", "PID", "PROCESS"
        ),
    );
    for entry in &entries {
        table_row(
            &ui,
            &format!(
                "{:<local_width$}{:<remote_width$}{:<14}{:<9}{}",
                entry.local, entry.remote, entry.state, entry.pid, entry.process
            ),
        );
    }
    println!();

    Ok(())
}