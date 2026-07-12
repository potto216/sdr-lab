pub mod backend;
pub mod cli;
pub mod config;
pub mod logging;
pub mod sigmf;

use std::io::{self, Write};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use anyhow::{Context, Result, bail};
use backend::{BackendKind, CaptureRequest, CaptureStats, SdrBackend};
use cli::{Cli, Commands};
use config::AppConfig;
use sigmf::{CaptureOutput, MetadataInput, write_metadata};

pub fn run(cli: Cli) -> Result<()> {
    let mut config = AppConfig::load_with_defaults(cli.config_path())?;
    config.apply_cli(&cli)?;
    config.validate()?;

    let _guard = logging::init(&config.logging)?;

    match &cli.command {
        Commands::Diagnose { json, .. } => {
            let backend = backend_for(cli.backend)?;
            let report = backend.diagnose(&config)?;
            print_result(*json || cli.json, &report)
        }
        Commands::List { json, .. } => {
            let backend = backend_for(cli.backend)?;
            let devices = backend.list(&config)?;
            print_result(*json || cli.json, &devices)
        }
        Commands::Probe { json, .. } => {
            let backend = backend_for(cli.backend)?;
            let report = backend.probe(&config)?;
            print_result(*json || cli.json, &report)
        }
        Commands::ConfigCheck { json } => {
            let summary = serde_json::json!({
                "ok": true,
                "remote": config.server.remote_address(),
                "driver": config.sdr.driver,
                "channel": config.sdr.channel,
                "sample_rate_hz": config.rf.sample_rate_hz,
                "frequency_hz": config.rf.frequency_hz
            });
            print_result(*json || cli.json, &summary)
        }
        Commands::Capture { .. } => capture(cli.backend, &config),
        Commands::Stop => bail!(
            "background captures are not implemented; stop the foreground capture with Ctrl-C"
        ),
    }
}

fn backend_for(kind: BackendKind) -> Result<Box<dyn SdrBackend>> {
    match kind {
        BackendKind::Simulated => Ok(Box::new(backend::simulated::SimulatedBackend)),
        BackendKind::Real => {
            #[cfg(feature = "real-soapysdr")]
            {
                Ok(Box::new(backend::soapysdr_backend::SoapySdrBackend))
            }

            #[cfg(not(feature = "real-soapysdr"))]
            {
                bail!(
                    "real SoapySDR backend requested, but this binary was built without the real-soapysdr feature"
                )
            }
        }
    }
}

fn capture(kind: BackendKind, config: &AppConfig) -> Result<()> {
    let backend = backend_for(kind)?;
    let stop = Arc::new(AtomicBool::new(false));
    let signal_stop = Arc::clone(&stop);
    ctrlc::set_handler(move || {
        signal_stop.store(true, Ordering::SeqCst);
    })
    .context("install Ctrl-C handler")?;

    let output = CaptureOutput::new(&config.capture)?;
    tracing::info!(data = %output.data_path.display(), meta = %output.meta_path.display(), "starting capture");

    let request = CaptureRequest {
        config,
        stop: Arc::clone(&stop),
    };
    let mut data_file = output.create_data_file()?;
    let stats = backend.capture(request, &mut data_file)?;
    data_file.flush().context("flush capture data")?;

    write_metadata(
        &output.meta_path,
        &MetadataInput {
            config,
            stats: &stats,
            data_file: &output.data_path,
        },
    )?;

    if stats.interrupted && config.capture.strict_interrupt {
        bail!("capture interrupted before the requested duration completed");
    }

    tracing::info!(
        samples = stats.total_samples,
        seconds = stats.elapsed_seconds,
        "capture complete"
    );
    Ok(())
}

fn print_result<T>(json: bool, value: &T) -> Result<()>
where
    T: serde::Serialize + std::fmt::Debug,
{
    if json {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{value:#?}")?;
    }
    Ok(())
}

pub fn write_cf32_le<W: Write + ?Sized>(
    writer: &mut W,
    samples: &[backend::Complex32],
) -> Result<()> {
    for sample in samples {
        writer.write_all(&sample.re.to_le_bytes())?;
        writer.write_all(&sample.im.to_le_bytes())?;
    }
    Ok(())
}

pub fn stats_for_capture(
    total_samples: u64,
    elapsed_seconds: f64,
    interrupted: bool,
) -> CaptureStats {
    CaptureStats {
        total_samples,
        elapsed_seconds,
        interrupted,
    }
}
