// `nits info`: shows host, OS, CPU and memory details plus the active network addresses
use sysinfo::System;

use crate::core::error::{NitsError, Result};
use crate::core::output::Ui;

use super::{field, title};

// Converts bytes to a readable GiB value like "7.52 GiB"
fn gib(bytes: u64) -> String {
    format!("{:.2} GiB", bytes as f64 / 1_073_741_824.0)
}

// Converts seconds to "3d 4h 12m", dropping the days part when it is zero
fn uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else {
        format!("{hours}h {minutes}m")
    }
}

pub fn run() -> Result<()> {
    let ui = Ui::detect();

    // Read a snapshot of the machine's CPU, memory and process data, failing with a clear error
    let sys = System::new_all().map_err(|err| NitsError::Network(format!("{err:?}")))?;

    // Fallback text for details the operating system does not report
    let unknown = || "unknown".to_string();

    // The CPU model name comes from the first core
    let cpu = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .unwrap_or_else(unknown);

    // System section: host, OS, kernel, architecture, uptime, CPU and memory
    title(&ui, "System Information");

    field(&ui, "Host", &System::host_name().unwrap_or_else(|_| unknown()));
    field(
        &ui,
        "OS",
        &System::long_os_version()
            .or_else(|_| System::name())
            .unwrap_or_else(|_| unknown()),
    );
    field(
        &ui,
        "Kernel",
        &System::kernel_version().unwrap_or_else(|_| unknown()),
    );
    field(&ui, "Architecture", std::env::consts::ARCH);
    field(&ui, "Uptime", &uptime(System::uptime().unwrap_or(0)));
    field(&ui, "CPU", &cpu);
    field(&ui, "Cores", &sys.cpus().len().to_string());
    field(
        &ui,
        "Memory",
        &format!("{} / {}", gib(sys.used_memory()), gib(sys.total_memory())),
    );

    // Network section: one line per active non-loopback interface with its IPv4 address
    println!();
    title(&ui, "Network");

    let mut active = 0;
    for iface in netdev::get_interfaces() {
        if !iface.is_up() || iface.is_loopback() {
            continue;
        }
        let Some(addr) = iface.ipv4.first() else {
            continue;
        };
        active += 1;
        field(&ui, &iface.name, &addr.to_string());
    }

    // Tell the user when nothing is connected instead of printing an empty section
    if active == 0 {
        field(&ui, "Status", "no active interface");
    }
    println!();

    Ok(())
}