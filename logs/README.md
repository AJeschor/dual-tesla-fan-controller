# logs

Runtime log output and diagnostic records. The directory is tracked so a
service account can be given a predictable path, but generated files are not
committed.

## Purpose

- Hold file-based logs when journald alone is insufficient (long-running
  traces, per-run diagnostics, operator-supplied reports).
- Provide a stable location referenced by the service configuration.
- Keep operational artifacts out of source control while preserving the
  directory itself.

## What belongs here

| File pattern | Contents |
| --- | --- |
| `controller.log` | Structured runtime log: startup, configuration summary, telemetry, duty changes, faults |
| `diagnostics-<date>.log` | Output of read-only diagnostic scripts (see [`../scripts/README.md`](../scripts/README.md)) |
| `*.log.gz` | Rotated archives |
| `.gitkeep` | Placeholder that keeps the directory in Git |

Do not place configuration, source, or test fixtures here.

## Conventions

- One line per event, machine-readable fields preferred (timestamp, level,
  component, GPU/fan identity, message).
- Never log secrets or credentials. Hardware identifiers are acceptable when
  they are already recorded in the inventory.
- Raise verbosity temporarily via configuration, not by patching the service.
- No hand-edited logs; generated files are evidence, not source.

## Rotation

File logs must be rotated to avoid unbounded growth on a long-running host:

- Use logrotate (or journald if stdout is the only sink) with size and/or daily
  triggers.
- Compress rotated files; keep the active file small enough to inspect quickly.
- Send `SIGHUP` or rely on reopen-on-rotate only if the logging backend supports
  it; document the mechanism in [`../docs/INSTALLATION.md`](../docs/INSTALLATION.md).
- Rotation must not race a write into a deleted file; prefer copy-truncate or a
  reopen-aware backend.

## Retention

- Keep short-term logs long enough to diagnose an overnight thermal event
  (suggested: days to weeks, adjusted per host).
- Keep a small number of rotated generations; discard older archives.
- Diagnostic snapshots tied to a hardware change should be promoted into
  [`../docs/DEVELOPMENT_LOG.md`](../docs/DEVELOPMENT_LOG.md) or the inventory,
  not kept as the only record.
- Deletion must be safe while the service is running.

## Why generated logs are not committed

- They are machine-specific, time-specific, and can contain host identifiers.
- They change constantly, producing noise and merge conflicts.
- They can grow without bound and contain operational details that do not
  belong in history.
- Reproducibility comes from configuration and documented procedure, not from
  archived runtime output.

`.gitignore` keeps everything in this directory except `.gitkeep` and this
README.

## Related directories

- [`../systemd/`](../systemd/README.md) — service logging and file-permission setup.
- [`../config/`](../config/README.md) — log level, format, and path settings.
- [`../scripts/`](../scripts/README.md) — produces diagnostic reports.
- [`../docs/`](../docs/README.md) — `TROUBLESHOOTING.md` explains how to read these logs.
