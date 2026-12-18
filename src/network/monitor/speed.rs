#[cfg(target_os = "windows")]
use std::collections::HashMap;
use std::io::{self, IsTerminal, Read, Write};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use netdev::prelude::InterfaceType;
use netdev::Interface;

use crate::core::error::{NitsError, Result};
use crate::core::output::{Ui, GREEN, WHITE};

const SERVER: &str = "Cloudflare";
const PING_URL: &str = "https://speed.cloudflare.com/__down?bytes=0";
const DOWNLOAD_URL: &str = "https://speed.cloudflare.com/__down?bytes=1000000";
const UPLOAD_URL: &str = "https://speed.cloudflare.com/__up";

const STREAMS: usize = 4; // parallel connections per phase
const PHASE: Duration = Duration::from_secs(8); // length of download and upload
const PING_COUNT: usize = 5;
const UPLOAD_CHUNK: usize = 262_144;

const TICK: Duration = Duration::from_millis(100);
const BAR_WIDTH: usize = 24;

// Secondary text
const GRAY: (u8, u8, u8) = (0x9C, 0xA3, 0xAF);

// ------------------------------------------------------------------ adapter

#[derive(Clone, Copy)]
enum Kind {
    WiFi,
    Ethernet,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::WiFi => "Wi-Fi",
            Kind::Ethernet => "Ethernet",
        }
    }
}

fn kind_of(iface: &Interface) -> Option<Kind> {
    match iface.if_type {
        InterfaceType::Wireless80211 => Some(Kind::WiFi),
        InterfaceType::Ethernet
        | InterfaceType::GigabitEthernet
        | InterfaceType::FastEthernetT
        | InterfaceType::FastEthernetFx
        | InterfaceType::Ethernet3Megabit => Some(Kind::Ethernet),
        _ => None,
    }
}

/// Describes the interface the test goes through (the default route)
fn interface_info() -> Vec<(&'static str, String)> {
    let Ok(iface) = netdev::get_default_interface() else {
        return vec![("Interface", "unknown".to_string())];
    };

    match kind_of(&iface) {
        Some(Kind::WiFi) => {
            let (ssid, band) = wifi_details(&iface);
            vec![
                ("Interface", Kind::WiFi.label().to_string()),
                ("Network", ssid.unwrap_or_else(|| "unknown".to_string())),
                ("Band", band.unwrap_or_else(|| "unknown".to_string())),
            ]
        }
        Some(Kind::Ethernet) => {
            let address = iface
                .ipv4
                .first()
                .map_or_else(|| "-".to_string(), |net| net.to_string());
            vec![
                ("Interface", Kind::Ethernet.label().to_string()),
                ("Network", format!("Wired ({address})")),
            ]
        }
        None => vec![(
            "Interface",
            iface
                .friendly_name
                .clone()
                .unwrap_or_else(|| iface.name.clone()),
        )],
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(target_os = "linux")]
fn band_from_mhz(mhz: f64) -> String {
    match mhz as u32 {
        2400..=2500 => "2.4 GHz",
        5150..=5925 => "5 GHz",
        5926..=7125 => "6 GHz",
        _ => "unknown",
    }
    .to_string()
}

/// Network name and band of a Wi-Fi adapter (uses `iw`, then `nmcli`)
#[cfg(target_os = "linux")]
fn wifi_details(iface: &Interface) -> (Option<String>, Option<String>) {
    let mut ssid: Option<String> = None;
    let mut freq: Option<f64> = None;

    if let Some(out) = command_output("iw", &["dev", iface.name.as_str(), "link"]) {
        for line in out.lines() {
            let line = line.trim();
            if let Some(value) = line.strip_prefix("SSID:") {
                ssid = Some(value.trim().to_string());
            } else if let Some(value) = line.strip_prefix("freq:") {
                freq = value
                    .split_whitespace()
                    .next()
                    .and_then(|f| f.parse::<f64>().ok());
            }
        }
    }

    // Fallback: NetworkManager
    if ssid.is_none() {
        if let Some(out) = command_output(
            "nmcli",
            &["-t", "-f", "IN-USE,SSID,FREQ", "device", "wifi"],
        ) {
            for line in out.lines() {
                let Some(rest) = line.strip_prefix("*:") else {
                    continue;
                };
                if let Some((name, mhz)) = rest.rsplit_once(':') {
                    ssid = Some(name.replace("\\:", ":"));
                    freq = mhz
                        .split_whitespace()
                        .next()
                        .and_then(|f| f.parse::<f64>().ok());
                }
                break;
            }
        }
    }

    (ssid.filter(|s| !s.is_empty()), freq.map(band_from_mhz))
}

/// Network name and band of a Wi-Fi adapter (uses `netsh`)
#[cfg(target_os = "windows")]
fn wifi_details(iface: &Interface) -> (Option<String>, Option<String>) {
    let Some(out) = command_output("netsh", &["wlan", "show", "interfaces"]) else {
        return (None, None);
    };

    // One block of key/value lines per wireless adapter
    let mut sections: Vec<HashMap<String, String>> = Vec::new();
    for line in out.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());

        if key == "Name" {
            sections.push(HashMap::new());
        }
        if let Some(section) = sections.last_mut() {
            section.insert(key.to_string(), value.to_string());
        }
    }

    let wanted = iface.friendly_name.as_deref();
    let Some(section) = sections
        .iter()
        .find(|s| s.get("Name").map(String::as_str) == wanted)
        .or_else(|| sections.first())
    else {
        return (None, None);
    };

    let ssid = section.get("SSID").cloned().filter(|s| !s.is_empty());

    // Newer Windows reports the band, older versions only the channel
    let band = section.get("Band").cloned().or_else(|| {
        let channel: u32 = section.get("Channel")?.parse().ok()?;
        Some(if channel <= 14 { "2.4 GHz" } else { "5 GHz" }.to_string())
    });

    (ssid, band)
}

