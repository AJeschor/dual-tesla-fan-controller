# Safety

> Status: policy defined in `PROJECT_GUIDE.md` §7; pure decision logic exists in
> `src/safety.rs`. Hardware actuation is not implemented.

## Invariants (S1–S12)

S1 control uses `max(T_P40, T_M40)` from valid samples; S2 no stale telemetry;
S3 duty clamped; S4 writes only to a positively identified writable PWM channel;
S5 loss of trustworthy telemetry fails toward cooling; S6 logs distinguish
requested/accepted/read-back-verified; S7 one tachometer does not confirm two
fans; S8 BIOS remains independent; S9 startup verifies before writing; S10
crash/shutdown leave fans in a defined state; S11 fault transitions logged;
S12 simulation never writes hardware.

## Fail-safe behavior (implemented in pure policy)

- Missing/invalid/stale required telemetry => fail-safe duty (default 100%,
  `[PDEC-09]` ASSUMED) when actuation is possible.
- One-GPU fault defaults to fail-safe (`[PDEC-08]` ASSUMED); configurable.
- No curve duty available => fail-safe.
- Implausible temperatures (< -40 C or > 150 C) or non-finite values are
  rejected as invalid readings.

## Not yet implemented / unresolved

- Positive PWM channel identification (needs `[PHW-05..07,17]`).
- Actual sysfs write/read-back/restore behavior.
- Startup/shutdown duty policy `[PDEC-06/07]`.
- Staleness threshold `[PDEC-05]`, poll interval `[PDEC-04]`.
- Tachometer interpretation `[PHW-08/09]`.
