# Architecture

> Status: design-level (simulation groundwork implemented for pure modules).
> Hardware binding is unresolved; no sysfs/NVML I/O is implemented.

## Control model

One control loop computes a single PWM duty from `max(T_P40, T_M40)` and applies
it to one motherboard PWM header that feeds both fans through a splitter
(`PROJECT_GUIDE.md` §4.1). Per-fan control is a non-goal.

## Module boundaries

| Module | Role | I/O |
| --- | --- | --- |
| `main` | Startup/shutdown wiring, exit codes | no (delegates) |
| `config` | Parse/validate TOML into typed config | file read (later) |
| `gpu_monitor` | Read GPU temps/identity via NVML behind a trait | NVML (later) |
| `hwmon` | Discover/validate/read/write PWM sysfs behind a trait | sysfs (later) |
| `fan_curve` | Pure temp→duty interpolation/ramp | none |
| `safety` | Pure fail-safe/staleness/clamp decisions | none |
| `fan_controller` | Orchestrates sample→safety→curve→actuate | none (uses traits) |
| `logging` | Structured logging setup | stdout/journal |
| `errors` | Typed errors with context | none |

Dependency direction (enforced by design):

```text
main -> config, logging, fan_controller
fan_controller -> gpu_monitor, fan_curve, safety, hwmon
fan_curve, safety -> errors (pure)
gpu_monitor, hwmon -> errors (boundary conversion)
```

## Hardware isolation

Only `gpu_monitor` and `hwmon` may touch hardware. They expose traits so tests
use scripted telemetry and a recording actuator. `fan_curve` and `safety` accept
values/previous state and return decisions; deterministic tests own the clock.

## Simulation-first

The default development mode is simulation/dry-run. Any real PWM write requires
the commissioning gate (`PROJECT_GUIDE.md` §7.9, G3/G4).
