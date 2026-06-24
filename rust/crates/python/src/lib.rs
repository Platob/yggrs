//! Python bindings for yggrs.
//!
//! This crate is a thin [PyO3] wrapper around [`yggrs_core`]. Keep it thin:
//! new functionality belongs in `yggrs-core` (pure Rust, fully tested), and is
//! merely *exposed* here. That keeps the core reusable outside Python and makes
//! the binding layer trivial to audit.
//!
//! [PyO3]: https://pyo3.rs

use pyo3::prelude::*;

/// `yggrs.hello() -> str`
///
/// Smoke-test entry point that returns the core library's version banner.
#[pyfunction]
fn hello() -> String {
    yggrs_core::hello()
}

/// `yggrs.simple_moving_average(values, window) -> list[float | None]`
///
/// Trailing simple moving average. Leading positions without a full window are
/// returned as `None`.
#[pyfunction]
fn simple_moving_average(values: Vec<f64>, window: usize) -> PyResult<Vec<Option<f64>>> {
    if window == 0 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "window must be greater than zero",
        ));
    }
    Ok(yggrs_core::timeseries::simple_moving_average(
        &values, window,
    ))
}

/// The Python module definition. Must match `[lib].name` in `Cargo.toml`.
#[pymodule]
fn yggrs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", yggrs_core::VERSION)?;
    m.add_function(wrap_pyfunction!(hello, m)?)?;
    m.add_function(wrap_pyfunction!(simple_moving_average, m)?)?;
    Ok(())
}
