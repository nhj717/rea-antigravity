#!/usr/bin/env python3
"""Bounded Linux binary triage emitting a compact <40-line summary (stdlib only)."""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ANCHOR_RE = re.compile(
    r"(https?://|/etc/|/usr/|/var/|/tmp/|/proc/|\.so\b|\.conf\b|\.json\b|"
    r"\.ui\b|\.css\b|gschema|org\.[a-z0-9_.-]+|"
    r"usage:|error|Error:|failed|undefined|invalid|"
    r"password|token|secret|key|socket|connect|listen|--[a-z0-9_-]{2,})",
    re.IGNORECASE,
)

GUI_LIB_PATTERNS: tuple[tuple[str, str], ...] = (
    ("GTK4", "libgtk-4"),
    ("Adwaita", "libadwaita"),
    ("GTK3", "libgtk-3"),
    ("Qt6", "libQt6"),
    ("Qt5", "libQt5"),
    ("SDL", "libSDL"),
    ("Electron", "libelectron"),
)

RE_LOCAL_TOOLS: tuple[str, ...] = (
    "gdb",
    "objdump",
    "readelf",
    "nm",
    "rizin",
    "r2",
    "gresource",
    "xvfb-run",
)


def _run(cmd: list[str], timeout: float = 5.0) -> tuple[int, str]:
    """Run a command safely, returning (returncode, combined_output)."""
    if shutil.which(cmd[0]) is None:
        return 127, f"[missing tool: {cmd[0]}]"
    try:
        proc = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=timeout,
            check=False,
        )
        out = proc.stdout.strip() or proc.stderr.strip()
        return proc.returncode, out
    except subprocess.TimeoutExpired:
        return 124, f"[timeout: {' '.join(cmd)}]"
    except OSError as exc:
        return 1, f"[error: {exc}]"


def _parse_readelf_header(text: str) -> list[str]:
    keep = ("Class:", "Data:", "Type:", "Machine:", "Entry point address:")
    out: list[str] = []
    for line in text.splitlines():
        s = line.strip()
        if any(s.startswith(k) for k in keep):
            out.append(re.sub(r"\s{2,}", " ", s))
    return out[:5]


def _parse_readelf_dynamic(text: str, limit: int | None = 8) -> list[str]:
    libs: list[str] = []
    for line in text.splitlines():
        if "(NEEDED)" in line:
            match = re.search(r"\[([^\]]+)\]", line)
            if match:
                libs.append(match.group(1))
    return libs[:limit] if limit is not None else libs


def _find_matching_schemas(stem: str, app_id: str | None) -> list[str]:
    schema_dir = Path("/usr/share/glib-2.0/schemas")
    if not schema_dir.is_dir():
        return []
    stem_l = stem.lower()
    stem_dot = re.sub(r"[-_]+", ".", stem_l)
    aid_l = app_id.lower() if app_id else ""
    tail_tokens = [t for t in re.split(r"[-_.]+", stem_l) if len(t) >= 5]

    exact: list[str] = []
    loose: list[str] = []
    for p in sorted(schema_dir.glob("*.gschema.xml")):
        nl = p.name.lower()
        if (aid_l and aid_l in nl) or stem_l in nl or stem_dot in nl:
            exact.append(p.name)
        elif any(f".{tok}." in nl for tok in tail_tokens):
            loose.append(p.name)
    return (exact if exact else loose)[:3]


def _detect_gui_line(
    target: Path, all_needed: list[str], ldd_out: str, sec_out: str
) -> str | None:
    haystack = "\n".join(all_needed) + "\n" + ldd_out
    toolkits = [label for label, pat in GUI_LIB_PATTERNS if pat in haystack]
    has_gres_sec = ".gresource" in sec_out
    if not toolkits and not has_gres_sec:
        return None
    if has_gres_sec and not toolkits:
        toolkits.append("GResource")

    gres_count = "n/a"
    app_id: str | None = None
    if shutil.which("gresource") is not None:
        rc_g, g_out = _run(["gresource", "list", str(target)], timeout=4.0)
        if rc_g == 0:
            res_paths = [
                ln.strip() for ln in g_out.splitlines() if ln.strip().startswith("/")
            ]
            gres_count = str(len(res_paths))
            if res_paths:
                try:
                    common = os.path.commonpath([os.path.dirname(p) for p in res_paths])
                    parts = [p for p in common.strip("/").split("/") if p]
                    if len(parts) >= 2:
                        app_id = ".".join(parts[:3] if len(parts) >= 3 else parts)
                except ValueError:
                    pass
        else:
            gres_count = "0"

    schemas = _find_matching_schemas(target.stem, app_id)
    schemas_str = ",".join(schemas) if schemas else "none"
    return f"GUI: {', '.join(toolkits)} | gresource={gres_count} | schemas={schemas_str}"


