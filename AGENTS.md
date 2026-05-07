# Repository Guidelines

## Project Structure & Module Organization

This repository is a Rust CLI project for terminal-based breathing training.

- `src/main.rs` contains the binary entry point and session loop.
- `src/lib.rs` exposes reusable modules for integration tests.
- `src/cli.rs` defines `clap` command-line arguments and modes.
- `src/menu.rs` contains the interactive no-argument mode picker and editable session options.
- `src/patterns.rs` defines breathing phases and pattern sequences.
- `src/persistence.rs` stores and loads per-mode menu defaults from the user config file.
- `src/rendering.rs` contains pure Braille rendering helpers for phase labels, animated progress bars, and direction-aware inhale/exhale output.
- `src/session.rs` contains testable session helpers such as countdown values, quit-key detection, and raw-mode line endings.
- `tests/` contains integration tests grouped by behavior: CLI parsing, menu state, breathing patterns, rendering, and session helpers.
- `docs/superpowers/` contains implementation specs and plans from recent feature work; treat these as historical design context, not always-current source of truth.
- `target/` and local agent directories are ignored and must not be committed.

## Build, Test, and Development Commands

- `cargo run` opens the interactive terminal menu. Use arrow keys to pick mode, duration, and cycles; press `Enter` to start or `q` to quit.
- `cargo run -- box` runs box breathing directly, bypassing the menu.
- `cargo run -- 478 --cycles 2` runs two cycles of 4-7-8 breathing.
- `cargo run -- equal --seconds 5` runs equal breathing with 5-second inhale/exhale.
- `cargo run -- box --tick-ms 50` runs with the fastest supported render tick for animation checks.
- `cargo test` runs all unit and integration tests.
- `cargo fmt --check` verifies Rust formatting.
- `cargo clippy --all-targets -- -D warnings` runs lint checks and treats warnings as failures.
- `cargo build --release` builds an optimized CLI binary.

## Coding Style & Naming Conventions

Use standard Rust formatting via `rustfmt`; do not hand-align code. Prefer small modules with clear responsibilities. Use `snake_case` for functions, variables, and module files; use `PascalCase` for types and enum variants.

Keep terminal I/O thin in `main.rs` and `menu.rs`. Put behavior that can be tested without a terminal in library modules, especially `patterns`, `rendering`, `session`, `menu` state transitions, and persistence parsing.

Model breathing holds explicitly as `HoldFull` and `HoldEmpty` even though both render as the user-facing label `Hold`. Preserve the distinction in patterns and rendering logic so post-inhale and post-exhale holds can animate differently.

The renderer intentionally uses Braille characters, easing, deterministic pseudo-random shimmer, sparse background twinkles, and optional `Direction::Backward` reversal for inhale/exhale. Keep rendering helpers deterministic for a given input so tests remain stable.

Menu persistence writes to `$HOME/.config/hioh/last` and stores `last_mode` plus per-mode `*_seconds` and `*_cycles` keys. Avoid introducing external config dependencies unless the storage format changes deliberately.

## Testing Guidelines

Tests use Rust’s built-in test framework. Add integration tests under `tests/` for user-visible behavior and pure helper logic. Name tests by the expected behavior, for example `hold_empty_stays_sparse_without_center_cluster` or `up_down_move_focus_and_left_right_adjust`.

Rendering tests should assert structural behavior such as bar length, density, direction reversal, and phase-specific hold behavior rather than exact frames for every progress value. Menu and session tests should exercise pure state helpers instead of relying on an actual terminal when possible.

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

When changing animation behavior, run the automated checks and also smoke-test a short session such as `cargo run -- box --cycles 1 --seconds 1 --tick-ms 50` when practical. Note any terminal output or visual behavior that matters in the PR summary.
