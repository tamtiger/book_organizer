# Project facts

Derived by `harnix init` and `harnix update`; do not edit, it is rewritten on every run. The stack below is the confirmed one from `.harnix/config.yaml`; `harnix verify-plan` prints the same commands.

## Stack
- Languages: rust, typescript
- Technologies: react-web
- `.`: rust, typescript, react-web
- `crates/core`: rust
- `src-tauri`: rust
- `ui`: typescript, react-web

## Verify commands
- project: test `cargo test`; lint `cargo clippy`; format `cargo fmt --check`
- `crates/core` (rust): test `cargo test`; lint `cargo clippy`; format `cargo fmt --check`
- `src-tauri` (rust): test `cargo test`; lint `cargo clippy`; format `cargo fmt --check`

<!-- git-commit: 03bc36d -->
