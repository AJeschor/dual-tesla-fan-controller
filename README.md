# dual-tesla-fan-controller

Rust daemon for Debian 13 (Trixie) that controls two PWM fans based on the
temperatures of two NVIDIA Tesla GPUs.

## Primary objective

Keep each Tesla GPU within a configured thermal envelope by continuously reading
GPU temperature telemetry, evaluating a fan curve, and applying the resulting
PWM duty to the corresponding fan through Linux `hwmon`, with fail-safe
behaviour when inputs or actuators are unavailable.

## Main hardware components (planned)

| Component | Role |
| --- | --- |
| Two NVIDIA Tesla GPUs | Temperature sources |
| Two PWM-capable fans | Cooling actuators |
| Linux `hwmon` / sysfs PWM interface | Fan discovery and duty control |
| Host running Debian 13 (Trixie) | Deployment target |

Specific models, GPU identifiers, `hwmon` paths, and PWM channel mappings are
recorded from the target machine during later stages; none are assumed here.

## Key planned features

- Independent or mapped GPU-to-fan control loops.
- Configurable temperature-to-duty curves with validation.
- Safety limits, fail-safe fan behaviour, and controlled shutdown/recovery.
- Structured logging for runtime and diagnostics.
- systemd service integration for unattended operation.
- Hardware-independent tests for configuration, curve evaluation, and safety
  logic.

## Current development status

**Stage 1.2 complete — scaffold and directory documentation only.** The
repository, Cargo crate, module layout, and per-directory READMEs exist. No GPU
monitoring, `hwmon` access, fan control, configuration parsing, or service
installation is implemented yet.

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

Requires Rust stable at or above the `rust-version` in [`Cargo.toml`](Cargo.toml)
(1.85). No runtime dependencies are declared yet.

```sh
# Build (implemented)
cargo build

# Run the scaffold binary (prints name/version only; no hardware access)
cargo run

# Checks (available now; test coverage is added in later stages)
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` currently passes with zero tests because no test cases have been
written yet. Hardware-in-the-loop validation is planned; see
[`tests/README.md`](tests/README.md). For contribution conventions, see
[`CONTRIBUTING.md`](CONTRIBUTING.md).
