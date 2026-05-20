//! JSON / JSONL → `Vec<serde_json::Value>` adapter.
//!
//! Auto-detects between a JSON array of records and JSONL (one record per
//! line). Either is fine — `.json` files tend to be arrays, `.jsonl` /
//! `.ndjson` are line-delimited.

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;

use crate::{DataError, DataSource};

#[derive(Debug, Clone)]
pub struct JsonSource {
    path: PathBuf,
}

impl JsonSource {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

#[async_trait]
impl DataSource for JsonSource {
    async fn read_all(&self) -> Result<Vec<Value>, DataError> {
        let bytes = tokio::fs::read(&self.path).await?;
        parse(&bytes)
    }
}

fn parse(bytes: &[u8]) -> Result<Vec<Value>, DataError> {
    // Try array form first.
    if let Ok(arr) = serde_json::from_slice::<Vec<Value>>(bytes) {
        return Ok(arr);
    }

    // Fall back to JSONL: each non-empty line is a record.
    let text = std::str::from_utf8(bytes)
        .map_err(|e| DataError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e)))?;

    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        out.push(serde_json::from_str(trimmed)?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[tokio::test]
    async fn reads_json_array() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("records.json");
        std::fs::write(&path, r#"[{"first_name":"Ada"},{"first_name":"Grace"}]"#).unwrap();

        let src = JsonSource::new(path);
        let records = src.read_all().await.unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[1]["first_name"], "Grace");
    }

    #[tokio::test]
    async fn reads_jsonl() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("records.jsonl");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            writeln!(f, r#"{{"first_name":"Ada"}}"#).unwrap();
            writeln!(f, r#"{{"first_name":"Grace"}}"#).unwrap();
            // Allow blank lines.
            writeln!(f).unwrap();
            writeln!(f, r#"{{"first_name":"Margaret"}}"#).unwrap();
        }

        let src = JsonSource::new(path);
        let records = src.read_all().await.unwrap();
        assert_eq!(records.len(), 3);
    }
}
