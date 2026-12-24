# Working in lipgloss-rs

This Rust workspace contains the core `lipgloss` crate, the table, list and tree
components, and the `lipgloss-extras` facade. Change rendering behavior in the
owning crate. Record user-visible fixes under `[Unreleased]` in CHANGELOG.md.

## Table layout

- Measure terminal cells with `lipgloss::width`. Byte counts and character counts
  both give incorrect offsets for colored text and wide glyphs. For example,
  `東京` occupies four cells and `…` occupies one.
- `Style::render` wraps at the configured width after subtracting horizontal
  padding. Reserve padding before truncating content. Applying a second wrap
  pass to the full column width can introduce unexpected line breaks.
- Compose each physical line across every column in `construct_row_content`.
  Fill exhausted cells with spaces and repeat the vertical borders on every
  line. Joining whole multiline cells shifts all subsequent columns.
- A mostly empty column can have a median width of zero. Leave room for
  nonempty values when shrinking columns. Test that characters survive as
  well as checking border positions.
- Count wrapped headers, separators and data lines against the height budget.
  An application that scrolls by record needs either a single-line layout or
  a mapping from records to rendered lines. Include footer wrapping in the
  application’s budget.
- Account for `border_left`, `border_right`, and `border_column` individually in
  `Resizer::total_horizontal_border()` instead of assuming `columns.len() + 1` or `0`.
- Apply `border_style` consistently to vertical borders (in both row content and
  overflow rows), and pad shorter cells in wrapped rows with their styled blank
  line so background colors span every physical line.
- Keep `Table::boxed_style_func` in an `Arc` so `Display` (`to_string()`) matches
  `render()` without dropping closure-based styles.
- Keep `lipgloss` free of unused `crossterm` dependencies, and run `cargo audit`
  after lockfile updates.

## Checks

Run from this workspace root for table changes.

```sh
cargo fmt -p lipgloss-table --check
cargo test -p lipgloss-table --test line_layout
cargo test -p lipgloss-table
cargo clippy -p lipgloss-table --all-targets
```

For a downstream check in a sibling bubbletea-rs checkout, run the following
from that repository. The override applies only to this Cargo invocation.

```sh
cargo build -p table-resize-example \\
  --config 'patch.crates-io.lipgloss-table.path="../lipgloss-rs/lipgloss-table"' \\
  --config 'patch.crates-io.lipgloss.path="../lipgloss-rs/lipgloss"'
```

Confirm the build uses both local paths. The facade and table must agree on
the same `lipgloss::Style` type. A normal build there uses the registry crates.
Do not commit a sibling path or publish a release to test a patch.

Use TUI testing MCP in buffer mode with the `table-resize` target. Test 48,
60, 72, 80, 100 and 120 columns at 24 rows, including resizing an open
session. Wait for a stable screen. Compare junctions and vertical separators
by cell index and check the top border and footer. The compact example avoids
wrapping, so also run the forced-wrap tests above.

Browser previews need a separate check. A fallback font can render Japanese
characters narrower than two monospace cells even when the PTY is correct.
Preserve the captured cell widths and compare the rendered border positions.
