use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

use owo_colors::{OwoColorize, Style};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const BANNER: [&str; 6] = [
    "███╗   ██╗██╗████████╗███████╗",
    "████╗  ██║██║╚══██╔══╝██╔════╝",
    "██╔██╗ ██║██║   ██║   ███████╗",
    "██║╚██╗██║██║   ██║   ╚════██║",
    "██║ ╚████║██║   ██║   ███████║",
    "╚═╝  ╚═══╝╚═╝   ╚═╝   ╚══════╝",
];

const TOP: (u8, u8, u8) = (0x39, 0xE7, 0x5F);
const BOTTOM: (u8, u8, u8) = (0x8B, 0x5C, 0xF6);

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    // Plain text when piped or when NO_COLOR is set
    let color = io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();

    match args.as_slice() {
        [] => print_banner(color),
        ["--help"] => print_help(color),
        ["--version"] => println!("nits {VERSION}"),
        _ => {
            eprintln!("nits: unknown arguments: {}", args.join(" "));
            eprintln!("Run `nits --help` to see available commands.");
            return ExitCode::from(2);
        }
    }

    ExitCode::SUCCESS
}

/// White text, or unstyled when color is off
fn text_style(color: bool) -> Style {
    if color {
        Style::new().truecolor(255, 255, 255)
    } else {
        Style::new()
    }
}

/// Blends TOP into BOTTOM, with `t` from 0.0 to 1.0
fn gradient(t: f32) -> (u8, u8, u8) {
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    (
        mix(TOP.0, BOTTOM.0),
        mix(TOP.1, BOTTOM.1),
        mix(TOP.2, BOTTOM.2),
    )
}

fn print_banner(color: bool) {
    let text = text_style(color);
    let title = if color { text.bold() } else { text };

    println!();
    for (row, line) in BANNER.iter().enumerate() {
        let (r, g, b) = gradient(row as f32 / (BANNER.len() - 1) as f32);
        let style = if color {
            Style::new().truecolor(r, g, b)
        } else {
            Style::new()
        };
        println!("   {}", line.style(style));
    }

    println!();
    println!(
        "   {}  {}",
        "Network Intelligence and Threat Scanner".style(title),
        format!("v{VERSION}").style(text)
    );
    println!();

    for line in [
        "A Rust-based command-line toolkit for network inspection,",
        "monitoring, and security testing, with a focus on identifying",
        "vulnerabilities based on the OWASP Top 10.",
    ] {
        println!("   {}", line.style(text));
    }

    println!();
    println!(
        "   {}",
        "Created by Renier (@kalabasaa) · https://github.com/kalabasaa".style(text)
    );
    println!();
}

fn print_help(color: bool) {
    let text = text_style(color);
    let heading = if color { text.bold() } else { text };

    println!();
    println!("{}", "Usage".style(heading));
    println!("  {}", "nits [COMMAND]".style(text));
    println!();
    println!("{}", "Commands".style(heading));
    println!("  {}", "--help       Display all available commands".style(text));
    println!("  {}", "--version    Display NITS version".style(text));
    println!();
}