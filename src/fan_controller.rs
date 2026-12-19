//! Fan control loop.
//!
//! Planned responsibility: each tick, sample both GPU temperatures, evaluate
//! the fan curve on `max(T_P40, T_M40)`, apply safety decisions, and request a
//! duty from the actuator. It coordinates the other modules through their
//! abstractions and performs no sysfs or NVML access itself, which keeps it
//! testable with scripted telemetry and a recording actuator.
//!
//! Placeholder: no control strategy is implemented. The runtime sequence is
//! described in `PROJECT_GUIDE.md` §6.4.
