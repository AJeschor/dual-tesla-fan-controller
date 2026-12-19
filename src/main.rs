//! Binary entry point.
//!
//! Planned responsibility: parse arguments, initialise logging, load and
//! validate configuration, run the startup checks, and hand off to the control
//! loop in the library. Control logic and direct hardware access belong in
//! library modules, not here.
//!
//! Placeholder only: no hardware is probed and no fan is driven. The binary
//! prints its name and version and exits successfully.

fn main() {
    println!(
        "{} {} (scaffold: no functionality implemented)",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
}
