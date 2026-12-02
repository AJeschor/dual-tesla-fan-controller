# Scripts

Supporting shell scripts for inspection, installation, and diagnostics. Scripts
must stay small, reviewable, and explicit about whether they are read-only or
can change hardware state.

## Script categories

| Category | Behaviour | Examples |
| --- | --- | --- |
| Read-only inspection | Collect facts; never write to sysfs or services | `inventory.sh`, `diagnostic.sh` |
| Simulation | Exercise control logic without touching real fans | `simulate.sh` |
| Hardware-affecting | May read or change device state; require explicit confirmation and operator awareness | `hardware_check.sh` |

Read-only scripts are the default and should remain usable without root where
the kernel permissions allow it.

## Potential files

| File | Purpose |
| --- | --- |
| `inventory.sh` | Record GPUs, `hwmon` devices, PWM channels, drivers, and kernel/OS versions for [`docs/HARDWARE_INVENTORY.md`](../docs/HARDWARE_INVENTORY.md). Read-only. |
| `diagnostic.sh` | Collect temperatures, PWM/fan readings, service status, and recent logs into a report for [`docs/TROUBLESHOOTING.md`](../docs/TROUBLESHOOTING.md). Read-only. |
| `simulate.sh` | Run the controller or its tests against synthetic telemetry without hardware writes. |
| `hardware_check.sh` | Opt-in verification of GPU/fan mapping and response. Potentially hardware-affecting; must prompt, document effects, and restore prior PWM state. |

None of these exist yet.

## Conventions

- POSIX `sh` or `bash` with `set -euo pipefail`; shellcheck-clean.
- Quote all expansions; support paths containing spaces.
- Print commands before mutating operations; refuse to run as root unless
  required and stated.
- Never hard-code GPU UUIDs, PCI addresses, `hwmon` numbers, or PWM channels;
  discover them and let the operator confirm.
- Read-only scripts must not write anywhere except an explicit report path.
- Any script that changes PWM state must capture and restore the previous value,
  including on error/interrupt.
- Keep output stable and greppable; timestamps go in reports, not decoration.

## Relationship to other directories

- Scripts consume the same facts documented in
  [`docs/HARDWARE_INVENTORY.md`](../docs/HARDWARE_INVENTORY.md) and the
  configuration schema in [`docs/CONFIGURATION.md`](../docs/CONFIGURATION.md).
- `simulate.sh` relates to [`tests/`](../tests/README.md); prefer a test when
  the scenario is deterministic.
- Deployment helpers belong with [`systemd/`](../systemd/README.md) if they
  install units; scripts here may call them.
