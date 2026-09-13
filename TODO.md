# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-003-ansi-aware-alignment.bundle` (see artifacts)
- Full stack from upstream `3eeb2a3` through this tip

## Done
### 001 — fix build
- Fixed `E0597` / `E0603` (ValueRef import + statement lifetime).
- Propagate query errors; drop unused `cid`; bool pragma flags; clippy `is_multiple_of`.

### 002 — harden identifiers and CLI exit path
- `quote_ident()` for safe double-quoted identifiers (escapes embedded `"`).
- All dynamic SQL goes through `quote_ident`.
- `main` returns `ExitCode`; clean user-facing `Error:` lines.
- Unit tests for quoting, number formatting, truncation.

### 003 — ANSI-aware column alignment
- `pad_right` / `pad_cell` / `strip_ansi` so colored output aligns on visible width.
- Pad plain text first, then apply color (headers, schema, table list).
- Data cells that already include ANSI (dimmed NULL) use `pad_cell`.
- Schema type width uses uppercased type string for consistency.
- Display rows computed once (truncate then measure) to avoid double work.
- Tests for padding and ANSI stripping.

## Open / optional
- Upgrade `rusqlite` when convenient.
- Nix flake re-check (nix not available in this agent environment).
