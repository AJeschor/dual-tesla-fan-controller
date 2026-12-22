//! Temperature-to-duty mapping and curve evaluation.
//!
//! This module is **pure**: it performs no I/O, reads no clocks, and touches no
//! hardware. That makes every decision deterministic and unit-testable on any
//! machine (see `PROJECT_GUIDE.md` §6.2, §8.3).
//!
//! # Model
//!
//! The control input is a single temperature in degrees Celsius — the hotter of
//! the two GPUs (`max(T_P40, T_M40)`, §4.1). The output is a PWM duty percentage
//! in the range `0..=100`.
//!
//! The curve is a list of `(temperature_c, duty_percent)` control points. For a
//! temperature between two points the duty is linearly interpolated. Outside the
//! defined range the duty is clamped to the first/last point's duty, then
//! clamped again to the configured global min/max limits.
//!
//! # Provisional curve
//!
//! `PROJECT_GUIDE.md` §5 defines a provisional curve. The 35–40 °C interval is
//! intentionally interpreted as linear interpolation from 35% at 35 °C to 45% at
//! 40 °C; this is **ASSUMED** (`[PDEC-01]`) and must be confirmed during
//! calibration.
//!
//! # What is not here
//!
//! Hysteresis and ramp-rate limiting are stateful over time; they are modeled as
//! pure functions that accept the previous state as an input, so the controller
//! can own the state while this module owns the math.

use crate::errors::{ConfigError, CurveError};

/// A single control-point on the fan curve.
///
/// `temp_c` is the GPU temperature in degrees Celsius. `duty_percent` is the PWM
/// duty to apply at that temperature, in percent (`0..=100`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    /// Temperature in degrees Celsius.
    pub temp_c: f64,
    /// PWM duty percentage (`0..=100`).
    pub duty_percent: u8,
}

impl CurvePoint {
    /// Creates a control point. Validation happens in [`FanCurve::validate`].
    #[must_use]
    pub const fn new(temp_c: f64, duty_percent: u8) -> Self {
        Self {
            temp_c,
            duty_percent,
        }
    }
}

/// A validated temperature-to-duty curve.
///
/// Invariants after [`FanCurve::validate`] succeeds:
/// - at least two points exist (interpolation needs a span);
/// - temperatures are strictly increasing (no duplicates, no unsorted points);
/// - no temperature is NaN/infinite;
/// - duty values are within `0..=100` (enforced by the `u8` type) and within
///   the configured global min/max limits;
/// - `min_duty_percent <= max_duty_percent`.
#[derive(Debug, Clone, PartialEq)]
pub struct FanCurve {
    points: Vec<CurvePoint>,
    min_duty_percent: u8,
    max_duty_percent: u8,
}

impl FanCurve {
    /// Constructs a curve. Call [`Self::validate`] before use.
    #[must_use]
    pub fn new(points: Vec<CurvePoint>, min_duty_percent: u8, max_duty_percent: u8) -> Self {
        Self {
            points,
            min_duty_percent,
            max_duty_percent,
        }
    }

    /// Returns the provisional curve from `PROJECT_GUIDE.md` §5.
    ///
    /// This is a starting policy, not a calibrated result. The 35% floor below
    /// 35 °C and the linear 35–40 °C segment are **ASSUMED** (`[PDEC-01]`).
    #[must_use]
    pub fn provisional() -> Self {
        Self {
            points: vec![
                CurvePoint::new(35.0, 35),
                CurvePoint::new(40.0, 45),
                CurvePoint::new(45.0, 55),
                CurvePoint::new(50.0, 65),
                CurvePoint::new(55.0, 75),
                CurvePoint::new(60.0, 85),
                CurvePoint::new(65.0, 95),
                CurvePoint::new(70.0, 100),
            ],
            min_duty_percent: 35,
            max_duty_percent: 100,
        }
    }

    /// Control points, in temperature order.
    #[must_use]
    pub fn points(&self) -> &[CurvePoint] {
        &self.points
    }

    /// Configured minimum duty clamp.
    #[must_use]
    pub const fn min_duty_percent(&self) -> u8 {
        self.min_duty_percent
    }

    /// Configured maximum duty clamp.
    #[must_use]
    pub const fn max_duty_percent(&self) -> u8 {
        self.max_duty_percent
    }

