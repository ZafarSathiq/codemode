# ADR-0001: Brand, license, and one binary

Status: accepted (2026-11-28)

## Context

CodeMode combines two existing tools: Serena, a Python code-intelligence MCP
server (GPL-3.0-or-later, with MIT-licensed SolidLSP portions), and
context-mode, a TypeScript context-economy plugin (Elastic-2.0). The goal is a
published, single-binary Rust tool for coding agents.

## Decision

1. **Brand.** The product is CodeMode, the binary is `codemode`, and the
   repository is `ZafarSathiq/codemode`.
2. **License.** The distributed work is GPL-3.0-or-later, because it is a
   derivative of Serena. SolidLSP-derived portions remain MIT and carry their
   original notices.
3. **One binary.** The MCP server, the hook entrypoint, and the administrative
   commands are subcommands of one statically linked executable.
4. **Clean room for context-mode.** No Elastic-2.0 code is translated or
   vendored. The sandbox, index, journal, resume, and hook features are
   implemented from their documented behaviour, with tests written against
   CodeMode's own specification.
5. **Stateless server.** Every MCP call derives its project root from its
   arguments; no global "active project" state exists.

## Consequences

- Publishing requires keeping the Elastic-2.0 boundary intact; a review must
  reject any contribution that copies context-mode source.
- GPL-3.0-or-later is incompatible with linking Elastic-2.0 code, so the two
  halves cannot be merged later without a relicensing decision.
- The single binary keeps hook latency in the millisecond range, which a
  Node or Python hook process cannot guarantee.
- Serena's dashboard, REPL, JetBrains client, and hosted integrations are out
  of scope and are not ported.
