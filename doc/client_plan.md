# Improved Plan: Rust SoapyRemote Client
## Summary
Build a Rust command-line client for SoapyRemote that can diagnose server connectivity, list/probe available SDRs, configure one SDR per process, and capture IQ/baseband RF samples. The client will use a JSON configuration file for all options, with CLI flags allowed to override config values. Captures will default to SigMF: .sigmf-data for samples and matching .sigmf-meta JSON for metadata.

The server remains responsible only for exposing SDR hardware through SoapyRemote. All SDR configuration and capture behavior belongs in the Rust client.

## Key Changes
- Create a Rust CLI project, for example soapyremote-client, using:
  - soapysdr for remote SDR access.
  - clap for subcommands and CLI overrides.
  - serde / serde_json for config and metadata.
  - tracing, tracing-subscriber, and tracing-appender for structured logging.
  - ctrlc or signal handling for clean capture shutdown.
- Add subcommands:
  - diagnose: connect to the configured SoapyRemote server, verify the remote driver is reachable, and report basic latency/connectivity failures.
  - list: enumerate available remote SDR devices, optionally filtered by driver.
  - probe: show capabilities for one selected SDR, including channels, antennas, gains, frequency ranges, sample rates, and bandwidths.
  - config-check: validate the JSON config without opening a capture.
  - capture: configure one SDR and capture samples for a fixed duration or until interrupted.
  - stop: only needed if a future background mode is added; for v1, foreground capture stops via duration, Ctrl-C, or process termination.
- Use one foreground client process per SDR capture.
  - Multiple simultaneous SDR captures are launched as separate client processes with separate config files or CLI overrides.
  - Do not build a multi-radio scheduler or daemon in v1.

## Configuration And Interfaces
- Provide a JSON config file containing all runtime options:
  - Server: host, port, explicit remote address.
  - SDR selection: driver, optional serial, optional channel.
  - RF settings: frequency Hz, sample rate, bandwidth, antenna, gain mode, gain values.
  - Stream settings: transport protocol, wire sample format, socket/window settings.
  - Capture settings: duration, output directory, base filename, sample format.
  - Logging settings: level, destination stdout / stderr / file, optional log file path.
- Precedence:
  - Built-in defaults.
  - JSON config file.
  - CLI flags override config values.
  - Environment variables are optional and limited to convenience values such as default config path or log level.
- Default capture format:
  - Use SigMF by default.
  - Write samples to <basename>.sigmf-data.
  - Write metadata to <basename>.sigmf-meta.
  - Include at minimum: sample rate, center frequency, capture start time, SDR driver, serial if known, gain settings, antenna, bandwidth, sample format, SoapyRemote server, client version, and total samples captured.
- Default sample representation:
  - Start with complex 32-bit float samples locally unless performance testing shows a need for raw integer output.
  - Use SoapyRemote CS16 transport by default to reduce network bandwidth.
  - Record both local file sample format and remote transport format in metadata.
## Logging And Errors
- Support log levels: error, warn, info, debug, and trace.
- Route logs to:
  - stderr by default for human CLI use.
  - A configured file when requested.
  - stdout only for machine-readable command output where appropriate.
- Keep command results parseable:
  - Human text by default.
  - Optional --json output for diagnose, list, probe, and config-check.
- Exit with nonzero status for invalid config, failed server connection, unsupported SDR settings, stream activation failure, capture write failure, or interrupted incomplete capture when configured as strict.
## Test Plan
- Unit tests:
  - CLI parsing and config precedence.
  - JSON config validation.
  - SigMF metadata generation.
  - Output path naming.
  - File I/O behavior for data and metadata files.
  - Logging destination configuration.
- System tests:
  - Use a simulated SoapyRemote-compatible test server or test harness that behaves like an SDR-backed server.
  - Verify diagnose, list, probe, and capture against the simulated server.
  - Confirm fixed-duration capture creates valid .sigmf-data and .sigmf-meta files.
  - Confirm metadata matches the requested SDR configuration.
  - Confirm Ctrl-C or controlled shutdown finalizes metadata and closes the data file cleanly.
- Manual hardware tests:
  - Run against RTL-SDR, Airspy/AirspyHF, and HackRF where available.
  - Validate listing, probing, tuning, gain configuration, and short captures.
  - Compare observed sample counts with requested sample rate and duration.

## Assumptions
- The Rust client will not implement the SoapyRemote wire protocol directly; it will use  SoapySDR through the Rust soapysdr crate.
- One client process controls one SDR capture.
- SigMF is the default standard capture format.
- Foreground capture is the v1 lifecycle model.
- The initial implementation targets receive/baseband capture only; transmit support is out of scope unless added later.

## Future additions
- Capture filenames with date+time, sdr.
- Capture file max size in samples so constant time