use std::env;
use std::io::{self, IsTerminal};

use owo_colors::{OwoColorize, Style};
use terminal_size::{terminal_size, Width};

const MAX_TEXT_WIDTH: usize = 60;

pub const GREEN: (u8, u8, u8) = (0x39, 0xE7, 0x5F);
pub const PURPLE: (u8, u8, u8) = (0x8B, 0x5C, 0xF6);
pub const WHITE: (u8, u8, u8) = (0xFF, 0xFF, 0xFF);

/// Screen settings shared by all terminal output
pub struct Ui {
    color: bool,
    margin: usize,
    pub width: usize,
}

impl Ui {
    pub fn detect() -> Self {
        // Falls back to 80 columns when piped or unknown
        let columns = terminal_size().map_or(80, |(Width(w), _)| w as usize);
        let margin = if columns >= 40 { 3 } else { 1 };

        Ui {
            color: io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
            margin,
            width: columns.saturating_sub(margin + 1).min(MAX_TEXT_WIDTH),
        }
    }

    pub fn fg(&self, (r, g, b): (u8, u8, u8)) -> Style {
        if self.color {
            Style::new().truecolor(r, g, b)
        } else {
            Style::new()
        }
    }

    pub fn text(&self) -> Style {
        self.fg(WHITE)
    }

    pub fn bold(&self) -> Style {
        if self.color {
            self.text().bold()
        } else {
            self.text()
        }
    }

    pub fn line(&self, indent: usize, text: &str, style: Style) {
        println!("{}{}", " ".repeat(self.margin + indent), text.style(style));
    }

    /// Prints text, wrapping it to the available width
    pub fn wrapped(&self, indent: usize, text: &str, style: Style) {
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
    pub fn pair(&self, label: &str, value: &str) {
        if label.chars().count() + value.chars().count() <= self.width {
            self.line(0, &format!("{label}{value}"), self.text());
        } else {
            self.line(0, label.trim_end_matches([' ', ':']), self.bold());
            self.wrapped(2, value, self.text());
        }
    }
}