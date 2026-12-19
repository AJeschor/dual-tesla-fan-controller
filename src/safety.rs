//! Safety interlocks, fail-safe behaviour, and limits.
//!
//! Planned responsibility: pure policy functions for fault classification,
//! telemetry staleness, duty clamping, and fail-safe decisions. They are
//! evaluated before any actuator write and perform no hardware access.
//!
//! Placeholder: the invariants (S1–S12) and fault matrix that this module must
//! encode are in `PROJECT_GUIDE.md` §7; `docs/SAFETY.md` will hold the detailed
//! policy.
