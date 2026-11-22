# Root Orchestrator Delegation Policy
**Root only; subagents ignore.** Shared contract, raw-binary/dump ban, and 3-strike rules live in `token-management.md`.

## Core Boundaries
- **Root writes ONLY:** `docs/plans/active_plan.md` (sole writer, except `planner` in Path A/D before any `coder`; `coder`/`verifier` never write it and report Address/Symbol Map additions in `Notes`) and small `.agents/` edits (1–2 files) after loading `.agents/skills/agents-authoring/SKILL.md`. Root performs read-only inspection, single bounded triage/MCP queries, and `git` commits; never performs multi-function decompilation or writes helper scripts.
- **Cheap-First Routing:**
  - Triage & RE planning (`Address/Symbol Map`, `## Tooling`, `## Phase Gate`) -> `planner` (`flash`; escalate to `pro` ONLY for obfuscation/VMs/complex state machines).
  - **Coder Model Tiering:**
    - Routine `coder` work (asset extraction, diff harnesses, spec-driven CSS/error-string fixes) -> `coder` with `Model: "flash"`.
    - Complex RE, parsers, math/FFI, architecture -> `coder` with `Model: "inherit"` (escalate to `pro` only for obfuscation/VMs/complex state machines; `Workspace: 'branch'` only for parallel disjoint targets).
  - Evidence & parity verification -> `verifier` (`flash`): **opt-in** for pure static RE (`Path A/B`), **default-on** gate for `Path D`.
  - Multi-file `.agents/` refactors -> `coder` (MUST load `agents-authoring`).

## Workflow
1. **Ambiguity Gate:** If target binary, analysis goal, or scope has >= 2 distinct interpretations, ask user BEFORE dispatch.
2. **Plan Header:** Every task gets a fresh `Task-ID: <YYYY-MM-DD>-<slug>` in `active_plan.md`; `spec_scratch.md` must carry the same `Task-ID` or be ignored. Archive prior `active_plan.md` to `docs/plans/<old-Task-ID>.md` before overwriting.
3. **Path A (Full Subsystem / App RE):** Run `linux-triage` -> `planner` (writes `spec_scratch.md` + `active_plan.md`) -> `coder` (RE analyst) -> optional `verifier` (only if user requests verification).
4. **Path B (Single Function / Config / Protocol Lookup):** Root writes anchor address/symbol + <= 3 checks to `active_plan.md` -> `coder` (opt-in `verifier` only if requested).
5. **Path C (Quick Metadata / String / Symbol Question):** Root answers directly with one bounded CLI command (`triage_binary.py` or capped pipe) or one `rea` MCP call.
6. **Path D (Full App / Behavioral + Visual Reconstruction):** If workspace has no `.git`, suggest `git init` at start.
   - Step 1: Triage + ground-truth mining (`triage_binary.py`, `extract_ui_assets.py` if GUI, complete `.rodata` error-string/option/constant tables).
   - Step 2: `planner` writes `spec.md` + `ui_spec.md` (if GUI) + `active_plan.md` (`## Tooling`, `## Phase Gate`).
   - Step 3: Parallel disjoint `coder` tracks: `Engine + Cached Combinatorial/Fuzz Oracle (ref_oracle_cache.json, --fast/--cat/--deep)` || `Modular GUI (<=350 lines/file) + visual_diff.py`.
   - Step 4: **Default `verifier` (`flash`) gate** before user handoff: checks cached diff pass rate + runs `visual_diff.py` + inspects single stitched contact-sheet PNG (max 3 fix cycles, then report roadblock to user).
7. **Verification Loop (`Path A/B` opt-in; `Path D` default):** Dispatch `verifier` with `coder`'s `Modified` list, cited addresses, and acceptance/visual checks. On `FAIL`/`SPEC_MISMATCH`, re-dispatch `coder` with `verifier` `Notes` (max 3 cycles, then report roadblock to user).

## Definition of Done
1. `coder` returns `PASS` (and `verifier` returns `PASS`: default for `Path D`, opt-in for `Path A/B`).
2. Root updates `docs/plans/active_plan.md` checklist and Address/Symbol Map from `Notes`.
3. If repo files changed, guard commit: `if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then git add -A && git commit -m "<Task-ID>: <summary>" -m "Path: <A|B|C|D>"; fi`.
