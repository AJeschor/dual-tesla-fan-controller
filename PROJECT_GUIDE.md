# Project Guide

Authoritative development and implementation guide for
`dual-tesla-fan-controller`: a Rust daemon on Debian 13 (Trixie) that monitors
two NVIDIA Tesla GPUs and drives two PWM fans from the hotter GPU's temperature.

| Field | Value |
| --- | --- |
| Document version | 1.2 |
| Status | Active — G1 approved; simulation-only groundwork authorized pre-G2 |
| Last updated | 2026-12-22 |
| Scope | Project-wide objectives, hardware baseline, control rules, architecture, safety, workflow |
| Owner | Project owner (repository maintainer) |
| Review trigger | Any stage gate, hardware change, or safety-relevant code change |

## 1. How to use this guide

This guide is the single source of truth for **why** the project exists, **what**
it must do, and **how** work is staged. It does not replace narrower documents:

- [`README.md`](README.md) — orientation and build commands.
- [`docs/`](docs/README.md) — per-topic detail (architecture, hardware, safety,
  operations).
- Directory `README.md` files — scope of each directory.

Precedence when documents disagree:

1. This guide for project-wide rules and stage order.
2. [`docs/SAFETY.md`](docs/SAFETY.md) for safety detail.
3. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for structural detail.
4. Everything else.

Record the conflict and fix it in the same change; do not silently follow one
document.

Any statement about the machine, its Linux interfaces, or test outcomes must
carry one of the evidence tags defined in §9.

## 2. Project objective

Build a reliable Rust application that:

1. Reads the temperature of two NVIDIA Tesla GPUs.
2. Uses `max(T_P40, T_M40)` as the control temperature.
3. Maps that temperature to a PWM duty through a configurable, calibrated curve.
4. Drives both fans through the single motherboard PWM header that feeds their
   splitter.
5. Fails toward cooling when telemetry or actuation is unreliable, and never
   reports more certainty than it has.

Non-goals for this phase: per-fan independent control, GPU clock/power tuning,
chassis fan management, remote telemetry, and GUI tooling.

## 3. Hardware configuration

All entries below are project-provided specifications. They describe the
intended machine, not verified Linux behavior. Evidence tags apply per §9.

### 3.1 Platform

| Component | Specification | Evidence |
| --- | --- | --- |
| Operating system | Debian 13 (Trixie) | OBSERVED (intended target) |
| Motherboard | ASUS ROG MAXIMUS XI FORMULA (Intel Z390) | OBSERVED (provided) |
| CPU | Intel Core i9-9900K | OBSERVED (provided) |
| GPU 1 | NVIDIA Tesla P40 24 GB, intended for `PCIEX16_1` | OBSERVED (provided); placement UNRESOLVED `[PHW-03]` `[PHW-14]` |
| GPU 2 | NVIDIA Tesla M40 12 GB, intended for `PCIEX16_2` | OBSERVED (provided); placement UNRESOLVED `[PHW-04]` `[PHW-14]` |
| Display output | Intel integrated graphics | OBSERVED (provided) |
| RAM | 64 GB DDR4 | OBSERVED (provided) |
| PSU | Thermaltake Toughpower 1000 W | OBSERVED (provided) |
| Case | Corsair Obsidian 750D Airflow | OBSERVED (provided) |

### 3.2 Cooling subsystem

| Item | Specification | Evidence |
| --- | --- | --- |
| Fans | 2 × HA8020H12SB-Z, each 12 V / 0.3 A | OBSERVED (provided) |
| Connection | Both fans on one 4-pin PWM splitter | OBSERVED (provided); splitter model UNRESOLVED `[PHW-09]` |
| Motherboard header | ASUS H_AMP | OBSERVED (provided) |
| Header rating | 12 V, 3 A, 36 W | OBSERVED (provided) |
| Combined fan load | 0.6 A nominal, 7.2 W nominal | Derived from provided values |
| Control signal | One PWM output drives both fans | Derived from the shared splitter |

Load is nominally 20% of the header's rated current and power by simple
arithmetic. This says nothing about splitter quality, cable rating, inrush
current, or stalled-fan current; those remain unverified `[PHW-09]`.

### 3.3 What is not yet known

Linux exposure and control of the H_AMP header are **not** established by the
specifications above. The motherboard's Super I/O device, the corresponding
`hwmon` instance, the PWM channel number, its enable mode, and whether the
header is software-controllable at all are all unresolved and registered in
§11.3. Do not treat the presence of a header rating as evidence that software
can drive it.

## 4. Control objective

### 4.1 Control temperature

```text
T_control = max(T_P40, T_M40)
```

Both fans follow `T_control`. There is no per-fan temperature mapping in this
phase: the splitter presents one PWM input, so one duty value is applied to
both fans.

### 4.2 GPU identity

