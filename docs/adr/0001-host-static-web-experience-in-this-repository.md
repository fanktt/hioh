# Host the static web experience in this repository

The browser experience will live under `web/` in this repository and deploy as a backend-free static site to GitHub Pages. It will run a shared, deterministic Rust core through WebAssembly while xterm.js provides terminal display and input; keeping the CLI and web adapters beside the shared core preserves behavioral parity and avoids the process isolation, security, and operating costs of a server-hosted PTY, while leaving generated web and Wasm artifacts out of version control.
