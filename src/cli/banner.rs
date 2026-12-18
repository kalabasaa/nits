use crate::core::output::{Ui, GREEN, PURPLE};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const WORDMARK: [&str; 6] = [
    "███╗   ██╗██╗████████╗███████╗",
    "████╗  ██║██║╚══██╔══╝██╔════╝",
    "██╔██╗ ██║██║   ██║   ███████╗",
    "██║╚██╗██║██║   ██║   ╚════██║",
    "██║ ╚████║██║   ██║   ███████║",
    "╚═╝  ╚═══╝╚═╝   ╚═╝   ╚══════╝",
];

const WORDMARK_WIDTH: usize = 30;

/// Blends GREEN into PURPLE, with `t` from 0.0 to 1.0
fn gradient(t: f32) -> (u8, u8, u8) {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (
        mix(GREEN.0, PURPLE.0),
        mix(GREEN.1, PURPLE.1),
        mix(GREEN.2, PURPLE.2),
    )
}

pub fn print() {
    let ui = Ui::detect();

    println!();

    if ui.width >= WORDMARK_WIDTH {
        for (row, line) in WORDMARK.iter().enumerate() {
            let t = row as f32 / (WORDMARK.len() - 1) as f32;
            ui.line(0, line, ui.fg(gradient(t)));
        }
    } else {
        // Too narrow for the block letters
        ui.line(0, "NITS", ui.fg(GREEN));
    }

    println!();
    ui.wrapped(0, "Network Intelligence and Threat Scanner", ui.bold());
    ui.line(0, &format!("v{VERSION}"), ui.text());
    println!();
    ui.wrapped(
        0,
        "A Rust-based command-line toolkit for network inspection, \
         monitoring, and security testing, with a focus on identifying \
         vulnerabilities based on the OWASP Top 10.",
        ui.text(),
    );
    println!();
    ui.pair("Project  : ", "github.com/kalabasaa/nits");
    ui.pair("Author   : ", "github.com/kalabasaa");
    ui.pair("Docs     : ", "Coming soon");
    ui.pair("Website  : ", "Coming soon");
    println!();
    ui.pair("nits --help       ", "Display all available commands");
    ui.pair("nits --version    ", "Display NITS version");
    println!();
    ui.wrapped(0, "Created by Renier", ui.text());
    println!();
}