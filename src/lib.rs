//! Library root for `dual-tesla-fan-controller`.
//!
//! Stage 1.1 scaffold: every module is an empty placeholder. GPU monitoring,
//! hwmon access, fan control, and configuration parsing are implemented in
//! later stages.

pub mod config;
pub mod errors;
pub mod fan_controller;
pub mod fan_curve;
pub mod gpu_monitor;
pub mod hwmon;
pub mod logging;
pub mod safety;
