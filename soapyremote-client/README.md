# soapyremote-client

Rust command-line client for SoapyRemote SDR capture workflows.

The default build includes a simulated backend so the CLI, configuration, logging, SigMF file output, and tests work on development machines without SDR hardware. Build with the real backend on an SDR client machine that has SoapySDR development files installed:

```bash
sudo apt install libsoapysdr-dev pkg-config
cargo build --release --features real-soapysdr
```

## Commands

```bash
cargo run -- config-check --json
cargo run -- diagnose --json
cargo run -- list --json
cargo run -- probe --driver rtlsdr --json
cargo run -- capture --duration-seconds 5 --frequency-hz 162550000 --basename noaa-weather
```

Use real SoapyRemote hardware:

```bash
cargo run --release --features real-soapysdr -- \
  --backend real \
  --config examples/config.json \
  capture \
  --driver rtlsdr \
  --frequency-hz 162550000 \
  --duration-seconds 10

cargo run --release --features real-soapysdr -- \
  --backend real \
  --config examples/config_rtlsdr.json \
  capture \
  --driver rtlsdr \
  --frequency-hz 162550000 \
  --duration-seconds 10  
```

Captures are written as SigMF pairs:

- `<basename>.sigmf-data`
- `<basename>.sigmf-meta`

The v1 lifecycle is foreground-only: run one client process per SDR and stop it with the configured duration or Ctrl-C.
