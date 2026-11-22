---
name: rea-mcp-workflow
description: Use when querying a binary through the rea MCP server for symbols, strings, xrefs, or decompilation. Do NOT use for pure CLI triage or non-RE code edits.
---
# rea MCP Workflow
## Query Order (Lowest Token Cost First)
1. **Check Cache:** Read `## Ground-Truth Address/Symbol Map` in `docs/plans/active_plan.md`; skip already-mapped addresses.
2. **Capability Fast-Check:** Read `## Tooling` in `active_plan.md`; if deep decompiler providers (Ghidra/Rizin/IDA/Hopper) absent, record once in `Notes`/`## Tooling` and pivot immediately to `rea` `open_binary`/`inspect_with_objdump` + bounded `objdump`/`gdb`/Python xref helpers without retrying missing decompilers.
3. **Metadata & Imports:** Query binary info, sections, and imports/exports to locate interesting subsystems (socket, SSL, dlopen, config).
4. **Anchor Strings:** Search targeted substrings (CLI flags, error messages, URLs, format magic) with small result limits (`<= 20`).
5. **Xrefs Only:** Resolve cross-references from anchor strings/imports to caller function addresses (`0xADDR`).
6. **Selective Decompile:** Decompile at most 1–3 anchor functions per turn; follow callees only if required by current hypothesis.
7. **Cache Summary:** Report `binary::0xADDR` or `binary::symbol — 1-line summary` in `Notes` (and `docs/re/<target>/` for Path A/D).
## Guardrails
- NEVER dump full symbol tables, full string tables, or whole-binary disassembly.
- NEVER paste raw disassembly or decompiled pseudocode into `Notes`, `spec_scratch.md`, or `active_plan.md`.
- If `rea` MCP is disconnected or lacks a tool, fall back to bounded CLI (`linux-triage` / `objdump --start-address=... | head -n 60`) or return `BLOCKED`.
## Verification
- Assert every newly analyzed function is cited as `binary::0xADDR` (or `binary::symbol`) with a 1-line behavioral summary.
