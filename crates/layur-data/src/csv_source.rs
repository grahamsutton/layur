//! CSV → `Vec<serde_json::Value>` adapter.
//!
//! Header row becomes object keys. All values are kept as strings — the
//! compositor's expression DSL can coerce them, and downstream code that
//! needs numbers should bind them via `int(record.foo)` / `double(...)`.

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::{Map, Value};

use crate::{DataError, DataSource};

#[derive(Debug, Clone)]
pub struct CsvSource {
    path: PathBuf,
}

impl CsvSource {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

#[async_trait]
impl DataSource for CsvSource {
    async fn read_all(&self) -> Result<Vec<Value>, DataError> {
        let path = self.path.clone();
        // CSV reading is blocking I/O — push to a blocking task to keep the runtime healthy.
        tokio::task::spawn_blocking(move || -> Result<Vec<Value>, DataError> {
            let mut rdr = csv::Reader::from_path(&path)?;
            let headers = rdr.headers()?.clone();
            let mut out = Vec::new();
            for record in rdr.records() {
                let record = record?;
                let mut obj = Map::new();
                for (i, header) in headers.iter().enumerate() {
                    let cell = record.get(i).unwrap_or_default().to_string();
                    obj.insert(header.to_string(), Value::String(cell));
                }
                out.push(Value::Object(obj));
            }
            Ok(out)
        })
        .await
        .map_err(|e| DataError::Io(std::io::Error::other(e)))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[tokio::test]
    async fn reads_simple_csv() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("people.csv");
        {
            let mut f = std::fs::File::create(&path).unwrap();
            writeln!(f, "first_name,last_name,eligible").unwrap();
            writeln!(f, "Ada,Lovelace,true").unwrap();
            writeln!(f, "Grace,Hopper,false").unwrap();
        }

        let src = CsvSource::new(path);
        let records = src.read_all().await.unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["first_name"], "Ada");
        assert_eq!(records[1]["last_name"], "Hopper");
    }
}
