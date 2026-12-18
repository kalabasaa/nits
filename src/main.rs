mod cli;
mod core;
mod network;
mod security;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::commands::{Cli, Command, ReportCommand, ScanCommand};

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("nits: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<()> {
    // No command: show the banner
    let Some(command) = cli.command else {
        cli::banner::print();
        return Ok(());
    };

    match command {
        // Network information
        Command::Info => network::info::system::run()?,
        /// List network interfaces
        Command::Interfaces => network::info::interfaces::run()?,
        /// Display IP addresses
        Command::Ip => network::info::addresses::run()?,
        /// Inspect open ports
        Command::Ports => network::info::ports::run()?,
        /// Show active connections
        Command::Show => network::info::connections::run()?,

        // Network monitoring
        Command::Monitor => {}         // TODO
        Command::Speed => network::monitor::speed::run()?,     
        Command::Traffic => {}         // TODO
        Command::Trace { host: _ } => {} // TODO

        // Security testing
        Command::Scan(args) => match (args.url, args.category) {
            (Some(_url), _) => {} // TODO: run all tests
            (None, Some(category)) => match category {
                ScanCommand::List => {}   // TODO
                ScanCommand::A1(_t) => {} // TODO: Broken Access Control
                ScanCommand::A2(_t) => {} // TODO: Security Misconfiguration
                ScanCommand::A3(_t) => {} // TODO: Software Supply Chain Failures
                ScanCommand::A4(_t) => {} // TODO: Cryptographic Failures
                ScanCommand::A5(_t) => {} // TODO: Injection
                ScanCommand::A6(_t) => {} // TODO: Insecure Design
                ScanCommand::A7(_t) => {} // TODO: Authentication Failures
                ScanCommand::A8(_t) => {} // TODO: Software or Data Integrity Failures
                ScanCommand::A9(_t) => {} // TODO: Security Logging and Alerting Failures
                ScanCommand::A10(_t) => {} // TODO: Mishandling of Exceptional Conditions
            },
            (None, None) => {}
        },

        // Reports
        Command::Report(args) => match args.action {
            None => {}                                         // TODO: list scans
            Some(ReportCommand::Show { scan_id: _ }) => {}     // TODO
            Some(ReportCommand::Export { format: _ }) => {}    // TODO
        },
    }

    Ok(())
}