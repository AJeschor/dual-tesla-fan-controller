# Fan Control Algorithm

> **Status: placeholder.** Written in Stage 9 (fan-curve implementation); calibration results are added after Stage 15 (commissioning).

**Owns:** curve math, hysteresis, ramp limits, timing, and calibration results.

**Must not contain:** safety limits (see [`SAFETY.md`](SAFETY.md)) or raw hardware measurements.

Ownership follows [`PROJECT_GUIDE.md`](../PROJECT_GUIDE.md) §11.1. Until then, the provisional curve, evaluation semantics, and open decisions (`[PDEC-01]`–`[PDEC-05]`) are in `PROJECT_GUIDE.md` §5.
