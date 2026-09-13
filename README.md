# sqlite-peek

A fast, visually clean SQLite overview CLI tool written in Rust.

## Features
- **Database Overview:** User tables and views with row counts and sample previews.
- **Single Relation View:** Pass a table or view name to inspect all rows (untruncated) plus schema metadata.
- **Schema Details:** Primary keys (`PK`), foreign keys (`→ table.column`), `NOT NULL`, and indexes (including `UNIQUE`).
- **Visual Polish:** Unicode-aware width, ANSI colors with correct column alignment, cell truncation using `…`.

## Usage
```
sqlite-peek <DB_PATH> [TABLE_OR_VIEW] [OPTIONS]
```

### Examples
```bash
# General database overview with truncated previews
sqlite-peek foo.db

# Inspect a specific table or view in full without truncation
sqlite-peek foo.db users
sqlite-peek foo.db active_users

# Customize preview row count and cell truncation width
sqlite-peek foo.db -r 5 -m 30

# Disable colors (also useful when piping)
sqlite-peek foo.db --no-color
```

## Build
```bash
cargo build --release
```

## Nix
```bash
nix run . -- foo.db
nix build
nix develop          # cargo, rustc, clippy, reuse, sqlite CLI, …
nix flake check      # package+tests, reuse lint, clippy -D warnings, cargo fmt --check
```

## License
[GPL-3.0-or-later](LICENSES/GPL-3.0-or-later.txt) — see [REUSE](https://reuse.software/) SPDX headers on source files.