def _detect_desktop_line() -> str | None:
    if shutil.which("gsettings") is None:
        return None
    vals: dict[str, str] = {}
    for key in ("icon-theme", "gtk-theme", "color-scheme"):
        rc, out = _run(
            ["gsettings", "get", "org.gnome.desktop.interface", key], timeout=3.0
        )
        if rc == 0 and out:
            vals[key] = out.strip().strip("'\"")
    if not vals:
        return None
    return (
        f"Desktop: icon-theme={vals.get('icon-theme', '?')} | "
        f"gtk-theme={vals.get('gtk-theme', '?')} | "
        f"color-scheme={vals.get('color-scheme', '?')}"
    )


def _detect_re_tools_line(file_out: str, sec_out: str) -> str:
    low_file = file_out.lower()
    if "not stripped" in low_file:
        stripped = "no"
    elif "stripped" in low_file:
        stripped = "yes"
    elif sec_out:
        stripped = "no" if ".symtab" in sec_out else "yes"
    else:
        stripped = "unknown"
    avail = [tool for tool in RE_LOCAL_TOOLS if shutil.which(tool) is not None]
    local_str = ",".join(avail) if avail else "none"
    return f"RE Tools: stripped={stripped} | local={local_str}"


def _parse_ldd(text: str, limit: int = 8) -> list[str]:
    libs: list[str] = []
    for line in text.splitlines():
        s = line.strip()
        if not s:
            continue
        if "not a dynamic executable" in s or "statically linked" in s:
            return [s]
        libs.append(s)
        if len(libs) >= limit:
            break
    return libs


def _extract_anchor_strings(target: Path, limit: int) -> list[str]:
    if limit <= 0:
        return []
    rc, out = _run(["strings", "-n", "6", str(target)], timeout=8.0)
    if rc == 127 or rc == 124:
        return [out]
    seen: set[str] = set()
    anchors: list[str] = []
    fallback: list[str] = []
    for raw in out.splitlines():
        s = raw.strip()
        if len(s) < 6 or len(s) > 120 or s in seen:
            continue
        seen.add(s)
        if ANCHOR_RE.search(s):
            anchors.append(s)
            if len(anchors) >= limit:
                break
        elif len(fallback) < limit:
            fallback.append(s)
    result = anchors if anchors else fallback
    return result[:limit]


def triage(target: Path, strings_limit: int) -> list[str]:
    """Return a compact (<40 lines) triage summary for target."""
    size = target.stat().st_size
    lines: list[str] = [f"Target: {target} ({size} bytes)"]

    _, file_out = _run(["file", "-b", str(target)])
    lines.append(f"File: {file_out.splitlines()[0][:140] if file_out else 'unknown'}")

    rc_h, elf_h = _run(["readelf", "-h", str(target)])
    if rc_h == 0:
        hdr = _parse_readelf_header(elf_h)
        if hdr:
            lines.append("ELF: " + " | ".join(hdr))
    elif rc_h == 127:
        lines.append(f"ELF: {elf_h}")

    all_needed: list[str] = []
    rc_d, elf_d = _run(["readelf", "-d", str(target)])
    if rc_d == 0:
        all_needed = _parse_readelf_dynamic(elf_d, limit=None)
        if all_needed:
            lines.append("NEEDED: " + ", ".join(all_needed[:8]))
    elif rc_d == 127:
        lines.append(f"NEEDED: {elf_d}")

    rc_l, ldd_out = _run(["ldd", str(target)])
    if rc_l == 0 or "statically linked" in ldd_out or "not a dynamic" in ldd_out:
        ldd_libs = _parse_ldd(ldd_out, limit=6)
        if ldd_libs:
            lines.append("ldd: " + " ; ".join(ldd_libs[:4]))
    elif rc_l == 127:
        lines.append(f"ldd: {ldd_out}")

    rc_s, sec_out = _run(["readelf", "-S", "-W", str(target)])
    sec_text = sec_out if rc_s == 0 else ""

    gui_line = _detect_gui_line(target, all_needed, ldd_out if rc_l == 0 else "", sec_text)
    if gui_line:
        lines.append(gui_line)
        desktop_line = _detect_desktop_line()
        if desktop_line:
            lines.append(desktop_line)

    lines.append(_detect_re_tools_line(file_out, sec_text))

    budget = max(0, min(strings_limit, 38 - len(lines) - 1))
    anchors = _extract_anchor_strings(target, budget)
    lines.append(f"Strings (filtered, up to {budget}):")
    if anchors:
        for item in anchors:
            lines.append(f"  - {item}")
    else:
        lines.append("  - (none)")

    return lines[:39]


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Bounded Linux binary triage (<40-line summary using file, readelf, ldd, strings)."
    )
    parser.add_argument("target", help="Path to target binary or shared object")
    parser.add_argument(
        "--strings-limit",
        type=int,
        default=15,
        help="Maximum filtered anchor strings to display (default: 15)",
    )
    args = parser.parse_args()

    target = Path(args.target)
    if not target.is_file():
        sys.stderr.write(f"Error: target file not found: {target}\n")
        return 1

    for line in triage(target, max(0, args.strings_limit)):
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
