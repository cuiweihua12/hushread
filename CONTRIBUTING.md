# Contributing to novel-moyu

Thanks for taking the time to contribute! This document explains how to set up the
project locally, what the coding conventions are, and how to get a change merged.

## Development environment

- **Rust**: stable toolchain, edition 2021. Install via [rustup](https://rustup.rs/).
- **Platform notes**:
  - Windows: no extra system packages required.
  - Linux: install the windowing / rendering headers used by `eframe`:
    ```bash
    sudo apt-get update
    sudo apt-get install -y libxkbcommon-dev libxcb-render0-dev \
        libxcb-shape0-dev libxcb-xfixes0-dev libssl-dev
    ```
  - macOS: no extra system packages required.

## Build, run and test

```bash
cargo build --locked                # debug build
cargo build --release --locked      # release build
cargo run --release -- books/sample_novel.txt   # start with a book loaded
cargo test --locked                 # run the test suite
cargo fmt --all -- --check          # formatting check
cargo clippy --all-targets          # lints
```

Please keep `Cargo.lock` updated when you change dependencies, and make sure
`cargo build --locked` still succeeds — CI relies on it.

## Coding conventions

- Run `cargo fmt` before committing; formatting is checked in CI.
- Keep platform-specific code isolated in `src/platform/` so other platforms keep compiling.
- Match the existing module layout and naming; prefer small, focused functions.
- Comments and user-facing strings are written in Chinese to match the rest of the codebase.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
feat: add EPUB chapter loading
fix: keep boss key working while the window is hidden
docs: document the disguise modes
chore: bump eframe to 0.36.3
```

Keep the subject in the imperative mood and under ~72 characters.

## Pull requests

1. Fork the repository and create a topic branch off `main`.
2. Make your change, add or update tests where it makes sense, and update `CHANGELOG.md`
   under the `Unreleased` section.
3. Ensure `cargo fmt`, `cargo clippy` and `cargo test` are clean.
4. Open a pull request and fill in the template; describe **what** changed and **why**.

Small, single-purpose pull requests get reviewed fastest. If you plan a larger
change, open an issue first so we can agree on the approach.

## Releases

Releases are cut by pushing a version tag (`vX.Y.Z`). That triggers the release
workflow, which builds per-platform archives and attaches them to a GitHub
Release. Normal pushes and pull requests only produce CI build artifacts — they
never publish a release.

## Reporting bugs and requesting features

Use the issue templates under `.github/ISSUE_TEMPLATE/`. For security issues,
please follow [`SECURITY.md`](SECURITY.md) instead of opening a public issue.
