//! Safety interlocks, fail-safe behaviour, and limits.
//!
//! This module is **pure policy**: it classifies faults and decides the next
//! duty. It performs no I/O and does not write to hardware. The controller
//! (`fan_controller`) is responsible for carrying out the decision through a
//! positively identified, writable actuator (see `PROJECT_GUIDE.md` §7).
//!
//! # Invariants encoded here
//!
//! - **S1**: normal control uses the hottest valid GPU temperature.
//! - **S2**: stale telemetry is never used for normal control.
//! - **S3**: duty requests are clamped to configured limits.
//! - **S5**: loss of trustworthy telemetry fails toward cooling.
//! - **S11**: fault transitions are representable as explicit decisions.
//!
//! Invariants that require real I/O (S4 positive identification, S6 logging of
//! requested/accepted/verified, S7 tach limits, S9/S10 lifecycle) are enforced by
//! the controller/hwmon/logging layers and documented in `docs/SAFETY.md`.

use crate::errors::TelemetryError;

/// A validated temperature sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemperatureSample {
    /// Temperature in degrees Celsius.
    pub temp_c: f64,
    /// Monotonic sample age in milliseconds at the time of evaluation.
    pub age_ms: u64,
}

/// Result of evaluating telemetry for one GPU.
#[derive(Debug, Clone, PartialEq)]
pub enum GpuTelemetry {
    /// A fresh, plausible sample.
    Ok(TemperatureSample),
    /// No trustworthy sample is available.
    Fault(TelemetryError),
}

/// Safety limits and fail-safe policy.
///
/// These values come from validated configuration. `fail_safe_duty_percent` is
/// the duty requested when control cannot trust its inputs (`[PDEC-09]` default
/// assumption: 100%).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafetyPolicy {
    /// Maximum acceptable sample age in milliseconds (`[PDEC-05]`, unresolved).
    pub stale_after_ms: u64,
    /// Duty to request when a fail-safe condition is active.
    pub fail_safe_duty_percent: u8,
    /// Minimum duty allowed for normal (non-fail-safe) control.
    pub min_duty_percent: u8,
    /// Maximum duty allowed for normal control.
    pub max_duty_percent: u8,
    /// If true, a single missing/invalid GPU forces fail-safe rather than
    /// degraded single-GPU control (`[PDEC-08]`, ASSUMED default: true).
    pub fail_safe_on_single_gpu_fault: bool,
}

impl SafetyPolicy {
    /// A conservative default used only for tests and simulation scaffolding.
    ///
    /// Real deployments must load policy from validated configuration; this
    /// default exists to make the fail-safe path easy to exercise.
    #[must_use]
    pub const fn conservative_default() -> Self {
        Self {
            stale_after_ms: 5_000,
            fail_safe_duty_percent: 100,
            min_duty_percent: 35,
            max_duty_percent: 100,
            fail_safe_on_single_gpu_fault: true,
        }
    }
}

/// The safety decision for one control iteration.
#[derive(Debug, Clone, PartialEq)]
pub struct SafetyDecision {
    /// Duty to request (already clamped to policy limits / fail-safe).
    pub duty_percent: u8,
    /// Whether the controller is in fail-safe mode.
    pub fail_safe: bool,
    /// Human-readable reasons; empty when operating normally.
    pub reasons: Vec<String>,
}

impl SafetyDecision {
    fn normal(duty_percent: u8) -> Self {
        Self {
            duty_percent,
            fail_safe: false,
            reasons: Vec::new(),
        }
    }

    fn fail_safe(duty_percent: u8, reasons: Vec<String>) -> Self {
        Self {
            duty_percent,
            fail_safe: true,
            reasons,
        }
    }
}

/// Clamps a duty to the policy's normal operating range.
#[must_use]
pub const fn clamp_normal_duty(policy: &SafetyPolicy, duty_percent: u8) -> u8 {
    let min = policy.min_duty_percent;
    let max = policy.max_duty_percent;
    if duty_percent < min {
        min
    } else if duty_percent > max {
        max
    } else {
        duty_percent
    }
}

