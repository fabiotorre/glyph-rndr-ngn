# glyph-rndr-ngn

**A terminal-native 3D renderer written in Rust.**

glyph-rndr-ngn renders 3D scenes **directly into Unicode terminal cells**. There is no conventional RGB framebuffer and no ASCII post-processing step.

Geometry becomes glyphs.

Most terminal “ASCII demos” rasterize or raytrace into pixels, then downsample and pick characters. **glyph-rndr-ngn does not.** The render target is the terminal cell grid; sub-cell coverage, depth, lighting, and glyph selection are part of the pipeline—not a filter at the end.

```text
3D geometry
    ↓
projection + cell aspect correction
    ↓
sub-cell rasterization
    ↓
per-sub-cell depth + lighting
    ↓
glyph encoder (Braille, half-block, …)
    ↓
Unicode cell (glyph + fg + bg)
    ↓
ANSI terminal
```

## Why?

- **Terminal as a graphics device** — cells carry glyph shape *and* two independent 24-bit colors.
- **Unicode sub-cells** — Braille patterns give 2×4 binary coverage per character; block elements give cheap half-plane splits.
- **Programmable glyph pipeline** — the architecture is shaped for pluggable encoders/shaders, not one fixed charset table.
- **CPU software rasterization** — portable, deterministic, and easy to debug; aligned with how terminal output is produced anyway.

## What glyph-rndr-ngn is not

- **Not** an image-to-ASCII converter.
- **Not** a renderer that paints an RGB framebuffer first and converts later.
- **Not** a game engine (yet). It is a renderer first.

## Status

Early experimental development. APIs will change.

| Area | State |
|------|--------|
| Workspace + crate layout | Implemented |
| Perspective camera + cell aspect | Implemented |
| Frustum clipping | Implemented |
| Sub-cell depth buffer | Implemented |
| Lambert + ambient lighting | Implemented (surfaces are lit on both sides) |
| Braille + half-block + quadrant encoders | Implemented |
| Rotating cube example | Implemented |
| Frame diff / dirty cells | Implemented |
| Terminal resize | Implemented (`TerminalSession::poll_quit` updates `cell_size`) |
| Pluggable cell shaders (runtime) | Implemented (`Renderer::set_cell_shader`) |
| Corridor showcase | Implemented |
| OBJ / MTL loading | Implemented (`glyphray_asset::load_obj`; diffuse color only, no textures) |
| glTF loading | Planned |
| Doom WAD (`glyphray-wad`) | Research |

## Visual target

The corridor scene below is the **target look** for the engine (reference mockup; run `cargo run --example corridor --release` for the live terminal renderer).

![glyph-rndr-ngn corridor — target visual bar](glyph-rndr-ngn_corridor.png)

## Quick start

Requires a **truecolor** ANSI terminal and a **Rust 1.75+** toolchain.

```bash
cargo run --example cube --release
cargo run --example corridor --release
cargo run --example obj_viewer --release -- --model examples/obj_viewer/house.obj
```

Encoder and aspect: `--encoder half-block --cell-aspect 0.5`

`--cell-aspect` is the width of a terminal cell divided by its height. If a cube looks too wide, raise it; if too narrow, lower it.

Controls: **Q** or **Esc** to quit.

## Architecture

| Crate | Role |
|-------|------|
| `glyphray-core` | `TerminalCell`, colors, sub-cell resolution, `CellFragment` |
| `glyphray-math` | Projection, view, terminal cell aspect |
| `glyphray-scene` | Meshes, materials, lights, camera, scene list |
| `glyphray-asset` | Model file loading (OBJ/MTL) into scene meshes and materials |
| `glyphray-raster` | Frustum clipping, triangle setup, sub-cell rasterization, depth buffer |
| `glyphray-glyph` | `GlyphEncoder` (Braille, half-block, quadrant) |
| `glyphray-terminal` | `TerminalFrame`, crossterm session, ANSI output |
| `glyphray` | `Renderer` facade |

## Roadmap (compressed)

0. Foundation — workspace, CI, terminal backend
1. Basic 3D — cube, depth, lighting
2. Sub-cell Unicode — Braille, fg/bg
3. Glyph shader system
4. Terminal optimizations (diff, 30–60 FPS)
5. Scene showcase (corridor)
6. Asset loading (OBJ / glTF)
7. Advanced lighting — Blinn–Phong specular: done (point/spot lights, shadows, PBR still open)
8. Doom WAD showcase (`glyphray-wad`, optional)
9. Experimental renderers (ray trace, SDF, …)
10. Optional `glyphray-game` layer

## Why Rust?

Memory safety without sacrificing control, strong types for pipeline stages, excellent tooling (`cargo test`, clippy), and good cross-platform behavior for a systems-style renderer.

## Wiki

Project documentation lives on the GitHub Wiki: https://github.com/fabiotorre/glyph-rndr-ngn/wiki

## Contributing

Issues and pull requests are welcome. Keep the terminal-native constraint: no primary RGB framebuffer on the render path.

## License

Dual-licensed under **MIT** and **Apache-2.0** at your option.