/// Other systems: network name and band are not available
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn wifi_details(_iface: &Interface) -> (Option<String>, Option<String>) {
    (None, None)
}

// ------------------------------------------------------------------ network

fn agent() -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(concat!("nits/", env!("CARGO_PKG_VERSION")))
        .build();
    ureq::Agent::new_with_config(config)
}

/// Average round trip and jitter in milliseconds
fn measure_ping(agent: &ureq::Agent) -> Result<(f64, f64)> {
    let mut times: Vec<f64> = Vec::new();

    for round in 0..=PING_COUNT {
        let started = Instant::now();

        let response = agent.get(PING_URL).call().map_err(|err| {
            NitsError::Request(format!("could not reach {SERVER}: {err}"))
        })?;
        io::copy(&mut response.into_body().into_reader(), &mut io::sink()).map_err(|err| {
            NitsError::Request(format!("failed reading ping response from {SERVER}: {err}"))
        })?;

        // The first round includes the TLS handshake, so it is not counted
        if round > 0 {
            times.push(started.elapsed().as_secs_f64() * 1000.0);
        }
    }

    let average = times.iter().sum::<f64>() / times.len() as f64;
    let jitter = times
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .sum::<f64>()
        / (times.len() - 1).max(1) as f64;

    Ok((average, jitter))
}

/// State shared between the worker threads and the screen
#[derive(Default)]
struct Shared {
    bytes: AtomicU64,
    stop: AtomicBool,
    failed: AtomicUsize,
    error: Mutex<Option<String>>,
}

impl Shared {
    fn fail(&self, message: String) {
        if self.stop.load(Ordering::Relaxed) {
            return;
        }
        self.failed.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut slot) = self.error.lock() {
            slot.get_or_insert(message);
        }
    }
}

fn download_worker(agent: &ureq::Agent, shared: &Shared) {
    let mut buffer = vec![0u8; 64 * 1024];

    while !shared.stop.load(Ordering::Relaxed) {
        let response = match agent.get(DOWNLOAD_URL).call() {
            Ok(response) => response,
            Err(err) => return shared.fail(err.to_string()),
        };
        let mut reader = response.into_body().into_reader();

        while !shared.stop.load(Ordering::Relaxed) {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    shared.bytes.fetch_add(n as u64, Ordering::Relaxed);
                }
                Err(err) => return shared.fail(err.to_string()),
            }
        }
    }
}

fn upload_worker(agent: &ureq::Agent, shared: &Shared) {
    let data = vec![0u8; UPLOAD_CHUNK];

    while !shared.stop.load(Ordering::Relaxed) {
        match agent.post(UPLOAD_URL).send(&data) {
            Ok(response) => {
                // Count the payload only after the server accepts the request.
                shared.bytes.fetch_add(data.len() as u64, Ordering::Relaxed);
                // Consume the small response so the connection can be reused.
                let mut reader = response.into_body().into_reader();
                if let Err(err) = io::copy(&mut reader, &mut io::sink()) {
                    return shared.fail(err.to_string());
                }
            }
            Err(err) => return shared.fail(err.to_string()),
        }
    }
}

// ------------------------------------------------------------------- screen

#[derive(Clone, Copy)]
enum Speed {
    Waiting,
    Live(f64),
    Done(f64),
}