/// Evaluates one GPU sample for freshness and plausibility.
///
/// This does not perform I/O; it applies policy to data already collected.
#[must_use]
pub fn evaluate_sample(
    device: &str,
    sample: &TemperatureSample,
    policy: &SafetyPolicy,
) -> GpuTelemetry {
    if !sample.temp_c.is_finite() {
        return GpuTelemetry::Fault(TelemetryError::InvalidReading {
            device: device.to_owned(),
            value: sample.temp_c.to_string(),
            reason: "temperature is not finite".to_owned(),
        });
    }
    // Plausibility bounds: below absolute zero or above a physically absurd GPU
    // temperature is treated as invalid. Real limits are tighter and belong in
    // config; this catches corrupted readings.
    if !(-40.0..=150.0).contains(&sample.temp_c) {
        return GpuTelemetry::Fault(TelemetryError::InvalidReading {
            device: device.to_owned(),
            value: format!("{:.1}", sample.temp_c),
            reason: "temperature outside plausible range (-40..=150 C)".to_owned(),
        });
    }
    if sample.age_ms > policy.stale_after_ms {
        return GpuTelemetry::Fault(TelemetryError::Stale {
            device: device.to_owned(),
            age_ms: sample.age_ms,
            limit_ms: policy.stale_after_ms,
        });
    }
    GpuTelemetry::Ok(*sample)
}

/// Decides the duty for a control iteration.
///
/// `gpu_a`/`gpu_b` are the evaluated telemetry states for the two GPUs.
/// `curve_duty` is the duty the curve requested for the control temperature; it
/// is only used when both GPUs are trustworthy.
///
/// The function returns a fail-safe decision when any required telemetry is
/// missing/invalid/stale (per policy), or when `curve_duty` is absent.
#[must_use]
pub fn decide(
    policy: &SafetyPolicy,
    gpu_a: &GpuTelemetry,
    gpu_b: &GpuTelemetry,
    curve_duty: Option<u8>,
) -> SafetyDecision {
    let mut faults: Vec<String> = Vec::new();

    let temp_a = match gpu_a {
        GpuTelemetry::Ok(sample) => Some(sample.temp_c),
        GpuTelemetry::Fault(err) => {
            faults.push(err.to_string());
            None
        }
    };
    let temp_b = match gpu_b {
        GpuTelemetry::Ok(sample) => Some(sample.temp_c),
        GpuTelemetry::Fault(err) => {
            faults.push(err.to_string());
            None
        }
    };

    let fail_safe_duty = policy
        .fail_safe_duty_percent
        .clamp(policy.min_duty_percent, 100);

    // S5/S2: no trustworthy telemetry for a required GPU => fail-safe.
    let trustworthy = match (temp_a, temp_b) {
        (Some(_), Some(_)) => true,
        (Some(_), None) | (None, Some(_)) => !policy.fail_safe_on_single_gpu_fault,
        (None, None) => false,
    };

    if !trustworthy {
        if faults.is_empty() {
            faults.push("telemetry missing".to_owned());
        }
        return SafetyDecision::fail_safe(fail_safe_duty, faults);
    }

    // Both (or the allowed single) temperatures are valid; compute control temp.
    let control_temp = match (temp_a, temp_b) {
        (Some(a), Some(b)) => a.max(b),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (None, None) => {
            return SafetyDecision::fail_safe(fail_safe_duty, faults);
        }
    };

    let Some(duty) = curve_duty else {
        faults.push(format!(
            "no curve duty available for control temperature {:.1} C",
            control_temp
        ));
        return SafetyDecision::fail_safe(fail_safe_duty, faults);
    };

    let clamped = clamp_normal_duty(policy, duty);
    if faults.is_empty() {
        SafetyDecision::normal(clamped)
    } else {
        // Degraded-but-allowed path (only when fail_safe_on_single_gpu_fault is
        // false). Keep the fault visible in the decision.
        faults.push("degraded mode: controlling from one GPU".to_owned());
        SafetyDecision {
            duty_percent: clamped,
            fail_safe: false,
            reasons: faults,
        }
    }
}

