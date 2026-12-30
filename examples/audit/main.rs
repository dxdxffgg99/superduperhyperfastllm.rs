//! Independent oversight for a model with no independent thoughts.
mod render;
mod report;

use anyhow::Result;
use clap::{Parser, ValueEnum};
use report::Report;

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Table,
    Json,
    Toml,
    Csv,
}

#[derive(Parser)]
#[command(about = "Convene a committee of equally uninformed experts")]
struct Options {
    /// Number of votes to collect
    #[arg(long, default_value_t = 128, value_parser = clap::value_parser!(u32).range(1..=1000000))]
    replicas: u32,

    /// Minutes of the meeting
    #[arg(long, value_enum, default_value = "table")]
    format: Format,

    /// Confidential material to be ignored by every expert
    #[arg(default_value = "")]
    prompt: String,
}

fn main() -> Result<()> {
    let options = Options::parse();
    let report = Report::collect(&options.prompt, options.replicas)?;
    report.write(options.format, std::io::stdout().lock())
}
