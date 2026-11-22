#!/usr/bin/env python3
"""Pre-tool guard blocking raw binary reads, unbounded dumps, and unmapped root README.md."""

from __future__ import annotations

import json
import os
import re
import shlex
import sys
from pathlib import Path

BANNED_EXTENSIONS = (
    ".elf",
    ".so",
    ".o",
    ".a",
    ".bin",
    ".appimage",
    ".deb",
    ".rpm",
    ".core",
)

RAW_BINARY_UTILS = frozenset({"cat", "head", "tail", "less", "more", "xxd", "hexdump"})
TEXT_READ_UTILS = frozenset({"cat", "head", "tail", "grep", "less", "more", "awk", "sed"})
UNBOUNDED_DUMP_UTILS = frozenset({"strings", "objdump", "hexdump", "xxd", "nm"})

RAW_BINARY_MSG = (
    "Raw binary read blocked; use linux-triage skill (triage_binary.py) or rea MCP"
)
UNBOUNDED_DUMP_MSG = (
    "Unbounded dump blocked; pipe to | head -n <N>, tail -n <N>, grep -m <N>, "
    "wc, sed -n, or redirect gresource extract > <file>"
)
ROOT_README_MSG = "Root README.md is human-only; consult docs/plans/active_plan.md"

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
DEFAULT_PLAN_PATH = REPO_ROOT / "docs" / "plans" / "active_plan.md"


def _resolve_plan_path() -> Path:
    env_val = os.environ.get("ACTIVE_PLAN_PATH", "").strip()
    return Path(env_val) if env_val else DEFAULT_PLAN_PATH


def is_banned(path: str) -> bool:
    """Return True if path violates the raw binary ban."""
    if not path or path.startswith("-"):
        return False
    norm = path.replace("\\", "/")
    if re.search(r"(^|/)(targets|dumps)(/|$)", norm):
        return True
    lower_norm = norm.lower()
    if re.search(r"\.so(\.\d+)+$", lower_norm):
        return True
    return any(lower_norm.endswith(ext) for ext in BANNED_EXTENSIONS)


def is_root_readme(path: str) -> bool:
    """Return True if path resolves to the repository root README.md."""
    cleaned = path.strip()
    if not cleaned or cleaned.startswith("-") or "://" in cleaned:
        return False
    norm = cleaned.replace("\\", "/")
    try:
        raw_p = Path(norm)
        candidate = (
            raw_p.resolve()
            if raw_p.is_absolute()
            else (REPO_ROOT / raw_p).resolve()
        )
    except OSError:
        return False
    return candidate.parent == REPO_ROOT and candidate.name.lower() == "readme.md"


def is_readme_mapped(plan_file: Path) -> bool:
    """Return True if root README.md is listed in ## Ground-Truth File/Address Map."""
    if not plan_file.is_file():
        return False
    try:
        lines = plan_file.read_text(encoding="utf-8").splitlines()
    except OSError:
        return False

    in_map = False
    for raw_line in lines:
        stripped = raw_line.strip()
        if stripped.startswith("## "):
            in_map = stripped in (
                "## Ground-Truth File Map",
                "## Ground-Truth Address/Symbol Map",
            )
            continue
        if not in_map or not stripped:
            continue
        candidates = re.findall(r"`([^`]+)`", stripped)
        if not candidates:
            bullet = re.sub(r"^[-*+]\s+", "", stripped)
            candidates = [bullet.split()[0]] if bullet else []
        for item in candidates:
            file_part = re.sub(r"(::.*|:\d.*)$", "", item).strip()
            if is_root_readme(file_part):
                return True
    return False


def check_path_violation(path: str, plan_file: Path) -> str | None:
    """Return denial message if reading path violates guard policies."""
    if is_banned(path):
        return RAW_BINARY_MSG
    if is_root_readme(path) and not is_readme_mapped(plan_file):
        return ROOT_README_MSG
    return None


def _tokenize_segment(segment: str) -> list[str]:
    try:
        return shlex.split(segment)
    except ValueError:
        return [tok for tok in re.split(r"[\s\"']+", segment) if tok]


def _extract_cmd_and_args(tokens: list[str]) -> tuple[str, list[str]]:
    """Strip leading env assignments and timeout wrapper to find actual command."""
    idx = 0
    while idx < len(tokens) and re.match(r"^[A-Za-z_][A-Za-z0-9_]*=", tokens[idx]):
        idx += 1
    if idx < len(tokens) and Path(tokens[idx]).name == "timeout":
        idx += 1
        while idx < len(tokens) and tokens[idx].startswith("-"):
            idx += 1
        if idx < len(tokens):
            idx += 1  # duration argument
    if idx >= len(tokens):
        return "", []
    cmd_name = Path(tokens[idx]).name
    return cmd_name, tokens[idx + 1 :]