GPU identity must be persistent and must not depend on enumeration order:

| Signal | Role |
| --- | --- |
| UUID | Primary persistent identifier; all configuration and logs reference it |
| PCI BDF | Validates physical placement and detects slot changes |
| Model | Additional check against the expected Tesla model |

Rules:

- Never use NVIDIA enumeration indexes (`0`, `1`, ...) as configuration keys or
  log identifiers for binding decisions.
- Resolve UUID → BDF → model as a tuple and compare with the recorded inventory.
- A mismatch (wrong BDF, wrong model, unexpected UUID) is a fault, not a warning.
- If a GPU cannot be resolved unambiguously, do not begin normal control.

### 4.3 Identity binding procedure

To be executed and recorded in Stage 5 (read-only):

1. Enumerate GPUs through NVML and through PCI (`lspci`-level inspection).
2. Record UUID, BDF, model, and serial (if exposed) per device.
3. Confirm the P40/M40 assignment matches the intended slots.
4. Repeat the observation after a reboot or driver reload to confirm stability.
5. Store results in [`docs/HARDWARE_INVENTORY.md`](docs/HARDWARE_INVENTORY.md)
   and register anything still unverified.

## 5. Fan curve

### 5.1 Provisional curve

| GPU temperature | PWM duty |
| --- | --- |
| Below 35 °C | 35% |
| 40 °C | 45% |
| 45 °C | 55% |
| 50 °C | 65% |
| 55 °C | 75% |
| 60 °C | 85% |
| 65 °C | 95% |
| 70 °C or higher | 100% |

The curve is **provisional**. It is a starting policy, not a calibrated result,
and must be validated physically before automatic operation.

### 5.2 Evaluation semantics

- Duty is derived by linear interpolation between adjacent points.
- Duty is clamped to `[35%, 100%]` for normal control; the 35% floor is a
  property of this curve, not a universal minimum for the fans.
- `T_control >= 70 °C` yields 100%.
- The guide does not define behavior for the 35–40 °C interval beyond
  interpolation from the 35% floor to 45% at 40 °C. That interpretation is
  ASSUMED and requires confirmation `[PDEC-01]`.
- Missing curve points, unsorted points, duplicate temperatures, or duty outside
  `0–100%` must be rejected at configuration validation.

### 5.3 Required capabilities

The implementation must support, via configuration:

- Interpolation between curve points.
- Hysteresis to prevent oscillation around a point.
- Separate ramp-up and ramp-down rate limits.
- Configurable minimum and maximum duty limits.
- A poll interval and a telemetry staleness threshold.

Concrete values for hysteresis, ramp rates, interval, and staleness are
unresolved `[PDEC-02]` `[PDEC-03]` `[PDEC-04]` `[PDEC-05]`; they must be chosen
with justification and, where relevant, physical measurement.

### 5.4 Calibration

Calibration must record, at minimum: starting duty threshold, duty-to-RPM
response, acoustic behavior, steady-state GPU temperatures, and time to cool
after load removal. Results belong in
[`docs/FAN_CONTROL_ALGORITHM.md`](docs/FAN_CONTROL_ALGORITHM.md) and
[`docs/DEVELOPMENT_LOG.md`](docs/DEVELOPMENT_LOG.md). Fan behavior data is
unresolved `[PHW-11]` `[PHW-12]`.

## 6. Technical architecture

### 6.1 Process model

- One long-running process supervised by systemd (Stage 17).
- Single control loop with a bounded poll interval; synchronous library calls.
- No async runtime unless a later stage documents a concrete need.
- Deterministic timing in tests through an injected clock, not sleeps.
- Startup fails closed: no normal control until configuration, GPU identity, and
  the PWM channel are all validated.

### 6.2 Modules

| Module | Responsibility | Direct hardware I/O |
| --- | --- | --- |
| `src/main.rs` | Entry point: arguments, logging setup, startup sequence, exit codes | No |
| `src/lib.rs` | Library root; exposes modules for tests | No |
| `src/config.rs` | Parse and validate TOML; produce typed configuration | No |
| `src/gpu_monitor.rs` | NVML-backed temperature and identity source behind a trait | Yes (NVML) |
| `src/hwmon.rs` | Discover `hwmon` devices, validate channels, read/write PWM | Yes (sysfs) |
| `src/fan_controller.rs` | Orchestrate sampling, curve, safety, actuation, logging | No (uses abstractions) |
| `src/fan_curve.rs` | Pure temperature-to-duty calculation, hysteresis, ramps | No |
| `src/safety.rs` | Fault classification, stale-data policy, fail-safe decisions | No |
| `src/logging.rs` | Logging initialization and record formatting | No |
| `src/errors.rs` | Shared error types and context | No |

### 6.3 Dependency direction

