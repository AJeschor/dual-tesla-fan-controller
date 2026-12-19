//! Library root for `dual-tesla-fan-controller`.
//!
//! The crate controls the fans that cool two NVIDIA Tesla GPUs. Both fans hang
//! off one motherboard PWM header through a splitter, so the controller computes
//! a single duty value from `max(T_P40, T_M40)` and applies it to that one
//! channel. See `PROJECT_GUIDE.md` §2 and §4 for the control objective.
//!
//! # Status
//!
//! Scaffold only. Every module below is an empty placeholder whose name records
//! its planned responsibility; no GPU telemetry, `hwmon` access, fan control, or
//! configuration parsing is implemented. Stage order and completion criteria are
//! defined in `PROJECT_GUIDE.md` §10.
//!
//! # Architecture
//!
//! Logic lives in this library rather than in the binary so it can be tested
//! without GPUs, fans, or root access. The planned dependency direction is:
//!
//! ```text
//! main ──> config, logging
//! main ──> fan_controller
//! fan_controller ──> gpu_monitor, fan_curve, safety, hwmon
//! safety, fan_curve ──> (pure logic, no I/O)
//! hwmon, gpu_monitor ──> errors
//! ```
//!
//! Only [`gpu_monitor`] (NVML) and [`hwmon`] (sysfs) are planned to touch
//! hardware. Keeping the code that can write to sysfs small makes it easier to
//! review for safety. `docs/ARCHITECTURE.md` will hold the full description once
//! written.

pub mod config;
pub mod errors;
pub mod fan_controller;
pub mod fan_curve;
pub mod gpu_monitor;
pub mod hwmon;
pub mod logging;
pub mod safety;
