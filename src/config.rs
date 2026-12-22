//! Configuration loading and validation.
//!
//! The configuration file is TOML (see `config/README.md`). This module defines
//! the typed schema and validation rules. It performs no hardware access.
//!
//! # Status
//!
//! The schema covers the values needed by the pure/simulated parts of the
//! project (curve, safety, runtime). GPU identity and hwmon binding fields are
//! present as optional strings so real values can be recorded later; they must
//! never be invented (`PROJECT_GUIDE.md` §8.10, §11.3).
//!
//! Loading from a file is deferred until the `toml` dependency is added in the
//! stage that needs it; for now the types and validation are usable directly by
//! tests and simulation.

use crate::errors::ConfigError;
use crate::fan_curve::{CurvePoint, FanCurve};
use crate::safety::SafetyPolicy;

/// Top-level configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct AppConfig {
    /// How often to sample and evaluate, in milliseconds.
    pub poll_interval_ms: u64,
    /// Safety/fail-safe policy.
    pub safety: SafetyPolicy,
    /// Temperature-to-duty curve.
    pub curve: FanCurve,
    /// Optional GPU identity bindings (placeholders until Stage 5).
    pub gpu_a: GpuIdentity,
    /// Optional GPU identity bindings (placeholders until Stage 5).
    pub gpu_b: GpuIdentity,
}

/// Expected identity for one GPU.
///
/// All fields are optional so a config can exist before hardware inventory is
/// complete. When a field is present it must be non-empty; real values come from
/// the target machine (`[PHW-01..04]`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GpuIdentity {
    /// Human label used in logs (e.g. "P40").
    pub label: String,
    /// NVIDIA UUID (primary identity).
    pub uuid: Option<String>,
    /// PCI bus/device/function, e.g. "0000:01:00.0".
    pub pci_bdf: Option<String>,
    /// Model name as reported by NVML.
    pub model: Option<String>,
}

impl AppConfig {
    /// Returns a conservative simulation-safe default.
    ///
    /// Uses the provisional curve from `PROJECT_GUIDE.md` §5 and conservative
    /// safety defaults. Device identifiers are empty placeholders.
    #[must_use]
    pub fn simulation_default() -> Self {
        Self {
            poll_interval_ms: 2_000,
            safety: SafetyPolicy::conservative_default(),
            curve: FanCurve::provisional(),
            gpu_a: GpuIdentity {
                label: "GPU_A".to_owned(),
                uuid: None,
                pci_bdf: None,
                model: None,
            },
            gpu_b: GpuIdentity {
                label: "GPU_B".to_owned(),
                uuid: None,
                pci_bdf: None,
                model: None,
            },
        }
    }

