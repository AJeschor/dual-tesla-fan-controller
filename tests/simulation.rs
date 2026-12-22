//! Deterministic simulation tests (no hardware, no I/O).
//!
//! These tests exercise the pure modules together as the controller will:
//! evaluate telemetry -> compute control temperature -> evaluate curve ->
//! apply safety policy. The "clock" is just values we pass in.

use dual_tesla_fan_controller::config::AppConfig;
use dual_tesla_fan_controller::fan_curve::FanCurve;
use dual_tesla_fan_controller::safety::{
    GpuTelemetry, SafetyPolicy, TemperatureSample, control_temperature, decide, evaluate_sample,
};

#[test]
fn rising_temperature_trace_increases_duty_and_reaches_full_speed() {
    let cfg = AppConfig::simulation_default();
    cfg.validate().expect("default config must be valid");
    let curve = FanCurve::provisional();
    let policy: SafetyPolicy = cfg.safety;

    // (gpu_a_temp, gpu_b_temp) in C; both fresh.
    let trace = [
        (30.0, 28.0), // below floor
        (38.0, 35.0), // mid 35-40 segment
        (50.0, 44.0), // 50C dominates
        (62.0, 55.0), // 62C
        (75.0, 60.0), // >=70 => 100
    ];
    let mut last_duty = 0_u8;
    for (a, b) in trace {
        let a_eval = evaluate_sample(
            "GPU_A",
            &TemperatureSample {
                temp_c: a,
                age_ms: 0,
            },
            &policy,
        );
        let b_eval = evaluate_sample(
            "GPU_B",
            &TemperatureSample {
                temp_c: b,
                age_ms: 0,
            },
            &policy,
        );
        let control = control_temperature(Some(a), Some(b)).expect("both present");
        let curve_duty = curve.duty_for_temperature(control).expect("curve valid");
        let decision = decide(&policy, &a_eval, &b_eval, Some(curve_duty));
        assert!(!decision.fail_safe, "fresh telemetry must not fail-safe");
        assert!(
            decision.duty_percent >= last_duty,
            "duty should not decrease in this rising trace"
        );
        last_duty = decision.duty_percent;
    }
    assert_eq!(last_duty, 100);
}

#[test]
fn stale_telemetry_triggers_fail_safe() {
    let cfg = AppConfig::simulation_default();
    let policy = cfg.safety;
    let stale = evaluate_sample(
        "GPU_A",
        &TemperatureSample {
            temp_c: 50.0,
            age_ms: policy.stale_after_ms + 1,
        },
        &policy,
    );
    let fresh = evaluate_sample(
        "GPU_B",
        &TemperatureSample {
            temp_c: 50.0,
            age_ms: 0,
        },
        &policy,
    );
    let decision = decide(&policy, &stale, &fresh, Some(55));
    assert!(decision.fail_safe);
    assert_eq!(decision.duty_percent, 100);
}

#[test]
fn missing_gpu_triggers_fail_safe_under_default_policy() {
    let cfg = AppConfig::simulation_default();
    let policy = cfg.safety;
    let missing = GpuTelemetry::Fault(
        dual_tesla_fan_controller::errors::TelemetryError::Unavailable {
            device: "GPU_A".to_owned(),
            reason: "not found".to_owned(),
        },
    );
    let fresh = evaluate_sample(
        "GPU_B",
        &TemperatureSample {
            temp_c: 40.0,
            age_ms: 0,
        },
        &policy,
    );
    let decision = decide(&policy, &missing, &fresh, Some(45));
    assert!(decision.fail_safe);
    assert_eq!(decision.duty_percent, 100);
}
