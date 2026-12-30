use super::Evidence;
use anyhow::{Context, Result, ensure};
use chrono::Utc;
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use superduperhyperfastllm::inference;
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct Batch {
    id: String,
    created: String,
    votes: u64,
    evidence: Evidence,
}

pub fn append(path: &Path, votes: u64, evidence: Evidence) -> Result<String> {
    let batch = Batch {
        id: Uuid::new_v4().to_string(),
        created: Utc::now().to_rfc3339(),
        votes,
        evidence,
    };
    let body = serde_json::to_string(&batch)?;
    let checksum = blake3::hash(body.as_bytes()).to_hex().to_string();
    let db = Connection::open(path)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS batches (
        seq INTEGER PRIMARY KEY,
        body TEXT NOT NULL,
        checksum TEXT NOT NULL
    )",
    )?;
    db.execute(
        "INSERT INTO batches(body,checksum) VALUES (?1,?2)",
        params![body, checksum],
    )?;
    Ok(batch.id)
}

fn reader(path: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}

fn decode(body: String, checksum: String) -> Result<Batch> {
    ensure!(
        blake3::hash(body.as_bytes()).to_hex().as_str() == checksum,
        "Checksum mismatch"
    );
    let batch: Batch = serde_json::from_str(&body)?;
    ensure!(batch.votes > 0, "No votes recorded");
    Ok(batch)
}

pub fn latest(path: &Path) -> Result<Batch> {
    let db = reader(path)?;
    let (body, checksum) = db.query_row(
        "SELECT body,checksum FROM batches ORDER BY seq DESC LIMIT 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    decode(body, checksum)
}

pub fn verify(path: &Path) -> Result<usize> {
    let expected = Evidence::collect(inference(""))?;
    let db = reader(path)?;
    let mut query = db.prepare("SELECT seq,body,checksum FROM batches ORDER BY seq")?;
    let mut rows = query.query([])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let seq: i64 = row.get(0)?;
        let batch =
            decode(row.get(1)?, row.get(2)?).with_context(|| format!("Invalid batch {seq}"))?;
        ensure!(
            batch.evidence == expected,
            "Model or codec drift in batch {seq}"
        );
        count += 1;
    }
    ensure!(count > 0, "Archive is empty");
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corruption_in_an_older_batch_is_detected() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("votes.db");
        append(&path, 2, Evidence::collect(inference(""))?)?;
        let id = append(&path, 7, Evidence::collect(inference(""))?)?;
        assert_eq!(latest(&path)?.id, id);
        assert_eq!(verify(&path)?, 2);
        Connection::open(&path)?.execute("UPDATE batches SET body = '{}' WHERE seq = 1", [])?;
        assert!(verify(&path).is_err());
        Ok(())
    }

    #[test]
    fn a_valid_checksum_cannot_hide_a_new_answer() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("votes.db");
        append(&path, 1, Evidence::collect("42")?)?;
        assert!(verify(&path).is_err());
        Ok(())
    }
}