```text
main ──> config, logging
main ──> fan_controller
fan_controller ──> gpu_monitor, fan_curve, safety, hwmon
safety, fan_curve ──> (pure logic, no I/O)
hwmon, gpu_monitor ──> errors
```

Rules:

- `fan_curve` and `safety` must be pure and unit-testable without a GPU or root.
- `fan_controller` must not read sysfs or call NVML directly.
- Hardware modules expose traits (or equivalents) so tests can substitute
  scripted telemetry and a recording actuator.
- Hardware identifiers are resolved at runtime from configuration and discovery;
  never hard-coded.

### 6.4 Runtime sequence

Startup:

1. Parse arguments and locate the configuration file.
2. Initialize logging to stdout/stderr (journald captures it).
3. Load and validate configuration; abort on any error.
4. Initialize NVML; resolve UUID, BDF, and model for both GPUs; compare with the
   recorded inventory.
5. Resolve the `hwmon` device and PWM channel; verify the channel is writable
   without changing it.
6. Read the current PWM value and enable mode; record the baseline.
7. Read the tachometer, if exposed, and record what it can and cannot prove.
8. Enter the control loop only if steps 1–7 succeeded.

Control loop, each iteration:

1. Sample both GPU temperatures with timestamps.
2. Validate freshness, type, and plausibility.
3. Compute `T_control` and evaluate the curve, hysteresis, and ramp limits.
4. Apply safety decisions, including fail-safe overrides.
5. Write duty only if the channel is positively identified and writable.
6. Read back the requested value where the interface supports it.
7. Log requested, accepted, and verified values as separate fields.
8. Sleep until the next scheduled tick.

Shutdown (signal or fatal fault): stop the loop, apply the approved shutdown
policy `[PDEC-07]`, log the final state, exit non-zero only for faults.

### 6.5 Dependencies

- GPU telemetry: NVML through a binding crate, `nvml-wrapper` preferred, subject
  to verified compatibility with the installed driver `[PSYS-03]`.
- Configuration: TOML with typed deserialization.
- No additional dependency without a written justification in the stage that
  adds it, and no dependency that duplicates the standard library trivially.
- Dependencies are added only when implementation reaches the module that needs
  them; this guide authorizes none by itself.

## 7. Safety

### 7.1 Non-negotiable invariants

| ID | Invariant |
| --- | --- |
| S1 | Normal control uses exactly `max(T_P40, T_M40)` from validated samples. |
| S2 | No control decision may use telemetry older than the staleness threshold. |
| S3 | Duty requests are clamped to the configured floor and ceiling. |
| S4 | Writes are permitted only to a positively identified, writable PWM channel. |
| S5 | On loss of trustworthy telemetry, fail toward cooling: request maximum duty if S4 holds; otherwise do not write and raise a loud fault. |
| S6 | Logs distinguish *requested*, *write-accepted*, *read-back verified*, and *tach-confirmed*. |
| S7 | One tachometer reading is never treated as confirmation that both fans turn. |
| S8 | The OS is never assumed to be the only thermal protection; BIOS fan control remains an independent layer. |
| S9 | Startup never assumes the previous PWM state; it reads and verifies before changing anything. |
| S10 | Crash and shutdown leave the fans in a defined, documented state. |
| S11 | Every fault transition is logged with cause, action, and recovery. |
| S12 | Simulation or dry-run modes never write to hardware. |

### 7.2 Positive identification of the PWM channel

A channel is "positively identified" only when all of the following hold:

- The `hwmon` device is the one recorded in the hardware inventory, matched by
  chip name and device path observed on this machine.
- The channel's `pwm*` file is the one mapped to the H_AMP header, confirmed
  during Stage 6/7 and recorded.
- The channel's enable mode permits software control.
- The file is opened read-write by the process without error.
- No other service or tool is known to control the same channel `[PSYS-07]`.

### 7.3 Fault handling

| Fault | Detection | Default action | Duty behavior |
| --- | --- | --- | --- |
| One GPU missing | NVML enumeration or identity check fails for one device | Degrade and alert; do not silently control on one GPU `[PDEC-08]` | Fail-safe maximum if S4 holds |
| Both GPUs missing | No valid devices | Stop normal control; exit non-zero after fail-safe attempt | Fail-safe maximum if S4 holds |
| Invalid telemetry | Non-numeric, negative, implausible, or out-of-range sample | Reject sample; count toward staleness | Fail-safe when threshold reached |
| NVML initialization failure | Library or driver error at startup | Do not enter normal control | Fail-safe maximum if S4 holds; else exit |
| Stale telemetry | Sample age exceeds threshold | Treat as invalid | Fail-safe maximum if S4 holds |
| Missing `hwmon` device | Discovery fails or chip mismatch | Do not touch any channel; alert; exit non-zero | BIOS control remains |
| PWM write failure | Write returns error | Bounded retries, then alarm | Do not claim maximum applied |
| Zero RPM | Tach reads 0 while duty is above the configured check point | Alarm with likely causes `[PDEC-10]` | Maximum only if S4 holds; otherwise alert |
| Unexpected mapping | UUID/BDF/model or `hwmon` identity mismatch | Refuse to actuate | BIOS control remains |
| Crash | Process dies unexpectedly | systemd restart policy (Stage 17) | Defined by startup sequence; verify state |
| Shutdown | `SIGTERM`/`SIGINT` | Stop loop, apply shutdown policy `[PDEC-07]` | Policy pending approval |
| Reboot | Host restart | BIOS controls fans until service starts | Verify header mode at startup |

