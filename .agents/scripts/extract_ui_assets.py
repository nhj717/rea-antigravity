#!/usr/bin/env python3
"""Extract and summarize embedded UI assets, GSettings schemas, .desktop, and icons (stdlib only)."""

from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET

UI_EXTS = {".ui"}
CSS_EXTS = {".css"}
ICON_EXTS = {".svg", ".png", ".jpg", ".jpeg", ".webp", ".ico", ".xpm"}
EXTRACT_EXTS = {".ui", ".css", ".svg"}

KEY_CSS_PROPS = frozenset(
    {
        "min-width",
        "min-height",
        "margin",
        "margin-top",
        "margin-bottom",
        "margin-left",
        "margin-right",
        "padding",
        "padding-top",
        "padding-bottom",
        "padding-left",
        "padding-right",
        "border-spacing",
        "font-size",
        "border-radius",
        "background-color",
    }
)

SIZE_PROPS = frozenset(
    {"default-width", "default-height", "width-request", "height-request"}
)

FALLBACK_UI_RE = re.compile(
    r"(?::/[A-Za-z0-9_./-]{2,}|[A-Za-z0-9_./-]+\.(?:ui|qml|qss|css)\b)"
)
APP_ID_RE = re.compile(
    r"\b(?:org|com|io|net|dev|app)\.[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)+\b"
)


def _run_text(cmd: list[str], timeout: float = 5.0) -> tuple[int, str]:
    if shutil.which(cmd[0]) is None:
        return 127, ""
    try:
        proc = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            errors="replace",
            timeout=timeout,
            check=False,
        )
        return proc.returncode, proc.stdout
    except (subprocess.TimeoutExpired, OSError):
        return 1, ""


def _run_bytes(cmd: list[str], timeout: float = 5.0) -> tuple[int, bytes]:
    if shutil.which(cmd[0]) is None:
        return 127, b""
    try:
        proc = subprocess.run(
            cmd,
            capture_output=True,
            timeout=timeout,
            check=False,
        )
        return proc.returncode, proc.stdout
    except (subprocess.TimeoutExpired, OSError):
        return 1, b""


def _list_gresources(target: Path) -> list[str]:
    rc, out = _run_text(["gresource", "list", str(target)], timeout=5.0)
    if rc != 0:
        return []
    return [line.strip() for line in out.splitlines() if line.strip().startswith("/")]


def _extract_gresource(target: Path, res_path: str) -> bytes | None:
    rc, data = _run_bytes(["gresource", "extract", str(target), res_path], timeout=5.0)
    return data if rc == 0 else None


def _derive_gresource_app_ids(paths: list[str]) -> list[str]:
    if not paths:
        return []
    dirs = [os.path.dirname(p) for p in paths]
    try:
        common = os.path.commonpath(dirs)
    except ValueError:
        return []
    parts = [p for p in common.strip("/").split("/") if p]
    if len(parts) >= 2:
        return [".".join(parts[:3]) if len(parts) >= 3 else ".".join(parts)]
    return []


