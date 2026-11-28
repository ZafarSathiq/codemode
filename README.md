# CodeMode

Code intelligence and context economy for coding agents, in one Rust binary.

CodeMode gives an agent two things it normally gets from two separate tools:

- **Structure.** Outline, read, reference, diagnose and edit code by symbol,
  through tree-sitter and a lazy per-worktree LSP multiplexer.
- **Economy.** Run commands in a sandbox, index the bulk output locally, and
  let the agent retrieve only the part it asks for.

One binary, one tool surface, no onboarding ceremony, no state shared between
worktrees.

## Status

Pre-alpha. The workspace, the license, and the MCP server skeleton exist; tools
land in the order described in `docs/adr/0001-brand-license-and-one-binary.md`.

## Tools

| Tool | Purpose |
| --- | --- |
| `code_outline` | Hierarchical symbol outline of a file |
| `code_read` | Exact source of one symbol, by name path |
| `code_refs` | References, definition, or implementations across the project |
| `code_diag` | Diagnostics for a file, grouped by owning symbol |
| `code_edit` | Replace a symbol body or rename across the project |
| `code_run` | Run code or a command in a sandbox |
| `code_index` | Index a file, directory, or URL |
| `code_search` | Search everything CodeMode has stored |
| `code_resume` | Recover the thread of a session after compaction |
| `code_memory` | Read and write durable project memories |
| `code_admin` | Doctor, stats, purge, upgrade |
| `code_batch` | Run several calls and return one summary |

## Install

Not released yet. Build from source:

```sh
cargo build --release
./target/release/codemode --version
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

CodeMode is a derivative work of [Serena](https://github.com/oraios/serena);
the language-server client parts descend from SolidLSP, which is MIT-licensed.
