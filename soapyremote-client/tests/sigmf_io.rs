use std::fs;

use soapyremote_client::backend::CaptureStats;
use soapyremote_client::config::AppConfig;
use soapyremote_client::sigmf::{CaptureOutput, MetadataInput, build_metadata, write_metadata};

#[test]
fn capture_paths_use_sigmf_extensions() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = AppConfig::default();
    config.capture.output_dir = dir.path().to_path_buf();
    config.capture.basename = Some("test-capture".to_owned());

    let output = CaptureOutput::new(&config.capture).unwrap();

    assert_eq!(
        output.data_path.file_name().unwrap(),
        "test-capture.sigmf-data"
    );
    assert_eq!(
        output.meta_path.file_name().unwrap(),
        "test-capture.sigmf-meta"
    );
}

#[test]
fn metadata_contains_required_capture_settings() {
    let dir = tempfile::tempdir().unwrap();
    let data_path = dir.path().join("test.sigmf-data");
    let config = AppConfig::default();
    let stats = CaptureStats {
        total_samples: 42,
        elapsed_seconds: 0.5,
        interrupted: false,
    };

    let metadata = build_metadata(&MetadataInput {
        config: &config,
        stats: &stats,
        data_file: &data_path,
    });

    assert_eq!(metadata.global["core:sample_rate"], 2_048_000.0);
    assert_eq!(metadata.global["soapyremote:driver"], "rtlsdr");
    assert_eq!(metadata.global["soapyremote:total_samples"], 42);
    assert_eq!(metadata.captures[0]["core:frequency"], 100_000_000.0);
}

#[test]
fn metadata_file_is_json() {
    let dir = tempfile::tempdir().unwrap();
    let meta_path = dir.path().join("test.sigmf-meta");
    let data_path = dir.path().join("test.sigmf-data");
    let config = AppConfig::default();
    let stats = CaptureStats {
        total_samples: 10,
        elapsed_seconds: 1.0,
        interrupted: false,
    };

    write_metadata(
        &meta_path,
        &MetadataInput {
            config: &config,
            stats: &stats,
            data_file: &data_path,
        },
    )
    .unwrap();

    let raw = fs::read_to_string(meta_path).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed["global"]["core:datatype"], "cf32_le");
}
