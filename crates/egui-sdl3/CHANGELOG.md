# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0] - 2026-12-16

### Added

- Text input starts and stops with egui's text focus, with the IME window at
  the text cursor.
- Text selected in egui becomes the primary selection.
- `EguiWindow`, which owns the window and keeps the first renderer from a
  list that comes up, with `set_rotation` for a UI turned by quarter turns.
- The `default_fonts` feature, on by default: egui's bundled fonts.
- The `sdl3-link-framework` feature.
- The `canvas-backend` paints `Shape::Clear`.
- `ViewportInfo::monitor_refresh_rate` reports the display's refresh rate.

### Changed

- The API follows egui-sdl2 0.14;
  [its changelog](https://github.com/mxmgorin/egui-sdl/blob/main/crates/egui-sdl2/CHANGELOG.md)
  from 0.5.0 on lists the changes since 0.4.0.
- egui's scale follows the display's scale setting.
- Moving the window does not trigger a repaint.
- Updated `egui`, `egui_glow` and `egui-wgpu` from 0.34 to 0.38, and `sdl3`
  from 0.18 to 0.23.

### Removed

- The `webbrowser` feature; `links` enables the same.
- The `sdl3-gfx` feature.

## [0.4.0] - 2026-06-27

- First release: egui-sdl2 0.4.0 ported to SDL3 by
  [abus-sh](https://github.com/abus-sh).

[Unreleased]: https://github.com/mxmgorin/egui-sdl/compare/egui-sdl3-v0.5.0...HEAD
[0.5.0]: https://github.com/mxmgorin/egui-sdl/releases/tag/egui-sdl3-v0.5.0
[0.4.0]: https://github.com/abus-sh/egui-sdl3
