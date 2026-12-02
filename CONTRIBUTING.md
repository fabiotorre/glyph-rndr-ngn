# Contributing to glyph-rndr-ngn

Thanks for your interest. glyph-rndr-ngn is experimental; we value clear design discussion as much as code.

## Build

```bash
cargo build --workspace
```

## Test & lint

```bash
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

## Run the demo

```bash
cargo run --example cube --release
```

Use a truecolor-capable terminal (Windows Terminal, iTerm2, Kitty, most modern Linux terminals).

## Pull requests

- Keep changes focused; prefer small PRs.
- Follow `cargo fmt` and clippy clean.
- Document public APIs with rustdoc where the type's role is not obvious.
- Add tests for deterministic math (projection, Braille bits, barycentric/edge cases).

## Architectural changes

glyph-rndr-ngn's core constraint is **terminal-native rendering**—no primary RGB framebuffer. If your change moves rasterization behind a pixel buffer or post-process ASCII step, open an issue first.

Larger design shifts should start with an issue before a large pull request.

## Code of conduct

Be respectful and constructive in issues and code review.