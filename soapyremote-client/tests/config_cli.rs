use std::fs;

use clap::Parser;
use soapyremote_client::cli::Cli;
use soapyremote_client::config::{AppConfig, LogDestination};

#[test]
fn defaults_are_valid() {
    let config = AppConfig::default();
    config.validate().unwrap();
    assert_eq!(config.server.remote_address(), "127.0.0.1:55132");
    assert_eq!(config.capture.sample_format, "cf32_le");
}

#[test]
fn cli_overrides_config_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    fs::write(
        &path,
        r#"{
          "sdr": { "driver": "airspy", "channel": 0 },
          "rf": { "frequency_hz": 100000000.0, "sample_rate_hz": 2048000.0 },
          "capture": { "duration_seconds": 3, "output_dir": "captures" }
        }"#,
    )
    .unwrap();

    let cli = Cli::parse_from([
        "soapyremote-client",
        "--config",
        path.to_str().unwrap(),
        "capture",
        "--driver",
        "hackrf",
        "--frequency-hz",
        "162550000",
        "--duration-seconds",
        "1",
    ]);

    let mut config = AppConfig::load_with_defaults(cli.config_path()).unwrap();
    config.apply_cli(&cli).unwrap();

    assert_eq!(config.sdr.driver, "hackrf");
    assert_eq!(config.rf.frequency_hz, 162_550_000.0);
    assert_eq!(config.capture.duration_seconds, Some(1));
}

#[test]
fn file_logging_requires_path() {
    let mut config = AppConfig::default();
    config.logging.destination = LogDestination::File;
    assert!(config.validate().is_err());
}