"Fail-safe maximum" means: the identified channel accepted a write of 100% duty.
If the write was not accepted, the correct log message is that maximum duty could
not be applied — never that it was.

### 7.4 Stale telemetry

- Each sample carries a timestamp from a monotonic clock.
- If the newest valid sample for either GPU exceeds the threshold `[PDEC-05]`,
  normal curve control is suspended.
- Recovery requires a fresh, valid sample for both GPUs and a documented
  re-entry path through the safety layer; the curve does not resume mid-fault.
- Repeated read failures are faults even if the last value looks plausible.

### 7.5 Maximum duty claims

The application may claim "maximum duty applied" only when:

1. The channel was positively identified per §7.2.
2. The write completed without error.
3. A read-back, where supported, is consistent with the requested value; or the
   log explicitly states that only write acceptance, not read-back, was
   available.

Tachometer readings are supplementary evidence and are limited by §7.6.

### 7.6 Tachometer limitations

A conventional 4-pin splitter typically forwards the tachometer signal of only
one fan, and some splitters forward none. Consequences:

- One RPM value cannot confirm that both fans are turning.
- Zero RPM may mean a stalled fan, an unconnected tach wire, or a splitter
  without tach support `[PHW-09]`.
- RPM is never used as the primary feedback signal for the control loop.
- Verification of both fans requires physical inspection or independent
  measurement during commissioning.

### 7.7 BIOS independence

The BIOS fan profile and its thermal protection must remain functional and
independent of the daemon. The project must not depend on the OS to prevent
overheating, and must not require BIOS changes to be safe. If software control
fails, the platform must still cool itself. BIOS settings are not to be modified
during this project without explicit approval.

### 7.8 Lifecycle safety

- **Startup:** verify before writing; never inherit assumptions from the previous
  run.
- **Crash:** assume the last duty persists until systemd restarts the process or
  the platform intervenes; the restart path must re-verify identity and
  writability.
- **Shutdown:** apply the approved policy; do not leave fans stopped while GPUs
  are still hot.
- **Reboot:** verify the PWM mode and current duty before the first write.

### 7.9 Commissioning gate

Any physical PWM write, including a single test write, requires explicit owner
approval, a documented test plan, a rollback procedure, and a development-log
entry. Until then, all work is read-only or simulated.

## 8. Development principles

1. **Small stages.** Implement one stage at a time, with explicit completion
   criteria. Do not skip stages.
2. **Documentation alongside code.** A change that alters behavior updates the
   affected document in the same change.
3. **Separation of simulation and control.** Simulation is a first-class mode
   and never writes to hardware.
4. **Simulation is the default during development.**
5. **No hardware writes without approval.** Read-only inspection is allowed;
   writes require the commissioning gate.
6. **Minimal dependencies.** Every dependency needs a stated reason and a
   maintenance check.
7. **Structured errors.** Return typed errors with context; never ignore a
   failure silently.
8. **Preserve working functionality.** Do not regress verified behavior to make
   a new stage easier.
9. **Organized repository.** Keep files in their documented directories and
   update indexes when adding documents.
10. **No invented facts.** Do not invent hardware identifiers, test results,
    thresholds, or compatibility claims. Use evidence tags and placeholders.

## 9. Evidence classification

### 9.1 Definitions

| Tag | Meaning | Minimum support |
| --- | --- | --- |
| VERIFIED | Reproduced on the target machine or by an automated test | Command/test, date, and recorded output location |
| OBSERVED | Seen at least once, or stated by a specific source, but not independently reproduced | Source and date; reproduction step noted if available |
| ASSUMED | Design premise accepted provisionally | Rationale and the stage that will confirm or reject it |
| UNRESOLVED | Unknown; placeholder exists | Placeholder ID from §11.3 |

### 9.2 Rules

- Safety-critical claims must be VERIFIED before automatic operation is enabled.
- A value may move from ASSUMED to VERIFIED only with recorded evidence.
- Contradictory evidence demotes a claim immediately and must be logged.
- Placeholders must not be replaced by guesses; resolve them or keep them.
- Logs and documentation use the tags explicitly where a claim could be
  mistaken for measured fact.

## 10. Development roadmap

