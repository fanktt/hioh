# Repository Guidelines

Rust CLI for terminal-based breathing training.

## Tooling

This project uses Cargo.

Before finishing a change, run:

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```

Build an optimized binary with `cargo build --release`.

## Always

- Preserve existing user changes and do not revert unrelated work.
- Do not commit `.claude/`, `.codex/`, `.entire/`, `.opencode/`, or `target/`.
- Follow the focused guidance relevant to the task:
  - [Code organization and conventions](docs/agents/code-organization.md)
  - [Testing](docs/agents/testing.md)
  - [Terminal rendering and animation](docs/agents/rendering.md)
  - [CLI usage](docs/agents/cli.md)
  - [Git workflow](docs/agents/git-workflow.md)
