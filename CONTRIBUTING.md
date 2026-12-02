# Contributing

## Requirements

- Rust stable, at least the version declared by `rust-version` in `Cargo.toml`.
- A Linux host for anything that touches hardware interfaces.

## Before opening a change

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Guidelines

- Keep hardware access and decision logic separate so fan behaviour can be
  tested without real hardware.
- Never hard-code GPU identifiers, sysfs paths, PWM channels, or fan limits.
  Record them from the target machine and document their provenance.
- Update `CHANGELOG.md` under `[Unreleased]`.
- Safety-relevant changes must update `docs/SAFETY.md` in the same change.