### 10.1 Stage overview

| # | Stage | Status |
| --- | --- | --- |
| 1 | Create project structure | Complete |
| 2 | Write directory README files | Complete |
| 3 | Write this central project guide | Complete — G1 approved 2026-12-22 |
| 4 | Complete hardware inventory | Not started |
| 5 | Establish GPU identities | Not started |
| 6 | Investigate Super I/O and hwmon compatibility | Not started |
| 7 | Verify H_AMP PWM control feasibility | Not started |
| 8 | Implement GPU monitoring | Not started |
| 9 | Implement fan-curve calculations | Not started |
| 10 | Implement hwmon discovery | Not started |
| 11 | Implement safety logic | Not started |
| 12 | Implement simulation | Not started |
| 13 | Complete automated tests | Not started |
| 14 | Prepare hardware-control functionality | Not started |
| 15 | Commission physical fan control after approval | Not started |
| 16 | Enable automatic operation after successful commissioning | Not started |
| 17 | Create and validate systemd deployment | Not started |

### 10.2 Completion criteria

| # | Stage | Deliverable | Done when | Gate |
| --- | --- | --- | --- | --- |
| 1 | Project structure | Git repository with Cargo crate, directories, placeholders, `.gitignore` | Required tree exists; `cargo build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass; no hardware access in code; status recorded | — |
| 2 | Directory READMEs | Root and per-directory README files | Every directory explains purpose, responsibilities, file types, examples, relationships, and conventions; relative links resolve; no unimplemented file is described as existing | — |
| 3 | Project guide | This document | Objectives, hardware baseline, control rules, architecture, safety, evidence system, roadmap with criteria, documentation standards, and AI workflow are present; placeholders registered; owner approval recorded | G1 (passed 2026-12-22) |
| 4 | Hardware inventory | `docs/HARDWARE_INVENTORY.md` | Platform, GPUs, fans, header, splitter, and OS facts recorded with evidence tags; read-only commands documented; unknown items registered; no writes performed | — |
| 5 | GPU identities | Inventory entries for both GPUs | UUID, BDF, and model recorded per GPU and matched to intended slots; stability confirmed by a second observation; no enumeration index used as identity | — |
| 6 | Super I/O and hwmon | `docs/HARDWARE_COMPATIBILITY.md` | Super I/O device, bound driver, `hwmon` instance, chip name, PWM channels, and exposed tach channels recorded from the target; conflicts noted; read-only only | — |
| 7 | H_AMP feasibility | Compatibility finding and fallback plan | Evidence that the H_AMP PWM signal is exposed and its mode is controllable; mapping to the correct channel documented; if a write test is required, it is approved and logged; fallback (alternative header or controller) documented | G2 |
| 8 | GPU monitoring | `gpu_monitor` implementation | Reads both temperatures through NVML; resolves UUID/BDF/model; returns typed errors; handles missing devices; unit tests use a fake source; no panics on malformed data; docs updated | — |
| 9 | Fan curve | `fan_curve` implementation | Pure function; interpolation, clamping, hysteresis, ramp limits, and limits are configurable; boundary tests include 35/40/70 °C; 35–40 °C interpretation is approved `[PDEC-01]`; docs updated | — |
| 10 | hwmon discovery | `hwmon` implementation | Read-only discovery over fixture trees and the real host; validates chip/device/channel; default run performs no writes; tests cover missing files, malformed values, and mode mismatches | — |
| 11 | Safety logic | `safety` implementation | Invariants S1–S12 encoded; fault matrix cases tested; staleness and fail-safe decisions are pure functions; no hardware access in the policy layer; safety limits approved and documented | — |
| 12 | Simulation | Deterministic simulator | Fake clock, scripted telemetry, recording actuator; scenario traces reproduce curve, hysteresis, ramp, and fault behavior; development default is simulation; logs show requested vs accepted vs verified | — |
| 13 | Automated tests | Test suite and `docs/TESTING.md` | Unit and integration tests cover config, curve, safety, discovery, and controller sequencing; hardware tests are opt-in and ignored by default; full check suite passes | — |
| 14 | Hardware-control preparation | Dry-run-capable actuator and test plan | Actuator path exists behind explicit flag; rollback and restore procedure written; safety review complete; no automatic enablement; approval requested | G3 |
| 15 | Commissioning | Recorded physical test results | Approved tests confirm header mapping and both fans respond across duty steps including maximum; tach behavior characterized; starting duty and limits validated; baseline restored; results logged; failures trigger rollback | G4 |
| 16 | Automatic operation | Continuously running control with supervision | Operation enabled with monitoring window; alarms verified; fail-safe behavior observed; no unexplained duty oscillation; owner sign-off recorded; rollback criteria documented | — |
| 17 | systemd deployment | Installed unit and validation evidence | Unit verified, started, stopped, restarted, and boot-tested on the target; permissions and hardening confirmed; logs reach the journal; failure injection behaves as designed; enablement approved | G5 |

### 10.3 Gates

| Gate | After stage | Decision |
| --- | --- | --- |
| G1 | 3 | Approve this guide before hardware discovery. **Passed 2026-12-22 (owner approval).** Simulation-only groundwork (curve/safety/config/traits/tests/docs), no hardware binding, no PWM writes, is explicitly authorized before G2. |
| G2 | 7 | Proceed with software implementation, or redesign if H_AMP PWM is not controllable. |
| G3 | 14 | Authorize physical PWM writes. |
| G4 | 15 | Accept commissioning evidence and authorize continuous operation. |
| G5 | 17 | Authorize service enablement. |

A gate is passed only with explicit owner approval recorded in
[`docs/DEVELOPMENT_LOG.md`](docs/DEVELOPMENT_LOG.md), or in this guide's stage
table if the log does not yet exist. No stage begins before its gate.

### 10.4 Stage workflow

1. Read this guide and the relevant directory README.
2. Inspect current code and documentation.
3. Confirm the previous stage is complete and its gate passed.
4. Define the change and its completion criteria.
5. Implement, including tests and documentation.
6. Run formatting, lint, and tests.
7. Record decisions and evidence in the development log.
8. Report modified files, risks, and the recommended next stage.
9. Stop and wait for approval.

## 11. Documentation standards

### 11.1 Required documents and ownership

| Document | Owns | Must not contain |
| --- | --- | --- |
| [`README.md`](README.md) | Orientation, status, layout, build commands | Design detail or hardware claims |
| `PROJECT_GUIDE.md` | Objectives, rules, architecture, safety policy, roadmap, workflow | Step-by-step operational procedures |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Component boundaries, data flow, dependency rules | Configuration key reference, hardware inventory |
| [`docs/HARDWARE_INVENTORY.md`](docs/HARDWARE_INVENTORY.md) | Observed machine facts and identifiers | Design rationale, unverified compatibility |
| [`docs/HARDWARE_COMPATIBILITY.md`](docs/HARDWARE_COMPATIBILITY.md) | Verified support, driver/kernel constraints, fallbacks | Speculative compatibility claims |
| [`docs/FAN_CONTROL_ALGORITHM.md`](docs/FAN_CONTROL_ALGORITHM.md) | Curve math, hysteresis, ramps, timing, calibration results | Safety limits, hardware measurements |
| [`docs/SAFETY.md`](docs/SAFETY.md) | Limits, fail-safe policy, fault response, procedures | General architecture narrative |
| [`docs/INSTALLATION.md`](docs/INSTALLATION.md) | Build, install, permissions, deployment steps | Configuration schema |
| [`docs/CONFIGURATION.md`](docs/CONFIGURATION.md) | Schema, keys, defaults, validation, examples | Hardware facts |
| [`docs/TESTING.md`](docs/TESTING.md) | Test strategy, fixtures, mocks, hardware validation procedure | Unverified test results |
| [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md) | Symptom → cause → check → fix, log interpretation | Design rationale |
| [`docs/DEVELOPMENT_LOG.md`](docs/DEVELOPMENT_LOG.md) | Dated decisions, measurements, deviations, gate approvals | Normative policy |

Directory README files remain scoped to their directory and link to the owners
above instead of duplicating them.

### 11.2 Rules

- One canonical location per fact; other documents link to it.
- Every hardware or compatibility claim carries an evidence tag.
- Use relative links for in-repository targets.
- Tables for inventories, matrices, keys, and stage criteria.
- Keep documents short enough to review in one sitting; split by topic when
  they grow.
- Update [`CHANGELOG.md`](CHANGELOG.md) for notable changes.

### 11.3 Placeholder register

Placeholders use the form `[PHW-nn]` (hardware), `[PSYS-nn]` (system/software),
and `[PDEC-nn]` (project decision). Resolve them only with recorded evidence or
an explicit owner decision. Until resolved, the placeholder stands.

#### Hardware

| ID | Missing item | Why it matters | Resolve at | Status |
| --- | --- | --- | --- | --- |
| `[PHW-01]` | UUID of the Tesla P40 | Primary identity for configuration and logs | 5 | UNRESOLVED |
| `[PHW-02]` | UUID of the Tesla M40 | Primary identity for configuration and logs | 5 | UNRESOLVED |
| `[PHW-03]` | Actual PCI BDF of the P40 | Confirms placement in `PCIEX16_1` | 5 | UNRESOLVED |
| `[PHW-04]` | Actual PCI BDF of the M40 | Confirms placement in `PCIEX16_2` | 5 | UNRESOLVED |
| `[PHW-05]` | Super I/O chip model and bound driver | Determines whether hwmon can see the header | 6 | UNRESOLVED |
| `[PHW-06]` | `hwmon` instance and chip name for H_AMP | Required for positive identification | 6 | UNRESOLVED |
| `[PHW-07]` | PWM channel number, enable mode, value range | Required to actuate safely | 6 | UNRESOLVED |
| `[PHW-08]` | Tachometer channel(s) exposed by the header | Defines what RPM can and cannot show | 6 | UNRESOLVED |
| `[PHW-09]` | Splitter model and tach wiring | Explains single-tach limitation | 4 | UNRESOLVED |
| `[PHW-10]` | GPU thermal limits (throttle, shutdown) | Safety thresholds and alert policy | 4 | UNRESOLVED |
| `[PHW-11]` | Fan start duty, stall behavior, RPM range | Minimum usable duty and zero-RPM detection | 15 | UNRESOLVED |
| `[PHW-12]` | Fan airflow, noise, and RPM vs duty response | Calibration of the curve | 15 | UNRESOLVED |
| `[PHW-13]` | GPU power draw and PSU/cabling budget | Confirms platform power margin | 4 | UNRESOLVED |
| `[PHW-14]` | PCIe link width/speed and actual slot placement | Validates physical installation | 4 | UNRESOLVED |
| `[PHW-15]` | BIOS fan profile and H_AMP mode setting | Baseline behavior and handover safety | 4 | UNRESOLVED |
| `[PHW-16]` | Ambient and case airflow baseline | Interprets temperatures during calibration | 15 | UNRESOLVED |
| `[PHW-17]` | Whether H_AMP PWM is software-controllable and unshared | Core feasibility question | 7 | UNRESOLVED |

#### System and software

| ID | Missing item | Why it matters | Resolve at | Status |
| --- | --- | --- | --- | --- |
| `[PSYS-01]` | Kernel version and relevant kernel configuration | Driver and sysfs behavior baseline | 4 | UNRESOLVED |
| `[PSYS-02]` | NVIDIA driver and NVML library versions | Determines telemetry capabilities | 4 | UNRESOLVED |
| `[PSYS-03]` | `nvml-wrapper` compatibility with that driver | Dependency choice depends on it | 8 | UNRESOLVED |
| `[PSYS-04]` | Need for persistence mode or exclusive access | Affects setup and permissions | 8 | UNRESOLVED |
| `[PSYS-05]` | systemd version, service user, install prefix | Deployment design | 17 | UNRESOLVED |
| `[PSYS-06]` | Available log rotation mechanism | Retention design | 17 | UNRESOLVED |
| `[PSYS-07]` | Other software controlling the same `hwmon` channel | Prevents write conflicts | 6 | UNRESOLVED |

#### Project decisions

| ID | Decision needed | Default until decided | Resolve at | Status |
| --- | --- | --- | --- | --- |
| `[PDEC-01]` | Curve behavior between 35 °C and 40 °C | Interpolate 35% → 45% | 9 | ASSUMED |
| `[PDEC-02]` | Hysteresis magnitude and directionality | None implemented | 9 | UNRESOLVED |
| `[PDEC-03]` | Ramp-up and ramp-down rate limits | No rate limiting | 9 | UNRESOLVED |
| `[PDEC-04]` | Poll interval | Not chosen | 9 | UNRESOLVED |
| `[PDEC-05]` | Telemetry staleness threshold | Not chosen; stale data never used | 11 | UNRESOLVED |
| `[PDEC-06]` | Startup duty policy before first valid sample | No writes until sample is valid | 11 | UNRESOLVED |
| `[PDEC-07]` | Shutdown duty policy | Not chosen | 11 | UNRESOLVED |
| `[PDEC-08]` | One-GPU fault: fail-safe maximum vs degraded control | Fail-safe maximum | 11 | ASSUMED |
| `[PDEC-09]` | Fail-safe duty value | 100% when writable | 11 | ASSUMED |
| `[PDEC-10]` | Zero-RPM alert threshold and action | Alert; no automatic conclusion | 11 | UNRESOLVED |
| `[PDEC-11]` | Reject unknown configuration keys | Reject | 9 | ASSUMED |
| `[PDEC-12]` | Duty ceiling below 100% for acoustic limits | 100% | 9 | UNRESOLVED |

Every placeholder listed here must be referenced where it is relevant; the
register is the canonical index of what is not yet known.

## 12. AI development instructions

These rules apply to any AI agent or human contributor making changes.

### 12.1 Before modifying files

1. Read this guide.
2. Read the README for the directory being changed.
3. Inspect the existing implementation; do not assume it matches the plan.
4. Check [`docs/DEVELOPMENT_LOG.md`](docs/DEVELOPMENT_LOG.md) for recent
   decisions.
5. State the intended change and its completion criteria.
6. Confirm no unrelated change is needed; avoid drive-by edits.

### 12.2 After modifying files

1. Run the verification suite and confirm each result:
   `cargo fmt --check`, `cargo check`,
   `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   and `cargo doc --no-deps`. Report any check that was not run, and why.
