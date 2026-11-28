# Implementation plan

Status: living document · last updated 2026-11-28
Brand: **CodeMode** · binary `codemode` · repository `ZafarSathiq/codemode`
License: **GPL-3.0-or-later** (see [ADR-0001](adr/0001-brand-license-and-one-binary.md))

This file is the contract for how the project is built. One row is one pull
request. A PR that grows beyond its row is split; a row that turns out to be
wrong is edited here first, in its own PR.

## Decisions already taken

1. GPL-3.0-or-later for the whole work, because it derives from Serena.
2. One statically linked binary with several entrypoints.
3. Antigravity and OpenCode first; Claude Code and Codex after.
4. `code_` prefix on all twelve tools.
5. A new on-disk format (`.codemode/`); no `.serena/` compatibility.
6. Code Mode over the typed API is an RFC in v1, not a shipped feature.
7. Clean room for the Elastic-2.0 predecessor: behaviour may be borrowed,
   source may not.

## Baseline

| Asset | Origin | Lines | State |
| --- | --- | ---: | --- |
| `astlens` v1.3 binary | `landigit/serena` → `rust/astlens/` | 2,338 | 5 tools, 18 tests, measured latency |
| name-path port + recordings | `landigit/serena` → `rust/name-path/` | — | gated 464/464 |
| diagnostics grouping + recordings | `landigit/serena` → `rust/diagnostics-group-rs/` | — | gated 92/92 |
| Serena port map | `landigit/serena` → `rust/PORT_MAP.md` | — | 24 units, 5 done |
| Tool contract rationale | `landigit/serena` → `concept.md` | — | 5 flat tools, no REPL |

**Performance budgets** (from the astlens baseline; a regression above 10% fails
the PR):

| Call | Budget |
| --- | ---: |
| `initialize` | 1.1 ms |
| `code_read` (warm) | 2.1 ms |
| `code_outline` (34 KB file) | 7.6 ms |
| `code_outline` (85 KB file) | 18.4 ms |
| `code_refs` (warm) | 19 ms |
| `codemode hook pre-tool` | p99 < 10 ms |

## Target layout

```
crates/
  core/        roots, errors, config, name_path, text, diff
  ts/          tree-sitter, symbols, outline, chunk shape
  lsp/         transport, multiplexer, disk truth, diagnostics
  lang/        languages.toml registry and version probing
  store/       rusqlite, schema, migrations, sources/chunks/events
  retrieval/   chunking, BM25, snippet, ranking
  sandbox/     runtime detection, spawn, caps, kill
  policy/      shell lexer, read-deny, own-file
  hooks/       pre-tool, session-start, spool, throttle
  mcp/         tool registry, schemas, stdio server
  cli/         the codemode binary
xtask/         gate replay, language registry validation
plugins/
  antigravity/ plugin.json, mcp_config.json, hooks.json, skills/
  opencode/    @codemode/opencode shim
tests/languages/  per-language conformance fixtures
docs/
```

A crate is created by the PR that first needs it. The layout is the target, not
a prerequisite.

## PR sequence

