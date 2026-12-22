# Fan Control Algorithm

> Status: pure curve/ramp implemented in `src/fan_curve.rs` with unit tests.
> Hysteresis/ramp integration into the control loop is not wired yet.

## Control input

`T_control = max(T_P40, T_M40)` (both valid, fresh). See `PROJECT_GUIDE.md` §4/§5.

## Provisional curve (ASSUMED until calibrated)

| Temp (C) | Duty (%) |
| ---:| ---:|
| < 35 | 35 (clamped to first point) |
| 35 | 35 |
| 40 | 45 |
| 45 | 55 |
| 50 | 65 |
| 55 | 75 |
| 60 | 85 |
| 65 | 95 |
| >= 70 | 100 |

The 35–40 C segment is linear interpolation (35%→45%) as an explicit assumption
(`[PDEC-01]`). Values between points are linearly interpolated and rounded to the
nearest integer percent; result is clamped to configured min/max.

## Ramp limiting

`ramp_duty(current, target, max_up_per_s, max_down_per_s, dt_s)` limits how fast
duty may change. Non-positive/invalid `dt` yields no movement; infinite limit
disables limiting for that direction. This is pure; the controller owns state.

## Open decisions

Hysteresis `[PDEC-02]`, ramp rates `[PDEC-03]`, poll interval `[PDEC-04]`,
35–40 C confirmation `[PDEC-01]`, acoustic ceiling `[PDEC-12]`.