2. Keep rustdoc comments (`//!` module docs, `///` item docs) accurate for
   every changed public item.
3. Update affected documentation, including safety-relevant documents.
4. Record decisions, evidence, and gate approvals in the development log.
5. Summarize every modified file.
6. Identify outstanding risks and unresolved placeholders.
7. Recommend the next stage.

### 12.3 Prohibited actions

- Proceeding to a later stage without explicit approval.
- Writing PWM sysfs attributes, running `pwmconfig`, or enabling automatic fan
  control before the commissioning gate.
- Modifying BIOS settings, kernel parameters, or kernel module state.
- Installing packages unrelated to the approved stage.
- Creating or enabling the systemd service before Stage 17.
- Replacing a placeholder with a guess.
- Claiming a measurement, compatibility result, or safety outcome that was not
  actually obtained.

### 12.4 Required report format

After each change, report:

```text
Stage:
Modified files:
Summary:
Verification performed:
Evidence recorded:
Outstanding risks / placeholders:
Recommended next stage:
Approval required: yes/no
```

## 13. Hardware and system restrictions in force

Until the relevant gate is passed and explicitly authorized:

- Do not write PWM sysfs attributes.
- Do not run `pwmconfig`.
- Do not modify BIOS settings.
- Do not change kernel parameters.
- Do not load or unload kernel modules.
- Do not install unrelated packages.
- Do not enable automatic fan control.
- Do not create or enable the systemd service.
- Read-only inspection commands are allowed and should be recorded.

