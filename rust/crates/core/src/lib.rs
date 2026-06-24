//! # yggrs-core
//!
//! Pure-Rust core for **yggrs** — Yggdrasil optimized data access and
//! timeseries trading analysis.
//!
//! This crate intentionally has **no Python dependency**. All numeric and
//! data-access logic lives here so it can be reused from plain Rust, exposed
//! through the [`yggrs`](../yggrs) Python bindings, or compiled to other
//! targets (WASM, C FFI, ...) without dragging in a Python runtime.

pub mod timeseries;

/// Crate version, sourced from `Cargo.toml` at compile time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns a short greeting identifying the core library.
///
/// Handy as a smoke-test from downstream bindings.
pub fn hello() -> String {
    format!("yggrs-core v{VERSION}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_reports_version() {
        assert!(hello().contains(VERSION));
    }
}
