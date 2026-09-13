# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-004-dep-upgrade-and-packaging.bundle` (see artifacts)
- Full stack from upstream `3eeb2a3` through this tip

## Done
### 001 — fix build
- Fixed `E0597` / `E0603` (ValueRef import + statement lifetime).
- Propagate query errors; drop unused `cid`; bool pragma flags.

### 002 — harden identifiers and CLI exit path
- `quote_ident()`; `ExitCode` main; clean missing-table error; unit tests.

### 003 — ANSI-aware column alignment
- `pad_right` / `pad_cell` / `strip_ansi`; pad then color; tests.

### 004 — dependency upgrade and packaging
- rusqlite `0.31` → `0.40` (bundled); adapt counts to `i64` (`usize` no longer `FromSql`).
- colored `2` → `3`; unicode-width `0.1` → `0.2`; clap `4.5`.
- Regenerated `Cargo.lock`.
- Added `.gitignore` (`target/`, nix `result`).
- Flake: `meta.mainProgram`, drop redundant package `sqlite` buildInput (bundled), `devShell` uses `packages` + rust-analyzer.
- README: `--no-color`, cargo/nix build notes.
- Did **not** invent a LICENSE (upstream has none).

## Open / optional
- Add a LICENSE if/when the author decides (likely GPLv3+ for Grumbel projects).
- Nix flake evaluation/build not run here (no nix in agent env).
- Optional: show views/indexes; page long single-table output.
