mod cli;
mod core;
mod network;
mod security;

use clap::Parser;
use cli::commands::Cli;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        None => cli::banner::print(),
        Some(command) => println!("{command:?} is not implemented yet"),
    }
}