# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-007-flake-checks.bundle` (see artifacts)
- Full stack from upstream `3eeb2a3` through this tip

## Done
### 001 — fix build (rusqlite lifetime / ValueRef)
### 002 — quote_ident + ExitCode error path
### 003 — ANSI-aware column alignment
### 004 — dep upgrade (rusqlite 0.40, colored 3, …) + packaging
### 005 — views and indexes
### 006 — GPLv3+ and REUSE
### 007 — flake checks
- `checks.package` — default package (includes `cargo test` via buildRustPackage)
- `checks.reuse` — `reuse lint` (pkgs.reuse)
- `checks.clippy` — `cargo clippy --all-targets -- --deny warnings`
- `checks.fmt` — `cargo fmt --all -- --check`
- `reuse` added to `devShells.default`
- README documents `nix flake check`
- Shared `commonRustArgs` for package + clippy

## Open / optional
- Confirm `nix flake check` on a machine with Nix (not available in this agent env).
- Optional: page very large single-relation dumps; omit `sqlite_autoindex_*` if noisy.
