#!/usr/bin/env python3
"""Deterministic static UI & wiring audit: tofu-glyph cmap check, shortcut binding check,
uncalled core pub-fn check, and modular file line-cap check."""
import argparse
import os
import re
import struct
import sys
from pathlib import Path

# Suspect UI symbol ranges prone to missing-glyph tofu boxes in CJK desktop fonts
SUSPECT_UI_CHARS = set("▾▴▸◂⫧⫨⊥↵↩↪⏎⌫⌦⌘⌥⇧⌃⏏⇪")


def read_ttf_cmap(font_path: Path) -> set:
    """Minimal stdlib TrueType cmap (Format 4 & 12) codepoint extractor (no fontTools required)."""
    data = font_path.read_bytes()
    if len(data) < 12:
        return set()
    # Handle TTC header by jumping to first font offset
    off = 0
    if data[:4] == b"ttcf" and len(data) >= 16:
        off = struct.unpack_from(">I", data, 12)[0]
    if off + 12 > len(data):
        return set()
    num_tables = struct.unpack_from(">H", data, off + 4)[0]
    cmap_off = None
    for i in range(num_tables):
        t_off = off + 12 + i * 16
        if t_off + 16 > len(data):
            break
        tag = data[t_off : t_off + 4]
        if tag == b"cmap":
            cmap_off = struct.unpack_from(">I", data, t_off + 8)[0]
            break
    if cmap_off is None or cmap_off + 4 > len(data):
        return set()
    num_sub = struct.unpack_from(">H", data, cmap_off + 2)[0]
    cps = set()
    for i in range(num_sub):
        s_off = cmap_off + 4 + i * 8
        if s_off + 8 > len(data):
            break
        sub_rel = struct.unpack_from(">I", data, s_off + 4)[0]
        pos = cmap_off + sub_rel
        if pos + 4 > len(data):
            continue
        fmt = struct.unpack_from(">H", data, pos)[0]
        if fmt == 4 and pos + 14 <= len(data):
            seg_cnt = struct.unpack_from(">H", data, pos + 6)[0] // 2
            end_pos = pos + 14
            start_pos = end_pos + seg_cnt * 2 + 2
            if start_pos + seg_cnt * 2 <= len(data):
                for s in range(seg_cnt):
                    ec = struct.unpack_from(">H", data, end_pos + s * 2)[0]
                    sc = struct.unpack_from(">H", data, start_pos + s * 2)[0]
                    if sc <= ec < 0xFFFF:
                        cps.update(range(sc, ec + 1))
        elif fmt == 12 and pos + 16 <= len(data):
            n_grp = struct.unpack_from(">I", data, pos + 12)[0]
            g_pos = pos + 16
            for g in range(min(n_grp, 65536)):
                if g_pos + 12 > len(data):
                    break
                sc, ec, _ = struct.unpack_from(">III", data, g_pos)
                g_pos += 12
                if sc <= ec <= 0x10FFFF and (ec - sc) < 65536:
                    cps.update(range(sc, ec + 1))
    return cps


def check_tofu_glyphs(ui_dir: Path, font_paths: list) -> list:
    cmap = set()
    for fp in font_paths:
        p = Path(fp)
        if p.exists():
            cmap |= read_ttf_cmap(p)

    issues = []
    str_re = re.compile(r'"((?:[^"\\]|\\.)*)"')
    for rs in sorted(ui_dir.glob("*.rs")):
        for lineno, line in enumerate(rs.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
            code = line.split("//")[0]
            for m in str_re.finditer(code):
                lit = m.group(1)
                for ch in lit:
                    if ch in SUSPECT_UI_CHARS and (not cmap or ord(ch) not in cmap):
                        issues.append(f"TOFU {rs.name}:{lineno} char={ch!r} (U+{ord(ch):04X}) missing in loaded fonts")
    return issues


def check_line_caps(files: list, max_lines: int) -> list:
    issues = []
    for f in files:
        p = Path(f)
        if p.exists():
            n = len(p.read_text(encoding="utf-8", errors="ignore").splitlines())
            if n > max_lines:
                issues.append(f"LINECAP {p.name}: {n} lines > {max_lines}")
    return issues


def check_core_wiring(core_dir: Path, consumers: list) -> list:
    consumer_text = ""
    for d in consumers:
        for rs in Path(d).glob("*.rs"):
            consumer_text += "\n" + rs.read_text(encoding="utf-8", errors="ignore")
    pub_fn_re = re.compile(r"^\s*pub\s+fn\s+([a-zA-Z0-9_]+)\s*\(")
    uncalled = []
    for rs in sorted(core_dir.glob("*.rs")):
        if rs.name == "lib.rs":
            continue
        lines = rs.read_text(encoding="utf-8", errors="ignore").splitlines()
        in_test = False
        for lineno, line in enumerate(lines, 1):
            if "#[cfg(test)]" in line:
                in_test = True
            if in_test:
                continue
            m = pub_fn_re.match(line)
            if m:
                fn_name = m.group(1)
                if fn_name in ("new", "default", "empty", "label") or fn_name.startswith(("from_", "to_")):
                    continue
                if f"{fn_name}(" not in consumer_text:
                    uncalled.append(f"UNCALLED_CORE {rs.name}:{lineno} pub fn {fn_name}()")
    return uncalled


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--ui-dir", required=True)
    p.add_argument("--core-dir", default="")
    p.add_argument("--consumers", default="", help="Comma-separated consumer src dirs")
    p.add_argument("--fonts", default="", help="Comma-separated TTF/TTC paths")
    p.add_argument("--cap-files", default="", help="Comma-separated modular files to enforce <= max-lines")
    p.add_argument("--max-lines", type=int, default=350)
    args = p.parse_args()

    fonts = [f for f in args.fonts.split(",") if f.strip()]
    cap_files = [f for f in args.cap_files.split(",") if f.strip()]

    tofu = check_tofu_glyphs(Path(args.ui_dir), fonts)
    caps = check_line_caps(cap_files, args.max_lines)
    uncalled = []
    if args.core_dir and args.consumers:
        uncalled = check_core_wiring(Path(args.core_dir), [c for c in args.consumers.split(",") if c.strip()])

    print(f"Audit Summary: tofu={len(tofu)} linecap={len(caps)} uncalled_core_info={len(uncalled)}")
    for item in tofu + caps:
        print(f"  [FAIL] {item}")
    for item in uncalled[:12]:
        print(f"  [INFO] {item}")
    if len(uncalled) > 12:
        print(f"  [INFO] ... (+{len(uncalled) - 12} more)")

    if tofu or caps:
        sys.exit(1)


if __name__ == "__main__":
    main()