| PR | Title | Wave | Depends | Size | Status |
| ---: | --- | --- | --- | --- | --- |
| 1 | Workspace scaffold, license, CI, empty MCP server | W0 | — | M | done (#1) |
| 2 | Lift the astlens engine into `core`/`ts`/`lsp`/`mcp` | W1 | 1 | L (move) | next |
| 3 | Freeze tool names, schemas, output envelope | W1 | 2 | M | |
| 4 | Lift gated ports as pure Rust + `xtask gate` | W1 | 2 | M | |
| 5 | Antigravity plugin package | W1 | 3 | S | |
| 6 | OpenCode MCP entry and hook shim | W1 | 3, 16 | S | |
| 7 | Language registry (~40 languages) | W2 | 2 | L | |
| 8 | Version probing and candidate selection | W2 | 7 | M | |
| 9 | Language conformance suite (top 10) | W2 | 8 | L | |
| 10 | `store`: schema v1, migrations, project id | W3 | 1 | L | |
| 11 | `code_index`: walk, chunk, classify | W3 | 10 | L | |
| 12 | `code_search`: FTS5, BM25, snippets | W3 | 10, 11 | L | |
| 13 | `sandbox` and `code_run` | W3 | 1 | L | |
| 14 | Spill pipeline for every tool | W3 | 10, 12, 13 | M | |
| 15 | `policy`: shell lexer, read-deny | W4 | 1 | L | |
| 16 | `hooks` and the `codemode hook` entrypoint | W4 | 15 | L | |
| 17 | Journal and `code_admin stats` | W4 | 10 | M | |
| 18 | `code_resume` and compaction recall | W4 | 17 | M | |
| 19 | `code_admin doctor/purge/upgrade` | W4 | 10 | M | |
| 20 | `.codemode` project format | W5 | 10 | M | |
| 21 | `code_memory` and the reference graph | W5 | 20 | L | |
| 22 | Modes and tool policy | W5 | 20 | S | |
| 23 | Claude Code and Codex manifests | W6 | 6 | S | |
| 24 | Release engineering | W6 | 2–22 | M | |
| 25 | Cutover: docs, benchmarks, migration guide | W6 | all | M | |
| 26 | Code Mode RFC and spike | W7 | 13 | S | |

Branch naming: `feat/<slug>`, `docs/<slug>`, `fix/<slug>`. One PR, one row.

---

## PR cards

### PR 2 — Lift the astlens engine

**Goal:** move the working engine without changing behaviour.

| From (`landigit/serena`) | To (`codemode`) |
| --- | --- |
| `rust/astlens/src/ts.rs` | `crates/ts/src/{symbols,outline,queries}.rs` |
| `rust/astlens/src/roots.rs` | `crates/core/src/roots.rs` |
| `rust/astlens/src/lsp.rs` | `crates/lsp/src/{client,multiplexer,disk}.rs` |
| `rust/astlens/src/diff.rs` | `crates/core/src/diff.rs` |
| `rust/astlens/src/tools.rs` | `crates/mcp/src/tools/` |
| `rust/astlens/src/mcp.rs` | `crates/mcp/src/server.rs` |
| `rust/astlens/src/main.rs` | `crates/cli/src/main.rs` |

- Narrow the public surface of each crate; `DashMap` stays private to the
  multiplexer.
- Grammars become Cargo features (`lang-typescript`, `lang-rust`, …) so a
  release build can trim.
- The 18 existing tests move with the code and stay green.

**Acceptance:** the five tools work through the new binary; latency within 10%
of the baseline; clippy clean.

### PR 3 — Freeze names, schemas, envelope

- Rename: `ast_outline`→`code_outline`, `read_symbol`→`code_read`,
  `find_references`→`code_refs`, `diagnostics`→`code_diag`,
  `edit_symbol`→`code_edit`.
- Register the other seven tools as `not_implemented` so the surface is stable.
- Every reply carries `{ text, bytes, truncated, source_id?, cursor? }`.
- Default caps: `code_read` 6,000 chars, `code_outline` 8 KB, `code_diag` 6 KB.
- Snapshot every JSON schema; a schema change must be a reviewed diff.

**Acceptance:** 12 tools listed; every reply bounded; schema snapshots
committed.

### PR 4 — Lift gated ports as pure Rust

- `crates/core/src/name_path.rs` from `name-path/src/port.rs`, with
  `cases.jsonl`, `inputs.jsonl`, `recorded-from.json`.
- `crates/lsp/src/diagnostics_group.rs` from `diagnostics-group-rs/src/port.rs`,
  with its 92 cases.
- `xtask gate --unit name_path|diagnostics_group` replays the recordings; CI
  runs both.

**Acceptance:** 464/464 and 92/92 green; no PyO3 in the dependency tree.

### PR 5 — Antigravity plugin package

```
plugins/antigravity/
├── plugin.json
├── mcp_config.json
├── hooks.json
├── bin/codemode
└── skills/codemode/SKILL.md
```

- Install script writes absolute paths and verifies `tools/list`.
- No `rules/AGENTS.md`, no onboarding tool, no blocking hook before PR 16.

**Acceptance:** a fresh profile lists 12 tools; the skill stays under 60 lines.

### PR 6 — OpenCode MCP entry and hook shim

- `@codemode/opencode`: ~50 lines that forward hook events to
  `codemode hook <event>`; no logic in TypeScript.
- `opencode.json` snippet plus an end-to-end smoke test.

**Acceptance:** both hosts call the same binary.

### PR 7 — Language registry

- `crates/lang/languages.toml`, embedded, with `id`, `extensions`, `markers`,
  ordered `candidates`, `init_options`, `settings`, `install_hint`,
  `min_version`.
- 40 languages from TypeScript to TeX; adding a server is a data change.
- `xtask validate-languages`; `codemode doctor --languages` shows
  installed/missing.

**Acceptance:** the registry validates; no language needs code.

### PR 8 — Version probing and candidate selection

- Probe `--version`, cache by mtime, choose the first compatible candidate.
- `CODEMODE_LSP_<LANG>` override; `ASTLENS_LSP_*` accepted with a warning.
- Errors list every candidate and its install hint.

**Acceptance:** a machine with only `vtsls` still serves TypeScript; doctor
explains every rejection.

### PR 9 — Language conformance suite

- Fixtures per language: nested symbols, one edit, one known diagnostic.
- Gated by `CODEMODE_LANG_TESTS`, mirroring Serena's pytest markers.
- Nightly run over all 40 languages.

**Acceptance:** top 10 green locally and nightly; a broken server fails by name.

### PR 10 — `store`

```sql
sources(id, project_id, session_id, worktree, kind, label, bytes_total,
        chunk_count, content_hash, created_ts, accessed_ts)
chunks  -- FTS5, tokenize = 'porter unicode61 remove_diacritics 2'
events(seq, session_id, worktree, agent, kind, tool, key, path, ok,
       exit_code, bytes, body, turn, sandbox_bytes, returned_bytes,
       created_ts, accessed_ts)
memories(name, path, content_hash, updated_ts)
meta(key, value)
```

- Bundled SQLite with FTS5, WAL, `busy_timeout`, `BEGIN IMMEDIATE` writes.
- Forward-only migrations, version in `meta`.
- Project id = `sha256(git remote + path relative to repo root)`.

**Acceptance:** open/migrate/idempotency/concurrency tests; writes only in the
store crate.

### PR 11 — `code_index`

- `ignore`-based walk with `.codemodeignore`, size cap, binary sniff.
- Shape classification; symbol-aware chunk boundaries when a grammar exists.
- HTML→text, token estimate, content-hash dedupe.

**Acceptance:** deterministic indexing; unchanged files are a no-op.

### PR 12 — `code_search`

- Phrases, `AND`/`OR`, prefix, `path:`/`kind:`/`session:` filters.
- BM25 with recency tie-break; snippet with highlight; `source_id` for
  follow-up.
- Cursor pagination and a hard output cap.

**Acceptance:** ranking golden tests; 10 MB log searched in <100 ms warm.

### PR 13 — `sandbox` and `code_run`

- Runtimes: `bash`, `sh`, `node`, `python3` (PowerShell later).
- Env allowlist, scrubbed `PATH`, cwd confined to the project root.
- Timeout, byte cap, process-group kill, exit code, stderr tail.
- Background jobs recorded in `store`.

**Acceptance:** timeout leaves no orphans; cap keeps the tail; no writes outside
the root without an explicit flag.

### PR 14 — Spill pipeline

- Replies over `spill_bytes` (24 KB) become a `source`; the reply carries a
  2 KB preview and a `source_id`.
- Applies to every tool, including `code_refs`, `code_diag`, `code_run`.

**Acceptance:** a spill test per tool; returned bytes never exceed the cap.

### PR 15 — `policy`

- Bash and PowerShell tokenizer: quotes, escapes, heredocs, pipelines, `$(…)`.
- Unwrap `bash -c`, `env`, `timeout`, `xargs`, `sudo`, `command`, `nohup`.
- Read-target extraction; deny `.env*`, keys, `.git/`, binary media; own-file
  detection.

**Acceptance:** a corpus of at least 150 commands; no false allow on the deny
list.

### PR 16 — `hooks`

- Events: `pre-tool`, `session-start`, `post-tool`, `stop`.
- Read-cap injection, read-deny, session-start context, post-tool indexing,
  throttle, detached spool, fail-open.
- No async runtime on the hook path.

**Acceptance:** p99 under 10 ms enforced by a benchmark; every error path
returns `allow`.

### PR 17 — Journal and `code_admin stats`

- Events with turn numbers and byte accounting.
- Stats: bytes in versus returned, per tool and session.
- Journal writes never fail a tool call.

**Acceptance:** stats reproduce the raw numbers exactly.

### PR 18 — `code_resume`

- A 2 KB block: last task, files changed, open errors, search terms, decisions.
- Sources: journal, index, recent diagnostics; recency and error weighting.
- No dependence on in-context history.

**Acceptance:** a 400 KB transcript resumes in under 2 KB with the last task and
changed files present.

### PR 19 — `code_admin`

- `doctor`: DB integrity and heal, host config, language servers, hook wiring.
- `purge`: session/source/project, dry-run by default.
- `upgrade`: verify checksum, replace atomically.

**Acceptance:** doctor names every cause and fix; purge dry-run never writes.

### PR 20 — `.codemode` project format

```toml
languages = ["typescript", "rust"]
ignore = ["dist/**", "vendor/**"]
modes = ["editing", "research"]
spill_bytes = 24576

[tools]
deny = ["code_run"]

[lsp.typescript]
command = "vtsls"
args = ["--stdio"]
```

- Discovery walks up from the target file; no global active project.
- `codemode init` writes the minimal file; unknown keys warn, never fail.

**Acceptance:** two differently configured projects run in parallel in one
process; nothing is created implicitly.

### PR 21 — `code_memory`

- `.codemode/memories/*.md`, committed and reviewable.
- List, read, write, edit, delete, rename.
- `mem:` reference graph: rename propagates, integrity reports dangling refs.
- Indexed so `code_search` covers memories.
- Port `memory_reference_analysis` with the recording workflow.

**Acceptance:** all recorded cases pass; renaming a referenced memory updates
every referrer in one commit.

### PR 22 — Modes and tool policy

- Declarative modes in `project.toml`, enforced in the MCP registry.
- `code_admin config` explains the effective tool set.

**Acceptance:** disabling `code_run` removes it from `tools/list`.

### PR 23 — Claude Code and Codex

- MCP config and hooks JSON for both; same binary, no shim.
- Install docs and a headless smoke test.

**Acceptance:** identical tool list and hook behaviour across four hosts.

### PR 24 — Release engineering

- Targets: `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
  `aarch64-apple-darwin`.
- `lto`, `codegen-units = 1`, `strip`, `panic = "abort"`.
- Build matrix, checksums, `install.sh`, Homebrew tap, `cargo install`,
  `cargo deny`, SBOM.

**Acceptance:** one command installs on a fresh machine; `doctor` reports
healthy.

### PR 25 — Cutover

- README with the two halves, the 12 tools, measured latency, honest limits.
- `docs/benchmarks.md` with reproducible numbers.
- Migration guides from Serena and from the context-economy predecessor.
- `SECURITY.md` stating that the sandbox is not a security boundary.

**Acceptance:** install, index, and a useful search in under five minutes.

### PR 26 — Code Mode RFC

- RFC for typed API access inside `code_run`; spike behind a feature flag.
- Decision recorded as ADR-0002.

**Acceptance:** RFC merged; spike deleted or promoted by explicit decision.

---

## Dependency graph

```
1 ─ 2 ─ 3 ─ 5
      │    └ 6 (needs 16 for hooks)
      ├ 4
      ├ 7 ─ 8 ─ 9
      ├ 13 ─────────┐
      └ 10 ─ 11 ─ 12 ┼ 14
              ├ 17 ─ 18
              ├ 19
              └ 20 ─ 21
                   └ 22
1 ─ 15 ─ 16
23, 24, 25 after the rest
26 after 13
```

Parallel tracks after PR 2: engine (2–4), languages (7–9), context (10–14),
hooks (15–16), format (20–22).

## Quality gates

Every PR must pass:

- `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` on Linux and
  macOS.
- No new `unsafe` without a `// SAFETY:` comment and a test.
- No `TODO`, `unimplemented!`, or skipped tests merged.
- Behaviour documented in `docs/`; public API documented on the item.
- The relevant performance budget asserted by a benchmark or timing test.
- Recorded-case gates for any ported unit.
- Commit subject covers the whole change; sections end in `:`; lines wrap at
  100.

## Explicitly not ported

| Item | Reason |
| --- | --- |
| Serena dashboard, tray, GUI log viewer | Flask and pywebview; not worth a Rust rewrite |
| Serena REPL (`eval`, dynamic imports) | Replaced by the sandboxed `code_run` |
| JetBrains plugin client | Requires the JetBrains plugin; out of v1 |
| agno and anthropic integrations, analytics | Outside the tool contract |
| interprompt codegen, `repo_dir_sync`, `sync.py` | Build tooling of the old repo |
| Serena's per-language installers | Replaced by the registry and install hints |
| Context-economy Gateway, host matrix, migrations | Hosted service and cruft |
| The Elastic-2.0 predecessor's source | License-incompatible; clean room only |

## Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| License contamination | Cannot publish | Clean-room rule in ADR-0001; review every borrowed behaviour |
| 40-language matrix is untestable in CI | Silent regressions | Registry as data; top-10 conformance; nightly full run |
| Sandbox mistaken for a security boundary | Vulnerabilities | Document process isolation; optional Landlock in v2 |
| LSP cold diagnostics (~1.5 s) | Agent timeouts | Progress-based settle |
| OpenCode shim drift | Broken hooks | Shim holds no logic; end-to-end test |
| "CodeMode" is a generic term | Weak discoverability | Repository slug and tagline |
| Scope creep into Code Mode | Delays v1 | RFC only, behind a feature flag |
