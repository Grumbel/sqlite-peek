# TODO / Handoff

## Tip
- Bundle: (see artifacts for latest `sqlite-peek-NNN-*.bundle`)
- Base: upstream `master` @ `3eeb2a3` (Initial checkin)

## Done this session
- Fixed compile errors that blocked Nix build (`E0597`, `E0603`):
  - Import `ValueRef` from `rusqlite::types` (private at crate root in 0.31).
  - Bind `query_map(...).collect()` results to locals in `fetch_columns` / `fetch_foreign_keys` so the statement outlives the mapped rows temporary.
- Cleanup:
  - Propagate SQLite errors instead of swallowing them (`filter_map(|r| r.ok())` → `collect::<Result<...>>()`).
  - Drop unused `ColumnInfo.cid`; treat PRAGMA notnull/pk as bool via `i64 != 0`.
  - Remove unused `table` param from `render_data_table`.
  - Clippy: use `is_multiple_of(3)` in `format_number`.
- Verified with a small sample DB (overview + single-table view).

## Open / optional
- Consider upgrading `rusqlite` when convenient (API is stable for our use).
- Identifier quoting via `format!("... \"{}\" ...")` is intentional; still fragile if names contain quotes — could use a safer quote helper later.
- Nix flake still builds against `bundled` rusqlite + system sqlite in `buildInputs`; fine as-is.
