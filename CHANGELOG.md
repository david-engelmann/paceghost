# Changelog

All notable product and packaging changes to `paceghost` stand recorded in this file.

## 0.2.0

Released on 2026-12-03.

The v0.1.0 tag published on 2026-11-07 is a seed tag without release binaries, and 0.2.0 is the first packaged release.

### Added

- Narrative [docs/WRITEUP.md](docs/WRITEUP.md), ghost and window walkthrough recordings under [docs/walkthrough/](docs/walkthrough/README.md), and captured ghost and race SVG panels.
- Added [docs/THESIS.md](docs/THESIS.md), [docs/DEMO.md](docs/DEMO.md) with a real headless `asciinema` and `agg` recording, runnable `cargo run --example quickstart`, and [examples/verify.sh](examples/verify.sh) golden verification.
- Prebuilt five-target release workflow (`release.yml`) bundling shell completions, JSON Schemas, and manual pages into Linux, macOS, and Windows archives alongside a `SHA256SUMS` verification installer (`install.sh`).
- Crate packaging and `cargo-binstall` metadata in `Cargo.toml`, excluding internal gate binaries and handbook build sources so published `.crate` archives stay compact, plus `deny.toml` license and advisory checks.
- Draft 2020-12 JSON Schemas under `schemas/`, static tab-completion scripts under `completions/` (`bash`, `zsh`, `fish`, `PowerShell`), offline `man/paceghost.1` manual page, and root composite GitHub Action (`action.yml`).
- Searchable `mdBook` operator handbook under `book/` paired with GitHub Pages CI (`docs.yml`), clean-room installer verification (`clean-install.yml`), and three-OS matrix validation (`cross-platform.yml`).
- Documentation and visual media suite under `docs/` and `docs/media/` covering the operator guide, five-tool pipeline cookbook, pipeline architecture, Spectacle Line comparison, measured Apple Silicon release benchmarks, social preview cards, animated CLI showcase, and pinned-compatible storefront README draft.

## 0.1.0

### Added

- Exact arbitrary precision rational pacing projections computing full window token burn rates from recorded run checkpoints without floating point drift.
- Single run display, standing ghost selector, two run split race, per model season summary, live pace board, field day, window ladder, and two day rematch commands.
- Four multi day meet readings covering chronological record progressions, competitor tables, reigns, and days.
- Whole input validation reporting every reachable JSON schema defect before any report line prints.
- Deterministic report rendering with terminal width aware help formatting and full line break fencing.
