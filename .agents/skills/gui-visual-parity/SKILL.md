---
name: gui-visual-parity
description: Use when building, auditing, or polishing desktop GUI clones (Windows/Linux, egui, Win32, Qt, GTK, Electron) for visual, palette, alignment, or responsive-resize parity. Do NOT use for headless CLI tools or pure parser/backend edits.
---
# GUI Visual & Responsive Parity
## Commands
- Sample reference hex palette & strip heights BEFORE coding:
  `python .agents/scripts/gui_parity_kit.py sample-spec <ref_screenshot.png>`
- Stitch single 3-column contact sheet (Original | Clone Default | Clone Min-Size) + MAE table:
  `python .agents/scripts/gui_parity_kit.py stitch --ref-dir <ref_dir> --clone-dir <clone_dir> --narrow-dir <min_dir> --pairs "Edit=02_tab_edit.png=02_tab_edit.png=02_edit_tab.png,Table=by_tab/10_표_레이아웃/00_ribbon.png=10_tab_table.png=10_table_tab.png" --out <sheet.png>`
## Protocol
1. Run `sample-spec` on reference screenshots first; record exact hex tokens (`tab_bar`, `ribbon`, `quick_bar`, `ruler`, `desk`, `accent`, `hairline`) and strip heights in `docs/re/<target>/ui_spec.md`.
2. Enforce toolbar/ribbon layout invariants:
   - Outer strip & groups use top alignment (`horizontal_top`) with uniform fixed item height (`large_h == 2 * small_h + gap`).
   - Active tab label + dropdown caret share exact height (`TAB_BTN_H`); paint vector triangles instead of Unicode arrow glyphs.
   - Right-aligned controls render BEFORE truncated center/status labels so leftover width is computed dynamically (zero overlap at `min_inner_size`).
3. Capture BOTH default size (e.g. `1400x890`) AND `min_inner_size` (e.g. `--size 920x600`) after every UI phase.
4. Run `gui_parity_kit.py stitch` and inspect the SINGLE stitched contact-sheet PNG via `read_file` before handoff.
## Guardrails
- NEVER guess reference hex colors or ruler/ribbon heights before running `sample-spec`.
- NEVER hand off a GUI phase after testing only one window size; always check `min_inner_size`.
- NEVER duplicate controls across contextual tabs or add placeholder/static secondary dialog tabs.
## Verification
- Assert `gui_parity_kit.py stitch` exits 0 and visually confirm zero clipping, zero text overlap, zero tofu boxes, and uniform baseline alignment at both default and min window sizes.
