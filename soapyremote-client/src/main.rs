use anyhow::Result;
use clap::Parser;
use soapyremote_client::cli::Cli;

fn main() -> Result<()> {
    soapyremote_client::run(Cli::parse())
}
