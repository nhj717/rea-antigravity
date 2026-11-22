# Active Plan
Task-ID: 2026-11-21-workflow-v2-visual-parity

## Tooling
- Sandbox-verified GUI stack: `gresource`, `gtk4-builder-tool`, `gsettings`, `xvfb-run`, `xwininfo`, `xwd`, Python3 + `PIL` (Pillow) + `gi` (GTK4/Adw).
- Local RE CLI: `gdb`, `objdump`, `readelf`, `nm`, `strings`, `file`, `strace`; no local Ghidra/Rizin/IDA backend.

## Ground-Truth File Map
- `.agents/scripts/extract_ui_assets.py` — 1-shot `.ui`/`.css`/GSettings/`.desktop`/active-theme/icon extractor (<120 lines).
- `.agents/scripts/visual_diff.py` — Headless `xvfb-run` + `xwd` geometry/palette/MAE diff + stitched contact-sheet PNG.
- `.agents/scripts/triage_binary.py` — `<40`-line ELF triage upgraded with `GUI:`, `Desktop:`, and `RE Tools:` lines.
- `.agents/scripts/pre_tool_guard.py` — Pre-tool hook fixing pipeline false positives (`wc`/`tail`/scripts) + bounding `gresource`/`nm`/`readelf -s`.
- `.agents/skills/linux-gui-audit/SKILL.md` — On-demand visual RE + diff protocol (<=50 lines).
- `.agents/rules/orchestrator-dispatch.md`, `token-management.md` — Path D reconstruction, parallel tracks, `coder` model tiering, modular cap, contact sheets, safe git check.
- `.agents/agents/{planner,coder,verifier}.md`, `.agents/skills/{rea-mcp-workflow,linux-triage}/SKILL.md`, `.agents/index.md` — Synced roles, Path D verifier gate, MCP capability fast-check, drift-free index.

## Active Execution Plan
- [x] Task 1 (Scripts Track): Implement/update `extract_ui_assets.py`, `visual_diff.py`, `triage_binary.py`, `pre_tool_guard.py`; delete orphaned `verify_gate.cpython-314.pyc`.
- [x] Task 2 (Docs/Rules Track): Create `linux-gui-audit/SKILL.md`; update rules, agents, skills, `index.md`, and fix `docs/re/gnome-calculator/spec.md` relative link.
- [x] Task 3 (End-to-End Verification): Test all 4 scripts against `/usr/bin/gnome-calculator` + clone, inspect contact sheet via `read_file`, run `agents-authoring` drift checklist.

## Verification Checks
- `python3 -m py_compile .agents/scripts/*.py` — exits 0.
- `python3 .agents/scripts/triage_binary.py /usr/bin/gnome-calculator` — `<40` lines, shows `GUI:`, `Desktop:`, `RE Tools:`.
- `python3 .agents/scripts/extract_ui_assets.py /usr/bin/gnome-calculator` — `<=120` lines, lists 14 `.ui` + 3 `.css`, GSettings schema, Yaru icons.
- `python3 .agents/scripts/visual_diff.py --ref "/usr/bin/gnome-calculator -m {mode}" --clone "python3 reconstructed/gnome-calculator/gui.py -m {mode}" --modes basic,advanced --expect-invert --out /tmp/calc_visual_diff.png` — exits 0, outputs `<20`-line table + valid contact sheet PNG.
- `pre_tool_guard.py --cmd` tests — allows `strings /usr/bin/gnome-calculator | wc -l`, `objdump -d /usr/bin/gnome-calculator | tail -n 20`, `gresource extract ... > /tmp/x.ui`; denies unbounded `gresource extract`, `nm -D`, `readelf -s`, `strings`.
- Every `.agents/skills/*/SKILL.md` <= 50 body lines (excluding YAML frontmatter) & all `.agents/` entries match `.agents/index.md`.
