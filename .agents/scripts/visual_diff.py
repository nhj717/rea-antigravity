#!/usr/bin/env python3
"""Headless GUI capture & visual parity diff with stitched contact-sheet PNG (stdlib + Pillow)."""

from __future__ import annotations

import argparse
import os
from pathlib import Path
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageOps

XVFB_ENV_FLAG = "_VISUAL_DIFF_IN_XVFB"

XWININFO_LINE_RE = re.compile(
    r"^\s+(0x[0-9a-fA-F]+)\s+(.*?)\s+(\d+)x(\d+)([+-]\d+)([+-]\d+)\s+"
)
ROOT_WIN_RE = re.compile(r"Root window id:\s*(0x[0-9a-fA-F]+)")

PAD_GRAY = (128, 128, 128)
PAD_MAGENTA = (208, 48, 160)
BG_DARK = (18, 18, 22)
BANNER_BG = (30, 30, 38)
BORDER_COL = (64, 64, 76)


def _load_font(size: int = 13) -> ImageFont.ImageFont:
    try:
        return ImageFont.load_default(size=size)
    except TypeError:
        return ImageFont.load_default()


def _bit_shift_and_max(mask: int) -> tuple[int, int]:
    if mask == 0:
        return 0, 1
    shift = (mask & -mask).bit_length() - 1
    return shift, mask >> shift


def decode_xwd(path: Path) -> Image.Image:
    """Decode a 24-bit or 32-bit XWD v7 dump into an RGB PIL Image."""
    data = path.read_bytes()
    if len(data) < 100:
        raise ValueError(f"XWD file too short ({len(data)} bytes)")

    hdr = struct.unpack(">25I", data[:100])
    header_size = hdr[0]
    file_version = hdr[1]
    width = hdr[4]
    height = hdr[5]
    byte_order = hdr[7]  # 0 = LSBFirst, 1 = MSBFirst
    bpp = hdr[11]
    bytes_per_line = hdr[12]
    rmask, gmask, bmask = hdr[14], hdr[15], hdr[16]
    ncolors = hdr[19]

    if file_version != 7:
        raise ValueError(f"Unsupported XWD version: {file_version}")
    if width <= 0 or height <= 0:
        raise ValueError(f"Invalid XWD dimensions: {width}x{height}")
    if bpp not in (24, 32):
        raise ValueError(f"Unsupported XWD bits_per_pixel: {bpp}")

    pixel_offset = header_size + ncolors * 12
    needed = bytes_per_line * height
    if len(data) < pixel_offset + needed:
        raise ValueError(
            f"Truncated XWD pixel data: have {len(data) - pixel_offset}, need {needed}"
        )
    pix = memoryview(data)[pixel_offset : pixel_offset + needed]

    fast_map_32 = {
        (0, 0xFF0000, 0x00FF00, 0x0000FF): "BGRX",
        (0, 0x0000FF, 0x00FF00, 0xFF0000): "RGBX",
        (0, 0xFF000000, 0x00FF0000, 0x0000FF00): "XBGR",
        (0, 0x0000FF00, 0x00FF0000, 0xFF000000): "XRGB",
        (1, 0xFF0000, 0x00FF00, 0x0000FF): "XRGB",
        (1, 0x0000FF, 0x00FF00, 0xFF0000): "XBGR",
        (1, 0xFF000000, 0x00FF0000, 0x0000FF00): "RGBX",
        (1, 0x0000FF00, 0x00FF0000, 0xFF000000): "BGRX",
    }
    fast_map_24 = {
        (0, 0xFF0000, 0x00FF00, 0x0000FF): "BGR",
        (0, 0x0000FF, 0x00FF00, 0xFF0000): "RGB",
        (1, 0xFF0000, 0x00FF00, 0x0000FF): "RGB",
        (1, 0x0000FF, 0x00FF00, 0xFF0000): "BGR",
    }

    raw_mode = (fast_map_32 if bpp == 32 else fast_map_24).get(
        (byte_order, rmask, gmask, bmask)
    )
    if raw_mode is not None:
        return Image.frombuffer(
            "RGB", (width, height), pix, "raw", raw_mode, bytes_per_line, 1
        ).copy()

    # Generic fallback for arbitrary channel bitmasks
    rsh, rmax = _bit_shift_and_max(rmask)
    gsh, gmax = _bit_shift_and_max(gmask)
    bsh, bmax = _bit_shift_and_max(bmask)
    step = bpp // 8
    out = bytearray(width * height * 3)
    pos = 0
    order = "little" if byte_order == 0 else "big"
    for y in range(height):
        row_off = y * bytes_per_line
        for x in range(width):
            off = row_off + x * step
            val = int.from_bytes(pix[off : off + step], order)
            out[pos] = ((val & rmask) >> rsh) * 255 // rmax
            out[pos + 1] = ((val & gmask) >> gsh) * 255 // gmax
            out[pos + 2] = ((val & bmask) >> bsh) * 255 // bmax
            pos += 3
    return Image.frombytes("RGB", (width, height), bytes(out))