def _summarize_ui_xml(res_path: str, raw: bytes) -> str:
    name = os.path.basename(res_path)
    try:
        root = ET.fromstring(raw)
    except ET.ParseError as exc:
        return f"- `{name}`: [XML parse error: {exc}]"

    root_desc = "interface"
    tmpl = root.find("template")
    if tmpl is not None:
        cls = tmpl.attrib.get("class", "?")
        parent = tmpl.attrib.get("parent", "")
        root_desc = f"{cls}({parent})" if parent else cls
    else:
        top_obj = root.find("object")
        if top_obj is not None:
            cls = top_obj.attrib.get("class", "?")
            oid = top_obj.attrib.get("id", "")
            root_desc = f"{cls}#{oid}" if oid else cls
        else:
            top_menu = root.find("menu")
            if top_menu is not None:
                mid = top_menu.attrib.get("id", "")
                root_desc = f"menu#{mid}" if mid else "menu"

    grids = 0
    boxes = 0
    buttons = 0
    css_classes: list[str] = []
    seen_css: set[str] = set()
    sizes: list[str] = []
    seen_sizes: set[str] = set()
    labels: list[str] = []
    seen_labels: set[str] = set()

    def _add_label(val: str) -> None:
        cleaned = " ".join(val.split())
        if cleaned and cleaned not in seen_labels and len(labels) < 10:
            seen_labels.add(cleaned)
            labels.append(cleaned[:24])

    for elem in root.iter():
        tag = elem.tag
        if tag == "object":
            cls = elem.attrib.get("class", "")
            if cls == "GtkGrid":
                grids += 1
            elif cls in ("GtkBox", "GtkCenterBox", "GtkFlowBox", "GtkListBox"):
                boxes += 1
            elif "Button" in cls:
                buttons += 1

            if "Button" in cls or cls.endswith("Row"):
                btn_label = ""
                btn_action = ""
                for child in elem:
                    if child.tag != "property":
                        continue
                    pname = child.attrib.get("name", "")
                    ptext = (child.text or "").strip()
                    if pname in ("label", "title") and ptext:
                        btn_label = ptext
                    elif pname == "action-name" and ptext:
                        btn_action = ptext
                if btn_label:
                    _add_label(btn_label)
                elif btn_action:
                    _add_label(btn_action)

        elif tag == "style":
            for child in elem:
                if child.tag == "class":
                    cname = child.attrib.get("name", "").strip()
                    if cname and cname not in seen_css:
                        seen_css.add(cname)
                        css_classes.append(cname)

        elif tag == "property":
            pname = elem.attrib.get("name", "")
            if pname in SIZE_PROPS:
                pval = (elem.text or "").strip()
                entry = f"{pname}={pval}"
                if pval and entry not in seen_sizes:
                    seen_sizes.add(entry)
                    sizes.append(entry)

        elif tag == "item":
            lbl = ""
            act = ""
            for child in elem:
                if child.tag != "attribute":
                    continue
                aname = child.attrib.get("name", "")
                atext = (child.text or "").strip()
                if aname == "label" and atext:
                    lbl = atext
                elif aname == "action" and atext:
                    act = atext
            if lbl:
                _add_label(lbl)
            elif act:
                _add_label(act)

    parts = [f"`{name}`", f"`{root_desc}`"]
    counts = []
    if grids:
        counts.append(f"grid={grids}")
    if boxes:
        counts.append(f"box={boxes}")
    if buttons:
        counts.append(f"btn={buttons}")
    if counts:
        parts.append(" ".join(counts))
    if sizes:
        parts.append("size=" + ",".join(sizes[:4]))
    if css_classes:
        shown_css = css_classes[:8]
        extra = f"+{len(css_classes) - 8}" if len(css_classes) > 8 else ""
        parts.append(f"css=[{', '.join(shown_css)}{extra}]")
    if labels:
        parts.append(f"labels=[{', '.join(labels)}]")
    return "- " + " | ".join(parts)


