use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::cli::{Cli, Commands};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub sdr: SdrConfig,
    pub rf: RfConfig,
    pub stream: StreamConfig,
    pub capture: CaptureConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub fn load_with_defaults(path: Option<&Path>) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        let raw = fs::read_to_string(path)
            .with_context(|| format!("read config file {}", path.display()))?;
        serde_json::from_str(&raw).with_context(|| format!("parse config file {}", path.display()))
    }

    pub fn apply_cli(&mut self, cli: &Cli) -> Result<()> {
        if let Some(level) = &cli.log_level {
            self.logging.level = level.clone();
        }
        if let Some(destination) = cli.log_destination {
            self.logging.destination = destination;
        }
        if let Some(file) = &cli.log_file {
            self.logging.file_path = Some(file.clone());
        }

        match &cli.command {
            Commands::Diagnose { connection, .. } => self.apply_connection(connection),
            Commands::List { driver, .. } => {
                if let Some(driver) = driver {
                    self.sdr.driver = driver.clone();
                }
            }
            Commands::Probe { radio, .. } => self.apply_radio(radio),
            Commands::Capture {
                radio,
                rf,
                duration_seconds,
                output_dir,
                basename,
            } => {
                self.apply_radio(radio);
                self.apply_rf(rf);
                if let Some(seconds) = duration_seconds {
                    self.capture.duration_seconds = Some(*seconds);
                }
                if let Some(output_dir) = output_dir {
                    self.capture.output_dir = output_dir.clone();
                }
                if let Some(basename) = basename {
                    self.capture.basename = Some(basename.clone());
                }
            }
            Commands::ConfigCheck { .. } | Commands::Stop => {}
        }
        Ok(())
    }

    fn apply_connection(&mut self, overrides: &crate::cli::ConnectionOverrides) {
        if let Some(host) = &overrides.host {
            self.server.host = host.clone();
        }
        if let Some(port) = overrides.port {
            self.server.port = port;
        }
        if let Some(remote) = &overrides.remote {
            self.server.remote = Some(remote.clone());
        }
    }

    fn apply_radio(&mut self, overrides: &crate::cli::RadioOverrides) {
        if let Some(driver) = &overrides.driver {
            self.sdr.driver = driver.clone();
        }
        if let Some(serial) = &overrides.serial {
            self.sdr.serial = Some(serial.clone());
        }
        if let Some(channel) = overrides.channel {
            self.sdr.channel = channel;
        }
    }

    fn apply_rf(&mut self, overrides: &crate::cli::RfOverrides) {
        if let Some(frequency_hz) = overrides.frequency_hz {
            self.rf.frequency_hz = frequency_hz;
        }
        if let Some(sample_rate_hz) = overrides.sample_rate_hz {
            self.rf.sample_rate_hz = sample_rate_hz;
        }
        if let Some(bandwidth_hz) = overrides.bandwidth_hz {
            self.rf.bandwidth_hz = Some(bandwidth_hz);
        }
        if let Some(antenna) = &overrides.antenna {
            self.rf.antenna = Some(antenna.clone());
        }
        if let Some(automatic_gain) = overrides.automatic_gain {
            self.rf.automatic_gain = Some(automatic_gain);
        }
        if let Some(gain_db) = overrides.gain_db {
            self.rf.gain_db = Some(gain_db);
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.server.remote_address().trim().is_empty() {
            bail!("server remote address cannot be empty");
        }
        if self.sdr.driver.trim().is_empty() {
            bail!("sdr.driver cannot be empty");
        }
        if self.rf.frequency_hz <= 0.0 {
            bail!("rf.frequency_hz must be positive");
        }
        if self.rf.sample_rate_hz <= 0.0 {
            bail!("rf.sample_rate_hz must be positive");
        }
        if self.capture.sample_format != "cf32_le" {
            bail!("only capture.sample_format=cf32_le is implemented");
        }
        if self.logging.destination == LogDestination::File && self.logging.file_path.is_none() {
            bail!("logging.file_path is required when logging.destination=file");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub remote: Option<String>,
}

impl ServerConfig {
    pub fn remote_address(&self) -> String {
        self.remote
            .clone()
            .unwrap_or_else(|| format!("{}:{}", self.host, self.port))
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 55132,
            remote: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SdrConfig {
    pub driver: String,
    pub serial: Option<String>,
    pub channel: usize,
}

impl Default for SdrConfig {
    fn default() -> Self {
        Self {
            driver: "rtlsdr".to_owned(),
            serial: None,
            channel: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RfConfig {
    pub frequency_hz: f64,
    pub sample_rate_hz: f64,
    pub bandwidth_hz: Option<f64>,
    pub antenna: Option<String>,
    pub automatic_gain: Option<bool>,
    pub gain_db: Option<f64>,
    pub gains: BTreeMap<String, f64>,
}

impl Default for RfConfig {
    fn default() -> Self {
        Self {
            frequency_hz: 100_000_000.0,
            sample_rate_hz: 2_048_000.0,
            bandwidth_hz: None,
            antenna: None,
            automatic_gain: Some(true),
            gain_db: None,
            gains: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StreamConfig {
    pub transport: String,
    pub wire_format: String,
    pub window_bytes: Option<u32>,
}

impl Default for StreamConfig {
    fn default() -> Self {
        Self {
            transport: "udp".to_owned(),
            wire_format: "CS16".to_owned(),
            window_bytes: Some(33_554_432),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CaptureConfig {
    pub duration_seconds: Option<u64>,
    pub output_dir: PathBuf,
    pub basename: Option<String>,
    pub sample_format: String,
    pub strict_interrupt: bool,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            duration_seconds: Some(5),
            output_dir: PathBuf::from("captures"),
            basename: None,
            sample_format: "cf32_le".to_owned(),
            strict_interrupt: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    pub level: String,
    pub destination: LogDestination,
    pub file_path: Option<PathBuf>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_owned(),
            destination: LogDestination::Stderr,
            file_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum LogDestination {
    Stdout,
    Stderr,
    File,
}
