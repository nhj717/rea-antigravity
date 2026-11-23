# REA — Reverse Engineering Assistant Workspace (Antigravity)

Human setup and portability guide for running this Antigravity Reverse Engineering (RE) workspace on **Windows** with the same agents, rules, skills, safety hooks, and `rea` MCP server used on Linux.

> **Note for humans:** Root `README.md` is intentionally **human-only**. The workspace hook (`.agents/hooks.json` -> `pre_tool_guard.py`) blocks agents from reading `README.md` during normal runs to save context tokens; agents read `.agents/index.md` and `docs/plans/active_plan.md` instead.

---

## 1. Do You Need Any Global Skills, Rules, or Agents on Windows?

**No.** Everything required for this workspace is self-contained inside `.agents/` and is automatically discovered by Antigravity when you open this repository.

| Customization Type | Global Location on Windows (`%USERPROFILE%\.gemini\config\`) | Required for `rea`? | Notes |
| :--- | :--- | :--- | :--- |
| **Agents** | `%USERPROFILE%\.gemini\config\agents\` | **No (0 required)** | All 3 agents (`planner`, `coder`, `verifier`) live in `.agents/agents/`. |
| **Rules** | `%USERPROFILE%\.gemini\config\rules\` | **No (0 required)** | Both rules (`orchestrator-dispatch.md`, `token-management.md`) live in `.agents/rules/`. |
| **Plugins / MCP** | `%USERPROFILE%\.gemini\config\plugins\` | **No (0 required)** | `rea-mcp` is workspace-scoped in `.agents/plugins/rea-mcp/`. |
| **Skills** | `%USERPROFILE%\.gemini\config\skills\` | **No (0 required)** | All 5 RE/authoring skills (`linux-triage`, `linux-gui-audit`, `linux-runtime-probe`, `rea-mcp-workflow`, `agents-authoring`) live in `.agents/skills/`. |

### Optional Global Skills (From the Original Linux Machine)

The original Linux setup had 4 global skills in `~/.gemini/config/skills/`. None are required by `rea`:

- `agents-authoring` — **Already duplicated inside `.agents/skills/agents-authoring/`** (workspace copy takes precedence). No need to install globally.
- `handoff` — Optional general-purpose utility to checkpoint session state into `docs/plans/active_plan.md` + git when you type `handoff` or `/handoff`. Copy to `%USERPROFILE%\.gemini\config\skills\handoff\SKILL.md` only if you want it across all projects.
- `grill-me` — Optional interactive requirements-interview skill (Antigravity also includes the built-in `/grill-me` slash command).
- `skill-bootstrapper` — Legacy OpenCode skill template; superseded here by `.agents/skills/agents-authoring/`.

---

## 2. Choose Your Windows Setup Mode

| Capability | Option A: Native Windows | Option B: Windows + WSL2 (Ubuntu) |
| :--- | :--- | :--- |
| Multi-agent routing (`planner`, `coder`, `verifier`) & rules | Identical | Identical |
| `rea` MCP server (`rea-agents@latest`) + Ghidra decompilation | Identical (update paths in `mcp_config.json`) | Identical |
| Pre-tool guard hook (`pre_tool_guard.py`) | Identical (needs `python` / `python3` alias fix) | Identical |
| Windows PE (`.exe`/`.dll`), JAR, APK, firmware, Rust/Python builds | Native | Works (cross-analysis) |
| Linux CLI triage (`triage_binary.py`: `readelf`, `file`, `strings`, `nm`) | Partial (needs MSYS2/LLVM binutils) or use `rea` MCP | 100% identical |
| Linux GUI asset extraction & X11 visual diff (`extract_ui_assets.py`, `visual_diff.py`) | Not supported natively (requires `gresource`, `gsettings`, `xvfb-run`, `xwininfo`, `xwd`) | 100% identical |
| Dynamic Linux probing (`linux-runtime-probe`: `strace`, `ltrace`, `ldd`) | Not supported natively | 100% identical |

- Use **Option A (Native Windows)** if you primarily analyze Windows binaries (`.exe`/`.dll`), JAR/Java/Web/Electron apps, firmware, or cross-platform static RE via `rea` MCP + Ghidra.
- Use **Option B (WSL2 Ubuntu)** if you want **100% identical parity** with Linux ELF triage, `strace`, GTK/Adwaita `gresource` extraction, and headless `xvfb-run` visual contact-sheet diffs.

---

## 3. Option A: Native Windows Setup

### Step 1: Install Prerequisites

Install these tools (via `winget` or their official installers) and restart your terminal/Antigravity afterward so `PATH` updates take effect:

1. **Antigravity** (Windows build)
2. **Git for Windows**
   ```powershell
   winget install --id Git.Git -e
   ```
3. **Node.js (v22+ or v24 LTS)** — required to run `npx -y rea-agents@latest mcp`
   ```powershell
   winget install --id OpenJS.NodeJS.LTS -e
   ```
4. **Python 3.11+** (check **"Add python.exe to PATH"** during install) + Pillow (optional, used by image/diff scripts):
   ```powershell
   winget install --id Python.Python.3.13 -e
   python -m pip install pillow
   ```
5. **JDK 21+ (OpenJDK 25 tested) + Ghidra 12.x** — required for Ghidra headless decompilation inside `rea` MCP:
   ```powershell
   winget install --id EclipseAdoptium.Temurin.25.JDK -e
   ```
   Download and extract [Ghidra](https://github.com/NationalSecurityAgency/ghidra/releases) (e.g., `ghidra_12.2_PUBLIC`) to a path without spaces such as `C:\Tools\ghidra_12.2_PUBLIC`.
6. **Optional — Rust toolchain** (if doing Rust reconstructions like `reconstructed/imagej` or `reconstructed/gnome-calculator`):
   ```powershell
   winget install --id Rustlang.Rustup -e
   ```
7. **Optional — GNU binutils / `strings` / `objdump` / `readelf`** (if you want CLI fallbacks outside `rea` MCP):
   Install [MSYS2](https://www.msys2.org/) (`pacman -S mingw-w64-ucrt-x86_64-binutils file`) or [LLVM](https://releases.llvm.org/) and add its `bin` folder to your Windows `PATH`.

### Step 2: Clone the Repository

```powershell
git clone <your-repo-url> C:\Projects\rea
cd C:\Projects\rea
```

> Note: `reconstructed/` is listed in `.gitignore`, so cloning brings `.agents/` and `docs/` cleanly without prior local build artifacts.

### Step 3: Update `.agents/plugins/rea-mcp/mcp_config.json` for Windows

The committed `mcp_config.json` contains Linux paths (`/home/jitm/.local/...`). Update it for your Windows install locations (use `npx.cmd`, double backslashes `\\`, and `;`-separated `PATH`):

```json
{
  "mcpServers": {
    "rea": {
      "command": "C:\\Program Files\\nodejs\\npx.cmd",
      "args": [
        "-y",
        "rea-agents@latest",
        "mcp"
      ],
      "env": {
        "PATH": "C:\\Program Files\\Eclipse Adoptium\\jdk-25.0.0.36-hotspot\\bin;C:\\Program Files\\nodejs;C:\\Windows\\System32;C:\\Windows",
        "JAVA_HOME": "C:\\Program Files\\Eclipse Adoptium\\jdk-25.0.0.36-hotspot",
        "GHIDRA_INSTALL_DIR": "C:\\Tools\\ghidra_12.2_PUBLIC"
      }
    }
  }
}
```

Adjust the exact `jdk-25...`, `nodejs`, and `ghidra_12.2_PUBLIC` paths to match your PC. You can verify the exact paths in PowerShell:

```powershell
where.exe npx.cmd
where.exe java.exe
Test-Path "C:\Tools\ghidra_12.2_PUBLIC\support\analyzeHeadless.bat"
```

> **Git tip (keep Windows paths local):** If you sync this repo between Linux and Windows, tell git to ignore your machine-local `mcp_config.json` edits:
> ```powershell
> git update-index --skip-worktree .agents/plugins/rea-mcp/mcp_config.json
> ```
> (To undo later: `git update-index --no-skip-worktree .agents/plugins/rea-mcp/mcp_config.json`.)

### Step 4: Fix the `python3` Command for `.agents/hooks.json`

Antigravity runs lifecycle hooks via `cmd /c` on Windows, with working directory `.agents/`. The committed `.agents/hooks.json` invokes:

```json
"command": "python3 scripts/pre_tool_guard.py"
```

On Windows, standard Python installers provide `python.exe` and `py.exe`, while `python3` often triggers the broken Microsoft Store stub. Pick **one** of these two fixes:

- **Fix A (Recommended — zero repo diff):**
  1. Open **Windows Settings -> Apps -> Advanced app settings -> App execution aliases** and turn **OFF** both `python.exe` and `python3.exe` (App Installer).
  2. Create a `python3.cmd` wrapper in a folder already on your `PATH` (for example next to `python.exe`):
     ```cmd
     @echo off
     python %*
     ```
  3. Verify in a new PowerShell window: `python3 --version`.

- **Fix B (Local edit to `.agents/hooks.json`):**
  Change `"python3 scripts/pre_tool_guard.py"` to `"python scripts/pre_tool_guard.py"` (or `"py -3 scripts/pre_tool_guard.py"`) and optionally mark it local with `git update-index --skip-worktree .agents/hooks.json`.

### Step 5: Open in Antigravity and Verify

1. Open `C:\Projects\rea` as your workspace in Antigravity.
2. Open **Additional Options (`...`) > MCP Servers** and confirm **`rea`** (from workspace plugin `rea-mcp`) shows as connected with its tools loaded.
3. Verify the pre-tool guard script works directly from PowerShell:
   ```powershell
   python3 .agents/scripts/pre_tool_guard.py --path "README.md"
   # Expected: exit code 1 -> "Root README.md is human-only; consult docs/plans/active_plan.md"

   python3 .agents/scripts/pre_tool_guard.py --path "docs/plans/active_plan.md"
   # Expected: exit code 0 (allowed)
   ```
4. Verify the `rea` MCP binary can start cleanly outside Antigravity if troubleshooting:
   ```powershell
   npx.cmd -y rea-agents@latest mcp --help
   ```

---

## 4. Option B: Windows + WSL2 Setup (100% Linux Parity)

If you want all Linux skills (`linux-triage`, `linux-gui-audit`, `linux-runtime-probe`) and scripts (`triage_binary.py`, `extract_ui_assets.py`, `visual_diff.py`) to work identically to the Linux workstation:

1. **Install WSL2 (Ubuntu):**
   ```powershell
   wsl --install -d Ubuntu
   ```
2. **Clone inside the Linux filesystem** (faster I/O and proper POSIX permissions — avoid `/mnt/c/`):
   ```bash
   mkdir -p ~/projects && cd ~/projects
   git clone <your-repo-url> rea
   ```
3. **Install Linux RE, GUI, and runtime dependencies inside Ubuntu:**
   ```bash
   sudo apt update
   sudo apt install -y git python3 python3-pil binutils file gdb strace ltrace \
     libglib2.0-bin xvfb x11-utils x11-apps curl unzip
   ```
   - Install **Node.js 22/24** (via nvm or NodeSource), **OpenJDK 21/25**, **Ghidra 12.x**, and optionally **Rust** (`rustup`).
4. **Update `.agents/plugins/rea-mcp/mcp_config.json`** inside WSL to match your WSL paths for `npx`, `JAVA_HOME`, and `GHIDRA_INSTALL_DIR` (using Linux `/` paths and `:` `PATH` separators).
5. **Open the WSL folder in Antigravity.** No changes to `.agents/hooks.json` or any Python scripts are needed.

---

## 5. Workspace Architecture Quick Reference

- **Agents (`.agents/agents/`):**
  - `planner` (`flash`) — Writes RE hypotheses to `docs/plans/spec_scratch.md` and execution plan / address map to `docs/plans/active_plan.md`.
  - `coder` (`flash` routine / `inherit` complex) — Runs `rea` MCP & bounded CLI analysis, writes `docs/re/<target>/` notes, builds modular reconstructions (`<=350` lines/file) and cached differential oracles.
  - `verifier` (`flash`, read-only) — Opt-in spot-checker for static RE (Paths A/B); default parity gate for full reconstructions (Path D).
- **Rules (`.agents/rules/`):**
  - `orchestrator-dispatch.md` — Root routing across Path A (full RE), Path B (single function/protocol), Path C (quick metadata lookup), and Path D (full behavioral + visual reconstruction).
  - `token-management.md` — Shared efficiency contract: Address/Symbol Map caching, raw binary/unbounded dump ban, `rea` MCP query discipline, 3-point subagent returns, and 3-strike rule.
- **Hooks (`.agents/hooks.json`):**
  - `binary-dump-guard` (`scripts/pre_tool_guard.py`) — Blocks raw binary reads, unbounded `strings`/`objdump`/`nm`/`readelf -s/-a`/`gresource extract`, and unmapped root `README.md` reads.
- **Workspace Plugin (`.agents/plugins/rea-mcp/`):**
  - Loads `rea-agents@latest mcp` automatically only inside this workspace.