def _summarize_css(res_path: str, raw: bytes) -> list[str]:
    name = os.path.basename(res_path)
    text = raw.decode("utf-8", errors="replace")
    no_comments = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)

    colors: list[str] = []
    for m in re.finditer(r"@define-color\s+([^\s;]+)\s+([^;]+);", no_comments):
        colors.append(f"{m.group(1)}={m.group(2).strip()}")

    cleaned = re.sub(r"@define-color\s+[^;]+;", "", no_comments)
    cleaned = re.sub(r"@import\s+[^;]+;", "", cleaned)

    rules: list[tuple[str, list[str]]] = []
    i = 0
    n = len(cleaned)
    while i < n:
        brace = cleaned.find("{", i)
        if brace == -1:
            break
        selector = " ".join(cleaned[i:brace].split())
        depth = 1
        j = brace + 1
        while j < n and depth > 0:
            if cleaned[j] == "{":
                depth += 1
            elif cleaned[j] == "}":
                depth -= 1
            j += 1
        body = cleaned[brace + 1 : j - 1]
        i = j

        if not selector or selector.startswith("@"):
            continue
        decls: list[str] = []
        for stmt in body.split(";"):
            if ":" not in stmt:
                continue
            prop, val = stmt.split(":", 1)
            prop = prop.strip().lower()
            val = " ".join(val.split())
            if prop in KEY_CSS_PROPS and val:
                decls.append(f"{prop}:{val}")
        if decls:
            rules.append((selector, decls))

    out: list[str] = []
    hdr = f"- `{name}` ({len(rules)} keyed rules"
    if colors:
        hdr += f", {len(colors)} @define-color"
    hdr += ")"
    out.append(hdr)
    if colors:
        out.append("  - colors: " + "; ".join(colors[:12]))

    # Pack compact rule summaries (2 per line if short) to stay concise
    max_rules = 40
    items = [f"`{sel}` {{{', '.join(decls[:5])}}}" for sel, decls in rules[:max_rules]]
    if len(rules) > max_rules:
        items.append(f"... (+{len(rules) - max_rules} more rules)")
    idx = 0
    while idx < len(items):
        cur = items[idx]
        if idx + 1 < len(items) and len(cur) + len(items[idx + 1]) < 135:
            out.append(f"  - {cur} | {items[idx + 1]}")
            idx += 2
        else:
            out.append(f"  - {cur}")
            idx += 1
    return out


def _fallback_strings_scan(target: Path, stem: str) -> tuple[list[str], list[str]]:
    rc, out = _run_text(["strings", "-n", "5", str(target)], timeout=6.0)
    if rc != 0:
        return [], []
    ui_hits: list[str] = []
    seen_ui: set[str] = set()
    app_ids: list[str] = []
    seen_ids: set[str] = set()
    stem_tokens = [t for t in re.split(r"[-_.]", stem.lower()) if len(t) >= 4]
    for raw in out.splitlines():
        s = raw.strip()
        if len(s) > 160:
            continue
        if len(ui_hits) < 25:
            for m in FALLBACK_UI_RE.findall(s):
                if m not in seen_ui:
                    seen_ui.add(m)
                    ui_hits.append(m)
                    if len(ui_hits) >= 25:
                        break
        if len(app_ids) < 6:
            for m in APP_ID_RE.findall(s):
                ml = m.lower()
                if ml not in seen_ids and any(tok in ml for tok in stem_tokens):
                    seen_ids.add(ml)
                    app_ids.append(m)
    return ui_hits, app_ids


def _find_gsettings_schemas(stem: str, app_ids: list[str]) -> list[Path]:
    schema_dir = Path("/usr/share/glib-2.0/schemas")
    if not schema_dir.is_dir():
        return []
    stem_l = stem.lower()
    stem_dot = re.sub(r"[-_]+", ".", stem_l)
    app_ids_l = [a.lower() for a in app_ids]
    tail_tokens = [t for t in re.split(r"[-_.]+", stem_l) if len(t) >= 5]

    exact: list[Path] = []
    loose: list[Path] = []
    for p in sorted(schema_dir.glob("*.gschema.xml")):
        nl = p.name.lower()
        if any(aid in nl for aid in app_ids_l) or stem_l in nl or stem_dot in nl:
            exact.append(p)
        elif any(f".{tok}." in nl for tok in tail_tokens):
            loose.append(p)
    return (exact if exact else loose)[:3]


