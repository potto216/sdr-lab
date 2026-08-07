# SDR Lab Capture, Analysis, and LLM Automation

## Summary

Build `sdr-lab` as a file-first reception lab with several consistent command-line programs backed by shared Rust libraries. SigMF becomes the canonical analysis format: SoapyRemote and GNU Radio produce it directly, while WAV recordings are converted before analysis.

A Rust MCP server exposes the same operations through stdio and Streamable HTTP. Long operations use persistent job handles rather than blocking tool calls. Human exploration remains in Inspectrum, GNU Radio, and similar existing applications; no custom UI is planned.

The first milestone is an end-to-end path from simulated/Soapy capture or WAV import through SigMF validation and a concise generic signal report, accessible through both CLI and MCP.

## Architecture and Public Interfaces

### Tool suite

| Command | Responsibility |
|---|---|
| `sdr-capture` | `diagnose`, `list`, `probe`, Soapy/simulated `capture`, `import-wav`, validation, and interrupted-capture recovery |
| `sdr-analyze` | Generic recording summaries and later Rust-native DSP/demodulation stages |
| `sdr-pipeline` | Execute ordered JSON recipes containing SDR tools, external executables, Bash, Python, or GNU Radio stages |
| `sdr-mcp` | Expose capture, analysis, pipeline, job, and report operations through MCP |
| `sdr-fsk` | Clean Python implementation of the migrated FSK generator, detector, demodulator, and plot generation |

Create a root Cargo workspace with shared libraries for SigMF I/O, artifact/report types, capture backends, analysis stages, jobs, and pipeline execution. Keep `soapyremote-client` as a compatibility binary for one release while documenting `sdr-capture` as its replacement.

All CLIs will:

- Accept `--config`, `--json`, `--report`, and explicit output/data-directory options.
- Write logs and diagnostics to stderr; machine-readable results are the only stdout content under `--json`.
- Use exit codes `0` for completed work, `2` for usage/configuration errors, `3` for unavailable dependencies/backends, `4` for runtime/I/O/hardware failures, and `130` for cancellation.
- Treat “no signal/packet detected” as a successful analysis result, not a process failure.
- Refuse to overwrite outputs unless `--force` is supplied.

### Recording and report contracts

Introduce versioned shared types:

- `RecordingRefV1`: metadata path, dataset path, datatype, sample rate, channel count, sample count, optional center frequency, and SHA-512.
- `ArtifactRefV1`: role, path, media type, size, hash, and producing step.
- `ReportV1`: run ID, tool/version, operation, status, timestamps, inputs, parameters, bounded summary facts, typed metrics, top detections, artifacts, warnings/errors, and provenance.
- `JobV1`: job ID, kind, queued/running/succeeded/failed/cancelled state, progress, run directory, report URI, and failure summary.
- `PipelineV1`: strict JSON schema containing inputs and an ordered list of stages.

Reports must remain concise—normally below 32 KiB. Raw FFT bins, CFAR windows, bit arrays, and logs go into referenced artifacts; reports contain aggregate metrics and a bounded top-N selection.

Use `$SDR_LAB_DATA_DIR/runs/<run-id>/` for managed runs, defaulting to `./sdr-runs`. Each run contains a manifest, reports, logs, and artifacts. Large recordings and run directories are ignored by Git.

### SigMF normalization

