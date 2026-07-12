use std::fs::{self, File};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use serde_json::json;

use crate::backend::CaptureStats;
use crate::config::{AppConfig, CaptureConfig};

pub struct CaptureOutput {
    pub data_path: PathBuf,
    pub meta_path: PathBuf,
}

impl CaptureOutput {
    pub fn new(config: &CaptureConfig) -> Result<Self> {
        fs::create_dir_all(&config.output_dir)
            .with_context(|| format!("create capture directory {}", config.output_dir.display()))?;
        let basename = config.basename.clone().unwrap_or_else(default_basename);
        Ok(Self {
            data_path: config.output_dir.join(format!("{basename}.sigmf-data")),
            meta_path: config.output_dir.join(format!("{basename}.sigmf-meta")),
        })
    }

    pub fn create_data_file(&self) -> Result<File> {
        File::create(&self.data_path)
            .with_context(|| format!("create capture data file {}", self.data_path.display()))
    }
}

pub struct MetadataInput<'a> {
    pub config: &'a AppConfig,
    pub stats: &'a CaptureStats,
    pub data_file: &'a Path,
}

pub fn write_metadata(path: &Path, input: &MetadataInput<'_>) -> Result<()> {
    let metadata = build_metadata(input);
    let file =
        File::create(path).with_context(|| format!("create metadata file {}", path.display()))?;
    serde_json::to_writer_pretty(file, &metadata)
        .with_context(|| format!("write metadata file {}", path.display()))
}

pub fn build_metadata(input: &MetadataInput<'_>) -> SigMfMetadata {
    let config = input.config;
    let datatype = match config.capture.sample_format.as_str() {
        "cf32_le" => "cf32_le",
        other => other,
    };

    SigMfMetadata {
        global: json!({
            "core:datatype": datatype,
            "core:sample_rate": config.rf.sample_rate_hz,
            "core:version": "1.2.0",
            "core:description": "SoapyRemote client capture",
            "core:recorder": format!("soapyremote-client {}", env!("CARGO_PKG_VERSION")),
            "core:hw": config.sdr.driver,
            "core:author": "sdr-lab",
            "soapyremote:server": config.server.remote_address(),
            "soapyremote:driver": config.sdr.driver,
            "soapyremote:serial": config.sdr.serial,
            "soapyremote:channel": config.sdr.channel,
            "soapyremote:wire_format": config.stream.wire_format,
            "soapyremote:transport": config.stream.transport,
            "soapyremote:window_bytes": config.stream.window_bytes,
            "soapyremote:sample_format": config.capture.sample_format,
            "soapyremote:total_samples": input.stats.total_samples,
            "soapyremote:elapsed_seconds": input.stats.elapsed_seconds,
            "soapyremote:interrupted": input.stats.interrupted,
            "soapyremote:data_file": input.data_file.file_name().and_then(|name| name.to_str()),
            "soapyremote:bandwidth_hz": config.rf.bandwidth_hz,
            "soapyremote:antenna": config.rf.antenna,
            "soapyremote:automatic_gain": config.rf.automatic_gain,
            "soapyremote:gain_db": config.rf.gain_db,
            "soapyremote:gains": config.rf.gains
        }),
        captures: vec![json!({
            "core:sample_start": 0,
            "core:frequency": config.rf.frequency_hz,
            "core:datetime": Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
        })],
        annotations: Vec::new(),
    }
}

fn default_basename() -> String {
    format!("capture-{}", Utc::now().format("%Y%m%dT%H%M%SZ"))
}

#[derive(Debug, Serialize)]
pub struct SigMfMetadata {
    pub global: serde_json::Value,
    pub captures: Vec<serde_json::Value>,
    pub annotations: Vec<serde_json::Value>,
}
