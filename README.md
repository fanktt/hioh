# hioh

`hioh` is a terminal breathing trainer with interactive and direct CLI modes.

## Prerequisites and build

You need a stable Rust toolchain ([rustup](https://rustup.rs/)). Native sound
is a default cargo feature, and on Linux it needs the ALSA development headers:

```bash
sudo apt-get install libasound2-dev   # Debian and Ubuntu
```

macOS and Windows need nothing extra. To build without sound, and without the
ALSA headers, turn off default features:

```bash
cargo build --release --no-default-features
```

Build an optimized binary at `target/release/hioh`, or install it on your
`PATH`:

```bash
cargo build --release
cargo install --path .
```

## Usage

Open the interactive menu:

```bash
cargo run
```

Run a mode directly:

```bash
cargo run -- box
cargo run -- 478 --cycles 2
cargo run -- equal --seconds 5
cargo run -- box --infinite
```

Useful development smoke test:

```bash
cargo run -- box --cycles 1 --seconds 1 --tick-ms 50
```

During a breathing session:

- Press `i` to toggle infinite mode on or off.
- Press `q`, `Esc`, or `Ctrl-C` to quit.

## Modes

- `box`: inhale, hold, exhale, hold with equal phase duration.
- `equal`: inhale and exhale with equal duration.
- `478`: inhale for 4 seconds, hold for 7 seconds, exhale for 8 seconds.

## Accessibility

For screen readers, low-motion use, plain terminals, or terminals that do not render Braille well, use `--plain`:

```bash
cargo run -- box --plain --cycles 3 --seconds 4
```

Plain mode uses ASCII progress bars, explicit hold labels, and slower updates. For example, holds are announced as `Hold after inhale` and `Hold after exhale` instead of both being displayed as `Hold`.

Disable terminal colors with `--no-color`:

```bash
cargo run -- equal --plain --no-color --seconds 5
```

`hioh` also respects the standard `NO_COLOR` environment variable:

```bash
NO_COLOR=1 cargo run -- 478 --plain --cycles 2
```

Ring the terminal bell at each phase change with `--bell`:

```bash
cargo run -- box --plain --bell --cycles 1 --seconds 4
```

Play a soft wave sound as each phase starts, and a chime when the session
completes, with `--sound` (or turn on Sound in the menu, which remembers it).
`--no-sound` silences one session, and `--bell` can be used alongside sound:

```bash
cargo run -- box --sound --cycles 1 --seconds 4
```

With no audio device (over SSH, in a container, in CI), sound quietly stays
off. Builds without the `sound` feature (see
[Prerequisites and build](#prerequisites-and-build)) have no audio cues.

Recommended accessible command:

```bash
cargo run -- box --plain --no-color --cycles 3 --seconds 4
```

## Development

Run the full verification suite before finishing changes:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

The platform-neutral `hioh-core` crate lives under `crates/core/`. It contains
the breathing patterns, cycles, phases, deterministic session state machine, and
pure renderers without terminal or native event dependencies. After installing
the WebAssembly target, verify its native tests and WebAssembly test build with:

```bash
rustup target add wasm32-unknown-unknown
cargo test -p hioh-core
cargo test -p hioh-core --target wasm32-unknown-unknown --no-run
```

The first browser experience lives under `web/`. Install `wasm-pack`, then build
or run its static preview with:

```bash
cargo install wasm-pack --locked
cd web
pnpm install
pnpm build
pnpm test:e2e
```

The browser app is backend-free: xterm.js handles terminal input and display,
while the wasm-bindgen adapter advances the shared deterministic core.

The published browser app is available at
<https://fanktt.github.io/hioh/>. Pull requests run the repository CI workflow,
which verifies Rust, WebAssembly, the web build, and Playwright without
publishing. Merging an up-to-date pull request to `main` automatically deploys
the production site through GitHub Pages.

The `Pages` workflow in `.github/workflows/pages.yml` builds the WebAssembly
release artifact once, uploads the generated `web/dist/` directory as a Pages
artifact, and deploys it through the official Pages deployment action. It runs
on every push to `main` and can be rerun manually from the Actions page with no
inputs. Manual reruns only redeploy the current `main` commit; arbitrary source
SHAs are not accepted.

For urgent fixes, open an expedited pull request through the same required
quality gate. Direct pushes and bypasses are disabled. Rollback is a normal
revert pull request merged to `main`; the Pages workflow redeploys the restored
source.

Generated `web/dist/` and `web/src/wasm/` outputs remain ignored and are never
committed to `main`. The Wasm release profile deliberately skips `wasm-opt` so the
reproducible build does not download an unpinned optimizer binary.

The local web build prerequisites are:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.0 --locked
cargo install wasm-bindgen-cli --version "$(./scripts/wasm-bindgen-version.sh)" --locked
pnpm --version # 12.4.2
pnpm --dir web install --frozen-lockfile
pnpm --dir web exec playwright install chromium
```

The installed wasm-bindgen CLI must match the wasm-bindgen crate version in
`Cargo.lock`, because `pnpm wasm:build` runs `wasm-pack` with `--mode no-install`.
`Cargo.lock` is the single source of truth: `scripts/wasm-bindgen-version.sh`
prints the locked version, and CI (`.github/actions/install-wasm-tools`),
`scripts/verify.sh`, and `.agents/setup` all read it from there. Bumping
wasm-bindgen only needs `cargo update -p wasm-bindgen`; locally, reinstall the
CLI with the command above afterwards.

Run the same local checks the CI quality gate uses:

```bash
./scripts/verify.sh
```

Set `HIOH_BASE_PATH=/hioh/` when building the Pages project path locally; the
Pages workflow reads the base path from the repository's Pages configuration.

### Run locally

Run a short native CLI session:

```bash
cargo run -- box --cycles 1 --seconds 1 --tick-ms 50
```

Run the browser app with Vite:

```bash
cd web
pnpm install # first time only
pnpm dev
```

Open the URL printed by Vite, usually `http://localhost:5173/`. Add
`?test=1` to the URL for an accelerated browser session when manually testing
session controls.

To preview the production browser build locally:

```bash
cd web
pnpm build
pnpm preview --host 127.0.0.1
```

Open `http://127.0.0.1:4173/`. The full browser verification command builds the
app and runs the Playwright smoke tests:

```bash
cd web
pnpm test:e2e
```

To run the same smoke tests against the GitHub Pages project-site base path:

```bash
cd web
HIOH_BASE_PATH=/hioh/ pnpm test:e2e
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
