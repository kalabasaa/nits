use clap::builder::styling::{Color, RgbColor, Style, Styles};
use clap::{Args, Parser, Subcommand};

const GREEN: Color = Color::Rgb(RgbColor(0x39, 0xE7, 0x5F));
const PURPLE: Color = Color::Rgb(RgbColor(0x8B, 0x5C, 0xF6));

// Headings in green, commands and options in purple
const STYLES: Styles = Styles::styled()
    .header(Style::new().bold().fg_color(Some(GREEN)))
    .usage(Style::new().bold().fg_color(Some(GREEN)))
    .literal(Style::new().fg_color(Some(PURPLE)))
    .placeholder(Style::new());

const HELP_TEMPLATE: &str = concat!(
    "\n",
    "   \x1b[38;2;57;231;95m███╗   ██╗██╗████████╗███████╗\x1b[0m\n",
    "   \x1b[38;2;73;203;125m████╗  ██║██║╚══██╔══╝██╔════╝\x1b[0m\n",
    "   \x1b[38;2;90;175;155m██╔██╗ ██║██║   ██║   ███████╗\x1b[0m\n",
    "   \x1b[38;2;106;148;186m██║╚██╗██║██║   ██║   ╚════██║\x1b[0m\n",
    "   \x1b[38;2;123;120;216m██║ ╚████║██║   ██║   ███████║\x1b[0m\n",
    "   \x1b[38;2;139;92;246m╚═╝  ╚═══╝╚═╝   ╚═╝   ╚══════╝\x1b[0m\n",
    "\n",
    "{about}\n",
    "\n",
    "{usage-heading} {usage}\n",
    "\n",
    "{after-help}\n",
    "\x1b[1;38;2;57;231;95mOptions\x1b[0m\n",
    "{options}"
);

const COMMANDS: &str = "\
\x1b[1;38;2;57;231;95mNetwork Information\x1b[0m
  info                  Display system and network information
  interfaces            List network interfaces
  ip                    Display IP addresses
  ports                 Inspect open ports
  show                  Show active connections

\x1b[1;38;2;57;231;95mNetwork Monitoring\x1b[0m
  monitor               Monitor network activity
  speed                 Check bandwidth usage
  traffic               Inspect network traffic
  trace <host>          Trace network route

\x1b[1;38;2;57;231;95mSecurity Testing\x1b[0m
  scan <url>            Run all available security tests
  scan list             List OWASP scan categories
  scan a1 <url>         Broken Access Control
  scan a2 <url>         Security Misconfiguration
  scan a3 <url>         Software Supply Chain Failures
  scan a4 <url>         Cryptographic Failures
  scan a5 <url>         Injection
  scan a6 <url>         Insecure Design
  scan a7 <url>         Authentication Failures
  scan a8 <url>         Software or Data Integrity Failures
  scan a9 <url>         Security Logging and Alerting Failures
  scan a10 <url>        Mishandling of Exceptional Conditions

\x1b[1;38;2;57;231;95mScan Reports\x1b[0m
  report                View previous scan results
  report show <id>      View a specific scan
  report export <fmt>   Export scan results
";

/// Network Intelligence and Threat Scanner
#[derive(Debug, Parser)]
#[command(
    name = "nits",
    version,
    about,
    disable_help_subcommand = true,
    styles = STYLES,
    help_template = HELP_TEMPLATE,
    after_help = COMMANDS
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    // Network information
    /// Display system and network information
    Info,
    /// List network interfaces
    Interfaces,
    /// Display IP addresses
    Ip,
    /// Inspect open ports
    Ports,
    /// Show active connections
    Show,

    // Network monitoring
    /// Monitor network activity
    Monitor,
    /// Check bandwidth usage
    Speed,
    /// Inspect network traffic
    Traffic,
    /// Trace network route
    Trace {
        /// Host to trace
        host: String,
    },

    // Security testing
    /// Run security tests against a URL
    Scan(ScanArgs),

    // Reports
    /// View and export scan results
    Report(ReportArgs),
}

/// `nits scan <url>`, `nits scan list` or `nits scan a1 <url>`
#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true, arg_required_else_help = true)]
pub struct ScanArgs {
    /// Target URL, runs all available security tests
    pub url: Option<String>,

    #[command(subcommand)]
    pub category: Option<ScanCommand>,
}

/// Target for a single OWASP category scan
#[derive(Debug, Args)]
pub struct Target {
    /// Target URL
    pub url: String,
}

#[derive(Debug, Subcommand)]
pub enum ScanCommand {
    /// List OWASP scan categories
    List,

    /// Broken Access Control
    #[command(name = "a1")]
    A1(Target),

    /// Security Misconfiguration
    #[command(name = "a2")]
    A2(Target),

    /// Software Supply Chain Failures
    #[command(name = "a3")]
    A3(Target),

    /// Cryptographic Failures
    #[command(name = "a4")]
    A4(Target),

    /// Injection
    #[command(name = "a5")]
    A5(Target),

    /// Insecure Design
    #[command(name = "a6")]
    A6(Target),

    /// Authentication Failures
    #[command(name = "a7")]
    A7(Target),

    /// Software or Data Integrity Failures
    #[command(name = "a8")]
    A8(Target),

    /// Security Logging and Alerting Failures
    #[command(name = "a9")]
    A9(Target),

    /// Mishandling of Exceptional Conditions
    #[command(name = "a10")]
    A10(Target),
}

/// `nits report`, `nits report show <scan-id>` or `nits report export <format>`
#[derive(Debug, Args)]
pub struct ReportArgs {
    #[command(subcommand)]
    pub action: Option<ReportCommand>,
}

#[derive(Debug, Subcommand)]
pub enum ReportCommand {
    /// View a specific scan
    Show {
        /// Scan ID
        scan_id: String,
    },
    /// Export scan results
    Export {
        /// Export format
        format: String,
    },
}