//! Lifecycle state machine for license verification.
//!
//! Split from token parsing so it can be tested without manipulating the
//! system clock or constructing real PASETO tokens.

use std::path::Path;

use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use tracing::warn;

use crate::{ActiveLicense, Claims, LicenseError};

/// Per the project plan: pre-expiry warning window.
const WARNING_WINDOW_DAYS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicenseState {
    Active,
    Warning,
    Grace,
    Expired,
    Tampered,
}

/// Drives license loading + state evaluation.
///
/// Typical usage at process start:
///
/// ```ignore
/// let lifecycle = layur_license::Lifecycle::load_from_env()?;
/// lifecycle.warn_if_near_expiry();
/// let license = lifecycle.require_active_or_grace()?;
/// ```
#[derive(Debug)]
pub struct Lifecycle {
    claims: Claims,
    state: LicenseState,
}

impl Lifecycle {
    /// Construct a [`Lifecycle`] directly from claims and an instant — the
    /// path the test suite uses. Production code goes through
    /// [`Self::load_from_env`].
    ///
    /// Returns the state derived from the claims at `now`. `last_seen_at`
    /// is checked against `now`: a clock that has moved backwards is treated
    /// as Tampered.
    pub fn evaluate_from_claims(
        claims: Claims,
        now: OffsetDateTime,
        last_seen_at: Option<OffsetDateTime>,
    ) -> Result<Self, LicenseError> {
        if claims.product != "layur" {
            return Err(LicenseError::WrongProduct {
                found: claims.product.clone(),
            });
        }

        if let Some(seen) = last_seen_at {
            if now + Duration::seconds(1) < seen {
                return Err(LicenseError::Tampered(
                    "system clock has moved backwards".to_string(),
                ));
            }
        }

        let state = if now < claims.not_before {
            return Err(LicenseError::NotYetActive);
        } else if now < claims.expires_at - Duration::days(WARNING_WINDOW_DAYS) {
            LicenseState::Active
        } else if now < claims.expires_at {
            LicenseState::Warning
        } else if now < claims.expires_at + Duration::days(i64::from(claims.grace_period_days)) {
            LicenseState::Grace
        } else {
            LicenseState::Expired
        };

        Ok(Self { claims, state })
    }

    /// Load the configured license file, verify it, and evaluate its
    /// current state. Hard-fails on Expired or Tampered.
    ///
    /// The path is read from `LAYUR_LICENSE_FILE` if set, else
    /// `/etc/layur/license.paseto`. To override programmatically, use
    /// [`Self::load_from_path`].
    pub fn load_from_env() -> Result<Self, LicenseError> {
        let path = std::env::var("LAYUR_LICENSE_FILE")
            .unwrap_or_else(|_| "/etc/layur/license.paseto".to_string());
        Self::load_from_path(Path::new(&path))
    }

    /// Like [`Self::load_from_env`] but takes the license path explicitly.
    pub fn load_from_path(path: &Path) -> Result<Self, LicenseError> {
        #[cfg(feature = "dev-unsigned-bypass")]
        {
            if std::env::var("LAYUR_LICENSE_DEV_BYPASS").is_ok() {
                warn!(
                    "LAYUR_LICENSE_DEV_BYPASS active — running with synthetic dev license. \
                     This feature is gated by `dev-unsigned-bypass` and must not be enabled \
                     in production release builds."
                );
                return Ok(dev_bypass_lifecycle());
            }
        }

        if !path.exists() {
            return Err(LicenseError::NotFound {
                path: path.display().to_string(),
            });
        }

        let token = std::fs::read_to_string(path)?;
        let claims = crate::verify::verify_token(token.trim())?;

        let now = OffsetDateTime::now_utc();
        let last_seen = last_seen::load(path).ok();

        let lifecycle = Self::evaluate_from_claims(claims, now, last_seen)?;

        // Persist the new last-seen marker so a future clock rollback is detected.
        let _ = last_seen::store(path, now);

        Ok(lifecycle)
    }

    pub const fn state(&self) -> LicenseState {
        self.state
    }

    pub const fn claims(&self) -> &Claims {
        &self.claims
    }

