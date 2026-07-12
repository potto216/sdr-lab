# SDR Lab

SDR Lab is a small workspace for building a SoapyRemote-based software-defined radio capture setup. The current focus is:

- Running SDR hardware behind `SoapySDRServer`.
- Capturing IQ/baseband samples with a Rust CLI client.
- Writing captures as SigMF `.sigmf-data` and `.sigmf-meta` pairs.
- Analyzing recordings with existing open source tools instead of building a custom viewer first.

![Airspy HF capture example](doc/sdr_airspyhf_106.1MHz.png)

## Repository Guide

Start with the document that matches the job in front of you:

- [doc/setup_sdrs.md](doc/setup_sdrs.md): Ubuntu, SoapySDR, SDR driver, and SoapyRemote installation notes.
- [doc/soapyremote-plan.md](doc/soapyremote-plan.md): SoapyRemote server architecture, systemd service setup, localhost binding, and remote device checks.
- [doc/client_plan.md](doc/client_plan.md): Design notes for the Rust capture client.
- [soapyremote-client/README.md](soapyremote-client/README.md): How to build and run the Rust CLI client.
- [doc/analysis_plan.md](doc/analysis_plan.md): Recommended open source tools for viewing, plotting, and statistically analyzing SigMF captures.

## Current Components

The `soapyremote-client/` crate provides the implemented Rust command-line client. It includes:

- JSON configuration.
- Structured logging.
- `config-check`, `diagnose`, `list`, `probe`, and `capture` commands.
- A simulated backend for development and tests without SDR hardware.
- An optional real SoapySDR backend.
- SigMF capture output.

## Quick Start

Run the client with the simulated backend:

```bash
cd soapyremote-client
cargo run -- config-check --json
cargo run -- capture --backend simulated --sample-rate-hz 16 --duration-seconds 1 --basename smoke
```

Build the real backend on a machine with SoapySDR development files installed:

```bash
cd soapyremote-client
sudo apt install libsoapysdr-dev pkg-config
cargo run --release --features real-soapysdr -- --backend real diagnose --json
```

For hardware setup and service management, follow [doc/setup_sdrs.md](doc/setup_sdrs.md) and [doc/soapyremote-plan.md](doc/soapyremote-plan.md).

## Capture Analysis

Captures are written in SigMF format so they can be opened by existing SDR analysis tools. The recommended first viewer is Inspectrum:

```bash
inspectrum capture.sigmf-meta
```

For deeper workflows, see [doc/analysis_plan.md](doc/analysis_plan.md). It covers Inspectrum, GNU Radio Companion, IQEngine, and Jupyter-based analysis.

## Repository Access Note

If this repository is checked out with a dedicated deploy key, one working pattern is:

```bash
ssh-keygen -t ed25519
# Save as: /home/user/.ssh/github_potto216_sdr-lab
# Add the public key as a GitHub deploy key.

git clone -c "core.sshCommand=ssh -i ~/.ssh/github_potto216_sdr-lab" git@github.com:potto216/sdr-lab.git
```