def _summarize_gschema(schema_path: Path) -> list[str]:
    lines: list[str] = []
    try:
        root = ET.parse(schema_path).getroot()
    except (ET.ParseError, OSError) as exc:
        return [f"- `{schema_path.name}`: [parse error: {exc}]"]

    for schema in root.findall("schema"):
        sid = schema.attrib.get("id", schema_path.stem)
        keys: list[str] = []
        for key in schema.findall("key"):
            kname = key.attrib.get("name", "?")
            ktype = key.attrib.get("type") or (
                "enum:" + key.attrib["enum"].rsplit(".", 1)[-1]
                if "enum" in key.attrib
                else "?"
            )
            def_el = key.find("default")
            kdef = " ".join((def_el.text or "").split()) if def_el is not None else ""
            keys.append(f"`{kname}` ({ktype})={kdef}")
        lines.append(f"- `{schema_path.name}` (`{sid}`, {len(keys)} keys):")
        # Pack 3 keys per line for compact high-signal output
        for idx in range(0, len(keys), 3):
            lines.append("  - " + " | ".join(keys[idx : idx + 3]))
    return lines


def _parse_desktop_entry(path: Path) -> dict[str, str]:
    fields: dict[str, str] = {}
    in_entry = False
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return fields
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("["):
            in_entry = line == "[Desktop Entry]"
            continue
        if in_entry and "=" in line:
            k, v = line.split("=", 1)
            if k in ("Name", "Icon", "Exec", "StartupWMClass") and k not in fields:
                fields[k] = v.strip()
    return fields


def _find_desktop_files(
    target: Path, stem: str, app_ids: list[str]
) -> list[tuple[Path, dict[str, str]]]:
    dirs = [
        Path("/usr/share/applications"),
        Path.home() / ".local" / "share" / "applications",
    ]
    stem_l = stem.lower()
    stem_dot = re.sub(r"[-_]+", ".", stem_l)
    app_ids_l = [a.lower() for a in app_ids]
    bin_name_l = target.name.lower()

    matched: list[tuple[Path, dict[str, str]]] = []
    seen: set[Path] = set()
    for d in dirs:
        if not d.is_dir():
            continue
        for p in sorted(d.glob("*.desktop")):
            if p in seen:
                continue
            nl = p.stem.lower()
            name_hit = (
                any(aid == nl or aid in nl for aid in app_ids_l)
                or stem_l in nl
                or stem_dot in nl
            )
            fields = _parse_desktop_entry(p)
            exec_cmd = fields.get("Exec", "").split()[0] if fields.get("Exec") else ""
            exec_base = os.path.basename(exec_cmd).lower()
            if name_hit or exec_base == bin_name_l:
                seen.add(p)
                matched.append((p, fields))
                if len(matched) >= 3:
                    return matched
    return matched


def _query_host_theme() -> dict[str, str]:
    out: dict[str, str] = {}
    for key in ("icon-theme", "gtk-theme", "color-scheme"):
        rc, val = _run_text(
            ["gsettings", "get", "org.gnome.desktop.interface", key], timeout=3.0
        )
        if rc == 0 and val.strip():
            out[key] = val.strip().strip("'\"")
    return out


def _icon_priority(path: Path, theme_dir: Path | None) -> tuple[int, int, str]:
    in_active = 0 if (theme_dir and str(path).startswith(str(theme_dir))) else 1
    s = str(path).lower()
    if "scalable" in s or path.suffix.lower() == ".svg":
        size_rank = 0
    elif "256x256" in s:
        size_rank = 1
    elif "128x128" in s:
        size_rank = 2
    elif "64x64" in s or "48x48@2x" in s:
        size_rank = 3
    elif "48x48" in s or "32x32@2x" in s:
        size_rank = 4
    elif "32x32" in s:
        size_rank = 5
    else:
        size_rank = 6
    return (in_active, size_rank, str(path))


