# sqlite-peek

A fast, visually clean SQLite overview CLI tool written in Rust.

## Features
- **Database Overview:** Summary of user tables with row counts and sample previews.
- **Single-Table View:** Pass a table name as a positional argument to inspect all rows untruncated along with full schema metadata.
- **Schema Details:** Primary keys (`PK`), Foreign keys (`→ table.column`), and `NOT NULL` flags.
- **Visual Polish:** Smart Unicode width calculation, ANSI colors, and cell truncation using `…`.

## Usage
```
sqlite-peek <DB_PATH> [TABLE_NAME] [OPTIONS]
```

### Examples
```bash
# General database overview with truncated previews
sqlite-peek foo.db

# Inspect a specific table in full without truncation
sqlite-peek foo.db users

# Customize preview row count and cell truncation width
sqlite-peek foo.db -r 5 -m 30
```

## Nix Setup
```bash
# Run directly with Nix
nix run . -- foo.db

# Build with Nix
nix build
```
