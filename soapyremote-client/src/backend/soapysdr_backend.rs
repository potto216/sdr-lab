use std::collections::BTreeMap;
use std::io::Write;
use std::sync::atomic::Ordering;
use std::time::Instant;

use anyhow::{Context, Result};
use num_complex::Complex32 as NumComplex32;
use soapysdr::Direction::Rx;

use super::{
    CaptureRequest, CaptureStats, ChannelReport, Complex32, DeviceSummary, DiagnoseReport,
    ProbeReport, SdrBackend,
};
use crate::{config::AppConfig, write_cf32_le};

pub struct SoapySdrBackend;

impl SdrBackend for SoapySdrBackend {
    fn diagnose(&self, config: &AppConfig) -> Result<DiagnoseReport> {
        let start = Instant::now();
        let args = device_args(config);
        let _device = soapysdr::Device::new(args.as_str()).context("open SoapyRemote device")?;
        Ok(DiagnoseReport {
            ok: true,
            backend: "soapysdr".to_owned(),
            remote: config.server.remote_address(),
            driver: config.sdr.driver.clone(),
            elapsed_ms: start.elapsed().as_millis(),
            message: "SoapyRemote device opened successfully".to_owned(),
        })
    }

    fn list(&self, config: &AppConfig) -> Result<Vec<DeviceSummary>> {
        let found =
            soapysdr::enumerate(device_args(config).as_str()).context("enumerate devices")?;
        Ok(found
            .into_iter()
            .enumerate()
            .map(|(index, args)| DeviceSummary {
                label: format!("SoapySDR device {index}"),
                args: args
                    .into_iter()
                    .map(|(key, value)| (key.to_string(), value.to_string()))
                    .collect::<BTreeMap<_, _>>(),
            })
            .collect())
    }

    fn probe(&self, config: &AppConfig) -> Result<ProbeReport> {
        let device = soapysdr::Device::new(device_args(config).as_str()).context("open device")?;
        let channel = config.sdr.channel;
        Ok(ProbeReport {
            driver: config.sdr.driver.clone(),
            serial: config.sdr.serial.clone(),
            channels: vec![ChannelReport {
                channel,
                antennas: device
                    .antennas(Rx, channel)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|value| value.to_string())
                    .collect(),
                gains: device
                    .list_gains(Rx, channel)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|value| value.to_string())
                    .collect(),
                frequency_ranges_hz: device
                    .frequency_range(Rx, channel)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|range| [range.minimum, range.maximum])
                    .collect(),
                sample_rate_ranges_hz: device
                    .get_sample_rate_range(Rx, channel)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|range| [range.minimum, range.maximum])
                    .collect(),
                bandwidth_ranges_hz: device
                    .bandwidth_range(Rx, channel)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|range| [range.minimum, range.maximum])
                    .collect(),
            }],
            notes: Vec::new(),
        })
    }

    fn capture(&self, request: CaptureRequest<'_>, writer: &mut dyn Write) -> Result<CaptureStats> {
        let config = request.config;
        let device = soapysdr::Device::new(device_args(config).as_str()).context("open device")?;
        let channel = config.sdr.channel;

        device.set_sample_rate(Rx, channel, config.rf.sample_rate_hz)?;
        device.set_frequency(Rx, channel, config.rf.frequency_hz, ())?;
        if let Some(bandwidth_hz) = config.rf.bandwidth_hz {
            device.set_bandwidth(Rx, channel, bandwidth_hz)?;
        }
        if let Some(antenna) = &config.rf.antenna {
            device.set_antenna(Rx, channel, antenna.as_str())?;
        }
        if let Some(automatic_gain) = config.rf.automatic_gain {
            if device.has_gain_mode(Rx, channel).unwrap_or(false) {
                device.set_gain_mode(Rx, channel, automatic_gain)?;
            }
        }
        if let Some(gain_db) = config.rf.gain_db {
            device.set_gain(Rx, channel, gain_db)?;
        }
        for (name, gain_db) in &config.rf.gains {
            device.set_gain_element(Rx, channel, name.as_str(), *gain_db)?;
        }

        let stream_args = stream_args(config);
        let mut stream =
            device.rx_stream_args::<NumComplex32, _>(&[channel], stream_args.as_str())?;
        let mtu = stream.mtu()?;
        let mut samples = vec![NumComplex32::new(0.0, 0.0); mtu];
        let mut block = vec![Complex32 { re: 0.0, im: 0.0 }; mtu];
        let requested_samples = config
            .capture
            .duration_seconds
            .map(|seconds| (config.rf.sample_rate_hz * seconds as f64).round() as u64);
        let start = Instant::now();
        let mut total_samples = 0_u64;

        stream.activate(None)?;
        while !request.stop.load(Ordering::SeqCst) {
            if let Some(limit) = requested_samples {
                if total_samples >= limit {
                    break;
                }
            }
            let count = stream.read(&mut [&mut samples[..]], 1_000_000)?;
            for (output, input) in block.iter_mut().zip(samples.iter()).take(count) {
                output.re = input.re;
                output.im = input.im;
            }
            write_cf32_le(writer, &block[..count])?;
            total_samples += count as u64;
        }
        stream.deactivate(None)?;

        Ok(CaptureStats {
            total_samples,
            elapsed_seconds: start.elapsed().as_secs_f64(),
            interrupted: request.stop.load(Ordering::SeqCst),
        })
    }
}

fn device_args(config: &AppConfig) -> String {
    let mut args = format!(
        "driver=remote,remote={},remote:driver={}",
        config.server.remote_address(),
        config.sdr.driver
    );
    if let Some(serial) = &config.sdr.serial {
        args.push_str(",remote:serial=");
        args.push_str(serial);
    }
    args
}

fn stream_args(config: &AppConfig) -> String {
    let mut args = format!(
        "remote:prot={},remote:format={}",
        config.stream.transport, config.stream.wire_format
    );
    if let Some(window_bytes) = config.stream.window_bytes {
        args.push_str(",remote:window=");
        args.push_str(&window_bytes.to_string());
    }
    args
}
