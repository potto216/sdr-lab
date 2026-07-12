use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::io::Write;
use std::sync::atomic::Ordering;
use std::time::Instant;

use anyhow::Result;

use super::{
    CaptureRequest, CaptureStats, ChannelReport, Complex32, DeviceSummary, DiagnoseReport,
    ProbeReport, SdrBackend,
};
use crate::{config::AppConfig, write_cf32_le};

pub struct SimulatedBackend;

impl SdrBackend for SimulatedBackend {
    fn diagnose(&self, config: &AppConfig) -> Result<DiagnoseReport> {
        let start = Instant::now();
        Ok(DiagnoseReport {
            ok: true,
            backend: "simulated".to_owned(),
            remote: config.server.remote_address(),
            driver: config.sdr.driver.clone(),
            elapsed_ms: start.elapsed().as_millis(),
            message: "simulated SoapyRemote server is reachable".to_owned(),
        })
    }

    fn list(&self, config: &AppConfig) -> Result<Vec<DeviceSummary>> {
        let mut args = BTreeMap::new();
        args.insert("driver".to_owned(), "remote".to_owned());
        args.insert("remote".to_owned(), config.server.remote_address());
        args.insert("remote:driver".to_owned(), config.sdr.driver.clone());
        args.insert("remote:serial".to_owned(), "SIM0001".to_owned());
        Ok(vec![DeviceSummary {
            label: format!("Simulated {} SDR", config.sdr.driver),
            args,
        }])
    }

    fn probe(&self, config: &AppConfig) -> Result<ProbeReport> {
        Ok(ProbeReport {
            driver: config.sdr.driver.clone(),
            serial: config
                .sdr
                .serial
                .clone()
                .or_else(|| Some("SIM0001".to_owned())),
            channels: vec![ChannelReport {
                channel: config.sdr.channel,
                antennas: vec!["RX".to_owned()],
                gains: vec!["LNA".to_owned(), "VGA".to_owned()],
                frequency_ranges_hz: vec![[24_000_000.0, 1_766_000_000.0]],
                sample_rate_ranges_hz: vec![[1_024_000.0, 2_400_000.0]],
                bandwidth_ranges_hz: vec![[200_000.0, 2_000_000.0]],
            }],
            notes: vec!["simulated backend; no SDR hardware was opened".to_owned()],
        })
    }

    fn capture(&self, request: CaptureRequest<'_>, writer: &mut dyn Write) -> Result<CaptureStats> {
        let sample_rate = request.config.rf.sample_rate_hz;
        let requested_seconds = request.config.capture.duration_seconds.unwrap_or(u64::MAX);
        let requested_samples = if requested_seconds == u64::MAX {
            u64::MAX
        } else {
            (sample_rate * requested_seconds as f64).round() as u64
        };

        let mut total_samples = 0_u64;
        let mut phase = 0.0_f32;
        let phase_step = (1_000.0_f32 / sample_rate as f32) * TAU;
        let mut block = vec![Complex32 { re: 0.0, im: 0.0 }; 4096];
        let start = Instant::now();

        while total_samples < requested_samples && !request.stop.load(Ordering::SeqCst) {
            let remaining = requested_samples.saturating_sub(total_samples);
            let count = remaining.min(block.len() as u64) as usize;
            for sample in &mut block[..count] {
                sample.re = phase.cos() * 0.2;
                sample.im = phase.sin() * 0.2;
                phase += phase_step;
                if phase >= TAU {
                    phase -= TAU;
                }
            }
            write_cf32_le(writer, &block[..count])?;
            total_samples += count as u64;

            if requested_seconds == u64::MAX && total_samples >= sample_rate as u64 {
                break;
            }
        }

        Ok(CaptureStats {
            total_samples,
            elapsed_seconds: start.elapsed().as_secs_f64(),
            interrupted: request.stop.load(Ordering::SeqCst) && total_samples < requested_samples,
        })
    }
}