    /// Log a stderr warning if the license is in the warning or grace window.
    pub fn warn_if_near_expiry(&self) {
        match self.state {
            LicenseState::Warning => {
                let days = (self.claims.expires_at - OffsetDateTime::now_utc()).whole_days();
                warn!(
                    days_remaining = days,
                    expires_at = %self.claims.expires_at,
                    "layur license expires soon — please renew"
                );
            }
            LicenseState::Grace => {
                warn!(
                    expires_at = %self.claims.expires_at,
                    "layur license has expired — running in read-only grace period. \
                     New render jobs are rejected until the license is renewed."
                );
            }
            _ => {}
        }
    }

    /// Consume the lifecycle and return an [`ActiveLicense`] if the
    /// current state is Active, Warning, or Grace. Refuses Expired and
    /// Tampered.
    pub fn require_active_or_grace(self) -> Result<ActiveLicense, LicenseError> {
        match self.state {
            LicenseState::Active | LicenseState::Warning | LicenseState::Grace => {
                Ok(ActiveLicense::new(self.claims, self.state))
            }
            LicenseState::Expired => Err(LicenseError::Expired),
            LicenseState::Tampered => Err(LicenseError::Tampered("see logs".to_string())),
        }
    }

    /// Strict variant that refuses Grace as well — used by interactive
    /// commands where read-only is not useful.
    pub fn require_active(self) -> Result<ActiveLicense, LicenseError> {
        match self.state {
            LicenseState::Active | LicenseState::Warning => {
                Ok(ActiveLicense::new(self.claims, self.state))
            }
            LicenseState::Grace => Err(LicenseError::Expired),
            LicenseState::Expired => Err(LicenseError::Expired),
            LicenseState::Tampered => Err(LicenseError::Tampered("see logs".to_string())),
        }
    }
}

#[cfg(feature = "dev-unsigned-bypass")]
fn dev_bypass_lifecycle() -> Lifecycle {
    use crate::claims::{Customer, VersionRange};
    let now = OffsetDateTime::now_utc();
    let claims = Claims {
        license_id: "DEV-BYPASS".to_string(),
        customer: Customer {
            id: "dev".into(),
            name: "Local Dev".into(),
            contact: "dev@localhost".into(),
        },
        product: "layur".to_string(),
        product_version_range: VersionRange {
            min: "0.0.0".into(),
            max: "999.0.0".into(),
        },
        issued_at: now,
        not_before: now - Duration::hours(1),
        expires_at: now + Duration::days(365),
        grace_period_days: 30,
        seats: None,
        annual_record_quota: None,
        features: vec!["pro".into(), "ai".into(), "sso".into(), "pdf-x4".into()],
        deployment: "self-hosted".into(),
        machine_binding: None,
    };
    Lifecycle {
        claims,
        state: LicenseState::Active,
    }
}

/// Persisted "last seen" timestamp, used to detect clock rollback tampering.
///
/// Stored alongside the license file: if the license is at
/// `/etc/layur/license.paseto`, the marker is at
/// `/etc/layur/license.paseto.last_seen.json`.
pub mod last_seen {
    use std::path::{Path, PathBuf};

    use time::OffsetDateTime;

    use super::Deserialize;
    use super::Serialize;

    #[derive(Debug, Serialize, Deserialize)]
    struct Marker {
        #[serde(with = "time::serde::rfc3339")]
        at: OffsetDateTime,
    }

    fn marker_path(license_path: &Path) -> PathBuf {
        let mut p = license_path.as_os_str().to_owned();
        p.push(".last_seen.json");
        PathBuf::from(p)
    }

    pub fn load(license_path: &Path) -> Result<OffsetDateTime, std::io::Error> {
        let bytes = std::fs::read(marker_path(license_path))?;
        let parsed: Marker = serde_json::from_slice(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(parsed.at)
    }

    pub fn store(license_path: &Path, at: OffsetDateTime) -> Result<(), std::io::Error> {
        let m = Marker { at };
        let body = serde_json::to_vec(&m)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(marker_path(license_path), body)
    }
}

// ---------------------------------------------------------------------------
// Tests — the state machine in isolation, no PASETO and no filesystem.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claims::{Customer, VersionRange};
    use time::macros::datetime;

