# Changelog

All notable changes to this project are documented here. The format follows
Keep a Changelog, and the project adheres to Semantic Versioning.

## Unreleased

### Added

- Cargo workspace with `codemode-core`, `codemode-mcp`, and `codemode-cli`.
- `codemode` binary with entrypoints `mcp`, `hook`, `index`, `doctor`,
  `stats`, `purge`, and `upgrade`; only `mcp` is implemented.
- MCP stdio server answering `initialize` and an empty `tools/list`.
- Filesystem layout rooted at `CODEMODE_HOME` or `XDG_DATA_HOME/codemode`.
- GPL-3.0-or-later license, NOTICE with upstream attribution, and ADR-0001.
