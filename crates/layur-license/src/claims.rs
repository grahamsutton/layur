//! The signed payload of a layur license token.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub license_id: String,
    pub customer: Customer,
    pub product: String,
    pub product_version_range: VersionRange,

    #[serde(with = "time::serde::rfc3339")]
    pub issued_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub not_before: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,

    /// Read-only window after `expires_at` during which existing in-flight
    /// jobs may finish but new render jobs are rejected.
    #[serde(default = "default_grace_days")]
    pub grace_period_days: u32,

    #[serde(default)]
    pub seats: Option<u32>,

    /// Sliding-12-month batch render quota. `None` = unlimited.
    #[serde(default)]
    pub annual_record_quota: Option<u64>,

    /// Feature flags gating runtime capabilities (e.g. `"ai"`, `"sso"`, `"pdf-x4"`).
    #[serde(default)]
    pub features: Vec<String>,

    #[serde(default = "default_deployment")]
    pub deployment: String,

    /// Optional machine fingerprint pin. Not set by default — enterprises hate it.
    #[serde(default)]
    pub machine_binding: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: String,
    pub name: String,
    pub contact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionRange {
    pub min: String,
    pub max: String,
}

const fn default_grace_days() -> u32 {
    30
}

fn default_deployment() -> String {
    "self-hosted".to_string()
}
