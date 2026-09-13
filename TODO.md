# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-006-gplv3-reuse.bundle` (see artifacts)
- Full stack from upstream `3eeb2a3` through this tip

## Done
### 001 — fix build (rusqlite lifetime / ValueRef)
### 002 — quote_ident + ExitCode error path
### 003 — ANSI-aware column alignment
### 004 — dep upgrade (rusqlite 0.40, colored 3, …) + packaging
### 005 — views and indexes
### 006 — GPLv3+ and REUSE
- `LICENSES/GPL-3.0-or-later.txt` (official GNU text)
- SPDX headers on `src/main.rs` and `flake.nix`
- `REUSE.toml` annotations for lockfiles, README, TODO, Cargo.toml, .gitignore
- `Cargo.toml`: `license = "GPL-3.0-or-later"`, authors, repository
- Flake `meta.license = licenses.gpl3Plus`
- README license section

## Open / optional
- Nix flake build verification (no nix in agent env).
- Optional: page very large single-relation dumps; omit `sqlite_autoindex_*` if noisy.
- Optional: run `reuse lint` when the tool is available.