impl Speed {
    fn text(self) -> String {
        match self {
            Speed::Waiting => "waiting...".to_string(),
            Speed::Live(bps) | Speed::Done(bps) => format!("{:.2} Mbps", bps / 1_000_000.0),
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Download,
    Upload,
}

impl Phase {
    /// Where this phase starts on the progress bar (0.0 to 1.0)
    fn start(self) -> f64 {
        match self {
            Phase::Download => 0.10,
            Phase::Upload => 0.55,
        }
    }

    fn set(self, test: &mut Test, speed: Speed) {
        match self {
            Phase::Download => test.download = speed,
            Phase::Upload => test.upload = speed,
        }
    }
}

struct Test {
    info: Vec<(&'static str, String)>,
    status: &'static str,
    progress: f64,
    ping: Option<(f64, f64)>,
    download: Speed,
    upload: Speed,
}

/// `Label       : value`, padded so a shorter value fully covers the old one
fn field(ui: &Ui, label: &str, value: &str) {
    ui.spans([
        (format!("{label:<13}"), ui.fg(GREEN)),
        (": ".to_string(), ui.fg(GRAY)),
        (format!("{value:<28}"), ui.fg(WHITE)),
    ]);
}

/// Draws the whole screen and returns how many lines it printed
fn draw(ui: &Ui, test: &Test) -> usize {
    let progress = test.progress.clamp(0.0, 1.0);
    let filled = ((progress * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
    let percent = (progress * 100.0).round() as u32;

    ui.line(0, "Network Speed", ui.bold());
    ui.spans([
        ("━".repeat(filled), ui.fg(GREEN)),
        ("─".repeat(BAR_WIDTH - filled), ui.fg(GRAY)),
        (
            format!("  {percent:>3}%  {:<18}", test.status),
            ui.fg(GRAY),
        ),
    ]);
    println!();

    let (ping, jitter) = match test.ping {
        Some((ping, jitter)) => (format!("{ping:.0} ms"), format!("{jitter:.0} ms")),
        None => ("waiting...".to_string(), "waiting...".to_string()),
    };

    let mut fields = test.info.clone();
    fields.push(("Ping", ping));
    fields.push(("Jitter", jitter));
    fields.push(("Download", test.download.text()));
    fields.push(("Upload", test.upload.text()));

    for (label, value) in &fields {
        field(ui, label, value);
    }
    println!();

    3 + fields.len() + 1
}

/// Redraws the screen in place on a terminal
struct Screen {
    ui: Ui,
    live: bool,
    drawn: usize,
}

impl Screen {
    fn render(&mut self, test: &Test, force: bool) {
        // Piped output only gets the final result
        if !self.live && !force {
            return;
        }
        if self.live && self.drawn > 0 {
            print!("\x1b[{}A", self.drawn);
        }
        self.drawn = draw(&self.ui, test);
        io::stdout().flush().ok();
    }
}

/// Runs one test phase and returns the average speed in bits per second
fn run_phase(
    agent: &ureq::Agent,
    worker: fn(&ureq::Agent, &Shared),
    screen: &mut Screen,
    test: &mut Test,
    phase: Phase,
) -> Result<f64> {
    let shared = Shared::default();
    let started = Instant::now();
    let mut samples = vec![(started, 0u64)];

    let (bytes, elapsed) = thread::scope(|scope| {
        for _ in 0..STREAMS {
            scope.spawn(|| worker(agent, &shared));
        }

        loop {
            thread::sleep(TICK);
            let now = Instant::now();
            let elapsed = now.duration_since(started);
            let bytes = shared.bytes.load(Ordering::Relaxed);

            // Live speed over the last second
            samples.push((now, bytes));
            samples.retain(|(time, _)| now.duration_since(*time) <= Duration::from_secs(1));
            let (first_time, first_bytes) = samples[0];
            let window = now.duration_since(first_time).as_secs_f64();
            let live_bps = if window > 0.0 {
                bytes.saturating_sub(first_bytes) as f64 * 8.0 / window
            } else {
                0.0
            };

            let fraction = (elapsed.as_secs_f64() / PHASE.as_secs_f64()).min(1.0);
            test.progress = phase.start() + fraction * 0.45;
            phase.set(test, Speed::Live(live_bps));
            screen.render(test, false);

            let all_failed = shared.failed.load(Ordering::Relaxed) >= STREAMS;
            if elapsed >= PHASE || all_failed {
                shared.stop.store(true, Ordering::Relaxed);
                return (bytes, elapsed);
            }
        }
    });

    if bytes == 0 {
        let message = shared
            .error
            .lock()
            .ok()
            .and_then(|slot| slot.clone())
            .unwrap_or_else(|| "no data received".to_string());
        return Err(NitsError::Request(message));
    }

    Ok(bytes as f64 * 8.0 / elapsed.as_secs_f64())
}

/// `nits speed`: ping, download and upload speed test
pub fn run() -> Result<()> {
    let ui = Ui::detect();
    let live = io::stdout().is_terminal();
    let agent = agent();

    let mut info = interface_info();
    info.push(("Server", SERVER.to_string()));

    let mut test = Test {
        info,
        status: "Measuring ping",
        progress: 0.0,
        ping: None,
        download: Speed::Waiting,
        upload: Speed::Waiting,
    };
    let mut screen = Screen {
        ui,
        live,
        drawn: 0,
    };

    println!();
    screen.render(&test, false);

    test.ping = Some(measure_ping(&agent)?);

    test.status = "Testing download";
    let download = run_phase(&agent, download_worker, &mut screen, &mut test, Phase::Download)?;
    test.download = Speed::Done(download);

    test.status = "Testing upload";
    let upload = run_phase(&agent, upload_worker, &mut screen, &mut test, Phase::Upload)?;
    test.upload = Speed::Done(upload);

    test.status = "Done";
    test.progress = 1.0;
    screen.render(&test, true);

    Ok(())
}