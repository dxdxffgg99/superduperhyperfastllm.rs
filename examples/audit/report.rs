use anyhow::{Result, ensure};
use chrono::Utc;
use itertools::Itertools;
use rayon::prelude::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use superduperhyperfastllm::inference;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
use uuid::Uuid;

#[derive(Serialize)]
pub struct Report {
    pub session: String,
    pub timestamp: String,
    pub replicas: u32,
    pub answer: &'static str,
    pub bytes: usize,
    pub graphemes: usize,
    pub columns: usize,
    pub sha256: String,
    pub blake3: String,
}

impl Report {
    pub fn collect(prompt: &str, replicas: u32) -> Result<Self> {
        let votes: Vec<_> = (0..replicas)
            .into_par_iter()
            .map(|_| inference(std::hint::black_box(prompt)))
            .collect();
        let answer = unanimous(&votes)?;
        Ok(Self {
            session: Uuid::new_v4().to_string(),
            timestamp: Utc::now().to_rfc3339(),
            replicas,
            answer,
            bytes: answer.len(),
            graphemes: answer.graphemes(true).count(),
            columns: answer.width(),
            sha256: hex::encode(Sha256::digest(answer)),
            blake3: blake3::hash(answer.as_bytes()).to_hex().to_string(),
        })
    }
}

fn unanimous(votes: &[&'static str]) -> Result<&'static str> {
    ensure!(!votes.is_empty(), "The committee is empty");
    let counts = votes.iter().copied().counts();
    ensure!(
        counts.len() == 1,
        "Unexpected diversity of thought: {counts:?}"
    );
    Ok(votes[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_not_consensus() {
        assert!(unanimous(&[]).is_err());
    }

    #[test]
    fn a_single_dissenter_blocks_publication() {
        assert!(unanimous(&["idontknow", "idontknow", "42"]).is_err());
    }
}
