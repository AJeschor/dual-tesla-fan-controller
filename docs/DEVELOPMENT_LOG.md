# Development Log

**Owns:** dated decisions, measurements, deviations, and gate approvals.

**Must not contain:** normative policy. Promote durable facts into the document
that owns them (see [`PROJECT_GUIDE.md`](../PROJECT_GUIDE.md) §11.1).

The log is append-only: add new entries at the bottom and do not rewrite
earlier ones. Correct a mistake with a new entry that references the original.

## Entry format

```text
### YYYY-MM-DD — <short title>

Stage: <number and name>
Type: decision | measurement | deviation | gate approval
Evidence: VERIFIED | OBSERVED | ASSUMED | UNRESOLVED (PROJECT_GUIDE.md §9)
Details: <what happened, commands run, where output is recorded>
Follow-up: <placeholders resolved or opened, next action>
```

## Entries

### 2026-12-19 — Documentation consistency pass

Stage: 3 (project guide), pending gate G1
Type: deviation
Evidence: VERIFIED for the check results listed below
Details: Corrected cross-references and placeholder IDs in `PROJECT_GUIDE.md`
(v1.0 → v1.1, see its revision history); aligned README files with the
single-PWM-channel design; expanded module-level rustdoc; replaced empty
`docs/*.md` files with ownership stubs; enabled the `missing_docs` lint.
`cargo fmt --check`, `cargo check`,
`cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`
(0 tests), and `cargo doc --no-deps` passed on rustc 1.100.1.
Follow-up: Gate G1 approval is still outstanding. Owner approval should cover
`PROJECT_GUIDE.md` v1.1.
