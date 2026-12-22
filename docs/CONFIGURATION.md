# Configuration

> Status: typed schema and validation implemented in `src/config.rs`.
> TOML file loading is deferred until a TOML dependency is justified/added.

## Schema (current)

- `poll_interval_ms` (u64, 1..=60000)
- `safety.stale_after_ms` (u64, >=1) — `[PDEC-05]`
- `safety.fail_safe_duty_percent` (u8, >= min and <=100) — `[PDEC-09]`
- `safety.min_duty_percent` / `max_duty_percent` (u8, min<=max)
- `safety.fail_safe_on_single_gpu_fault` (bool) — `[PDEC-08]`
- `curve.points[]`: `{temp_c: f64, duty_percent: u8}`; strictly increasing temps,
  finite, >=2 points, duties within safety limits.
- `gpu_a`/`gpu_b`: `label` (required), optional `uuid`/`pci_bdf`/`model`.

## Validation rules

Rejects empty labels, empty-present identity fields, duplicate UUID/BDF/labels,
out-of-range values, invalid curves, and curves outside safety limits.
Unknown-key rejection (`[PDEC-11]`) will be enforced at the TOML-deserialize
layer when added.

## Hardware identifiers

`uuid`/`pci_bdf`/`model` are machine-specific and must come from the real target
(`[PHW-01..04]`). Never invent them. `config/config.example.toml` remains
comment-only until the schema is finalized.
