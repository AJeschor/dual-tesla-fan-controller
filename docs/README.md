# Documentation

This directory holds project documentation that is more durable than code
comments and more specific than the root [`README.md`](../README.md). For the
staged delivery plan, see [`PROJECT_GUIDE.md`](../PROJECT_GUIDE.md); this index
describes what each document owns.

## Document index

| Document | Category | Purpose |
| --- | --- | --- |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Architecture | Component boundaries, module responsibilities, runtime data flow, and dependency direction. |
| [HARDWARE_INVENTORY.md](HARDWARE_INVENTORY.md) | Hardware | Factual record of the target machine: GPUs, fans, controllers, headers, and identifiers as observed. |
| [HARDWARE_COMPATIBILITY.md](HARDWARE_COMPATIBILITY.md) | Hardware | Compatibility constraints and verified support for GPUs, `hwmon` drivers, PWM controllers, and OS/kernel expectations. |
| [FAN_CONTROL_ALGORITHM.md](FAN_CONTROL_ALGORITHM.md) | Algorithm | Temperature sampling, curve evaluation, hysteresis/smoothing, update cadence, and control-loop behaviour. |
| [SAFETY.md](SAFETY.md) | Safety | Fail-safe defaults, temperature/duty limits, fault detection, shutdown/recovery, and operator warnings. |
| [INSTALLATION.md](INSTALLATION.md) | Installation | Build prerequisites, installation layout, permissions, and deployment steps for Debian 13 (Trixie). |
| [CONFIGURATION.md](CONFIGURATION.md) | Installation/operations reference | Configuration schema, key meanings, defaults, validation rules, and examples. |
| [TESTING.md](TESTING.md) | Testing | Test strategy, unit/integration boundaries, fixtures/mocks, and hardware-in-the-loop procedure. |
| [TROUBLESHOOTING.md](TROUBLESHOOTING.md) | Troubleshooting | Symptom-driven diagnostics for GPU telemetry, `hwmon` discovery, PWM writes, service failures, and logs. |
| [DEVELOPMENT_LOG.md](DEVELOPMENT_LOG.md) | Development record | Dated, append-only record of decisions, measurements, experiments, and deviations. |

All documents are placeholders until their stage is executed. Each placeholder
states what it owns, which stage fills it, and where the interim reference is.

## Documentation categories

### Architecture documentation

Describes *how the software is structured*. `ARCHITECTURE.md` should explain
module boundaries, data flow, and why hardware access is isolated from control
calculations. It should not duplicate the configuration schema or hardware
inventory.

### Hardware documentation

Describes *what the software runs on*. `HARDWARE_INVENTORY.md` records observed
facts from the target machine; `HARDWARE_COMPATIBILITY.md` records what is known
to work or not work. Hardware docs must cite observation method and date; they
must never contain invented identifiers.

### Algorithm documentation

Describes *how control decisions are made*. `FAN_CONTROL_ALGORITHM.md` owns the
curve model, timing, filtering/hysteresis, and edge cases. Safety limits that
override the algorithm belong in `SAFETY.md`.

### Safety documentation

Describes *how the system avoids harm*. `SAFETY.md` owns fail-safe behaviour,
limits, fault handling, and operator procedures. Any safety-relevant code change
must update this document in the same change.

### Installation documentation

Describes *how to build and deploy*. `INSTALLATION.md` covers prerequisites,
build/install steps, file locations, permissions, and service deployment.
`CONFIGURATION.md` is the schema companion; installation should link to it
rather than restating keys.

### Testing documentation

Describes *how correctness is established*. `TESTING.md` covers automated tests,
fixtures, mocks, simulation, and manual hardware validation. It should
distinguish tests that can run in CI from tests that require the target host.

### Troubleshooting documentation

Describes *how to diagnose failures*. `TROUBLESHOOTING.md` is symptom-oriented:
observed problem, likely causes, read-only checks, and remediation. It should
link to scripts in [`scripts/`](../scripts/README.md) where appropriate.

### Development records

Describes *what happened and why*. `DEVELOPMENT_LOG.md` is an append-only log of
dated decisions, measurements, and unexpected findings. It is not a substitute
for the normative documents above; durable facts should be promoted into the
appropriate document.

## Conventions

- Keep each fact in one canonical document; link instead of copying.
- Mark assumptions explicitly and replace them with measured evidence.
- Use relative links to source, config, scripts, and other docs.
- Prefer tables for inventories, matrices, and key definitions.
- Update [`CHANGELOG.md`](../CHANGELOG.md) for notable documentation changes.
