# Configuration

Configuration files describe how the controller observes GPUs and drives fans.
The code that loads and validates them lives in [`src/config.rs`](../src/config.rs);
the schema reference will live in [`docs/CONFIGURATION.md`](../docs/CONFIGURATION.md).

## Purpose and responsibilities

- Provide a single, auditable source of runtime settings.
- Separate site-specific values (device selection, limits, paths) from code.
- Supply safe defaults where a default is defensible; require explicit values
  where guessing would be unsafe.

## TOML conventions

- Use [TOML](https://toml.io/) for all configuration files.
- Prefer explicit keys over positional or implicit meaning.
- Group related settings in tables (for example, GPU, fan, curve, safety,
  logging).
- Use descriptive units in key names or comments where ambiguity is possible
  (`interval_ms`, `temp_c`, `duty_percent`).
- Keep comments factual; do not encode machine state that can drift.

## Expected configuration categories

| Category | Typical contents |
| --- | --- |
| GPU selection | Which two Tesla GPUs to monitor; identity fields verified on the target machine |
| Fan/PWM channel | The single `hwmon` PWM output that drives both fans through the splitter; verified on the target machine |
| Fan curve | Temperature points, duty outputs, interpolation/hysteresis parameters |
| Safety | Temperature/failure limits, fail-safe duty, shutdown behaviour |
| Runtime | Poll interval, logging level/path, dry-run or diagnostic mode flags |

Exact keys and defaults are defined during the configuration stage, not assumed
here.

## Example and local files

| File | Status | Intent |
| --- | --- | --- |
| `config.example.toml` | Present, tracked | Comment-only template; safe to copy and fill in locally |
| `config.toml` | Not tracked | Machine-local active configuration (`.gitignore`d) |
| `config.production.toml` | Potential | Production-tuned values for a verified deployment |
| `config.development.toml` | Potential | Development/diagnostic values; never enables unsafe hardware writes by default |

Do not create speculative production configurations. Real files must be derived
from measured hardware and reviewed safety limits.

## Machine-specific hardware identifiers

GPU UUIDs/PCI addresses, `hwmon` device names, PWM channel numbers, fan RPM
limits, and temperature thresholds are **machine-specific**. They must be:

- Discovered by read-only inspection on the target machine (see
  [`scripts/README.md`](../scripts/README.md)).
- Recorded in [`docs/HARDWARE_INVENTORY.md`](../docs/HARDWARE_INVENTORY.md).
- Kept out of tracked example configs except as clearly marked placeholders.

## Validation requirements

Configuration loading must reject invalid or unsafe input before the control
loop starts. Planned validation includes:

- Schema/type checks and required-field presence.
- Range checks (duty 0–100%, temperatures ordered, intervals positive).
- Cross-field checks (every referenced GPU/fan mapping resolves).
- Hardware identity checks against the inventoried machine, where configured.
- Clear error reporting through [`src/errors.rs`](../src/errors.rs).

## Related directories

- [`src/`](../src/README.md) — `config.rs` loads/validates; other modules
  consume validated config.
- [`docs/`](../docs/README.md) — `CONFIGURATION.md` owns the schema; `SAFETY.md`
  owns safety limits.
- [`tests/`](../tests/README.md) — fixtures and validation tests.
- [`logs/`](../logs/README.md) — runtime log destination may be configured here.
