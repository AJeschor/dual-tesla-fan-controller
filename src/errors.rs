//! Shared error types for the crate.
//!
//! Planned responsibility: typed errors with context, so that hardware modules
//! convert I/O and NVML failures once at their boundary and the control and
//! safety logic reason about explicit failure modes rather than raw `errno`
//! values. This module is a leaf and must not depend on I/O modules.
//!
//! Placeholder: the error taxonomy is defined alongside the components that
//! produce the errors.
