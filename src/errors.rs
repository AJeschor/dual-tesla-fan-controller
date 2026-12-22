//! Shared error types for the crate.
//!
//! The crate uses explicit, typed errors so callers can distinguish failure
//! modes and the safety layer can decide whether to fail toward cooling. This
//! module is a leaf: it must not perform I/O or depend on hardware modules.
//!
//! Hardware-facing modules (`gpu_monitor`, `hwmon`) are expected to convert
//! NVML/sysfs failures into these types at their boundary, adding context
//! (which device, which file, which operation) so logs never lose the cause.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// Errors produced while loading or validating configuration.
///
/// Configuration is validated before the control loop starts (`PROJECT_GUIDE.md`
/// §6.4 step 3). A configuration error is non-retryable and must prevent normal
/// control from starting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// A required value is missing or a field is semantically invalid.
    InvalidValue {
        /// The configuration field path, e.g. `"curve.points"`.
        field: &'static str,
        /// A human-readable reason suitable for logs and diagnostics.
        reason: String,
    },
    /// A numeric value is outside the allowed range.
    OutOfRange {
        /// The configuration field path.
        field: &'static str,
        /// The provided value rendered for display.
        value: String,
        /// The allowed range rendered for display.
        expected: &'static str,
    },
    /// The curve or another ordered collection is structurally invalid.
    InvalidCurve {
        /// A human-readable reason.
        reason: String,
    },
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue { field, reason } => {
                write!(f, "invalid configuration for `{field}`: {reason}")
            }
            Self::OutOfRange {
                field,
                value,
                expected,
            } => {
                write!(
                    f,
                    "configuration `{field}` is out of range: {value} (expected {expected})"
                )
            }
            Self::InvalidCurve { reason } => write!(f, "invalid fan curve: {reason}"),
        }
    }
}

impl Error for ConfigError {}

/// Errors produced by the pure curve evaluator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurveError {
    /// The curve has no points or cannot be evaluated.
    Invalid(ConfigError),
}

impl Display for CurveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(err) => write!(f, "{err}"),
        }
    }
}

impl Error for CurveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Invalid(err) => Some(err),
        }
    }
}

impl From<ConfigError> for CurveError {
    fn from(value: ConfigError) -> Self {
        Self::Invalid(value)
    }
}

/// A temperature sample that cannot be trusted for control.
///
/// Safety treats invalid/stale telemetry as a fault (`PROJECT_GUIDE.md` §7.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TelemetryError {
    /// A sensor/device could not be read.
    Unavailable {
        /// Stable identity label (UUID/BDF slot name); never a transient index.
        device: String,
        /// The underlying reason.
        reason: String,
    },
    /// The reading is present but not plausible for control.
    InvalidReading {
        /// Stable identity label.
        device: String,
        /// The observed value, if one was produced.
        value: String,
        /// Why the value was rejected.
        reason: String,
    },
    /// The newest valid sample is older than the configured staleness threshold.
    Stale {
        /// Stable identity label.
        device: String,
        /// Age in milliseconds.
        age_ms: u64,
        /// Configured maximum age in milliseconds.
        limit_ms: u64,
    },
}

impl Display for TelemetryError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable { device, reason } => {
                write!(f, "telemetry unavailable for {device}: {reason}")
            }
            Self::InvalidReading {
                device,
                value,
                reason,
            } => {
                write!(f, "invalid telemetry for {device} ({value}): {reason}")
            }
            Self::Stale {
                device,
                age_ms,
                limit_ms,
            } => write!(
                f,
                "stale telemetry for {device}: age {age_ms} ms exceeds limit {limit_ms} ms"
            ),
        }
    }
}

impl Error for TelemetryError {}