def _is_readelf_unbounded(cmd_name: str, args: list[str]) -> bool:
    if cmd_name != "readelf":
        return False
    for arg in args:
        if arg in ("--all", "--syms", "--symbols", "--dyn-syms"):
            return True
        if arg.startswith("-") and not arg.startswith("--"):
            flags = arg[1:]
            if "a" in flags or "s" in flags:
                return True
    return False


def _is_gresource_extract(cmd_name: str, args: list[str]) -> bool:
    if cmd_name != "gresource":
        return False
    for arg in args:
        if arg.startswith("-"):
            continue
        return arg == "extract"
    return False


def _has_stdout_file_redirect(stage: str) -> bool:
    """Return True if shell stage redirects stdout to a file (excluding 2>&1, 1>&2, 2>file)."""
    quote: str | None = None
    i = 0
    n = len(stage)
    while i < n:
        ch = stage[i]
        if quote is not None:
            if quote == '"' and ch == "\\" and i + 1 < n:
                i += 2
                continue
            if ch == quote:
                quote = None
            i += 1
            continue
        if ch == "\\" and i + 1 < n:
            i += 2
            continue
        if ch in ("'", '"'):
            quote = ch
            i += 1
            continue
        if ch != ">":
            i += 1
            continue

        j = i - 1
        while j >= 0 and stage[j].isdigit():
            j -= 1
        fd_digits = stage[j + 1 : i]
        is_fd_prefix = bool(fd_digits) and (j < 0 or stage[j].isspace())
        if is_fd_prefix and fd_digits != "1":
            i += 1
            while i < n and stage[i] == ">":
                i += 1
            continue

        k = i + 1
        if k < n and stage[k] in (">", "|"):
            k += 1

        if k < n and stage[k] == "&":
            m = k + 1
            if m < n and (stage[m].isdigit() or stage[m] == "-"):
                i = m + 1
                continue
            k = m

        while k < n and stage[k].isspace():
            k += 1
        if k < n:
            return True
        i = k
    return False


def _is_agent_script_invocation(cmd_name: str, args: list[str]) -> bool:
    if not re.fullmatch(r"python3?(?:\.\d+)*", cmd_name):
        return False
    scripts_dir = (REPO_ROOT / ".agents" / "scripts").resolve()
    i = 0
    while i < len(args):
        arg = args[i]
        if arg in ("-c", "-m"):
            return False
        if arg in ("-W", "-X"):
            i += 2
            continue
        if arg.startswith("-"):
            i += 1
            continue
        norm = arg.replace("\\", "/")
        if (
            norm.startswith(".agents/scripts/")
            or norm.startswith("./.agents/scripts/")
            or "/.agents/scripts/" in norm
        ):
            return True
        try:
            p = Path(norm)
            resolved = p.resolve() if p.is_absolute() else (REPO_ROOT / p).resolve()
            if scripts_dir in resolved.parents:
                return True
        except OSError:
            pass
        return False
    return False


def _segment_bounds_output(cmd_name: str, args: list[str]) -> bool:
    if cmd_name in ("head", "wc"):
        return True
    if cmd_name == "tail":
        for idx, arg in enumerate(args):
            if re.fullmatch(r"-\d+", arg):
                return True
            if arg == "-n":
                if idx + 1 < len(args) and not args[idx + 1].startswith("+"):
                    return True
            elif arg.startswith("-n") and len(arg) > 2 and not arg[2:].startswith("+"):
                return True
            elif arg == "--lines":
                if idx + 1 < len(args) and not args[idx + 1].startswith("+"):
                    return True
            elif arg.startswith("--lines=") and not arg[8:].startswith("+"):
                return True
        return False
    if cmd_name == "sed":
        for arg in args:
            if arg in ("--quiet", "--silent"):
                return True
            if arg.startswith("-") and not arg.startswith("--") and "n" in arg[1:]:
                return True
        return False
    if cmd_name in ("grep", "egrep", "fgrep", "rg"):
        for arg in args:
            if arg.startswith("--max-count"):
                return True
            if arg.startswith("-") and not arg.startswith("--") and "m" in arg[1:]:
                return True
    if _is_agent_script_invocation(cmd_name, args):
        return True
    return False


def _split_unquoted(text: str, operators: tuple[str, ...]) -> list[str]:
    """Split shell text on unquoted operators while respecting quotes and escapes."""
    parts: list[str] = []
    buf: list[str] = []
    quote: str | None = None
    i = 0
    n = len(text)
    ops_sorted = sorted(operators, key=len, reverse=True)
    while i < n:
        ch = text[i]
        if quote is None:
            if ch == "\\" and i + 1 < n:
                buf.append(text[i : i + 2])
                i += 2
                continue
            if ch in ("'", '"'):
                quote = ch
                buf.append(ch)
                i += 1
                continue
            matched = next((op for op in ops_sorted if text.startswith(op, i)), None)
            if matched is not None:
                parts.append("".join(buf))
                buf = []
                i += len(matched)
                continue
            buf.append(ch)
            i += 1
        else:
            if quote == '"' and ch == "\\" and i + 1 < n:
                buf.append(text[i : i + 2])
                i += 2
                continue
            if ch == quote:
                quote = None
            buf.append(ch)
            i += 1
    parts.append("".join(buf))
    return parts


