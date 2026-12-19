//! Configuration loading and validation.
//!
//! Planned responsibility: deserialize TOML into typed configuration, apply
//! defensible defaults, and reject invalid or unsafe input (unsorted or
//! duplicate curve points, duty outside 0–100%, unknown keys) before the control
//! loop starts. Other modules receive only validated values.
//!
//! Placeholder: no schema is defined yet. The schema reference will live in
//! `docs/CONFIGURATION.md`; see also `config/README.md`.