The only exception is a commissioning test explicitly approved in writing with a
test plan and rollback procedure.

## 14. Risks and open questions

| ID | Risk | Impact | Mitigation |
| --- | --- | --- | --- |
| R1 | H_AMP PWM is not exposed or not software-controllable | No software fan control | Verify at Stage 7; fallback to another header or an external controller `[PHW-17]` |
| R2 | Splitter exposes only one tachometer | Cannot confirm both fans | Physical inspection, commissioning measurements; never infer both `[PHW-09]` |
| R3 | Passive Tesla cards depend entirely on chassis airflow | Rapid overheating if fans fail | Fail-safe maximum, BIOS independence, alerts |
| R4 | GPU UUID or driver behavior changes across updates | Identity binding breaks | Validate tuple at startup; fail closed |
| R5 | PWM scaling and enable modes differ between chips | Wrong duty applied | Channel-specific validation and read-back in commissioning |
| R6 | Power/cabling margin for two Tesla cards unverified | Instability under load | Measure and record at Stage 4 `[PHW-13]` |
| R7 | BIOS profile conflicts with daemon writes | Unexpected fan behavior | Document BIOS baseline; avoid relying on BIOS settings `[PHW-15]` |
| R8 | Crash leaves an unknown duty | Thermal exposure window | systemd restart plus startup verification |
| R9 | Fan does not start at the 35% floor | Insufficient cooling at low temperatures | Measure start duty during commissioning `[PHW-11]` |
| R10 | Target machine not yet available or not fully assembled | Stages 4–7 blocked | Keep placeholders; do not simulate measurements |

