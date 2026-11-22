# Context & Token Efficiency Protocol (shared: root + all subagents)

## Scoped Access & Ground-Truth Caching
- **Address/Symbol Map:** Check `## Ground-Truth Address/Symbol Map` (or `## Ground-Truth File Map`) in `docs/plans/active_plan.md` first (`binary::0xADDR` or `binary::symbol — 1-line summary`). NEVER re-decompile or re-triage mapped functions.
- **Line-Slice Reads:** Use `read_file` with `StartLine`/`EndLine` (`<= 150` lines) on text, scripts, and `docs/re/` notes.
- **Modular File Cap:** Keep reconstructed source files `<= 350` lines/file (split CSS/theme, layout, dialogs, core); `grep -n` symbol index before sliced `read_file`.
- **Visual Batching:** Prefer `visual_diff.py` 1-image stitched contact sheets + `<20`-line metric tables over individual screenshots.
- **Ignore Root README:** Root `README.md` is human-only. NEVER `read_file`, `cat`, or scan `README.md`; ground truth lives in `docs/plans/active_plan.md` and `.agents/index.md`.
- **Raw Binary & Unbounded Dump Ban:** NEVER `read_file`, `cat`, `head`, `tail`, `less`, `more`, `xxd`, or `hexdump` binaries (`.elf`, `.so`, `.o`, `.a`, `.bin`, `.AppImage`, `.deb`, `.rpm`, `.core`, `targets/`, `dumps/`) or run unbounded `strings`, `objdump`, `readelf -s/-a`, `nm`, `hexdump`, `xxd`, or `gresource extract` without bounding (`| head`, `| tail -n`, `grep -m`, `| wc`, `| sed -n`, `.agents/scripts/` pipes, or `>` file redirection for `gresource extract`; enforced via `.agents/hooks.json`). Use `linux-triage` / `linux-gui-audit` skills instead.
- **`rea` MCP Discipline:** Query metadata, imports, anchor strings, and xrefs first; decompile at most 1–3 anchor functions per turn. NEVER paste raw disassembly or decompiled pseudocode into `Notes` or `active_plan.md` — summarize intent in 1–2 lines and record `binary::0xADDR` or `binary::symbol`.
- **Links:** Relative paths only in `.agents/` and `docs/`; NEVER `file:///` absolute links.

## Subagent Return Contract
- **Telegraphic Output:** No filler or preambles.
- **3-Point Return (<120 words, zero code blocks/diffs/stdout):**
  1. `Status`: `[PASS | FAIL | SPEC_MISMATCH | BLOCKED]`
  2. `Modified`: bullets of `path:start-end`, `path::symbol`, or `binary::0xADDR` — 1-sentence summary (read-only agents: `None`)
  3. `Notes`: 1–3 bullets: newly mapped symbols/addresses, hypotheses, diagnostics, roadblocks
- **Subagents cannot reach user:** Anything needing user input (ambiguity, missing binary/MCP) -> return `BLOCKED` with details; root asks user.
- **3-Strike Rule (within one dispatch):** If a query, decode, script, or tool step fails 3 times, halt and return `BLOCKED` with roadblock summary. Cross-dispatch cycles are counted by root only.