Upgrade new recordings to [SigMF 1.2.6](https://sigmf.org/) and add:

- Atomic `.partial` output followed by close, sample-alignment validation, SHA-512 calculation, metadata writing, and rename.
- A documented optional `soapyremote` extension plus `core:extensions` for the existing custom metadata fields.
- Compatibility reads for existing 1.2.0 recordings; undeclared legacy fields produce warnings rather than rejection.
- Valid partial finalization after Ctrl-C. Process crashes leave recoverable `.partial` files handled by `sdr-capture recover`.
- `sdr-capture import-wav INPUT --output BASE`: decode PCM/float WAV into normalized interleaved `rf32_le` SigMF, preserve channel count with `core:num_channels`, use the WAV sample rate, omit RF frequency, and record original format/hash in the import report.
- GNU Radio simulations write SigMF directly and are validated by `sdr-capture validate`.

### Generic analysis

Implement `sdr-analyze summary RECORDING.sigmf-meta` as a chunked Rust stage suitable for large files. It reports:

- Recording metadata, duration, sample/channel count, and capture settings.
- Non-finite, clipping, DC-offset, RMS, peak, crest-factor, and average-power metrics.
- Bounded Welch PSD results, median noise-floor estimate, occupied bandwidth, and strongest spectral peaks.
- Complex-only IQ balance metrics when applicable.
- Optional sample/time region selection without loading the full recording into memory.

Detailed PSD data is written as CSV/JSON artifacts. Humans open the same SigMF recording in existing applications; documentation supplies Inspectrum and GNU Radio commands rather than building a viewer.

### Pipelines and external programs

`PipelineV1` is an ordered, fail-fast recipe. Each stage declares:

- A stable stage ID.
- Either argv-form execution or a Bash command string.
- Working directory, explicit environment additions, timeout, and optional stdin source.
- Declared output files and whether stdout follows `ReportV1`, generic JSON, text, or opaque output.
- References to recipe inputs, the run directory, and prior stage artifacts.

Because unrestricted trusted execution was selected, both CLI and MCP recipes may execute arbitrary commands directly as the server user, including Bash. There is no container or filesystem sandbox. Commands, exit status, duration, and explicitly supplied environment values are audited, with likely secret values redacted. Full stdout/stderr goes to log artifacts; MCP receives only a bounded excerpt.

GNU Radio integrations use checked-in parameterized flowgraphs plus Bash wrappers that follow the same flags and report contract. Missing GNU Radio modules fail as dependency errors with actionable diagnostics.

### MCP interface

Use the [official Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk) and target the latest stable MCP revision—currently 2025-11-25—while testing negotiation with newer revisions. Standard transports are stdio and Streamable HTTP. Structured tool results use output schemas and also include a short text summary for compatibility.

Expose these tools:

- `sdr_devices_list`, `sdr_device_probe`
- `sdr_capture_start`, `sdr_import_wav`
- `sdr_recording_validate`, `sdr_analysis_start`
- `sdr_pipeline_start`
- `sdr_job_get`, `sdr_job_cancel`
- `sdr_report_get`

Expose small metadata/report resources as `sdr://jobs/{id}`, `sdr://reports/{run_id}`, and `sdr://recordings/{run_id}`. Never return raw IQ data through MCP content.

Use explicit jobs rather than depending on experimental MCP Tasks. Jobs persist in run manifests, survive server restarts for inspection, and mark previously running processes interrupted after an unclean restart. Cancellation sends SIGINT, then SIGTERM, then SIGKILL after configurable grace periods.

HTTP defaults to loopback. Non-loopback binding requires a bearer token supplied through an environment variable, validates `Origin`, and documents TLS termination through a reverse proxy. The token represents full trusted-admin access because pipeline tools can execute arbitrary commands.

## Implementation Phases

1. **Workspace and contracts**
   - Establish the Cargo workspace, shared schemas/types, root build commands, data-directory conventions, and compatibility binary.
   - Add compliant SigMF reading/writing, hashing, validation, atomic finalization, WAV conversion, fixtures, and migration documentation.

2. **Capture-to-summary milestone**
   - Refactor the working simulated and Soapy capture backends behind the shared library.
   - Deliver `sdr-capture`, `sdr-analyze summary`, persistent jobs, and the initial stdio/HTTP MCP tools.
   - Demonstrate simulated capture → valid SigMF → concise report through CLI and both MCP transports.

3. **Pipeline and GNU Radio integration**
   - Add the ordered recipe runner, arbitrary argv/Bash stages, subprocess cancellation, auditing, and output validation.
   - Add GNU Radio simulation/analysis wrappers and example recipes that produce valid SigMF and `ReportV1`.

4. **Curated FSK migration**
   - Import the useful code from [`test_clock_recovery`](https://github.com/potto216/gnuradio-examples/tree/main/analysis/test_clock_recovery) into a maintained Python package managed with `uv`.
   - Separate modulation, CFAR detection, demodulation, SigMF I/O, reporting, and plotting. Core algorithms must not depend on Plotly.
   - Accept real-sample SigMF for analysis. Generate SigMF plus truth metadata for tests, with optional WAV export for playback.
   - Record the source repository, exact commit, original paths, MIT-0 license, and rewrite notes in a migration manifest; do not import archived experiments, generated flowgraphs, or notebooks automatically.
   - Emit packed-bit metadata, `payload.bin` for byte-aligned results, and newline-terminated `payload.hex`. The hex artifact can be piped directly into [`byteproc`](https://github.com/potto216/byteproc), whose current stdin contract is hexadecimal text. Keep `byteproc` external.

5. **Expansion and future transmit**
   - Add new Rust demodulators and GNU Radio adapters behind the same recording/report contracts.
   - Add comparison, batch-analysis, annotation, and selected-region operations as needs emerge.
   - Do not expose physical transmit APIs initially. Later transmission becomes a separate opt-in executable/MCP capability with explicit device selection, limits, and safety policy; receive remains the default repository focus.

## Test and Acceptance Plan

- Preserve the current eight passing simulated-backend tests. Keep the default CI independent of native SoapySDR; add a separate Soapy-enabled job/image because the present environment lacks the required system library.
- Validate report, recipe, job, and configuration JSON against committed schemas, including rejection of unknown fields and malformed artifact references.
- Test SigMF round trips, hashes, datatype/channel alignment, existing 1.2.0 compatibility, interrupted capture, crash recovery, collision handling, and malformed/truncated recordings.
- Test mono/stereo, PCM/float, empty, clipped, and invalid WAV imports.
- Use deterministic synthetic real and complex fixtures to verify summary metrics and PSD peaks within numeric tolerances.
- Run end-to-end tests for simulated capture/import → validation → summary → pipeline through the CLI, MCP stdio, and authenticated HTTP.
- Verify HTTP rejects missing tokens on non-loopback binds, invalid origins, and unauthorized calls; verify arbitrary-command runs are audited and cancellable.
- Test pipeline timeout, nonzero exit, invalid structured output, missing declared artifact, oversized stdout, cancellation, and downstream-stage suppression.
- For FSK, use seeded payloads covering clean decode, controlled noise, timing/frequency offsets, no detection, non-byte-aligned output, truth comparison, plots disabled, and `payload.hex | byteproc`.
- Run GNU Radio tests only when the pinned supported GNU Radio version is installed; keep flowgraph-generation and SigMF-validation smoke tests.
- Maintain a manual hardware matrix for RTL-SDR, Airspy/AirspyHF, and HackRF capture, including remote discovery, tuning, gain, interruption, and sample-count checks.

## Assumptions and Defaults

- Processing is offline and file-first; live streaming is deferred.
- WAV is an import format, while SigMF is the canonical analysis format.
- The CLI remains a suite of related programs rather than one monolithic command.
- JSON is used for configuration, recipes, manifests, and concise reports.
- MCP supports local stdio and safe-by-default LAN-capable HTTP.
- The HTTP service is single-admin, not multi-user. With unrestricted pipeline execution enabled, possession of its bearer token is equivalent to shell access as the service account.
- Human analysis uses existing UI tools; this repository supplies standardized recordings, summaries, and launch/documentation guidance.
- `gnuradio-examples` is absorbed through curated, provenance-recorded imports rather than subtree/history migration.
- Physical transmission remains out of scope until a separate safety and authorization design is approved.
