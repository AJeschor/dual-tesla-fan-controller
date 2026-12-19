# Contributing

## Requirements

- Rust stable, at least the version declared by `rust-version` in `Cargo.toml`,
  with the `rustfmt` and `clippy` components. Check with `rustc --version` and
  `cargo --version`.
- A Linux host for anything that touches hardware interfaces.

## Before opening a change

Run the full suite and report any check you could not run:

```sh
cargo fmt --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo doc --no-deps
```

## Documentation in code

- Every module starts with `//!` documentation describing its responsibility
  and how it relates to other modules.
- Public items get `///` documentation with `# Errors`, `# Panics`, and
  `# Examples` sections where relevant. The `missing_docs` lint is enabled in
  `Cargo.toml`.
- Comments explain intent, invariants, and non-obvious decisions, not syntax.
- Placeholder modules say what is planned and what is not implemented; never
  describe behaviour the code does not have.

## Guidelines

- Keep hardware access and decision logic separate so fan behaviour can be
  tested without real hardware.
- Never hard-code GPU identifiers, sysfs paths, PWM channels, or fan limits.
  Record them from the target machine and document their provenance.
- Update `CHANGELOG.md` under `[Unreleased]`.
- Follow the stage workflow and restrictions in `PROJECT_GUIDE.md` §10.4 and §12.
- Safety-relevant changes must update `docs/SAFETY.md` in the same change.
