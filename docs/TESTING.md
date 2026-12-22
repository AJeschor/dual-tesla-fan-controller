# Testing

> Status: unit tests exist for pure modules; no hardware-in-the-loop tests.

## Current automated coverage (VERIFIED by `cargo test`)

- `fan_curve`: provisional table, clamping, interpolation, boundaries, invalid
  curves, ramp limiting (14 tests).
- `safety`: control-temp max, normal decision, stale/invalid/missing telemetry,
  single-GPU degraded mode, missing curve duty, plausibility, clamping (9 tests).
- `config`: default validity, poll interval, duplicate UUID/empty label,
  fail-safe bounds, curve/safety limit compatibility (6 tests).

## How to run

```sh
cargo fmt --check
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo doc --no-deps --all-features
```

## Planned

- Scripted telemetry + recording actuator integration tests (simulation).
- Sysfs fixture-tree tests for `hwmon` discovery (read-only, no real /sys).
- Config TOML parse/unknown-key tests when deserialization is added.
- Opt-in hardware validation (ignored by default) only after G3 approval.