    /// Validates the curve structure and limits.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] when the curve cannot be used safely:
    /// too few points, unsorted/duplicate temperatures, non-finite temperatures,
    /// or duty limits that are inconsistent or exclude a point's duty.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.points.len() < 2 {
            return Err(ConfigError::InvalidCurve {
                reason: "at least two control points are required".to_owned(),
            });
        }
        if self.min_duty_percent > self.max_duty_percent {
            return Err(ConfigError::OutOfRange {
                field: "curve.min_duty_percent",
                value: self.min_duty_percent.to_string(),
                expected: "<= curve.max_duty_percent",
            });
        }

        let mut prev_temp: Option<f64> = None;
        for (index, point) in self.points.iter().enumerate() {
            if !point.temp_c.is_finite() {
                return Err(ConfigError::InvalidValue {
                    field: "curve.points.temp_c",
                    reason: format!("point {index} temperature is not finite"),
                });
            }
            if let Some(prev) = prev_temp {
                if point.temp_c <= prev {
                    return Err(ConfigError::InvalidCurve {
                        reason: format!(
                            "temperatures must be strictly increasing (point {index}: {} <= {})",
                            point.temp_c, prev
                        ),
                    });
                }
            }
            // duty_percent is u8, so 0..=100 is the representable domain; reject
            // values outside the configured global limits explicitly.
            if point.duty_percent < self.min_duty_percent
                || point.duty_percent > self.max_duty_percent
            {
                return Err(ConfigError::OutOfRange {
                    field: "curve.points.duty_percent",
                    value: point.duty_percent.to_string(),
                    expected: "within curve.min_duty_percent..=curve.max_duty_percent",
                });
            }
            prev_temp = Some(point.temp_c);
        }
        Ok(())
    }

    /// Evaluates the duty for `temp_c` degrees Celsius.
    ///
    /// The curve must be validated first; this method still behaves defensively
    /// (it clamps output) but returns an error for structural problems.
    ///
    /// # Errors
    ///
    /// Returns [`CurveError`] if the curve is invalid or the temperature is not
    /// finite.
    pub fn duty_for_temperature(&self, temp_c: f64) -> Result<u8, CurveError> {
        self.validate()?;
        if !temp_c.is_finite() {
            return Err(ConfigError::InvalidValue {
                field: "temperature_c",
                reason: "temperature is not finite".to_owned(),
            }
            .into());
        }

        let duty = if temp_c <= self.points[0].temp_c {
            self.points[0].duty_percent
        } else if temp_c >= self.points[self.points.len() - 1].temp_c {
            self.points[self.points.len() - 1].duty_percent
        } else {
            // Find the bracketing segment. Points are sorted by validate().
            let mut result = self.points[self.points.len() - 1].duty_percent;
            for window in self.points.windows(2) {
                let lo = window[0];
                let hi = window[1];
                if temp_c >= lo.temp_c && temp_c <= hi.temp_c {
                    let span = hi.temp_c - lo.temp_c;
                    let ratio = if span == 0.0 {
                        1.0
                    } else {
                        (temp_c - lo.temp_c) / span
                    };
                    let lo_d = f64::from(lo.duty_percent);
                    let hi_d = f64::from(hi.duty_percent);
                    let interpolated = lo_d + (hi_d - lo_d) * ratio;
                    // Round to nearest integer duty percent; clamp to representable range.
                    let rounded = interpolated.round().clamp(0.0, 100.0);
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    {
                        result = rounded as u8;
                    }
                    break;
                }
            }
            result
        };

        Ok(duty.clamp(self.min_duty_percent, self.max_duty_percent))
    }
}

