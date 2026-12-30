//! A permanent record of everything the model has ever known.
mod evidence;
mod ledger;

use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use evidence::Evidence;
use indicatif::ProgressBar;
use num_format::{Locale, ToFormattedString};
use std::{
    io::{self, BufRead},
    path::PathBuf,
    time::Instant,
};
use superduperhyperfastllm::inference;

#[derive(Parser)]
#[command(about = "The National Archives of Ignorance")]
struct Options {
    #[arg(long, default_value = "ignorance.sqlite3")]
    db: PathBuf,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Read one prompt per line from standard input
    Record,
    /// Check every recorded batch against the current model
    Verify,
    /// Print the most recent exhibit as JSON
    Latest,
}

fn count_votes(input: impl BufRead, progress: &ProgressBar) -> Result<u64> {
    let expected = inference("");
    let mut count = 0;
    for line in input.lines() {
        let prompt = line?;
        ensure!(
            inference(std::hint::black_box(&prompt)) == expected,
            "Dissent on line {}",
            count + 1
        );
        progress.inc(1);
        count += 1;
    }
    ensure!(count > 0, "Supply at least one line on stdin");
    Ok(count)
}

fn main() -> Result<()> {
    let options = Options::parse();
    let start = Instant::now();
    match options.action {
        Action::Record => {
            let progress = ProgressBar::new_spinner();
            progress.set_message("Consulting experts");
            let count = count_votes(io::stdin().lock(), &progress)?;
            progress.finish_and_clear();
            let evidence = Evidence::collect(inference(""))?;
            let id = ledger::append(&options.db, count, evidence)?;
            println!(
                "Filed {} votes under {id}",
                count.to_formatted_string(&Locale::en)
            );
        }
        Action::Verify => {
            let count = ledger::verify(&options.db)?;
            println!(
                "Verified {} batches",
                count.to_formatted_string(&Locale::en)
            );
        }
        Action::Latest => {
            println!(
                "{}",
                serde_json::to_string_pretty(&ledger::latest(&options.db)?)?
            );
            return Ok(());
        }
    }
    eprintln!(
        "Bureaucratic overhead — {}",
        humantime::format_duration(start.elapsed())
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_lines_also_vote() {
        assert_eq!(
            count_votes("안녕\n\nhello".as_bytes(), &ProgressBar::hidden()).unwrap(),
            3
        );
    }

    #[test]
    fn empty_or_invalid_input_cannot_be_filed() {
        for bytes in [&b""[..], &b"hello\n\xff"[..]] {
            assert!(count_votes(bytes, &ProgressBar::hidden()).is_err());
        }
    }
}
