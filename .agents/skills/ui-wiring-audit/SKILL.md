---
name: ui-wiring-audit
description: Use at the end of any GUI or feature phase to verify zero missing-glyph tofu chars, live UI-to-core wiring, shortcut bindings, and modular file line caps. Do NOT use for pure documentation edits.
---
# UI Static & Feature Wiring Audit
## Commands
- Run deterministic static audit (<1s, zero LLM tokens):
  `python .agents/scripts/ui_static_audit.py --ui-dir <app_src> --core-dir <core_src> --consumers <app_src>,<cli_src> --fonts <ttf1>,<ttf2> --cap-files <mod1>,<mod2> --max-lines 350`
- Cross-check advertised menu/tooltip shortcuts against keybinding handler:
  `Select-String -Path <app_src>\*.rs -Pattern '(Ctrl|Alt|Shift)\+[A-Z0-9,]+|F[1-9][0-2]?'`
## Protocol
1. Run `ui_static_audit.py` before marking any phase done.
2. Fix every `[FAIL] TOFU` by replacing missing Unicode symbols (`▾`, `▴`, `↵`, `⫧`, `⫨`) with vector-painted shapes or verified font-cmap glyphs.
3. Fix every `[FAIL] LINECAP` by compacting or extracting cohesive submodules (`<= 350` lines).
4. Review `[INFO] UNCALLED_CORE` and verify every new core API, UI toggle, enum variant (e.g. `ViewMode`), and advertised shortcut has live caller/rendering wiring (not test-only or dead state).
## Guardrails
- NEVER declare a phase complete while `ui_static_audit.py` exits non-zero.
- NEVER add a UI toggle, dropdown, enum variant, or dialog tab whose value is ignored at runtime.
- NEVER advertise a shortcut in menus/tooltips without binding it in the keyboard handler.
## Verification
- Assert `ui_static_audit.py` exits 0 (`tofu=0 linecap=0`) and every newly added core feature/UI control is wired end-to-end.
