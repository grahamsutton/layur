//! layur-data — pluggable data-source adapters.
//!
//! A [`DataSource`] yields a stream of records (each a `serde_json::Value`)
//! that the compositor binds against a template. Phase 0 ships CSV and JSON
//! file adapters; Postgres, S3 manifests, and streaming JSONL land in
//! later phases via the same trait.

use std::path::Path;

use async_trait::async_trait;
use thiserror::Error;

mod csv_source;
mod json_source;

pub use csv_source::CsvSource;
pub use json_source::JsonSource;

/// A source of records to drive a render job.
#[async_trait]
pub trait DataSource: Send + Sync {
    /// Read all records into memory. Suitable for small batches (CSVs of a
    /// few thousand rows). For multi-million-record VDP jobs, Phase 1 adds
    /// a streaming alternative.
    async fn read_all(&self) -> Result<Vec<serde_json::Value>, DataError>;
}

#[derive(Debug, Error)]
pub enum DataError {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("CSV parse: {0}")]
    Csv(#[from] csv::Error),

    #[error("JSON parse: {0}")]
    Json(#[from] serde_json::Error),

    #[error("unsupported data source extension `{0}`")]
    Unsupported(String),
}

/// Dispatch a path to the right adapter based on its extension.
pub fn data_source_for_path(path: &Path) -> Result<Box<dyn DataSource>, DataError> {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("csv") => Ok(Box::new(CsvSource::new(path.to_path_buf()))),
        Some("json" | "jsonl" | "ndjson") => Ok(Box::new(JsonSource::new(path.to_path_buf()))),
        Some(other) => Err(DataError::Unsupported(other.to_string())),
        None => Err(DataError::Unsupported("(no extension)".into())),
    }
}
