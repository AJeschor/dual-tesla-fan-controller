//! Linux `hwmon` discovery and PWM access.
//!
//! Planned responsibility: locate the `hwmon` device and PWM channel for the
//! fan header at runtime, verify the channel is writable, and read or write
//! `pwm*`, `pwm*_enable`, and `fan*_input`. Discovery will take a root-path
//! parameter so tests can use synthetic sysfs trees instead of the real host.
//!
//! Placeholder: no sysfs paths, channels, or device identifiers are known yet.
//! Writes to real hardware are prohibited until the commissioning gate in
//! `PROJECT_GUIDE.md` §7.9.
