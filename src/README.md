# Source Layout

The crate produces both a library (`lib.rs`) and a binary (`main.rs`). The binary
is a thin entry point; logic lives in library modules so it can be tested
without GPUs or fans.

## Entry points

| File | Responsibility |
| --- | --- |
| `main.rs` | Process entry point: initialise logging, load and validate configuration, construct the runtime, run the control loop, and map fatal errors to exit codes. Must not contain control logic or direct sysfs access. |
| `lib.rs` | Library root: module declarations and the small number of public items shared between binary and tests. Keeps the crate testable as a library. |

## Modules

| Module | Responsibility |
| --- | --- |
| `config.rs` | Deserialize TOML into typed configuration, apply defaults, and validate ranges and cross-field relationships before startup. |
| `gpu_monitor.rs` | Read-only acquisition of GPU temperature telemetry, plus the `GpuSource`-style abstraction that lets tests supply synthetic readings. |
| `hwmon.rs` | Linux `hwmon` discovery and PWM actuation: locate devices, verify channels, read `pwm*`/`fan*_input`, and write duty values. All sysfs paths are resolved at runtime, never hard-coded. |
| `fan_controller.rs` | The control loop: sample temperatures, consult the curve, apply safety overrides, and drive actuators at a fixed cadence. Coordinates modules; contains no low-level I/O. |
| `fan_curve.rs` | Pure temperature-to-duty mapping: control points, interpolation, clamping, and optional hysteresis/smoothing. Deterministic and easily unit-tested. |
| `safety.rs` | Safety policy: limits, fault detection, fail-safe duty, and escalation decisions. Evaluated before any actuator write. |
| `logging.rs` | Logging initialisation and formatting for runtime and diagnostics; no decision logic. |
| `errors.rs` | Shared error types and conversions used across modules, keeping failure modes explicit and testable. |

Every module is currently an empty placeholder; names describe intended
responsibilities, not implemented behaviour.

## Interaction rules

Intended dependency direction:

```text
main -> config, logging
main -> fan_controller
fan_controller -> gpu_monitor, fan_curve, safety, hwmon
safety        -> (pure policy; no I/O)
fan_curve     -> (pure calculation; no I/O)
hwmon         -> errors
gpu_monitor   -> errors
```

- `fan_controller` owns sequencing and policy application.
- `config` is read once at startup and passed as validated values.
- `errors` is a leaf: it must not depend on I/O modules.
- Modules must not reach into each other's internals; cross a public API.

## Why hardware access is isolated

- **Testability:** `fan_curve`, `safety`, and control sequencing can be unit
  tested with synthetic temperatures and mock actuators, with no root access.
- **Safety review:** the set of code that can write to sysfs is small and
  auditable.
- **Portability:** differing `hwmon` layouts and GPU telemetry backends are
  confined to `hwmon.rs` and `gpu_monitor.rs`.
- **Failure handling:** I/O errors are converted once at the boundary, so
  control logic reasons about typed errors rather than raw `errno` values.
- **Dry-run support:** a simulated actuator can replace `hwmon` without changing
  the controller.

## Conventions

- No hardware identifiers, `hwmon` paths, PWM channels, or GPU UUIDs in source;
  resolve them from configuration and runtime discovery.
- Keep pure calculations free of I/O and `unwrap`-style panics.
- Add unit tests in `#[cfg(test)]` modules beside the code; integration tests go
  in [`tests/`](../tests/README.md).
- Document public items and safety-relevant invariants.
- Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`
  before committing.

## Related directories

- [`config/`](../config/README.md) — supplies validated runtime settings.
- [`../tests/`](../tests/README.md) — integration tests and fixtures.
- [`../docs/`](../docs/README.md) — `ARCHITECTURE.md` and
  `FAN_CONTROL_ALGORITHM.md` describe the design in prose.
