use std::collections::BTreeMap;
use std::io::Write;
use std::sync::{Arc, atomic::AtomicBool};

use anyhow::Result;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;

pub mod simulated;

#[cfg(feature = "real-soapysdr")]
pub mod soapysdr_backend;

#[derive(Debug, Clone, Copy, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackendKind {
    Simulated,
    Real,
}

#[derive(Debug, Clone, Copy)]
pub struct Complex32 {
    pub re: f32,
    pub im: f32,
}

#[derive(Debug, Serialize)]
pub struct DiagnoseReport {
    pub ok: bool,
    pub backend: String,
    pub remote: String,
    pub driver: String,
    pub elapsed_ms: u128,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct DeviceSummary {
    pub label: String,
    pub args: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub struct ProbeReport {
    pub driver: String,
    pub serial: Option<String>,
    pub channels: Vec<ChannelReport>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ChannelReport {
    pub channel: usize,
    pub antennas: Vec<String>,
    pub gains: Vec<String>,
    pub frequency_ranges_hz: Vec<[f64; 2]>,
    pub sample_rate_ranges_hz: Vec<[f64; 2]>,
    pub bandwidth_ranges_hz: Vec<[f64; 2]>,
}

#[derive(Debug)]
pub struct CaptureRequest<'a> {
    pub config: &'a AppConfig,
    pub stop: Arc<AtomicBool>,
}

#[derive(Debug, Serialize)]
pub struct CaptureStats {
    pub total_samples: u64,
    pub elapsed_seconds: f64,
    pub interrupted: bool,
}

pub trait SdrBackend {
    fn diagnose(&self, config: &AppConfig) -> Result<DiagnoseReport>;
    fn list(&self, config: &AppConfig) -> Result<Vec<DeviceSummary>>;
    fn probe(&self, config: &AppConfig) -> Result<ProbeReport>;
    fn capture(&self, request: CaptureRequest<'_>, writer: &mut dyn Write) -> Result<CaptureStats>;
}