    fn make_claims(not_before: OffsetDateTime, expires_at: OffsetDateTime) -> Claims {
        Claims {
            license_id: "01HX0000000000000000000000".into(),
            customer: Customer {
                id: "acme".into(),
                name: "Acme".into(),
                contact: "ops@acme.example".into(),
            },
            product: "layur".into(),
            product_version_range: VersionRange {
                min: "0.0.0".into(),
                max: "1.x".into(),
            },
            issued_at: not_before,
            not_before,
            expires_at,
            grace_period_days: 30,
            seats: Some(25),
            annual_record_quota: Some(1_000_000),
            features: vec!["pro".into(), "ai".into(), "pdf-x4".into()],
            deployment: "self-hosted".into(),
            machine_binding: None,
        }
    }

    #[test]
    fn active_state_when_well_inside_term() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2029-01-01 00:00:00 UTC);
        let now = datetime!(2026-06-01 00:00:00 UTC);

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        assert_eq!(lc.state(), LicenseState::Active);
    }

    #[test]
    fn warning_state_within_60_day_pre_expiry_window() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2026-06-01 00:00:00 UTC);
        let now = datetime!(2026-05-15 00:00:00 UTC); // ~17 days before expiry

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        assert_eq!(lc.state(), LicenseState::Warning);
    }

    #[test]
    fn grace_state_after_expiry_within_30_days() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2026-06-01 00:00:00 UTC);
        let now = datetime!(2026-06-15 00:00:00 UTC); // 14 days past expiry

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        assert_eq!(lc.state(), LicenseState::Grace);
    }

    #[test]
    fn expired_state_after_grace_period() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2026-06-01 00:00:00 UTC);
        let now = datetime!(2026-08-01 00:00:00 UTC); // 60+ days past expiry

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        assert_eq!(lc.state(), LicenseState::Expired);
    }

    #[test]
    fn clock_rollback_detected_as_tampered() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2029-01-01 00:00:00 UTC);
        let now = datetime!(2026-06-01 00:00:00 UTC);
        let last_seen = datetime!(2026-09-01 00:00:00 UTC); // Future > now

        let err = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, Some(last_seen))
            .unwrap_err();
        assert!(matches!(err, LicenseError::Tampered(_)));
    }

    #[test]
    fn not_yet_active_when_before_not_before() {
        let issue = datetime!(2027-01-01 00:00:00 UTC);
        let expiry = datetime!(2029-01-01 00:00:00 UTC);
        let now = datetime!(2026-06-01 00:00:00 UTC);

        let err =
            Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap_err();
        assert!(matches!(err, LicenseError::NotYetActive));
    }

    #[test]
    fn wrong_product_rejected() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2029-01-01 00:00:00 UTC);
        let now = datetime!(2026-06-01 00:00:00 UTC);

        let mut c = make_claims(issue, expiry);
        c.product = "indesign-server".into();
        let err = Lifecycle::evaluate_from_claims(c, now, None).unwrap_err();
        assert!(matches!(err, LicenseError::WrongProduct { .. }));
    }

    #[test]
    fn feature_gate_works_for_known_and_unknown_features() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2029-01-01 00:00:00 UTC);
        let now = datetime!(2026-06-01 00:00:00 UTC);

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        let license = lc.require_active_or_grace().unwrap();

        license.require_feature("pdf-x4").unwrap();
        license.require_feature("ai").unwrap();
        license.require_feature("core").unwrap(); // implicit

        let err = license.require_feature("sso").unwrap_err();
        assert!(matches!(err, LicenseError::FeatureNotLicensed { .. }));
    }

    #[test]
    fn grace_rejected_by_require_active_but_accepted_by_require_active_or_grace() {
        let issue = datetime!(2026-01-01 00:00:00 UTC);
        let expiry = datetime!(2026-06-01 00:00:00 UTC);
        let now = datetime!(2026-06-15 00:00:00 UTC); // in grace

        let lc = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None).unwrap();
        assert_eq!(lc.state(), LicenseState::Grace);

        let strict = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None)
            .unwrap()
            .require_active();
        assert!(matches!(strict, Err(LicenseError::Expired)));

        let lenient = Lifecycle::evaluate_from_claims(make_claims(issue, expiry), now, None)
            .unwrap()
            .require_active_or_grace();
        assert!(lenient.is_ok());
        assert!(lenient.unwrap().is_grace());
    }
}
