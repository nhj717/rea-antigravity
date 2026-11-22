---
name: linux-gui-audit
description: Use when auditing or reconstructing GUI Linux binaries (GTK3/4, Adwaita, Qt5/6, Electron, SDL) or verifying visual/UI parity. Do NOT use for headless CLI binaries or pure backend/math edits.
---
# Linux GUI Audit & Visual Parity
## Commands
- `python3 .agents/scripts/extract_ui_assets.py <target> [--out-dir <dir>] [--max-lines 120]`
- `python3 .agents/scripts/visual_diff.py --ref "<cmd>" --clone "<cmd>" [--modes m1,m2] [--theme light|dark|both] [--expect-invert] [--out /tmp/visual_diff_sheet.png]`
- `python3 .agents/scripts/visual_diff.py --capture-only "<cmd>" [--modes m1,m2] --out /tmp/ref_sheet.png`
- `gsettings get org.gnome.desktop.interface icon-theme`
## Protocol
1. Run `extract_ui_assets.py` first; write compact `docs/re/<target>/ui_spec.md` (templates, CSS tokens, GSettings schema, active host theme/icons).
2. Reuse extracted `.ui`/`.css` where feasible with thin theme/override layer; keep modular GUI files (`<= 350` lines/file).
3. Run `visual_diff.py` across modes/themes; read `<20`-line metric table + inspect SINGLE stitched contact-sheet PNG via `read_file` before handoff.
## Guardrails
- NEVER guess window dimensions, CSS sizing, or icon theme before running `extract_ui_assets.py` + `visual_diff.py`.
- NEVER inspect >2 individual screenshots when stitched contact sheet covers all modes.
- NEVER paste raw `.ui` XML or full `.css` dumps into `Notes` or `active_plan.md`.
## Verification
- Assert `visual_diff.py` exits 0 with geometry/palette/MAE table and visually verified contact-sheet PNG.
