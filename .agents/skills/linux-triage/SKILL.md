---
name: linux-triage
description: Use when first inspecting an unknown Linux binary, shared object, or archive (.elf, .so, .o, .bin, .AppImage) to gather metadata, imports, and anchor strings cheaply. Do NOT use for already-mapped functions or pure docs edits.
---
# Linux Binary Triage
## Commands
- `python3 .agents/scripts/triage_binary.py <target> --strings-limit 20`
- Exported/dynamic symbols (capped): `nm -D --defined-only <target> 2>/dev/null | head -n 40`
- Section summary (capped): `readelf -S -W <target> 2>/dev/null | head -n 45`
- Anchor string search: `strings -n 6 <target> | grep -Eim 20 "<keyword>"`
## Protocol
1. Run `triage_binary.py` first (<40-line summary: arch, ELF type, interpreter, NEEDED libs, `GUI:`, `Desktop:`, `RE Tools:`, top anchor strings).
2. If `GUI:` appears, load `linux-gui-audit` skill before GUI/layout work; record `RE Tools:` availability for `## Tooling`.
3. Identify binary class (stripped vs symbols, C/C++/Rust/Go, static vs dynamic) before opening `rea` MCP or decompiler.
4. Extract 3–5 anchor strings or imported APIs (network, crypto, file I/O, IPC) to seed `docs/plans/active_plan.md`.
## Guardrails
- NEVER `read_file`, `cat`, `xxd`, or `hexdump` raw binaries.
- NEVER run unbounded `strings`, `objdump`, `nm`, `readelf -s/-a`, or `gresource extract` without `| head -n <N>`, `grep -m <N>`, or file redirection.
## Verification
- Assert triage output fits `<40` lines and records arch, linkage, `RE Tools:`, and >=1 anchor string or library.
