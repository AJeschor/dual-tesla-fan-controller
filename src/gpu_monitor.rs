//! Read-only GPU temperature and identity sources.
//!
//! Planned responsibility: read temperatures and resolve each GPU by UUID, PCI
//! BDF, and model (never by enumeration index), behind a trait so tests can
//! supply synthetic readings. NVML via the `nvml-wrapper` crate is the preferred
//! backend, pending a compatibility check against the installed driver.
//!
//! Placeholder: no backend is implemented and no dependency has been added.