def _is_window_viewable(wid: str) -> bool:
    proc = subprocess.run(
        ["xwininfo", "-id", wid],
        capture_output=True,
        text=True,
        errors="replace",
        timeout=3.0,
        check=False,
    )
    return proc.returncode == 0 and "Map State: IsViewable" in proc.stdout


def _find_target_window(
    window_re: re.Pattern[str] | None,
) -> tuple[str, int, int] | None:
    proc = subprocess.run(
        ["xwininfo", "-root", "-tree"],
        capture_output=True,
        text=True,
        errors="replace",
        timeout=3.0,
        check=False,
    )
    if proc.returncode != 0:
        return None
    root_m = ROOT_WIN_RE.search(proc.stdout)
    root_id = root_m.group(1).lower() if root_m else ""

    candidates: list[tuple[int, str, int, int]] = []
    for line in proc.stdout.splitlines():
        m = XWININFO_LINE_RE.match(line)
        if not m:
            continue
        wid = m.group(1)
        if wid.lower() == root_id:
            continue
        w, h = int(m.group(3)), int(m.group(4))
        if w < 50 or h < 50:
            continue
        if window_re is not None and not window_re.search(line):
            continue
        candidates.append((w * h, wid, w, h))

    candidates.sort(reverse=True)
    for _area, wid, w, h in candidates:
        if _is_window_viewable(wid):
            return wid, w, h
    return None


