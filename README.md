# dual-tesla-fan-controller

Rust daemon for Debian 13 (Trixie) that controls two PWM fans based on the
temperatures of two NVIDIA Tesla GPUs. Both fans share one motherboard PWM
header through a splitter, so they receive a single duty value derived from the
hotter GPU.

## Primary objective

Keep both Tesla GPUs within a configured thermal envelope by continuously
reading GPU temperature telemetry, evaluating a fan curve on the hotter of the
two readings, and applying the resulting PWM duty to the shared fan header
through Linux `hwmon`, failing toward cooling when inputs or actuators are
unavailable.

## Main hardware components (planned)

| Component | Role |
| --- | --- |
| Two NVIDIA Tesla GPUs | Temperature sources |
| Two PWM-capable fans on one splitter | Cooling actuators driven by a single PWM signal |
| Linux `hwmon` / sysfs PWM interface | Header discovery and duty control |
| Host running Debian 13 (Trixie) | Deployment target |

The intended models are listed in [`PROJECT_GUIDE.md`](PROJECT_GUIDE.md) §3 as
provided specifications, not verified facts. GPU identifiers, `hwmon` paths,
and the PWM channel are recorded from the target machine during later stages;
none are assumed here.

## Key planned features

- One control loop driven by `max(T_P40, T_M40)`; per-fan control is a
  non-goal for this phase.
- Configurable temperature-to-duty curves with validation.
- Safety limits, fail-safe fan behaviour, and controlled shutdown/recovery.
- Structured logging for runtime and diagnostics.
- systemd service integration for unattended operation.
- Hardware-independent tests for configuration, curve evaluation, and safety
  logic.

## Current development status

**G1 approved (2026-12-22). Simulation-only groundwork is in progress.**
The repository, toolchain pin (`rust-toolchain.toml`), CI, module layout, and
[`PROJECT_GUIDE.md`](PROJECT_GUIDE.md) exist. Pure, hardware-independent logic is
implemented and unit-tested for `fan_curve`, `safety`, `config` validation, and
`errors`; no GPU/NVML access, no `hwmon` sysfs access, no PWM writes, and no
service installation is implemented. Hardware-specific stages (4–7) remain
blocked until the target Tesla PC is available. The roadmap is in
`PROJECT_GUIDE.md` §10.

## Directory overview

| Path | Purpose |
| --- | --- |
| [`config/`](config/README.md) | Configuration templates and local configuration conventions |
| [`docs/`](docs/README.md) | Architecture, hardware, safety, operations, and development records |
| [`src/`](src/README.md) | Rust library modules and binary entry point |
| [`tests/`](tests/README.md) | Integration tests; unit tests live beside source |
| [`scripts/`](scripts/README.md) | Diagnostic and operational helper scripts |
| [`systemd/`](systemd/README.md) | systemd unit files and deployment notes |
| [`logs/`](logs/README.md) | Runtime log directory; generated contents are not committed |

## Documentation

- [Project guide](PROJECT_GUIDE.md) — staged plan and repository map.
- [Documentation index](docs/README.md) — links to all planned project documents.
- [Architecture](docs/ARCHITECTURE.md), [Safety](docs/SAFETY.md),
  [Configuration](docs/CONFIGURATION.md), [Testing](docs/TESTING.md) — planned
  detail documents (placeholders at this stage).

## Build and test

Requires a stable Rust toolchain at or above the `rust-version` in
[`Cargo.toml`](Cargo.toml) (1.85), with `rustfmt` and `clippy` installed. No
toolchain file is pinned yet. No runtime dependencies are declared.

```sh
# Build
cargo build

# Run the scaffold binary (prints name/version only; no hardware access)
cargo run

# Verification suite (run all before considering a change complete)
cargo fmt --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo doc --no-deps      # API docs in target/doc/dual_tesla_fan_controller/
```

`cargo test` currently passes with zero tests because no test cases have been
written yet. `Cargo.toml` enables the `missing_docs` lint, so undocumented
public items show up as warnings. Hardware-in-the-loop validation is planned; see
[`tests/README.md`](tests/README.md). For contribution conventions, see
[`CONTRIBUTING.md`](CONTRIBUTING.md).
