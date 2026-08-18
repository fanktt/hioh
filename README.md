# hioh

`hioh` is a terminal breathing trainer with interactive and direct CLI modes.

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
- Press `p` to pause; press `p` again to continue from inhale.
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
publishing. Merging a pull request does not deploy Pages.

After merging to `main`, an authenticated maintainer publishes explicitly with:

```bash
./scripts/publish-pages.sh
```

The publishing command requires a clean `main` worktree that is synchronized
with `origin/main`. It runs the complete verification sequence with the
`/hioh/` project base path, builds the production site, publishes only
`web/dist/` through a temporary worktree on `gh-pages`, configures GitHub Pages
to use the root of that branch, and runs the Playwright checks against the
published URL. It waits for the index and every generated asset to match the
published commit, then uses that commit as a cache-busting query during the
browser checks so GitHub Pages CDN propagation cannot mix releases. It retries
a browser session-start smoke test while the CDN converges before running the
full published-site suite. A lease protects `gh-pages` from being overwritten
if it changes while the command is running. Generated `web/dist/` and
`web/src/wasm/` outputs remain ignored and are never committed to `main`. The
Wasm release profile deliberately skips `wasm-opt` so the reproducible build
does not download an unpinned optimizer binary.

The local publishing prerequisites are:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --version 0.15.0 --locked
cargo install wasm-bindgen-cli --version 0.2.127 --locked
pnpm --version # 11.5.0
pnpm --dir web install --frozen-lockfile
pnpm --dir web exec playwright install chromium
gh auth login
```

For the same checks without publishing, run `./scripts/verify.sh`. Set
`HIOH_BASE_PATH=/hioh/` when checking the Pages project path locally; the
publisher sets it automatically.

To validate the publisher's clean, synchronized-`main` prerequisites without
building or pushing, run `./scripts/publish-pages.sh --check`.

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