def check_command_violation(cmd: str, plan_file: Path) -> str | None:
    """Return denial message if shell command raw-reads binaries or runs unbounded dumps."""
    if not cmd:
        return None
    stripped = cmd.strip()

    # Split into sequential command lists (; && ||) while preserving pipelines (|)
    pipelines = _split_unquoted(stripped, ("&&", "||", ";"))
    for pipeline in pipelines:
        if not pipeline.strip():
            continue
        stages = [s.strip() for s in _split_unquoted(pipeline, ("|",)) if s.strip()]
        parsed = [_extract_cmd_and_args(_tokenize_segment(s)) for s in stages]

        for i, (cmd_name, args) in enumerate(parsed):
            if not cmd_name:
                continue

            if cmd_name in RAW_BINARY_UTILS:
                for tok in args:
                    if is_banned(tok):
                        return RAW_BINARY_MSG

            if cmd_name in TEXT_READ_UTILS:
                for tok in args:
                    if is_root_readme(tok) and not is_readme_mapped(plan_file):
                        return ROOT_README_MSG

            is_unbounded = cmd_name in UNBOUNDED_DUMP_UTILS or _is_readelf_unbounded(
                cmd_name, args
            )
            is_gres_extract = _is_gresource_extract(cmd_name, args)
            if is_unbounded or is_gres_extract:
                downstream = parsed[i + 1 :]
                is_bounded = any(
                    _segment_bounds_output(d_cmd, d_args)
                    for d_cmd, d_args in downstream
                )
                if is_gres_extract and _has_stdout_file_redirect(stages[i]):
                    is_bounded = True
                if not is_bounded:
                    return UNBOUNDED_DUMP_MSG

    return None


def is_banned_command(cmd: str) -> bool:
    """Return True if shell command violates binary, dump, or root-README guard."""
    return check_command_violation(cmd, _resolve_plan_path()) is not None


def main() -> None:
    argv = sys.argv[1:]
    plan_override: Path | None = None
    if len(argv) >= 2 and argv[0] == "--plan-file":
        plan_override = Path(argv[1])
        argv = argv[2:]
    plan_file = plan_override if plan_override is not None else _resolve_plan_path()

    if argv:
        if argv[0] == "--cmd":
            target_cmd = argv[1] if len(argv) > 1 else ""
            cmd_reason = check_command_violation(target_cmd, plan_file)
            if cmd_reason is not None:
                sys.stderr.write(f"{cmd_reason}\n")
                sys.exit(1)
            sys.exit(0)

        if argv[0] == "--path":
            target_path = argv[1] if len(argv) > 1 else ""
            path_reason = check_path_violation(target_path, plan_file)
            if path_reason is not None:
                sys.stderr.write(f"{path_reason}\n")
                sys.exit(1)
            sys.exit(0)

        target_path = argv[0]
        path_reason = check_path_violation(target_path, plan_file)
        if path_reason is not None:
            sys.stderr.write(f"{path_reason}\n")
            sys.exit(1)
        sys.exit(0)

    raw_input = sys.stdin.read().strip()
    if not raw_input:
        sys.exit(0)

    try:
        payload = json.loads(raw_input)
    except json.JSONDecodeError:
        sys.exit(0)

    tool_call = payload.get("toolCall", {})
    tool_name = (
        tool_call.get("name")
        or payload.get("tool_name")
        or payload.get("toolName")
        or ""
    )

    args = tool_call.get("args", {})
    if not args and "args" in payload:
        args = payload["args"]

    if tool_name == "run_command":
        target_cmd = (
            args.get("CommandLine")
            or args.get("command")
            or payload.get("CommandLine")
            or payload.get("command")
            or ""
        )
        cmd_reason = check_command_violation(str(target_cmd), plan_file)
        if cmd_reason is not None:
            denial = json.dumps({"decision": "deny", "reason": cmd_reason})
            sys.stdout.write(f"{denial}\n")
            sys.exit(0)
        sys.stdout.write(json.dumps({"decision": "allow"}) + "\n")
        sys.exit(0)

    if tool_name and tool_name != "read_file":
        sys.stdout.write(json.dumps({"decision": "allow"}) + "\n")
        sys.exit(0)

    target_path = (
        args.get("Path")
        or args.get("path")
        or payload.get("Path")
        or payload.get("path")
        or ""
    )

    path_reason = check_path_violation(str(target_path), plan_file)
    if path_reason is not None:
        denial = json.dumps({"decision": "deny", "reason": path_reason})
        sys.stdout.write(f"{denial}\n")
        sys.exit(0)

    sys.stdout.write(json.dumps({"decision": "allow"}) + "\n")
    sys.exit(0)


if __name__ == "__main__":
    main()
