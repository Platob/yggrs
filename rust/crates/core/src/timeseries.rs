//! Timeseries primitives.
//!
//! Small, dependency-free building blocks for trading-analysis pipelines.
//! These are deliberately simple placeholders that establish the shape of the
//! API; richer indicators can be added alongside them.

/// Computes the trailing simple moving average (SMA) over `window` samples.
///
/// The output has the same length as `values`. Positions with fewer than
/// `window` preceding samples (the first `window - 1` entries) are `None`.
///
/// # Panics
/// Panics if `window` is zero.
///
/// # Examples
/// ```
/// use yggrs_core::timeseries::simple_moving_average;
///
/// let sma = simple_moving_average(&[1.0, 2.0, 3.0, 4.0], 2);
/// assert_eq!(sma, vec![None, Some(1.5), Some(2.5), Some(3.5)]);
/// ```
pub fn simple_moving_average(values: &[f64], window: usize) -> Vec<Option<f64>> {
    assert!(window > 0, "window must be greater than zero");

    let mut out = Vec::with_capacity(values.len());
    let mut sum = 0.0;

    for (i, &v) in values.iter().enumerate() {
        sum += v;
        if i >= window {
            sum -= values[i - window];
        }
        if i + 1 >= window {
            out.push(Some(sum / window as f64));
        } else {
            out.push(None);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sma_basic() {
        let sma = simple_moving_average(&[1.0, 2.0, 3.0, 4.0, 5.0], 3);
        assert_eq!(sma, vec![None, None, Some(2.0), Some(3.0), Some(4.0)]);
    }

    #[test]
    fn sma_window_one_is_identity() {
        let sma = simple_moving_average(&[10.0, 20.0], 1);
        assert_eq!(sma, vec![Some(10.0), Some(20.0)]);
    }

    #[test]
    fn sma_empty_input() {
        assert!(simple_moving_average(&[], 3).is_empty());
    }

    #[test]
    #[should_panic(expected = "window must be greater than zero")]
    fn sma_zero_window_panics() {
        simple_moving_average(&[1.0], 0);
    }
}
