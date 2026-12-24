# Changelog

All notable changes to this project will be documented in this file. All crates
in this repository share one version.

## [Unreleased]

## [0.1.3] - 2026-12-24

### Changed
- Removed unused `crossterm` dependency from `lipgloss` and aligned `examples/ssh-demo` to workspace `crossterm` `0.29`

### Fixed
- `lipgloss-table` aligns wrapped cells across physical lines and accounts for padding when truncating text. Wrapped headers and rows now count toward the height limit.
- `lipgloss-table`: fixed `Resizer::total_horizontal_border()` for disabled `border_column`/`border_left`/`border_right`, fixed `column.min` calculation, stopped `expand_table_width()` from overriding fixed-width columns, and accounted for wrapped headers when `wrap` is enabled
- `lipgloss-table`: preserved `boxed_style_func` in `fmt::Display` via `Arc`, applied `border_style` to vertical and overflow borders, kept background styling on continuation lines of shorter cells in wrapped rows, and clamped 2-cell glyphs that overflow narrow wrapped columns

## [0.1.2] - 2026-12-23

No changes to the API or to what is rendered.

### Changed
- Installation instructions name the current version
- `criterion`, used only for the benchmarks, updated to 0.8

### Fixed
- Clippy warning on current Rust

For older versions, see the [releases on GitHub](https://github.com/whit3rabbit/lipgloss-rs/releases).
