# CLI usage

- `cargo run` opens the interactive terminal menu. Use arrow keys to pick mode, duration, and cycles; press `Enter` to start or `q` to quit.
- `cargo run -- box` runs box breathing directly, bypassing the menu.
- `cargo run -- 478 --cycles 2` runs two cycles of 4-7-8 breathing.
- `cargo run -- equal --seconds 5` runs equal breathing with 5-second inhale/exhale phases.
- `cargo run -- box --tick-ms 50` uses the fastest supported render tick for animation checks.
