# systemd

Integration files for running the controller as a system service on Debian 13
(Trixie). No unit is created or enabled at this stage; this directory documents
what the eventual unit must guarantee.

## Purpose

- Start the controller automatically at boot, after the GPU driver and `hwmon`
  devices are available.
- Keep it running under supervision with bounded restart behaviour.
- Apply least-privilege permissions and a predictable environment.
- Route logs to the journal with consistent metadata.

## Service-file responsibilities

A production unit is expected to define:

| Area | Requirement |
| --- | --- |
| Identity | Dedicated unprivileged user/group, supplemented by the group that owns the PWM device nodes if needed. |
| Ordering | `After=` the GPU driver/hwmon bring-up and `local-fs.target`; avoid a blind `Requires=` on unstable device units. |
| Environment | Absolute path to the configuration file, log level, and any dry-run flag — no secrets in the unit. |
| Execution | Absolute `ExecStart` path to the installed binary; `ExecStartPre` may run a read-only validation check. |
| Restart | `Restart=on-failure` with a delay and start limit; never restart-loop silently on a persistent hardware fault. |
| Shutdown | `ExecStop`/`KillSignal` behaviour that leaves fans in a defined state; `TimeoutStopSec` short enough to be observable. |
| Hardening | `NoNewPrivileges`, `ProtectSystem`, `ProtectHome`, restricted `DeviceAllow`/`ReadWritePaths` for the specific PWM nodes only. |

Concrete directives are written when the binary's runtime interface exists.

## Startup and shutdown considerations

- **Startup:** verify configuration, resolve GPUs and fans, then begin control.
  If any required input is missing, fail closed with a clear journal message
  rather than driving an unverified channel.
- **Shutdown:** define whether fans keep the last duty, return to firmware
  control, or go to a safe default. Document the choice in
  [`docs/SAFETY.md`](../docs/SAFETY.md).
- **Crash:** the restart policy must not fight a hardware fault; a bounded
  number of retries followed by a failed unit is preferable to an endless loop.

## Permissions

- Run as a dedicated service account, not `root`, when PWM nodes permit it via
  group ownership or a udev rule.
- Grant read access to GPU telemetry and read/write access only to the specific
  `pwm*` files in use.
- Do not grant broad write access to `/sys`.
- Configuration files should be owned by root and readable by the service.

## Logging

- Log to stdout/stderr and let systemd capture to the journal; avoid a private
  log file as the primary destination.
- Include timestamps, GPU/fan identity, sampled temperature, requested duty, and
  applied duty at an appropriate level.
- Runtime file logs, if enabled, belong in [`logs/`](../logs/README.md) and are
  subject to the same rotation rules.

## Restart behaviour

- Use `Restart=on-failure` with `RestartSec` long enough to avoid thrash.
- Keep `StartLimitBurst`/`StartLimitIntervalSec` conservative.
- Treat configuration errors as non-retryable; treat transient read failures as
  retryable.
- Preserve the fail-safe state across restarts (fans must not be left stopped
  while the unit is between attempts).

## Service testing

Planned checks, to be documented in [`docs/TESTING.md`](../docs/TESTING.md):

```sh
systemd-analyze verify dual-tesla-fan-controller.service   # static check
systemctl start dual-tesla-fan-controller                 # on a test host
systemctl status dual-tesla-fan-controller
journalctl -u dual-tesla-fan-controller -f                # expect telemetry lines
systemctl stop dual-tesla-fan-controller                  # confirm defined end state
```

Do not run these on a production host until the safety behaviour is reviewed.

## Potential files

| File | Purpose |
| --- | --- |
| `dual-tesla-fan-controller.service` | Main unit definition |
| `dual-tesla-fan-controller.service.d/*.conf` | Optional drop-ins (resource limits, environment overrides) |
| `install-service.sh` | Deployment helper: copy unit, reload systemd, enable — review before use |
| `validate-service.sh` | Read-only `systemd-analyze verify` wrapper |

None exist yet; this stage does not install or enable the service.

## Related directories

- [`../src/`](../src/README.md) — process entry point and logging behaviour.
- [`../config/`](../config/README.md) — configuration path referenced by the unit.
- [`../docs/`](../docs/README.md) — installation and safety documents own the
  operator-facing procedure.
- [`../logs/`](../logs/README.md) — optional file-log destination.
