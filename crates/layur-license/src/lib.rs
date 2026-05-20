//! layur-license — offline-verifiable, time-bounded license tokens.
//!
//! Verification is **fully offline** — air-gap-compatible by construction.
//! Tokens are PASETO v4.public (Ed25519-signed JSON payloads); the vendor
//! holds the private key, the binary embeds the public key.
//!
//! Both `layur-cli` and `layur-server` gate startup through this crate from
//! day one, so license logic is load-bearing rather than retrofit.
//!
//! ## Lifecycle states
//!
//! - **Active** — `not_before ≤ now < expires_at`. Full functionality.
//! - **Warning** — within 60 days of `expires_at`. Banner / stderr nag.
//! - **Grace** — `expires_at ≤ now < expires_at + grace_period`. Read-only.
//! - **Expired** — past grace. No new render jobs.
//! - **Tampered** — clock rollback or signature invalid. Hard refuse.
//!
//! See the project plan for the full design.

mod claims;
mod state;
mod verify;

pub use claims::Claims;
pub use state::{last_seen, LicenseState, Lifecycle};
pub use verify::{verify_token, VENDOR_PUBLIC_KEY_HEX};

/// A license that has been verified and is currently usable
/// (Active or Grace). Held as a token by callers that need to gate work
/// on a valid license — pass `&ActiveLicense` rather than re-verifying.
#[derive(Debug, Clone)]
pub struct ActiveLicense {
    claims: Claims,
    state: LicenseState,
}

impl ActiveLicense {
    pub(crate) const fn new(claims: Claims, state: LicenseState) -> Self {
        Self { claims, state }
    }

    pub const fn state(&self) -> LicenseState {
        self.state
    }

    pub const fn claims(&self) -> &Claims {
        &self.claims
    }

    /// Returns `Ok(())` if the active license includes the named feature
    /// (e.g. `"pdf-x4"`, `"ai"`, `"sso"`), or a [`LicenseError::FeatureNotLicensed`]
    /// otherwise.
    pub fn require_feature(&self, feature: &str) -> Result<(), LicenseError> {
        if feature == "core" {
            // The `core` capability is implicit — covered by any valid license.
            return Ok(());
        }
        if self.claims.features.iter().any(|f| f == feature) {
            Ok(())
        } else {
            Err(LicenseError::FeatureNotLicensed {
                feature: feature.to_string(),
            })
        }
    }

    /// True when this license is in Grace: existing in-flight work may
    /// finish, but new render jobs should be rejected by the server.
    pub const fn is_grace(&self) -> bool {
        matches!(self.state, LicenseState::Grace)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LicenseError {
    #[error("no license file found at `{path}` (set LAYUR_LICENSE_FILE)")]
    NotFound { path: String },

    #[error("license file I/O: {0}")]
    Io(#[from] std::io::Error),

    #[error("license signature verification failed")]
    InvalidSignature,

    #[error("license malformed: {0}")]
    Malformed(String),

    #[error("license is for product `{found}`, expected `layur`")]
    WrongProduct { found: String },

    #[error("license is for version range `{min}`..`{max}`, this binary is `{actual}`")]
    WrongVersion {
        min: String,
        max: String,
        actual: String,
    },

    #[error("license has not yet started (not_before is in the future)")]
    NotYetActive,

    #[error("license has fully expired and grace period is over")]
    Expired,

    #[error("license has been tampered with: {0}")]
    Tampered(String),

    #[error("feature `{feature}` is not included in the active license")]
    FeatureNotLicensed { feature: String },
}
