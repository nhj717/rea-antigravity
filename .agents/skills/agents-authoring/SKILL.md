---
name: agents-authoring
description: Use when creating or editing files under .agents/ (skills, rules, agents, index.md). Do NOT use for application code or tests.
---
# Agents Authoring
## Protocol
- Prefer on-demand skills (`.agents/skills/<name>/SKILL.md`) over new agents or `always_on` rules (saves baseline tokens).
- New subagent ONLY if distinct tool permissions or model tier needed beyond `research`, `planner`, `coder`, `verifier`.
- Skill hard cap: 50 lines excluding YAML frontmatter.
- Telegraphic: no articles, pleasantries, rationale. Imperatives, exact commands, bullets.
- Reference material >50 lines -> `.agents/skills/<name>/references/<topic>.md`; link conditionally ("If <condition>, read references/<topic>.md").
- Agent frontmatter tools: ONLY `read_file`, `write_file`, `edit_file`, `run_command`. NEVER `read`, `write`, `bash`.
## Skill Template
```yaml
---
name: <kebab-case-name>
description: Use when <exact triggers & file types>. Do NOT use for <anti-triggers>.
---
# <Skill Name>
## Commands
- `<exact command>`
## Guardrails
- NEVER <prohibited action>.
## Verification
- Assert `<deterministic check>`.
```
## Index Drift Checklist
Run before finishing any `.agents/` change:
- [ ] Every `.agents/agents/*.md`, `.agents/rules/*.md`, `.agents/skills/*/SKILL.md`, and `.agents/hooks.json` has a row in `.agents/index.md` table with matching tier.
- [ ] Each skill <=50 lines; links relative (no `file:///`).
- [ ] Shared contract/lint/3-strike text only in `rules/token-management.md`; no duplicates in agent files.
- [ ] No hardcoded model branding, obsolete CLI flags, broken links.