/// Applies a ramp limit to a duty change.
///
/// This is a pure function: the caller owns the previous duty and the elapsed
/// time. `max_up_percent_per_sec` / `max_down_percent_per_sec` limit how fast
/// the duty may increase/decrease. A limit of `f64::INFINITY` disables that
/// direction's limiting.
///
/// The returned value is clamped to `0..=100`.
#[must_use]
pub fn ramp_duty(
    current: u8,
    target: u8,
    max_up_percent_per_sec: f64,
    max_down_percent_per_sec: f64,
    dt_seconds: f64,
) -> u8 {
    let current_f = f64::from(current);
    let target_f = f64::from(target);
    let dt = if dt_seconds.is_finite() && dt_seconds > 0.0 {
        dt_seconds
    } else {
        // No elapsed time or invalid dt: do not move.
        return current;
    };

    let next = if target_f > current_f {
        let max_up = if max_up_percent_per_sec.is_finite() && max_up_percent_per_sec >= 0.0 {
            max_up_percent_per_sec
        } else {
            f64::INFINITY
        };
        let allowed = current_f + max_up * dt;
        target_f.min(allowed)
    } else if target_f < current_f {
        let max_down = if max_down_percent_per_sec.is_finite() && max_down_percent_per_sec >= 0.0 {
            max_down_percent_per_sec
        } else {
            f64::INFINITY
        };
        let allowed = current_f - max_down * dt;
        target_f.max(allowed)
    } else {
        current_f
    };

    let rounded = next.round().clamp(0.0, 100.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        rounded as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provisional() -> FanCurve {
        let c = FanCurve::provisional();
        c.validate().expect("provisional curve must be valid");
        c
    }

    #[test]
    fn provisional_curve_matches_guide_table() {
        let c = provisional();
        let expected = [
            (35.0, 35_u8),
            (40.0, 45),
            (45.0, 55),
            (50.0, 65),
            (55.0, 75),
            (60.0, 85),
            (65.0, 95),
            (70.0, 100),
        ];
        let actual: Vec<(f64, u8)> = c
            .points()
            .iter()
            .map(|p| (p.temp_c, p.duty_percent))
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn duty_clamps_below_first_point() {
        let c = provisional();
        assert_eq!(c.duty_for_temperature(-10.0).unwrap(), 35);
        assert_eq!(c.duty_for_temperature(34.9).unwrap(), 35);
    }

    #[test]
    fn duty_at_defined_points() {
        let c = provisional();
        for (t, d) in [(35.0, 35), (40.0, 45), (55.0, 75), (70.0, 100)] {
            assert_eq!(c.duty_for_temperature(t).unwrap(), d, "at {t}C");
        }
    }

    #[test]
    fn duty_interpolates_linearly_between_points() {
        let c = provisional();
        // Midpoints
        assert_eq!(c.duty_for_temperature(37.5).unwrap(), 40); // 35->45
        assert_eq!(c.duty_for_temperature(42.5).unwrap(), 50); // 45->55
        assert_eq!(c.duty_for_temperature(67.5).unwrap(), 98); // 95->100 rounds
        // A non-midpoint
        assert_eq!(c.duty_for_temperature(36.0).unwrap(), 37); // 35 + (45-35)*0.2 = 37
    }

    #[test]
    fn duty_is_100_at_and_above_70() {
        let c = provisional();
        assert_eq!(c.duty_for_temperature(70.0).unwrap(), 100);
        assert_eq!(c.duty_for_temperature(95.0).unwrap(), 100);
    }

    #[test]
    fn rejects_unsorted_points() {
        let c = FanCurve::new(
            vec![CurvePoint::new(40.0, 40), CurvePoint::new(30.0, 30)],
            0,
            100,
        );
        let err = c.validate().unwrap_err();
        assert!(matches!(err, ConfigError::InvalidCurve { .. }));
    }

    #[test]
    fn rejects_duplicate_temperatures() {
        let c = FanCurve::new(
            vec![CurvePoint::new(40.0, 40), CurvePoint::new(40.0, 50)],
            0,
            100,
        );
        assert!(c.validate().is_err());
    }

    #[test]
    fn rejects_too_few_points() {
        let c = FanCurve::new(vec![CurvePoint::new(40.0, 40)], 0, 100);
        assert!(c.validate().is_err());
    }

    #[test]
    fn rejects_non_finite_temperature() {
        let c = FanCurve::new(
            vec![CurvePoint::new(f64::NAN, 40), CurvePoint::new(50.0, 50)],
            0,
            100,
        );
        assert!(c.validate().is_err());
        let c = provisional();
        assert!(c.duty_for_temperature(f64::INFINITY).is_err());
    }

    #[test]
    fn rejects_duty_outside_configured_limits() {
        let c = FanCurve::new(
            vec![CurvePoint::new(30.0, 10), CurvePoint::new(70.0, 100)],
            35,
            100,
        );
        let err = c.validate().unwrap_err();
        assert!(matches!(
            err,
            ConfigError::OutOfRange {
                field: "curve.points.duty_percent",
                ..
            }
        ));
    }

    #[test]
    fn ramp_limits_increase() {
        // 10%/s, 1s elapsed => +10
        assert_eq!(ramp_duty(40, 80, 10.0, 10.0, 1.0), 50);
        // small dt
        assert_eq!(ramp_duty(40, 80, 10.0, 10.0, 0.1), 41);
        // target below limit
        assert_eq!(ramp_duty(40, 45, 10.0, 10.0, 1.0), 45);
    }

    #[test]
    fn ramp_limits_decrease() {
        assert_eq!(ramp_duty(80, 40, 10.0, 10.0, 1.0), 70);
        assert_eq!(ramp_duty(80, 75, 10.0, 10.0, 1.0), 75);
    }

    #[test]
    fn ramp_no_time_no_move() {
        assert_eq!(ramp_duty(40, 80, 10.0, 10.0, 0.0), 40);
        assert_eq!(ramp_duty(40, 80, 10.0, 10.0, -1.0), 40);
        assert_eq!(ramp_duty(40, 80, 10.0, 10.0, f64::NAN), 40);
    }

    #[test]
    fn ramp_infinite_limit_allows_immediate_change() {
        assert_eq!(ramp_duty(40, 100, f64::INFINITY, f64::INFINITY, 0.01), 100);
    }
}
