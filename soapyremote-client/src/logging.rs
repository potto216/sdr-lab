use std::fs::OpenOptions;

use anyhow::{Context, Result};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, fmt, fmt::writer::MakeWriterExt};

use crate::config::{LogDestination, LoggingConfig};

pub fn init(config: &LoggingConfig) -> Result<Option<WorkerGuard>> {
    let filter =
        EnvFilter::try_new(config.level.as_str()).unwrap_or_else(|_| EnvFilter::new("info"));

    match config.destination {
        LogDestination::Stdout => {
            fmt()
                .with_env_filter(filter)
                .with_writer(std::io::stdout)
                .try_init()
                .ok();
            configure_native_logging();
            Ok(None)
        }
        LogDestination::Stderr => {
            fmt()
                .with_env_filter(filter)
                .with_writer(std::io::stderr)
                .try_init()
                .ok();
            configure_native_logging();
            Ok(None)
        }
        LogDestination::File => {
            let path = config
                .file_path
                .as_ref()
                .context("logging.file_path is required for file logging")?;
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .with_context(|| format!("open log file {}", path.display()))?;
            let (writer, guard) = tracing_appender::non_blocking(file);
            fmt()
                .with_env_filter(filter)
                .with_ansi(false)
                .with_writer(std::io::stdout.and(writer))
                .try_init()
                .ok();
            configure_native_logging();
            Ok(Some(guard))
        }
    }
}

fn configure_native_logging() {
    #[cfg(feature = "real-soapysdr")]
    soapysdr::configure_logging();
}
