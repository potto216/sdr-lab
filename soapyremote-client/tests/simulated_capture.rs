use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn simulated_capture_writes_data_and_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = Command::cargo_bin("soapyremote-client").unwrap();
    command.args([
        "--backend",
        "simulated",
        "capture",
        "--sample-rate-hz",
        "16",
        "--duration-seconds",
        "1",
        "--output-dir",
        dir.path().to_str().unwrap(),
        "--basename",
        "sim",
    ]);

    command.assert().success();

    let data_path = dir.path().join("sim.sigmf-data");
    let meta_path = dir.path().join("sim.sigmf-meta");
    assert_eq!(fs::metadata(data_path).unwrap().len(), 16 * 8);

    let meta = fs::read_to_string(meta_path).unwrap();
    assert!(meta.contains("\"soapyremote:total_samples\": 16"));
}

#[test]
fn config_check_supports_json_output() {
    let mut command = Command::cargo_bin("soapyremote-client").unwrap();
    command.args(["config-check", "--json"]);
    command
        .assert()
        .success()
        .stdout(predicate::str::contains("\"ok\": true"));
}