/// Selects the control temperature from two valid samples (S1).
///
/// Returns `None` when neither sample is present.
#[must_use]
pub fn control_temperature(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> SafetyPolicy {
        SafetyPolicy::conservative_default()
    }

    fn ok(temp_c: f64, age_ms: u64) -> GpuTelemetry {
        GpuTelemetry::Ok(TemperatureSample { temp_c, age_ms })
    }

    fn fault(device: &str) -> GpuTelemetry {
        GpuTelemetry::Fault(TelemetryError::Unavailable {
            device: device.to_owned(),
            reason: "gone".to_owned(),
        })
    }

    #[test]
    fn control_temperature_uses_max() {
        assert_eq!(control_temperature(Some(50.0), Some(60.0)), Some(60.0));
        assert_eq!(control_temperature(Some(60.0), Some(50.0)), Some(60.0));
        assert_eq!(control_temperature(Some(55.0), None), Some(55.0));
        assert_eq!(control_temperature(None, None), None);
    }

    #[test]
    fn normal_path_returns_curve_duty_clamped() {
        let p = policy();
        let d = decide(&p, &ok(55.0, 0), &ok(50.0, 100), Some(75));
        assert_eq!(d, SafetyDecision::normal(75));
    }

    #[test]
    fn stale_sample_forces_fail_safe() {
        let p = policy();
        let stale = evaluate_sample(
            "P40",
            &TemperatureSample {
                temp_c: 50.0,
                age_ms: 9_999,
            },
            &p,
        );
        let d = decide(&p, &stale, &ok(50.0, 0), Some(40));
        assert!(d.fail_safe);
        assert_eq!(d.duty_percent, 100);
        assert!(d.reasons.iter().any(|r| r.contains("stale")));
    }

    #[test]
    fn invalid_reading_forces_fail_safe() {
        let p = policy();
        let bad = evaluate_sample(
            "P40",
            &TemperatureSample {
                temp_c: f64::NAN,
                age_ms: 0,
            },
            &p,
        );
        let d = decide(&p, &bad, &ok(50.0, 0), Some(40));
        assert!(d.fail_safe);
        assert_eq!(d.duty_percent, 100);
    }

    #[test]
    fn missing_gpu_forces_fail_safe_by_default() {
        let p = policy(); // fail_safe_on_single_gpu_fault = true
        let d = decide(&p, &fault("GPU_A"), &ok(50.0, 0), Some(40));
        assert!(d.fail_safe);
        assert_eq!(d.duty_percent, 100);
    }

    #[test]
    fn degraded_mode_allows_one_gpu_when_policy_permits() {
        let mut p = policy();
        p.fail_safe_on_single_gpu_fault = false;
        let d = decide(&p, &fault("GPU_A"), &ok(50.0, 0), Some(65));
        assert!(!d.fail_safe);
        assert_eq!(d.duty_percent, 65);
        assert!(d.reasons.iter().any(|r| r.contains("degraded")));
    }

    #[test]
    fn missing_curve_duty_fails_safe() {
        let p = policy();
        let d = decide(&p, &ok(50.0, 0), &ok(50.0, 0), None);
        assert!(d.fail_safe);
        assert_eq!(d.duty_percent, 100);
    }

    #[test]
    fn implausible_temperature_rejected() {
        let p = policy();
        let bad = evaluate_sample(
            "M40",
            &TemperatureSample {
                temp_c: 999.0,
                age_ms: 0,
            },
            &p,
        );
        assert!(matches!(
            bad,
            GpuTelemetry::Fault(TelemetryError::InvalidReading { .. })
        ));
    }

    #[test]
    fn normal_duty_is_clamped() {
        let p = SafetyPolicy {
            min_duty_percent: 35,
            max_duty_percent: 90,
            ..policy()
        };
        let d = decide(&p, &ok(80.0, 0), &ok(80.0, 0), Some(100));
        assert_eq!(d.duty_percent, 90);
        assert!(!d.fail_safe);
    }
}
