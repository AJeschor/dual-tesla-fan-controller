# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial repository scaffold: Cargo project, module placeholders, documentation
  placeholders, configuration example, and support directories.
- Directory READMEs for the repository root, `config/`, `docs/`, `src/`,
  `tests/`, `scripts/`, `systemd/`, and `logs/`.
- Authoritative `PROJECT_GUIDE.md`: objectives, hardware baseline, control and
  safety rules, architecture, evidence classification, placeholder register,
  staged roadmap with completion criteria, and development workflow.
- `[lints.rust] missing_docs = "warn"` in `Cargo.toml`.
- Ownership stubs for every document in `docs/` (previously empty files) and an
  entry format for `docs/DEVELOPMENT_LOG.md`.
- Rustdoc conventions in `CONTRIBUTING.md`.

### Changed

- Module-level (`//!`) documentation in every `src/` file now states the planned
  responsibility, its links to `PROJECT_GUIDE.md`, and that nothing is
  implemented.
- Verification commands in `README.md`, `CONTRIBUTING.md`, `src/README.md`, and
  `PROJECT_GUIDE.md` §12.2 now cover `cargo check`, `cargo clippy --all-targets
  --all-features`, and `cargo doc --no-deps`.
- `README.md` status updated to Stages 1–3.

### Fixed

- `PROJECT_GUIDE.md` (v1.1): evidence-tag references pointed to §11 instead of
  §9; splitter and fan-behaviour placeholder IDs in §3.2, §5.4, and §7.6 did not
  match the register.
- `README.md`, `src/README.md`, and `config/README.md` described per-fan or
  multi-channel control, which contradicts the single shared PWM channel in
  `PROJECT_GUIDE.md` §4.
