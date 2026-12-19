//! Temperature-to-duty mapping and curve evaluation.
//!
//! Planned responsibility: a pure, deterministic calculation covering linear
//! interpolation between control points, clamping to configured limits,
//! hysteresis, and ramp-rate limits. It performs no I/O.
//!
//! Placeholder: no curve model or interpolation is implemented. The provisional
//! curve and its open decisions are in `PROJECT_GUIDE.md` §5.
