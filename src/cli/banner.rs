use crate::core::output::{Ui, GREEN, PURPLE, WHITE};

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

// Secondary text
const GRAY: (u8, u8, u8) = (0x9C, 0xA3, 0xAF);

const LABEL_WIDTH: usize = 9;
const COMMAND_WIDTH: usize = 16;

/// Blends GREEN into PURPLE, with `t` from 0.0 to 1.0
fn gradient(t: f32) -> (u8, u8, u8) {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (
        mix(GREEN.0, PURPLE.0),
        mix(GREEN.1, PURPLE.1),
        mix(GREEN.2, PURPLE.2),
    )
}

/// Green label with a value next to it, stacked on narrow screens
fn field(ui: &Ui, label: &str, value: &str, value_color: (u8, u8, u8)) {
    if LABEL_WIDTH + value.chars().count() <= ui.width {
        ui.spans([
            (format!("{label:<LABEL_WIDTH$}"), ui.fg(GREEN)),
            (value.to_string(), ui.fg(value_color)),
        ]);
    } else {
        ui.line(0, label, ui.fg(GREEN));
        ui.wrapped(2, value, ui.fg(value_color));
    }
}

/// Purple command with a gray description, stacked on narrow screens
fn command(ui: &Ui, name: &str, description: &str) {
    if COMMAND_WIDTH + description.chars().count() <= ui.width {
        ui.spans([
            (format!("{name:<COMMAND_WIDTH$}"), ui.fg(PURPLE)),
            (description.to_string(), ui.fg(GRAY)),
        ]);
    } else {
        ui.line(0, name, ui.fg(PURPLE));
        ui.wrapped(2, description, ui.fg(GRAY));
    }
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

    // Title and version, on one line when there is room
    let title = "Network Intelligence and Threat Scanner";
    let version = format!("v{VERSION}");

    if ui.width >= title.chars().count() + 2 + version.chars().count() {
        ui.spans([
            (title.to_string(), ui.bold()),
            ("  ".to_string(), ui.text()),
            (version, ui.fg(PURPLE)),
        ]);
    } else {
        ui.wrapped(0, title, ui.bold());
        ui.line(0, &version, ui.fg(PURPLE));
    }

    // Tagline, one color step per word
    ui.spans([
        ("Observe.".to_string(), ui.fg(gradient(0.0))),
        (" ".to_string(), ui.text()),
        ("Analyze.".to_string(), ui.fg(gradient(0.5))),
        (" ".to_string(), ui.text()),
        ("Detect.".to_string(), ui.fg(gradient(1.0))),
    ]);

    println!();
    ui.wrapped(
        0,
        "A Rust-based command-line toolkit for network inspection, \
         monitoring, and security testing, with a focus on identifying \
         vulnerabilities based on the OWASP Top 10.",
        ui.fg(GRAY),
    );

    println!();
    field(&ui, "Project", "github.com/kalabasaa/nits", WHITE);
    field(&ui, "Author", "github.com/kalabasaa", WHITE);
    field(&ui, "Docs", "Coming soon", GRAY);
    field(&ui, "Website", "Coming soon", GRAY);

    println!();
    command(&ui, "nits --help", "Display all available commands");
    command(&ui, "nits --version", "Display NITS version");

    println!();
    ui.spans([
        ("Created by ".to_string(), ui.fg(GRAY)),
        ("Renier".to_string(), ui.fg(WHITE)),
    ]);
    println!();
}