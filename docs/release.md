# Releasing

This repository publishes five crates that share one version, set in the root
`Cargo.toml`. It depends on neither `bubbletea-rs` nor `bubbletea-widgets`, so it
is released before them. The order across all three repositories is in
[bubbletea-rs/docs/release.md](https://github.com/whit3rabbit/bubbletea-rs/blob/main/docs/release.md).

## Choosing a version

The crates are 0.x, so Cargo treats a minor bump (0.1 to 0.2) as breaking and a
patch bump as compatible.

- **Patch**: release it alone. `bubbletea-widgets` picks it up.
- **Minor**: `bubbletea-widgets` needs a minor release too, because its API uses
  `lipgloss` types. Until then, apps using both get two copies of `lipgloss`.

## Steps

1. Merge or close the open Dependabot pull requests.
2. In `CHANGELOG.md`, move the `[Unreleased]` entries under the new version and
   date.
3. Update the version in the root `Cargo.toml`: `[workspace.package]` and the four
   `lipgloss*` entries in `[workspace.dependencies]`. Then update the install
   blocks. To find them:

   ```bash
   git grep -nE 'lipgloss[a-z-]* = .*"[0-9]+\.[0-9]+\.[0-9]+"'
   ```

4. Run the checks. The release workflow runs them again and stops if one fails:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-features --tests -- -D warnings
   COLORTERM=truecolor cargo test --workspace --all-features
   cargo publish --dry-run --allow-dirty -p lipgloss -p lipgloss-tree -p lipgloss-table -p lipgloss-list -p lipgloss-extras
   ```

   The golden tests in `lipgloss-tree` compare exact color codes, so they can
   fail in a terminal without truecolor. `COLORTERM` above avoids that.
5. Commit, push `main`, and wait for CI to pass.
6. Push the tag. It publishes the crates, which cannot be undone:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

   The workflow publishes in dependency order: `lipgloss`, `lipgloss-tree`,
   `lipgloss-table`, `lipgloss-list`, `lipgloss-extras`.
7. `lipgloss-extras` goes last. Once it is on the index, all of them are:

   ```bash
   curl -s https://index.crates.io/li/pg/lipgloss-extras | tail -1 | grep -o '"vers":"[^"]*"' | tail -1
   ```

## When a release fails halfway

Rerunning the workflow does not help once a crate is published: it stops at the
first one that already exists. Release a new patch version instead, so that all
five crates share a version again.

If nothing was published, fix the cause and use `gh run rerun RUN_ID`. For
`403 Forbidden: authentication failed`, replace the `CARGO_REGISTRY_TOKEN` secret
as described in the `bubbletea-rs` procedure.
