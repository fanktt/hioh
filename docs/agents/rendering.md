# Terminal rendering and animation

The renderer intentionally uses Braille characters, easing, deterministic pseudo-random shimmer, sparse background twinkles, and optional `Direction::Backward` reversal for inhale/exhale. Keep rendering helpers deterministic for a given input so tests remain stable.

When changing animation behavior:

1. Run the standard checks from the root [`AGENTS.md`](../../AGENTS.md).
2. If a local terminal is available, smoke-test a short session:

   ```bash
   cargo run -- box --cycles 1 --seconds 1 --tick-ms 50
   ```

3. Include notable terminal output or visual behavior in the PR summary.
