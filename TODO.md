# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-005-views-and-indexes.bundle` (see artifacts)
- Full stack from upstream `3eeb2a3` through this tip

## Done
### 001 — fix build (rusqlite lifetime / ValueRef)
### 002 — quote_ident + ExitCode error path
### 003 — ANSI-aware column alignment
### 004 — dep upgrade (rusqlite 0.40, colored 3, …) + packaging
### 005 — views and indexes
- Overview lists **Views** (with row counts) alongside **Tables**.
- Per-table: `PRAGMA index_list` / `index_info` (name, UNIQUE, columns).
- Single-target mode accepts tables **or** views (`View:` vs `Table:` label).
- Refactors: `list_master_names`, `count_rows`, shared relation section helper.
- README updated for views/indexes.

## Open / optional
- LICENSE file when author decides.
- Nix flake build verification (no nix in agent env).
- Optional: page very large single-relation dumps; omit `sqlite_autoindex_*` if noisy.
