# Development Log

Append-only record of dated decisions, measurements, deviations, and gate
approvals. Normative policy lives in [`../PROJECT_GUIDE.md`](../PROJECT_GUIDE.md);
durable facts are promoted into the owning document in this directory.

## Entry format

- Date/time (local), stage, and author.
- Evidence tag per `PROJECT_GUIDE.md` §9 (`VERIFIED` / `OBSERVED` / `ASSUMED` / `UNRESOLVED`).
- What was done or observed (commands/output locations when relevant).
- Decision, risk, and next action.

## 2026-12-22 — Stage 1.3 / G1 (owner decision)

- **Evidence:** OBSERVED (owner instruction in session).
- **Decision:** Gate G1 approved. `PROJECT_GUIDE.md` is accepted as the
  authoritative guide.
- **Decision:** Simulation-only software groundwork is explicitly authorized
  before G2: fan curve, safety policy, config schema/validation, hardware-access
  traits, deterministic simulation, tests, and documentation. No hardware
  binding, no device identifiers invented, no PWM/sysfs writes, no BIOS/kernel/
  service changes.
- **Rationale:** The target Tesla PC is not set up; pure/simulated work reduces
  commissioning risk and is testable on a laptop. Stages 4–7 remain blocked on
  the real machine.
- **Risks:** `[PDEC-01..12]` and all `[PHW-*]` remain unresolved; simulation
  results do not validate real hardware behavior.
- **Next:** tooling hygiene (`rust-toolchain.toml`, CI), then simulation-only
  implementation with tests.