def _resolve_icons(icon_names: list[str], icon_theme: str | None) -> list[Path]:
    search_roots: list[tuple[str, Path]] = []
    if icon_theme:
        p = Path("/usr/share/icons") / icon_theme
        if p.is_dir():
            search_roots.append(("active", p))
    local_dir = Path.home() / ".local" / "share" / "icons"
    if local_dir.is_dir():
        search_roots.append(("local", local_dir))
    hicolor_dir = Path("/usr/share/icons/hicolor")
    if hicolor_dir.is_dir():
        search_roots.append(("hicolor", hicolor_dir))

    ordered_names = [n.lower() for n in icon_names if n]
    targets_l = set(ordered_names)
    if not targets_l:
        return []
    primary_l = ordered_names[0]

    buckets: dict[str, list[Path]] = {"active": [], "local": [], "hicolor": []}
    seen: set[Path] = set()
    for tag, root in search_roots:
        for dirpath, _dirnames, filenames in os.walk(root):
            for fname in filenames:
                low = fname.lower()
                if low.endswith(".symbolic.svg"):
                    stem = low[: -len(".symbolic.svg")]
                else:
                    base, ext = os.path.splitext(low)
                    if ext not in ICON_EXTS:
                        continue
                    stem = base
                if stem in targets_l:
                    fp = Path(dirpath) / fname
                    if fp not in seen:
                        seen.add(fp)
                        buckets[tag].append(fp)

    def _rank(path: Path) -> tuple[int, int, str]:
        low = path.name.lower()
        stem = low[:-13] if low.endswith(".symbolic.svg") else path.stem.lower()
        name_rank = 0 if stem == primary_l else 1
        _, size_rank, sp = _icon_priority(path, None)
        return (name_rank, size_rank, sp)

    for tag in buckets:
        buckets[tag].sort(key=_rank)

    selected: list[Path] = []
    # Reserve up to 4 from active theme + up to 2 from local/hicolor, then fill remaining up to 6
    selected.extend(buckets["active"][:4])
    selected.extend(buckets["local"][:2])
    selected.extend(buckets["hicolor"][:2])
    if len(selected) < 6:
        for tag in ("active", "local", "hicolor"):
            for fp in buckets[tag]:
                if fp not in selected:
                    selected.append(fp)
                    if len(selected) >= 6:
                        break
    return selected[:6]


