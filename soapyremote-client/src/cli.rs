use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand};

use crate::backend::BackendKind;
use crate::config::LogDestination;

#[derive(Debug, Parser)]
#[command(author, version, about)]
pub struct Cli {
    #[arg(short, long, env = "SOAPYREMOTE_CLIENT_CONFIG")]
    pub config: Option<PathBuf>,
    #[arg(long, global = true)]
    pub json: bool,
    #[arg(long, value_enum, default_value = "simulated", global = true)]
    pub backend: BackendKind,
    #[arg(long, global = true)]
    pub log_level: Option<String>,
    #[arg(long, value_enum, global = true)]
    pub log_destination: Option<LogDestination>,
    #[arg(long, global = true)]
    pub log_file: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Commands,
}

impl Cli {
    pub fn config_path(&self) -> Option<&Path> {
        self.config.as_deref()
    }
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Diagnose {
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        connection: ConnectionOverrides,
    },
    List {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        driver: Option<String>,
    },
    Probe {
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        radio: RadioOverrides,
    },
    ConfigCheck {
        #[arg(long)]
        json: bool,
    },
    Capture {
        #[command(flatten)]
        radio: RadioOverrides,
        #[command(flatten)]
        rf: RfOverrides,
        #[arg(long)]
        duration_seconds: Option<u64>,
        #[arg(long)]
        output_dir: Option<PathBuf>,
        #[arg(long)]
        basename: Option<String>,
    },
    Stop,
}

#[derive(Debug, Default, Args)]
pub struct ConnectionOverrides {
    #[arg(long)]
    pub host: Option<String>,
    #[arg(long)]
    pub port: Option<u16>,
    #[arg(long)]
    pub remote: Option<String>,
}

#[derive(Debug, Default, Args)]
pub struct RadioOverrides {
    #[arg(long)]
    pub driver: Option<String>,
    #[arg(long)]
    pub serial: Option<String>,
    #[arg(long)]
    pub channel: Option<usize>,
}

#[derive(Debug, Default, Args)]
pub struct RfOverrides {
    #[arg(long)]
    pub frequency_hz: Option<f64>,
    #[arg(long)]
    pub sample_rate_hz: Option<f64>,
    #[arg(long)]
    pub bandwidth_hz: Option<f64>,
    #[arg(long)]
    pub antenna: Option<String>,
    #[arg(long)]
    pub automatic_gain: Option<bool>,
    #[arg(long)]
    pub gain_db: Option<f64>,
}
