# TODO / Handoff

## Tip
- Bundle: `sqlite-peek-002-quote-ident-and-exitcode.bundle` (see artifacts)
- Stacks on: `sqlite-peek-001-fix-build-and-cleanup.bundle` / commit `99eea0d`

## Done
### 001 — fix build
- Fixed `E0597` / `E0603` (ValueRef import + statement lifetime).
- Propagate query errors; drop unused `cid`; bool pragma flags; clippy `is_multiple_of`.

### 002 — harden identifiers and CLI exit path
- `quote_ident()` for safe double-quoted identifiers (escapes embedded `"`).
- All dynamic SQL (COUNT, SELECT, PRAGMA) goes through `quote_ident`.
- `main` returns `ExitCode`; user-facing errors print once as `Error: …` (no `process::exit` inside render).
- Missing table message is clean (no rusqlite variant misuse).
- Unit tests for `quote_ident`, `format_number`, `truncate_str`.
- Verified with a table name containing `"`.

## Open / optional
- Upgrade `rusqlite` when convenient.
- ANSI-aware column alignment (colored strings inflate format width).
- Nix not available in this agent environment; flake was not re-validated here.
