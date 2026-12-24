# Working in lipgloss-rs

This workspace ports Charmbracelet’s Go Lip Gloss library to Rust. Preserve
rendered output and public API behavior where possible. Use Rust ownership,
builder methods and naming conventions. The optional `lipgloss-master/` checkout
is a local Go reference. Git ignores it.

## Where to make changes

| Crate | Responsibility |
| --- | --- |
| `lipgloss` | Styles, colors, borders, rendering, text measurement and layout |
| `lipgloss-list` | Lists, enumerators and nested items |
| `lipgloss-table` | Column sizing, wrapping, row composition and scrolling |
| `lipgloss-tree` | Tree structure, branches and custom enumerators |
| `lipgloss-extras` | Facade with core styles always available and optional `lists`, `tables` and `trees` features. `full` enables all three. |

Use `st` for text searches. Check the owning crate’s `src/lib.rs` and the
facade’s re-exports when changing public APIs.

- Start with `lipgloss/src/style/` for `Style::new()`, setters, getters, unset
  methods, inheritance, transforms, inline mode and rendering. Keep style
  equality field-based. Rendering to compare styles adds work to hot paths.
- Check `color.rs` and `renderer.rs` for ANSI, truecolor, adaptive colors and
  output profiles. Use `border.rs` for border definitions.
- Use `join.rs`, `position.rs` and `size.rs` for joining, placing and measuring
  text blocks. Partial styling helpers `style_ranges` and `style_runes` live in
  `utils.rs`.

## Build and test

Run from the workspace root. Use `-p` for an individual package.

```sh
cargo check --workspace --all-features
cargo build --workspace --all-features
cargo fmt --all -- --check
cargo clippy --workspace --all-features --tests -- -D warnings
COLORTERM=truecolor cargo test --workspace --all-features
cargo test --doc --workspace
```

Tree golden tests compare exact color codes. Set `COLORTERM=truecolor` when
reproducing them locally. For performance claims, measure with
`cargo bench -p lipgloss --bench performance_bench`.

Examples are workspace packages. Use `cargo metadata --no-deps --format-version 1`
to find additional package names.

```sh
cargo run -p layout-demo
cargo run -p simple-list-demo
cargo run -p table-demo-pokemon
cargo run -p tree-demo-simple
cargo run -p theme-showcase
```

## Input and allocation limits

- Reuse `lipgloss/src/security.rs`. `validate_dimension` clamps values to
  `0..=10_000`. Use `validate_tab_width` for tabs because `-1` preserves tabs
  and `0` removes them.
- Use `safe_repeat` and `safe_str_repeat` for input-dependent repetition. Bound
  ANSI scans with `MAX_ANSI_SEQ_LEN`. Test oversized and malformed inputs.
- `is_safe_allocation` checks one requested size against 50,000,000 bytes.
  It does not track cumulative render allocations. Bound input size, output
  dimensions and redraw frequency when handling untrusted content.
- Keep unused terminal dependencies such as `crossterm` out of the core crate.
  Run `cargo audit` after lockfile updates.

## Table layout

Column allocation lives in `lipgloss-table/src/resizing.rs`. Cell and row
rendering live in `lipgloss-table/src/lib.rs`.

- Measure with `lipgloss::width`. ANSI styling occupies zero cells, `東京`
  occupies four and `…` occupies one. A wide glyph in a one-cell column must
  leave the next border in place.
- Count left, right and internal borders independently in
  `Resizer::total_horizontal_border()`. When every column has a fixed width,
  leave surplus space outside the table.
- A sparse column can have a median width of zero. Preserve room for its
  nonempty values when shrinking. Check content as well as separator positions.
- `Style::render` subtracts horizontal padding before wrapping. Reserve padding
  before truncation and avoid wrapping the same content twice.
- In `construct_row_content`, assemble each physical line across all columns.
  Use styled blank cells after shorter cells end so backgrounds continue.
  Apply `border_style` to vertical separators and overflow rows too.
- Count wrapped headers, data lines, separators and borders against the height
  budget. Apps that scroll by record must account for multiline records and
  reserve space for the footer.
- Keep the boxed style callback shared internally through `Arc`. Check that
  `Display` preserves closure-based styling when it copies the table.

### Regression checks

```sh
cargo fmt -p lipgloss-table --check
COLORTERM=truecolor cargo test -p lipgloss-table --test line_layout
COLORTERM=truecolor cargo test -p lipgloss-table
cargo clippy -p lipgloss-table --all-targets
```

For a downstream check, run this from the sibling `bubbletea-rs` root. Patch
both crates so the facade and table use the same `lipgloss::Style` type.

```sh
cargo build -p table-resize-example \
  --config 'patch.crates-io.lipgloss-table.path="../lipgloss-rs/lipgloss-table"' \
  --config 'patch.crates-io.lipgloss.path="../lipgloss-rs/lipgloss"'
```

Confirm Cargo resolves both local paths. The overrides last one invocation.
Launch the built binary directly through the `table-resize` TUI MCP target.
Rebuilding without the overrides switches back to registry dependencies.
Keep sibling paths out of committed manifests.

Use buffer mode at 24 rows and 48, 60, 72, 80, 100 and 120 columns. Resize
an open session in both directions. Wait for the screen to stabilize, then
compare border cell positions and check the top border and footer. The compact
example avoids wrapping, so keep the forced-wrap tests in `line_layout.rs`.

Verify browser previews separately. Fallback fonts can make Japanese glyphs
narrower than two monospace cells. Preserve captured terminal cell widths and
measure border positions in the browser.

## Releases

Record user-visible changes under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md).
Read [docs/release.md](docs/release.md) before bumping versions. Check
`../bubbletea-rs/docs/release.md` for the cross-repository procedure.

- All five crates share the root workspace version. Update the four internal
  version requirements alongside `[workspace.package]`.
- Release Lip Gloss before `bubbletea-rs` and `bubbletea-widgets`. Keep both
  out of this workspace’s library dependencies to avoid a release cycle.
- Prefer a patch for compatible changes. A minor bump in the current 0.x
  series also requires a minor release of `bubbletea-widgets`.
- Pushing a `v*` tag triggers irreversible crates.io publication. The workflow
  publishes core, tree, table, list and extras in that order. If only some
  crates publish, follow the recovery procedure in the release guide.
