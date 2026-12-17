use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

use owo_colors::{OwoColorize, Style};
use terminal_size::{terminal_size, Width};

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
const MAX_TEXT_WIDTH: usize = 60;

const GREEN: (u8, u8, u8) = (0x39, 0xE7, 0x5F);
const PURPLE: (u8, u8, u8) = (0x8B, 0x5C, 0xF6);
const WHITE: (u8, u8, u8) = (0xFF, 0xFF, 0xFF);

/// Screen settings shared by the banner and help
struct Ui {
    color: bool,
    margin: usize,
    width: usize,
}

impl Ui {
    fn detect() -> Self {
        // Falls back to 80 columns when piped or unknown
        let columns = terminal_size().map_or(80, |(Width(w), _)| w as usize);
        let margin = if columns >= 40 { 3 } else { 1 };

        Ui {
            color: io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
            margin,
            width: columns.saturating_sub(margin + 1).min(MAX_TEXT_WIDTH),
        }
    }

    fn fg(&self, (r, g, b): (u8, u8, u8)) -> Style {
        if self.color {
            Style::new().truecolor(r, g, b)
        } else {
            Style::new()
        }
    }

    fn text(&self) -> Style {
        self.fg(WHITE)
    }

    fn bold(&self) -> Style {
        if self.color {
            self.text().bold()
        } else {
            self.text()
        }
    }

    fn line(&self, indent: usize, text: &str, style: Style) {
        println!("{}{}", " ".repeat(self.margin + indent), text.style(style));
    }

    /// Prints text, wrapping it to the available width
    fn wrapped(&self, indent: usize, text: &str, style: Style) {
        let width = self.width.saturating_sub(indent);
        let mut current = String::new();

        for word in text.split_whitespace() {
            let needed = current.chars().count() + 1 + word.chars().count();
            if !current.is_empty() && needed > width {
                self.line(indent, &current, style);
                current.clear();
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }

        if !current.is_empty() {
            self.line(indent, &current, style);
        }
    }

    /// Label and value side by side, or stacked on narrow screens
    fn pair(&self, label: &str, value: &str) {
        if label.chars().count() + value.chars().count() <= self.width {
            self.line(0, &format!("{label}{value}"), self.text());
        } else {
            self.line(0, label.trim_end_matches([' ', ':']), self.bold());
            self.wrapped(2, value, self.text());
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ui = Ui::detect();

    match args.as_slice() {
        [] => print_banner(&ui),
        
        _ => {
            eprintln!("nits: unknown arguments: {}", args.join(" "));
            eprintln!("Run `nits --help` to see available commands.");
            return ExitCode::from(2);
        }
    }

    ExitCode::SUCCESS
}

/// Blends GREEN into PURPLE, with `t` from 0.0 to 1.0
fn gradient(t: f32) -> (u8, u8, u8) {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (
        mix(GREEN.0, PURPLE.0),
        mix(GREEN.1, PURPLE.1),
        mix(GREEN.2, PURPLE.2),
    )
}

fn print_banner(ui: &Ui) {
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