    /// Validates the full configuration.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] for any value that would make control unsafe or
    /// ambiguous.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.poll_interval_ms == 0 {
            return Err(ConfigError::OutOfRange {
                field: "poll_interval_ms",
                value: self.poll_interval_ms.to_string(),
                expected: ">= 1",
            });
        }
        if self.poll_interval_ms > 60_000 {
            return Err(ConfigError::OutOfRange {
                field: "poll_interval_ms",
                value: self.poll_interval_ms.to_string(),
                expected: "<= 60000 (unusually long; confirm intent)",
            });
        }
        if self.safety.stale_after_ms == 0 {
            return Err(ConfigError::OutOfRange {
                field: "safety.stale_after_ms",
                value: self.safety.stale_after_ms.to_string(),
                expected: ">= 1",
            });
        }
        if self.safety.min_duty_percent > self.safety.max_duty_percent {
            return Err(ConfigError::OutOfRange {
                field: "safety.min_duty_percent",
                value: self.safety.min_duty_percent.to_string(),
                expected: "<= safety.max_duty_percent",
            });
        }
        if self.safety.fail_safe_duty_percent < self.safety.min_duty_percent
            || self.safety.fail_safe_duty_percent > 100
        {
            return Err(ConfigError::OutOfRange {
                field: "safety.fail_safe_duty_percent",
                value: self.safety.fail_safe_duty_percent.to_string(),
                expected: ">= safety.min_duty_percent and <= 100",
            });
        }

        // Curve must be valid and compatible with safety limits.
        self.curve.validate()?;
        if self.curve.min_duty_percent() < self.safety.min_duty_percent {
            return Err(ConfigError::OutOfRange {
                field: "curve.min_duty_percent",
                value: self.curve.min_duty_percent().to_string(),
                expected: ">= safety.min_duty_percent",
            });
        }
        if self.curve.max_duty_percent() > self.safety.max_duty_percent {
            return Err(ConfigError::OutOfRange {
                field: "curve.max_duty_percent",
                value: self.curve.max_duty_percent().to_string(),
                expected: "<= safety.max_duty_percent",
            });
        }

        validate_gpu_identity(&self.gpu_a, "gpu_a")?;
        validate_gpu_identity(&self.gpu_b, "gpu_b")?;
        if !self.gpu_a.label.is_empty() && self.gpu_a.label == self.gpu_b.label {
            return Err(ConfigError::InvalidValue {
                field: "gpu_a/gpu_b.label",
                reason: "GPU labels must be distinct".to_owned(),
            });
        }
        if let (Some(a), Some(b)) = (&self.gpu_a.uuid, &self.gpu_b.uuid) {
            if a == b {
                return Err(ConfigError::InvalidValue {
                    field: "gpu_a/gpu_b.uuid",
                    reason: "GPU UUIDs must be distinct".to_owned(),
                });
            }
        }
        if let (Some(a), Some(b)) = (&self.gpu_a.pci_bdf, &self.gpu_b.pci_bdf) {
            if a == b {
                return Err(ConfigError::InvalidValue {
                    field: "gpu_a/gpu_b.pci_bdf",
                    reason: "GPU PCI BDFs must be distinct".to_owned(),
                });
            }
        }

        Ok(())
    }

    /// Convenience: build the curve from raw points.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if validation fails.
    pub fn curve_from_points(
        points: Vec<(f64, u8)>,
        min_duty_percent: u8,
        max_duty_percent: u8,
    ) -> Result<FanCurve, ConfigError> {
        let curve = FanCurve::new(
            points
                .into_iter()
                .map(|(temp_c, duty_percent)| CurvePoint::new(temp_c, duty_percent))
                .collect(),
            min_duty_percent,
            max_duty_percent,
        );
        curve.validate()?;
        Ok(curve)
    }
}

fn validate_gpu_identity(id: &GpuIdentity, field: &'static str) -> Result<(), ConfigError> {
    if id.label.trim().is_empty() {
        return Err(ConfigError::InvalidValue {
            field,
            reason: "label must not be empty".to_owned(),
        });
    }
    for (name, value) in [
        ("uuid", id.uuid.as_deref()),
        ("pci_bdf", id.pci_bdf.as_deref()),
        ("model", id.model.as_deref()),
    ] {
        if let Some(v) = value {
            if v.trim().is_empty() {
                return Err(ConfigError::InvalidValue {
                    field,
                    reason: format!("{name} must not be empty when present"),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_default_is_valid() {
        let cfg = AppConfig::simulation_default();
        cfg.validate().expect("default config must validate");
    }

    #[test]
    fn rejects_zero_poll_interval() {
        let mut cfg = AppConfig::simulation_default();
        cfg.poll_interval_ms = 0;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_duplicate_gpu_uuid() {
        let mut cfg = AppConfig::simulation_default();
        cfg.gpu_a.uuid = Some("GPU-UUID".to_owned());
        cfg.gpu_b.uuid = Some("GPU-UUID".to_owned());
        let err = cfg.validate().unwrap_err();
        assert!(matches!(
            err,
            ConfigError::InvalidValue {
                field: "gpu_a/gpu_b.uuid",
                ..
            }
        ));
    }

    #[test]
    fn rejects_empty_label() {
        let mut cfg = AppConfig::simulation_default();
        cfg.gpu_a.label = "  ".to_owned();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn rejects_fail_safe_below_min() {
        let mut cfg = AppConfig::simulation_default();
        cfg.safety.min_duty_percent = 40;
        cfg.safety.fail_safe_duty_percent = 35;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn curve_must_fit_safety_limits() {
        let mut cfg = AppConfig::simulation_default();
        cfg.safety.min_duty_percent = 50; // but curve starts at 35
        let err = cfg.validate().unwrap_err();
        assert!(matches!(
            err,
            ConfigError::OutOfRange {
                field: "curve.min_duty_percent",
                ..
            }
        ));
    }
}
