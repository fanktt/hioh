# Code organization and conventions

## Module map

- `src/main.rs`: binary entry point and terminal adapter for the core session.
- `src/lib.rs`: reusable modules exposed to integration tests.
- `src/cli.rs`: `clap` command-line arguments and modes.
- `src/menu.rs`: interactive no-argument mode picker and editable session options.
- `crates/core/src/patterns.rs`: platform-neutral breathing phases, cycles, and pattern sequences.
- `crates/core/src/audio_cue.rs`: platform-neutral Audio Cue design shared by the web and the CLI: layer tables, End Chime, cue selection on a phase change, and stretching a cue to its phase.
- `src/audio/`: native Audio Cue playback. `synth.rs` renders cues to samples (pink noise, biquad sweeps, S-curve envelopes, stereo wash, drift) with no device; `engine.rs` mixes voices on the audio thread; `output.rs` (cargo feature `sound`, on by default) feeds the engine to the default device through `rodio`.
- `crates/core/src/session.rs`: deterministic host-driven Breathing Session state machine and snapshots.
- `crates/web/src/lib.rs`: wasm-bindgen adapter exposing the shared core to the browser.
- `src/persistence.rs`: per-mode menu defaults in the user config file.
- `crates/core/src/rendering.rs`: platform-neutral Braille and ASCII rendering helpers for labels, progress bars, and direction-aware inhale/exhale output.
- `src/lib.rs`: native-library adapters and compatibility re-exports for the shared core.
- `src/session.rs`: native adapter helpers such as countdown values, quit-key detection, and raw-mode line endings.
- `web/src/main.ts`: xterm.js browser adapter for the menu and Box Breathing Session tracer bullet.
- `web/src/menu.ts`: terminal-free browser menu state transitions.
- `web/tests/app.spec.ts`: Playwright browser acceptance test for the menu-to-completion path.

## Design rules

- Keep terminal I/O thin in `main.rs` and `menu.rs`.
- Put behavior that can be tested without a terminal in library modules, especially `patterns`, `rendering`, `session`, menu state transitions, and persistence parsing.
- Keep `hioh-core` free of terminal I/O, filesystem, environment, sleeping, and native event dependencies so it can compile for WebAssembly.
- Have native and browser hosts advance `hioh-core::BreathingSession` with host timestamps and actions; keep polling, sleeping, and rendering in adapters.
- Keep generated WebAssembly bindings under `web/src/wasm/` and generated site output under `web/dist/`; both remain outside version control.
- Model breathing holds explicitly as `HoldFull` and `HoldEmpty`, even though both render as the user-facing label `Hold`. Preserve the distinction so post-inhale and post-exhale holds can animate differently.
- Menu persistence writes to `$HOME/.config/hioh/last` and stores `last_mode` plus per-mode `*_seconds` and `*_cycles` keys, and a mode-independent `sound=on|off` key. Do not add an external config dependency unless the storage format changes deliberately.

## Rust style

- Use `rustfmt`; do not hand-align code.
- Use `snake_case` for functions, variables, and module files; use `PascalCase` for types and enum variants.

The files under `docs/superpowers/` are historical design context. Check the current implementation and current guidance before treating them as authoritative.