## 15. Glossary

| Term | Meaning |
| --- | --- |
| BDF | PCI bus/device/function address, e.g. the slot location of a GPU |
| NVML | NVIDIA Management Library, used to read GPU telemetry |
| `hwmon` | Linux hardware monitoring subsystem exposed under `/sys/class/hwmon` |
| Super I/O | Motherboard chip that provides fan and temperature monitoring |
| PWM duty | Fraction of full speed commanded on a fan's PWM input |
| Tachometer | Fan signal reporting rotation, often one pulse per revolution |
| Stale | A sample older than the configured threshold, or superseded by failures |
| Fail-safe | Behavior chosen to protect hardware when normal control is unavailable |
| Positive identification | A channel is confirmed as the intended one and writable |
| Dry run | Execution path that computes and logs decisions without hardware writes |
| Commissioning | Approved physical testing that validates the real installation |

## 16. Revision history

| Version | Date | Change |
| --- | --- | --- |
| 1.0 | 2026-12-01 | Initial authoritative guide created at Stage 1.3 |
| 1.1 | 2026-12-19 | Consistency pass; corrected evidence/placeholder references; aligned module/readme wording with the single-channel design |
| 1.2 | 2026-12-22 | G1 recorded as approved by owner; simulation-only pre-G2 groundwork explicitly authorized (no hardware binding, no PWM writes) |
| 1.1 | 2026-12-19 | Corrected evidence-tag section references (§11 → §9) and placeholder IDs in §3.2, §5.4, §7.6 to match the register; aligned §12.2 verification with the full check suite |
