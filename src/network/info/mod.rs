// Shared helpers and the module list for all network info commands
use std::collections::HashMap;
use std::net::IpAddr;

use sysinfo::System;

use crate::core::output::{Ui, GREEN, WHITE};

pub mod addresses;
pub mod connections;
pub mod interfaces;
pub mod ports;
pub mod system;

// Secondary text color used for separators and table headers
pub const GRAY: (u8, u8, u8) = (0x9C, 0xA3, 0xAF);

// Prints a bold screen title with a blank line above and below
pub fn title(ui: &Ui, text: &str) {
    println!();
    ui.line(0, text, ui.bold());
    println!();
}

// Prints one `Label       : value` line with the label padded to 13 characters
pub fn field(ui: &Ui, label: &str, value: &str) {
    ui.spans([
        (format!("{label:<13}"), ui.fg(GREEN)),
        (": ".to_string(), ui.fg(GRAY)),
        (value.to_string(), ui.fg(WHITE)),
    ]);
}

// Prints a table header row in the dim secondary color
pub fn table_header(ui: &Ui, text: &str) {
    ui.line(0, text, ui.fg(GRAY));
}

// Prints a normal table row in the main text color
pub fn table_row(ui: &Ui, text: &str) {
    ui.line(0, text, ui.fg(WHITE));
}

// Joins a list into "a, b, c", or "-" when the list is empty
pub fn join<T: ToString>(items: &[T]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    items
        .iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

// Formats an address and port, wrapping IPv6 in brackets like [::1]:80
pub fn endpoint(addr: IpAddr, port: u16) -> String {
    match addr {
        IpAddr::V4(addr) => format!("{addr}:{port}"),
        IpAddr::V6(addr) => format!("[{addr}]:{port}"),
    }
}

// Builds a lookup of process ID to process name, or an empty one if the system can't be read
pub fn process_names() -> HashMap<u32, String> {
    let Ok(sys) = System::new_all() else {
        return HashMap::new();
    };

    sys.processes()
        .iter()
        .map(|(pid, process)| {
            (
                pid.as_u32(),
                process.name().to_string_lossy().into_owned(),
            )
        })
        .collect()
}

// Returns the (pid, process name) for a socket, or "-" when the owner is hidden
pub fn process_label(names: &HashMap<u32, String>, pids: &[u32]) -> (String, String) {
    match pids.first() {
        Some(pid) => (
            pid.to_string(),
            names.get(pid).cloned().unwrap_or_else(|| "-".to_string()),
        ),
        None => ("-".to_string(), "-".to_string()),
    }
}