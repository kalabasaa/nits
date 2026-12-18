<div align="center">

# NITS

**Network Intelligence and Threat Scanner**

![Rust](https://img.shields.io/badge/Rust-2024-39E75F?logo=rust&logoColor=white)
![Version](https://img.shields.io/badge/version-0.1.0-8B5CF6)
![Status](https://img.shields.io/badge/status-in%20development-8B5CF6)

</div>

> **Status:** Early development. `nits interfaces` is available. The other commands described below are planned and not yet implemented.

## About

NITS is a Rust-based command-line toolkit for network inspection, monitoring, and security testing, with a focus on identifying web application vulnerabilities based on the OWASP Top 10:2025.

It aims to provide developers with practical tools to examine network activity, investigate potential vulnerabilities, and assess web application security through its own testing engine. The goal is to make network diagnostics and security testing accessible through a single CLI tool.

## Tech Stack

- Rust (Edition 2024)

| Dependency | Version | Purpose |
| --- | --- | --- |
| `clap` | 4.6.10 | Command-line argument parsing with derive support |
| `anyhow` | 1.0.105 | Simplified error handling |
| `netdev` | 0.48.1 | Network interface and device information |
| `comfy-table` | 8.0.1 | Terminal table formatting |
| `owo-colors` | 4.4.2 | Colored terminal output |
| `indicatif` | 0.18.6 | Progress bars and indicators |

## Planned Commands

These commands describe the intended CLI interface. Only `nits interfaces` is functional so far.

### General

| Command | Description |
| --- | --- |
| `nits --help` | Display available commands |
| `nits --version` | Display NITS version |

### Network Information

| Command | Description |
| --- | --- |
| `nits info` | Display system and network information |
| `nits interfaces` | List network interfaces |
| `nits ip` | Display IP addresses |
| `nits ports` | Inspect open ports |
| `nits show` | Show active connections |

### Network Monitoring

| Command | Description |
| --- | --- |
| `nits monitor` | Monitor network activity |
| `nits speed` | Check bandwidth usage |
| `nits traffic` | Inspect network traffic |
| `nits trace <host>` | Trace network route |

### Security Testing

| Command | Description |
| --- | --- |
| `nits scan <url>` | Run all available security tests |
| `nits scan list` | List OWASP scan categories |
| `nits scan a1 <url>` | Broken Access Control |
| `nits scan a2 <url>` | Security Misconfiguration |
| `nits scan a3 <url>` | Software Supply Chain Failures |
| `nits scan a4 <url>` | Cryptographic Failures |
| `nits scan a5 <url>` | Injection |
| `nits scan a6 <url>` | Insecure Design |
| `nits scan a7 <url>` | Authentication Failures |
| `nits scan a8 <url>` | Software or Data Integrity Failures |
| `nits scan a9 <url>` | Security Logging and Alerting Failures |
| `nits scan a10 <url>` | Mishandling of Exceptional Conditions |

Only scan systems you own or have explicit permission to test.

### Scan Reports

| Command | Description |
| --- | --- |
| `nits report` | View previous scan results |
| `nits report show <scan-id>` | View a specific scan |
| `nits report export <format>` | Export scan results |

### Examples

The following show planned usage:

```bash
nits show
nits ports
nits scan http://localhost:3000
nits scan a5 http://localhost:3000
nits report show <scan-id>
```

## Project Structure

Project layout:

```text
nits/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── rules/
│   └── owasp/
│       └── .gitkeep
└── src/
    ├── main.rs
    ├── cli/
    │   ├── mod.rs
    │   ├── banner.rs
    │   └── commands.rs
    ├── core/
    │   ├── mod.rs
    │   ├── error.rs
    │   └── output.rs
    ├── network/
    │   ├── mod.rs
    │   ├── info/
    │   │   ├── mod.rs
    │   │   ├── system.rs
    │   │   ├── interfaces.rs
    │   │   ├── addresses.rs
    │   │   ├── ports.rs
    │   │   └── connections.rs
    │   └── monitor/
    │       ├── mod.rs
    │       ├── monitor.rs
    │       ├── speed.rs
    │       ├── traffic.rs
    │       └── trace.rs
    └── security/
        ├── mod.rs
        ├── engine.rs
        ├── rules.rs
        ├── request.rs
        ├── analyzer.rs
        └── report.rs
```

---

## Developer

**Renier** ([@kalabasaa](https://github.com/kalabasaa))

Creator and developer of NITS, focused on building tools for network intelligence, inspection, and security testing.