def _kill_process_group(proc: subprocess.Popen[bytes]) -> None:
    try:
        pgid = os.getpgid(proc.pid)
    except ProcessLookupError:
        return
    try:
        os.killpg(pgid, signal.SIGTERM)
    except ProcessLookupError:
        return
    try:
        proc.wait(timeout=0.6)
        return
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(pgid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    try:
        proc.wait(timeout=1.0)
    except subprocess.TimeoutExpired:
        pass


def _build_app_env(theme: str) -> dict[str, str]:
    env = os.environ.copy()
    env["GSK_RENDERER"] = "cairo"
    env["GDK_BACKEND"] = "x11"
    env["QT_QPA_PLATFORM"] = "xcb"
    env["NO_AT_BRIDGE"] = "1"
    # Prevent single-instance GtkApplication from activating an external desktop session
    env.pop("DBUS_SESSION_BUS_ADDRESS", None)
    if theme == "dark":
        env["GTK_THEME"] = "Adwaita:dark"
        env["ADW_DEBUG_COLOR_SCHEME"] = "prefer-dark"
    else:
        env.pop("GTK_THEME", None)
        env["ADW_DEBUG_COLOR_SCHEME"] = "force-light"
    return env


def capture_window(
    cmd_str: str,
    theme: str,
    wait_sec: float,
    window_re: re.Pattern[str] | None,
) -> Image.Image:
    """Launch cmd_str in isolated process group, wait for window, capture via xwd."""
    env = _build_app_env(theme)
    stderr_file = tempfile.TemporaryFile()
    proc = subprocess.Popen(
        cmd_str,
        shell=True,
        env=env,
        start_new_session=True,
        stdout=subprocess.DEVNULL,
        stderr=stderr_file,
    )
    wid: str | None = None
    try:
        deadline = time.monotonic() + max(0.3, wait_sec)
        while time.monotonic() < deadline:
            hit = _find_target_window(window_re)
            if hit is not None:
                wid = hit[0]
                break
            if proc.poll() is not None:
                break
            time.sleep(0.15)

        if wid is None:
            stderr_file.seek(0)
            err_tail = (
                stderr_file.read(400).decode("utf-8", errors="replace").strip()
            )
            status = (
                f"exited with code {proc.returncode}"
                if proc.poll() is not None
                else f"timed out after {wait_sec:.1f}s"
            )
            detail = f" | stderr: {err_tail.splitlines()[-1]}" if err_tail else ""
            raise RuntimeError(
                f"No mapped >=50x50 window for `{cmd_str}` ({status}){detail}"
            )

        # Let GTK/Qt finish initial paint & layout pass
        time.sleep(0.35)

        with tempfile.NamedTemporaryFile(suffix=".xwd", delete=False) as tf:
            xwd_path = Path(tf.name)
        try:
            res = subprocess.run(
                ["xwd", "-id", wid, "-silent", "-out", str(xwd_path)],
                capture_output=True,
                text=True,
                errors="replace",
                timeout=5.0,
                check=False,
            )
            if res.returncode != 0:
                raise RuntimeError(
                    f"xwd failed for window {wid}: {res.stderr.strip()}"
                )
            img = decode_xwd(xwd_path)
        finally:
            xwd_path.unlink(missing_ok=True)
        return img
    finally:
        _kill_process_group(proc)
        stderr_file.close()
        # Brief wait so X11 destroys the old window before the next capture
        if wid is not None:
            for _ in range(10):
                if not _is_window_viewable(wid):
                    break
                time.sleep(0.05)


def dominant_hex_colors(img: Image.Image, top_k: int = 3) -> list[str]:
    """Return top-k dominant hex colors using Pillow median-cut quantization (no getdata())."""
    rgb = img if img.mode == "RGB" else img.convert("RGB")
    q = rgb.quantize(
        colors=16, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE
    )
    palette = q.getpalette() or []
    hist = q.histogram()
    entries: list[tuple[int, tuple[int, int, int]]] = []
    for idx, count in enumerate(hist[:16]):
        if count <= 0 or idx * 3 + 2 >= len(palette):
            continue
        entries.append(
            (count, (palette[idx * 3], palette[idx * 3 + 1], palette[idx * 3 + 2]))
        )
    entries.sort(reverse=True)

    merged: list[tuple[int, tuple[int, int, int]]] = []
    for count, col in entries:
        placed = False
        for i, (m_cnt, m_col) in enumerate(merged):
            if sum(abs(a - b) for a, b in zip(col, m_col)) <= 18:
                merged[i] = (m_cnt + count, m_col)
                placed = True
                break
        if not placed:
            merged.append((count, col))
    merged.sort(reverse=True)
    return [f"#{r:02x}{g:02x}{b:02x}" for _c, (r, g, b) in merged[:top_k]]


def _mae_from_rgb_diff(diff_img: Image.Image) -> float:
    w, h = diff_img.size
    if w <= 0 or h <= 0:
        return 0.0
    hist = diff_img.histogram()
    total = sum((i % 256) * c for i, c in enumerate(hist))
    return total / (3.0 * w * h)


def _build_heatmap_lut() -> tuple[list[int], list[int], list[int]]:
    r_lut: list[int] = []
    g_lut: list[int] = []
    b_lut: list[int] = []
    for v in range(256):
        s = min(255, v * 3)
        if s < 85:
            t = s / 85.0
            r, g, b = int(12 + 18 * t), int(12 + 120 * t), int(18 + 210 * t)
        elif s < 170:
            t = (s - 85) / 85.0
            r, g, b = int(30 + 225 * t), int(132 + 58 * t), int(228 * (1.0 - t))
        else:
            t = (s - 170) / 85.0
            r, g, b = 255, int(190 + 65 * t), int(210 * t)
        r_lut.append(r)
        g_lut.append(g)
        b_lut.append(b)
    return r_lut, g_lut, b_lut


_HEAT_R, _HEAT_G, _HEAT_B = _build_heatmap_lut()


def compare_images(
    ref_img: Image.Image,
    clone_img: Image.Image,
    expect_invert: bool,
) -> dict[str, object]:
    """Compare ref vs clone on a common canvas, returning metrics and rendered panels."""
    expected_ref = ImageOps.invert(ref_img) if expect_invert else ref_img
    rw, rh = expected_ref.size
    cw, ch = clone_img.size
    max_w, max_h = max(rw, cw), max(rh, ch)
    min_w, min_h = min(rw, cw), min(rh, ch)

    ref_canvas = Image.new("RGB", (max_w, max_h), PAD_GRAY)
    ref_canvas.paste(expected_ref, (0, 0))

    clone_canvas = Image.new("RGB", (max_w, max_h), PAD_GRAY)
    clone_canvas.paste(clone_img, (0, 0))

    diff_rgb = ImageChops.difference(ref_canvas, clone_canvas)
    mae = _mae_from_rgb_diff(diff_rgb)

    r_ch, g_ch, b_ch = diff_rgb.split()
    max_ch = ImageChops.lighter(ImageChops.lighter(r_ch, g_ch), b_ch)
    m_hist = max_ch.histogram()
    pct_diff = 100.0 * sum(m_hist[16:]) / float(max_w * max_h)

    y1 = max(1, max_h // 3)
    y2 = max(y1 + 1, (2 * max_h) // 3)
    band_t = _mae_from_rgb_diff(diff_rgb.crop((0, 0, max_w, y1)))
    band_m = _mae_from_rgb_diff(diff_rgb.crop((0, y1, max_w, y2)))
    band_b = _mae_from_rgb_diff(diff_rgb.crop((0, y2, max_w, max_h)))

    # 3x amplified color heatmap with distinct magenta padding strips
    heat = Image.merge(
        "RGB",
        (
            max_ch.point(_HEAT_R),
            max_ch.point(_HEAT_G),
            max_ch.point(_HEAT_B),
        ),
    )
    if max_w > min_w or max_h > min_h:
        draw = ImageDraw.Draw(heat)
        if max_w > min_w:
            draw.rectangle([min_w, 0, max_w - 1, max_h - 1], fill=PAD_MAGENTA)
        if max_h > min_h:
            draw.rectangle([0, min_h, max_w - 1, max_h - 1], fill=PAD_MAGENTA)

    return {
        "ref_size": (rw, rh),
        "clone_size": (cw, ch),
        "delta": (cw - rw, ch - rh),
        "mae": mae,
        "pct_diff": pct_diff,
        "bands": (band_t, band_m, band_b),
        "ref_colors": dominant_hex_colors(expected_ref, 3),
        "clone_colors": dominant_hex_colors(clone_img, 3),
        "ref_panel": ref_canvas,
        "clone_panel": clone_canvas,
        "diff_panel": heat,
    }


def _make_labeled_panel(img: Image.Image, label: str, font: ImageFont.ImageFont) -> Image.Image:
    banner_h = 24
    w, h = img.size
    panel = Image.new("RGB", (w + 2, h + banner_h + 2), BORDER_COL)
    draw = ImageDraw.Draw(panel)
    draw.rectangle([1, 1, w, banner_h], fill=BANNER_BG)
    draw.text((6, 5), label, fill=(240, 240, 245), font=font)
    panel.paste(img, (1, banner_h + 1))
    return panel


def build_contact_sheet(
    rows: list[list[tuple[str, Image.Image]]],
    out_path: Path,
    max_width: int = 1400,
) -> None:
    """Stitch panel rows into one compact PNG contact sheet."""
    font = _load_font(13)
    gap = 8
    pad = 10
    rendered_rows: list[Image.Image] = []

    for row_items in rows:
        panels = [_make_labeled_panel(im, lbl, font) for lbl, im in row_items]
        row_w = sum(p.width for p in panels) + gap * (len(panels) - 1)
        row_h = max(p.height for p in panels)
        row_img = Image.new("RGB", (row_w, row_h), BG_DARK)
        x = 0
        for p in panels:
            row_img.paste(p, (x, 0))
            x += p.width + gap
        if row_w > max_width:
            scale = max_width / float(row_w)
            row_img = row_img.resize(
                (max_width, max(1, int(round(row_h * scale)))),
                Image.Resampling.LANCZOS,
            )
        rendered_rows.append(row_img)

    sheet_w = max(r.width for r in rendered_rows) + pad * 2
    sheet_h = sum(r.height for r in rendered_rows) + pad * (len(rendered_rows) + 1)
    sheet = Image.new("RGB", (sheet_w, sheet_h), BG_DARK)
    y = pad
    for r in rendered_rows:
        sheet.paste(r, (pad, y))
        y += r.height + pad

    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path, format="PNG", optimize=True)


def _ensure_xvfb(screen: str) -> int | None:
    """Re-exec once under a single xvfb-run session; returns exit code if re-exec'd."""
    if os.environ.get(XVFB_ENV_FLAG) == "1":
        return None
    missing = [t for t in ("xvfb-run", "xwininfo", "xwd") if shutil.which(t) is None]
    if missing:
        sys.stderr.write(f"Error: missing required X11 tools: {', '.join(missing)}\n")
        return 1
    env = os.environ.copy()
    env[XVFB_ENV_FLAG] = "1"
    cmd = [
        "xvfb-run",
        "-a",
        "-s",
        f"-screen 0 {screen}",
        sys.executable,
        str(Path(__file__).resolve()),
        *sys.argv[1:],
    ]
    proc = subprocess.run(cmd, env=env, check=False)
    return proc.returncode


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Headless GUI visual parity diff & contact-sheet generator."
    )
    parser.add_argument("--ref", help="Reference GUI command (supports {mode})")
    parser.add_argument("--clone", help="Clone GUI command (supports {mode})")
    parser.add_argument(
        "--capture-only", help="Capture a single GUI command without diffing"
    )
    parser.add_argument(
        "--modes",
        default="",
        help="Comma-separated modes for {mode} placeholder (default: single 'default' run)",
    )
    parser.add_argument(
        "--theme",
        choices=("light", "dark", "both"),
        default="light",
        help="Theme variant(s) to capture (default: light)",
    )
    parser.add_argument(
        "--expect-invert",
        action="store_true",
        help="Invert reference screenshot before diffing (labels panel REF (INVERTED))",
    )
    parser.add_argument(
        "--wait",
        type=float,
        default=2.0,
        help="Max seconds to wait for mapped >=50x50 window (default: 2.0)",
    )
    parser.add_argument(
        "--window-match",
        default=None,
        help="Optional regex matched against xwininfo window line",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=Path("/tmp/visual_diff_sheet.png"),
        help="Output contact-sheet PNG path (default: /tmp/visual_diff_sheet.png)",
    )
    parser.add_argument(
        "--screen",
        default="1280x900x24",
        help="Xvfb virtual screen geometry (default: 1280x900x24)",
    )
    args = parser.parse_args()

    if args.capture_only:
        if args.ref or args.clone:
            parser.error("--capture-only cannot be combined with --ref/--clone")
    elif not (args.ref and args.clone):
        parser.error("Provide both --ref and --clone, or --capture-only")

    window_re = re.compile(args.window_match) if args.window_match else None

    rc = _ensure_xvfb(args.screen)
    if rc is not None:
        return rc

    modes = [m.strip() for m in args.modes.split(",") if m.strip()] or ["default"]
    themes = ["light", "dark"] if args.theme == "both" else [args.theme]

    sheet_rows: list[list[tuple[str, Image.Image]]] = []
    table_lines: list[str] = []
    errors: list[str] = []

    if args.capture_only:
        table_lines.append("| Mode/Theme | Size | Top-3 Colors |")
        table_lines.append("|---|---|---|")
        for mode in modes:
            cmd = args.capture_only.replace("{mode}", mode)
            for theme in themes:
                tag = f"{mode}/{theme}"
                try:
                    img = capture_window(cmd, theme, args.wait, window_re)
                except Exception as exc:
                    errors.append(f"[{tag}] {exc}")
                    continue
                w, h = img.size
                cols = " ".join(dominant_hex_colors(img, 3))
                sheet_rows.append([(f"CAPTURE [{tag}] {w}x{h}", img)])
                table_lines.append(f"| {tag} | {w}x{h} | {cols} |")
    else:
        table_lines.append(
            "| Mode/Theme | Ref | Clone | Delta | MAE | %Diff | T/M/B MAE | Ref Top-3 | Clone Top-3 |"
        )
        table_lines.append("|---|---|---|---|---:|---:|---|---|---|")
        ref_tag = "REF (INVERTED)" if args.expect_invert else "REF"
        for mode in modes:
            ref_cmd = args.ref.replace("{mode}", mode)
            clone_cmd = args.clone.replace("{mode}", mode)
            for theme in themes:
                tag = f"{mode}/{theme}"
                try:
                    ref_img = capture_window(ref_cmd, theme, args.wait, window_re)
                except Exception as exc:
                    errors.append(f"[{tag} ref] {exc}")
                    continue
                try:
                    clone_img = capture_window(clone_cmd, theme, args.wait, window_re)
                except Exception as exc:
                    errors.append(f"[{tag} clone] {exc}")
                    continue

                res = compare_images(ref_img, clone_img, args.expect_invert)
                rw, rh = res["ref_size"]  # type: ignore[misc]
                cw, ch = res["clone_size"]  # type: ignore[misc]
                dw, dh = res["delta"]  # type: ignore[misc]
                mae = float(res["mae"])  # type: ignore[arg-type]
                pct = float(res["pct_diff"])  # type: ignore[arg-type]
                bt, bm, bb = res["bands"]  # type: ignore[misc]
                ref_cols = " ".join(res["ref_colors"])  # type: ignore[arg-type]
                clone_cols = " ".join(res["clone_colors"])  # type: ignore[arg-type]

                sheet_rows.append(
                    [
                        (f"{ref_tag} [{tag}] {rw}x{rh}", res["ref_panel"]),  # type: ignore[arg-type]
                        (f"CLONE [{tag}] {cw}x{ch}", res["clone_panel"]),  # type: ignore[arg-type]
                        (
                            f"DIFF 3x [{tag}] MAE={mae:.1f} ({pct:.1f}%)",
                            res["diff_panel"],  # type: ignore[arg-type]
                        ),
                    ]
                )
                table_lines.append(
                    f"| {tag} | {rw}x{rh} | {cw}x{ch} | {dw:+d},{dh:+d} | "
                    f"{mae:.1f} | {pct:.1f}% | {bt:.1f}/{bm:.1f}/{bb:.1f} | "
                    f"{ref_cols} | {clone_cols} |"
                )

    if sheet_rows:
        build_contact_sheet(sheet_rows, args.out)
        for line in table_lines[:18]:
            print(line)
        print(f"Contact sheet: {args.out}")

    if errors:
        for err in errors:
            sys.stderr.write(f"Error: {err}\n")
        return 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
