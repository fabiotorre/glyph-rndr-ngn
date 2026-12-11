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

While working on something, `cargo test --workspace --lib` runs only the unit tests. The full run adds
the comparison with a ray tracer and the example programs in a pseudo-terminal (Linux only).

CI also runs the tests on Rust 1.75, the oldest supported version. When updating `Cargo.lock`, keep
dependencies that still build there:

```bash
CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo update
```

## Run the demo

```bash
cargo run --example cube --release
```

Use a truecolor-capable terminal (Windows Terminal, iTerm2, Kitty, most modern Linux terminals).

## Working on a roadmap phase

Before coding:

- Decide how the result will be checked independently of the new code, and build that check early. The
  ray tracer in `reference.rs` is one example; loading the same model from two formats and comparing
  them is another. Tests for problems you can already think of miss the others.

While coding:

- Run the unit tests after each edit and the full suite before each commit.
- Give every bug fix a test that fails without the fix. Prefer testing the rule that was broken over the
  one case where it showed.
- Keep the full suite fast, at a few seconds. Treat a slow test as a defect.
- Tests that start programs must stop them even when they fail, and wait for a condition with a timeout
  rather than for a fixed time.

Before calling it done:

- Look at the examples on screen, with every encoder. Tests can pass while the picture is wrong.
- Compare frame times with the previous commit in a release build.
- Leave no known bug without a decision: fix it, or agree with the maintainers to postpone it and open an
  issue. This includes bugs that were there before.
- Say what was not checked, such as platforms or terminals you could not try.

Mutation testing with [cargo-mutants](https://mutants.rs) shows which code the tests do not really check.
It takes hours for the whole workspace, so use it occasionally, and only on what changed:

```bash
git diff main > /tmp/changes.diff
cargo mutants --workspace --test-workspace=true --in-diff /tmp/changes.diff
```

## Pull requests

- Keep changes focused; prefer small PRs.
- Follow `cargo fmt` and clippy clean.
- Document public APIs with rustdoc where the type's role is not obvious.
- Add tests for deterministic math (projection, Braille bits, barycentric/edge cases).
- Changes to projection, rasterization or glyph encoding must pass `crates/glyphray/tests/reference.rs`, which compares random scenes with an independent ray tracer. Raise `SCENES` there for a more thorough run.

## Architectural changes

glyph-rndr-ngn's core constraint is **terminal-native rendering**—no primary RGB framebuffer. If your change moves rasterization behind a pixel buffer or post-process ASCII step, open an issue first.

Larger design shifts should start with an issue before a large pull request.

## Code of conduct

Be respectful and constructive in issues and code review.