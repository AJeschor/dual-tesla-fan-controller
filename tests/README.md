# Tests

Testing spans pure logic, filesystem and telemetry fakes, and eventual
hardware-in-the-loop validation. Unit tests live beside the code in `src/`;
files in this directory are integration tests that exercise the crate through
its public API.

## Test layers

| Layer | Location | Scope |
| --- | --- | --- |
| Unit tests | `src/*.rs` (`#[cfg(test)]`) | Individual functions: curve math, validation, safety predicates, error conversions. Fast, no I/O. |
| Integration tests | `tests/*.rs` | Multiple modules together: config loading → controller setup → simulated actuator writes. |
| Simulation | `tests/` + fixtures | Full control-loop runs over synthetic temperature traces and a fake `hwmon` backend. |
| Hardware validation | `tests/` (ignored by default) or [`scripts/`](../scripts/README.md) | Manual/opt-in checks against the real target machine. |

## Hardware-independent testing

The crate is split so the control loop depends on abstractions rather than
sysfs. Planned seams:

- GPU telemetry behind a trait that returns typed temperature readings or
  errors; tests supply scripted sequences.
- PWM actuation behind a trait that records writes (or applies them to a temp
  directory tree); tests assert the duty sequence.
- `hwmon` discovery behind a root-path parameter so sysfs layouts can be
  reproduced under `tempfile`-style directories without root.

No test may write to the host's real `/sys/class/hwmon` or require a GPU.

## Filesystem fixtures

Real sysfs-like trees are small text files (`name`, `temp1_input`, `pwm1`,
`pwm1_enable`, `fan1_input`). Introduce them as checked-in fixture trees or
generate them per test in a temporary directory, covering:

- A valid two-device layout.
- Missing or unreadable files.
- Out-of-range and malformed numeric contents.
- Unexpected `pwm*_enable` modes.
- Device reordering between runs.

Fixtures must be synthetic; never capture a real machine's identifiers into the
repository.

## Mock GPU telemetry

Useful scenarios to encode:

- Steady temperatures across the curve.
- A rising trace that crosses a control point and triggers a duty change.
- Values at and outside clamp limits.
- Momentary spikes that must not cause output oscillation (hysteresis).
- Read failures, timeouts, and stale samples.
- One GPU unavailable while the other remains healthy.

## Simulation testing

Simulation drives the controller with a clock the test controls, so timing,
poll intervals, and fail-safe escalation can be asserted deterministically.
Prefer injected time over sleeping. A future `simulate.sh` in
[`scripts/`](../scripts/README.md) may run an end-to-end scenario without
hardware.

## Future hardware validation

Opt-in tests (for example `#[ignore]`) or scripts that:

- Confirm GPU telemetry resolves to the inventoried devices.
- Confirm PWM channels map to the expected fans.
- Verify duty changes produce the expected response.
- Exercise fail-safe behaviour with a simulated read failure.

These must be documented in [`docs/TESTING.md`](../docs/TESTING.md) and run only
with operator awareness; they can affect fan speed on a live host.

## Potential files

| File | Focus |
| --- | --- |
| `gpu_monitor_tests.rs` | Telemetry parsing, unavailable devices, scripted sequences |
| `fan_curve_tests.rs` | Interpolation, clamping, hysteresis, boundary temperatures |
| `safety_tests.rs` | Limit enforcement, fail-safe duty, escalation ordering |
| `hwmon_tests.rs` | Discovery over fixture trees, permission/format errors |
| `fan_controller_tests.rs` | Loop sequencing, config-to-actuator integration, deterministic timing |

These do not exist yet. Naming is a convention, not a commitment.

## Conventions

- One behaviour per test; name tests after the behaviour, not the function.
- No wall-clock sleeps; inject time.
- No root, GPU, or network in the default `cargo test` run.
- Keep shared helpers in a `tests/common/` support module if needed.

## Related directories

- [`../src/`](../src/README.md) — module boundaries that make these tests possible.
- [`../config/`](../config/README.md) — example configs and validation expectations.
- [`../docs/`](../docs/README.md) — `TESTING.md` owns the full strategy.
