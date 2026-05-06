# Repository Guidelines

## Project Structure & Module Organization

This repository is a Rust CLI project for terminal-based breathing training.

- `src/main.rs` contains the binary entry point and session loop.
- `src/lib.rs` exposes reusable modules for integration tests.
- `src/cli.rs` defines `clap` command-line arguments and modes.
- `src/patterns.rs` defines breathing phases and pattern sequences.
- `src/rendering.rs` contains pure rendering helpers for progress bars.
- `tests/` contains integration tests grouped by behavior.
- `target/` and local agent directories are ignored and must not be committed.

## Build, Test, and Development Commands

- `cargo run -- box` runs the default box breathing trainer.
- `cargo run -- 478 --cycles 2` runs two cycles of 4-7-8 breathing.
- `cargo run -- equal --seconds 5` runs equal breathing with 5-second inhale/exhale.
- `cargo test` runs all unit and integration tests.
- `cargo fmt --check` verifies Rust formatting.
- `cargo clippy --all-targets -- -D warnings` runs lint checks and treats warnings as failures.
- `cargo build --release` builds an optimized CLI binary.

## Coding Style & Naming Conventions

Use standard Rust formatting via `rustfmt`; do not hand-align code. Prefer small modules with clear responsibilities. Use `snake_case` for functions, variables, and module files; use `PascalCase` for types and enum variants.

Keep terminal I/O thin in `main.rs`. Put behavior that can be tested without a terminal in library modules, especially `patterns` and `rendering`.

## Testing Guidelines

Tests use Rust’s built-in test framework. Add integration tests under `tests/` for user-visible behavior and pure helper logic. Name tests by the expected behavior, for example `phase_bar_width_grows_on_inhale_and_shrinks_on_exhale`.

Before finishing a change, run:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

## Commit & Pull Request Guidelines

The git history uses concise Conventional Commits, such as:

- `feat: add breathing trainer cli`
- `feat: refine breathing animations`
- `chore: ignore local agent state`

Use imperative subjects and keep them focused. For pull requests, include a short summary, test commands run, and any relevant terminal output or screenshots for animation changes. Link issues when applicable.

## Agent-Specific Instructions

Do not commit `.claude/`, `.codex/`, `.entire/`, `.opencode/`, or `target/`. Work with existing user changes instead of reverting them. Prefer `rg` for search and `cargo` commands for verification.
