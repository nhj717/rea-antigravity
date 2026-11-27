# Workspace Agents, Rules & Skills (human README)
Routing lives in [`rules/orchestrator-dispatch.md`](rules/orchestrator-dispatch.md); this file is reference only.

| Type | Name | Tier | Purpose |
| :--- | :--- | :--- | :--- |
| Agent | [`planner`](agents/planner.md) | `flash` | RE hypotheses/contracts -> `spec_scratch.md`/`spec.md`/`ui_spec.md`; Tooling, Map, Phase Gate, Checklist, Checks -> `active_plan.md` (<=60 lines) |
| Agent | [`coder`](agents/coder.md) | `inherit` (`flash` routine) | RE Analyst, Reconstructor & Helper Script Author (`rea` MCP, bounded CLI, `docs/re/` notes, modular Path D apps + cached oracle) |
| Agent | [`verifier`](agents/verifier.md) | `flash` | Read-only verifier: opt-in for Path A/B static RE, default gate for Path D cached diff + `visual_diff.py` contact-sheet parity |
| Rule | [`orchestrator-dispatch`](rules/orchestrator-dispatch.md) | — | Root-only token-first routing (Path A/B/C/D, `coder` tiering `flash`/`inherit`, parallel tracks, Path D verifier gate, guarded git commit) |
| Rule | [`token-management`](rules/token-management.md) | — | Shared: Address/Symbol Map, modular `<=350`-line cap, visual contact-sheet batching, raw binary/dump ban, `rea` MCP bounds, 3-point return, 3-strike |
| Skill | [`linux-triage`](skills/linux-triage/SKILL.md) | — | Bounded ELF metadata, NEEDED libs, `GUI:`/`Desktop:`/`RE Tools:`, and anchor strings via `scripts/triage_binary.py` |
| Skill | [`linux-gui-audit`](skills/linux-gui-audit/SKILL.md) | — | Linux GUI asset/theme extraction (`scripts/extract_ui_assets.py`) + headless geometry/palette/MAE contact-sheet diff (`scripts/visual_diff.py`) |
| Skill | [`gui-visual-parity`](skills/gui-visual-parity/SKILL.md) | — | Cross-platform GUI pixel/palette sampling (`scripts/gui_parity_kit.py sample-spec`) + multi-viewport Original/Default/Min-Size contact-sheet stitcher |
| Skill | [`ui-wiring-audit`](skills/ui-wiring-audit/SKILL.md) | — | Deterministic static UI audit (`scripts/ui_static_audit.py`): TTF cmap tofu-glyph check, `<=350`-line caps, shortcut & UI-to-core wiring |
| Skill | [`rea-mcp-workflow`](skills/rea-mcp-workflow/SKILL.md) | — | Token-efficient `rea` MCP query order with capability fast-check before selective decompile |
| Skill | [`linux-runtime-probe`](skills/linux-runtime-probe/SKILL.md) | — | Bounded `timeout 5 strace`, `ldd`, `--help` dynamic scoping before static decompilation |
| Skill | [`agents-authoring`](skills/agents-authoring/SKILL.md) | — | `.agents/` editing protocol + drift checklist |
| Hook | [`binary-dump-guard`](hooks.json) | — | Pre-tool guard (`scripts/pre_tool_guard.py`) blocking raw binary reads, unbounded `strings`/`objdump`/`nm`/`readelf -s/-a`/`gresource extract`, and root `README.md`; allows bounded pipes (`wc`/`tail`/scripts) |
| Plugin | [`rea-mcp`](plugins/rea-mcp/plugin.json) | — | Workspace-scoped `rea` MCP server config (`plugins/rea-mcp/mcp_config.json`), active only in RE workspaces |

Note: `planner` defaults to `flash` (escalatable to `pro`); `coder` uses `flash` for routine work and `inherit` for complex RE/architecture (escalatable to `pro`); `verifier` uses `flash` (opt-in Path A/B, default gate Path D).