def extract_ui_assets(
    target: Path, out_dir: Path | None, max_lines: int
) -> list[str]:
    stem = target.stem
    lines: list[str] = [f"# UI Asset Summary: `{target}`"]

    resources = _list_gresources(target)
    app_ids = _derive_gresource_app_ids(resources)

    if resources:
        ui_res = [r for r in resources if Path(r).suffix.lower() in UI_EXTS]
        css_res = [r for r in resources if Path(r).suffix.lower() in CSS_EXTS]
        icon_res = [r for r in resources if Path(r).suffix.lower() in ICON_EXTS]
        other_res = [
            r
            for r in resources
            if r not in ui_res and r not in css_res and r not in icon_res
        ]
        lines.append(
            f"- **GResources ({len(resources)})**: "
            f"{len(ui_res)} `.ui`, {len(css_res)} `.css`, "
            f"{len(icon_res)} icons/images, {len(other_res)} other"
            + (f" | app-id=`{app_ids[0]}`" if app_ids else "")
        )

        to_fetch = list(ui_res) + list(css_res)
        if out_dir is not None:
            for r in icon_res:
                if Path(r).suffix.lower() in EXTRACT_EXTS:
                    to_fetch.append(r)

        extracted: dict[str, bytes] = {}
        if to_fetch:
            with ThreadPoolExecutor(max_workers=6) as pool:
                futs = {
                    pool.submit(_extract_gresource, target, r): r for r in to_fetch
                }
                for fut, r in futs.items():
                    data = fut.result()
                    if data is not None:
                        extracted[r] = data

        if out_dir is not None and extracted:
            written = 0
            for r, data in extracted.items():
                if Path(r).suffix.lower() in EXTRACT_EXTS:
                    dest = out_dir / r.lstrip("/")
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    dest.write_bytes(data)
                    written += 1
            lines.append(f"- **Extracted**: {written} files under `{out_dir}`")

        if ui_res:
            lines.append(f"## `.ui` Templates ({len(ui_res)})")
            for r in ui_res:
                raw = extracted.get(r)
                if raw is None:
                    lines.append(f"- `{os.path.basename(r)}`: [extract failed]")
                else:
                    lines.append(_summarize_ui_xml(r, raw))

        if css_res:
            lines.append(f"## `.css` Stylesheets ({len(css_res)})")
            for r in css_res:
                raw = extracted.get(r)
                if raw is None:
                    lines.append(f"- `{os.path.basename(r)}`: [extract failed]")
                else:
                    lines.extend(_summarize_css(r, raw))

        if icon_res:
            sample = [os.path.basename(r) for r in icon_res[:10]]
            extra = f" (+{len(icon_res) - 10})" if len(icon_res) > 10 else ""
            lines.append(f"- **Embedded Icons/Images**: {', '.join(sample)}{extra}")
        if other_res:
            sample = [os.path.basename(r) for r in other_res[:8]]
            extra = f" (+{len(other_res) - 8})" if len(other_res) > 8 else ""
            lines.append(f"- **Other GResources**: {', '.join(sample)}{extra}")
    else:
        ui_hits, str_ids = _fallback_strings_scan(target, stem)
        app_ids.extend(i for i in str_ids if i not in app_ids)
        lines.append(
            "- **GResources**: none (fallback bounded `strings` scan)"
            + (f" | app-id=`{app_ids[0]}`" if app_ids else "")
        )
        if ui_hits:
            lines.append("## Fallback UI/QRC/CSS Strings")
            for idx in range(0, len(ui_hits), 3):
                lines.append("  - " + " | ".join(f"`{h}`" for h in ui_hits[idx : idx + 3]))

    # GSettings schemas
    schemas = _find_gsettings_schemas(stem, app_ids)
    lines.append("## GSettings Schemas")
    if schemas:
        for sp in schemas:
            lines.extend(_summarize_gschema(sp))
    else:
        lines.append("- (none found in `/usr/share/glib-2.0/schemas/`)")

    # .desktop entries
    desktops = _find_desktop_files(target, stem, app_ids)
    lines.append("## Desktop Entries")
    icon_candidates: list[str] = []
    if desktops:
        for dp, fields in desktops:
            parts = [f"`{dp}`"]
            for k in ("Name", "Icon", "Exec", "StartupWMClass"):
                if k in fields:
                    parts.append(f"{k}=`{fields[k]}`")
            if "Icon" in fields and fields["Icon"]:
                icon_candidates.append(fields["Icon"])
            lines.append("- " + " | ".join(parts))
    else:
        lines.append("- (none matched in `/usr/share/applications/`)")

    if not icon_candidates:
        icon_candidates = [stem] + app_ids[:1]
    elif stem not in icon_candidates:
        icon_candidates.append(stem)

    # Host Desktop Theme & Resolved Icons
    theme = _query_host_theme()
    lines.append("## Host Theme & Resolved Icons")
    if theme:
        lines.append(
            "- **Theme**: "
            + " | ".join(
                f"{k}=`{theme.get(k, 'unknown')}`"
                for k in ("icon-theme", "gtk-theme", "color-scheme")
            )
        )
    else:
        lines.append("- **Theme**: (gsettings unavailable)")

    icons = _resolve_icons(icon_candidates, theme.get("icon-theme"))
    if icons:
        for ip in icons:
            lines.append(f"- `{ip}`")
    else:
        lines.append(f"- (no icons resolved for {', '.join(icon_candidates)})")

    if max_lines > 0 and len(lines) > max_lines:
        lines = lines[: max_lines - 1] + [f"... (truncated to {max_lines} lines)"]
    return lines


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Extract & summarize UI assets (GResources, .ui, .css, GSettings, .desktop, icons)."
    )
    parser.add_argument("target", help="Path to target binary or shared object")
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=None,
        help="Optional directory to extract raw .ui/.css/.svg resources into",
    )
    parser.add_argument(
        "--max-lines",
        type=int,
        default=120,
        help="Strict maximum output lines (default: 120)",
    )
    args = parser.parse_args()

    target = Path(args.target)
    if not target.is_file():
        sys.stderr.write(f"Error: target file not found: {target}\n")
        return 1

    for line in extract_ui_assets(target, args.out_dir, max(1, args.max_lines)):
        print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
