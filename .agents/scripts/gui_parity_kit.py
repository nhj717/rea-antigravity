#!/usr/bin/env python3
"""Cross-platform GUI visual parity helper: reference pixel/band spec sampler & contact-sheet stitcher."""
import argparse
import os
import sys
from pathlib import Path

try:
    from PIL import Image, ImageDraw
except ImportError:
    sys.stderr.write("ERROR: Pillow (PIL) required. Install via: pip install pillow\n")
    sys.exit(2)


def rgb_hex(rgb):
    return f"#{rgb[0]:02X}{rgb[1]:02X}{rgb[2]:02X}"


def median_row_color(img, y, x0=0.05, x1=0.95):
    w, h = img.size
    y = max(0, min(h - 1, y))
    xs = range(int(w * x0), max(int(w * x0) + 1, int(w * x1)), max(1, w // 120))
    px = [img.getpixel((x, y))[:3] for x in xs]
    rs = sorted(c[0] for c in px)
    gs = sorted(c[1] for c in px)
    bs = sorted(c[2] for c in px)
    m = len(px) // 2
    return (rs[m], gs[m], bs[m])


def cmd_sample_spec(args):
    img = Image.open(args.ref).convert("RGB")
    w, h = img.size
    bands = [
        ("top_strip", int(h * 0.045)),
        ("ribbon_bg", int(h * 0.11)),
        ("quick_bar", int(h * 0.16)),
        ("ruler_bg", int(h * 0.19)),
        ("desk_left", int(h * 0.50)),
        ("bottom_tabs", int(h * 0.945)),
        ("status_bar", int(h * 0.98)),
    ]
    print(f"# UI Pixel Spec ({Path(args.ref).name}, {w}x{h})")
    for name, y in bands:
        x0, x1 = (0.03, 0.12) if name == "desk_left" else (0.10, 0.90)
        c = median_row_color(img, y, x0, x1)
        print(f"- {name:<12} y={y:<4} median={rgb_hex(c)} rgb={c}")


def mae_rgb(a, b):
    a_r = a.convert("RGB").resize((320, 200))
    b_r = b.convert("RGB").resize((320, 200))
    pa, pb = list(a_r.getdata()), list(b_r.getdata())
    diff = sum(abs(x[0] - y[0]) + abs(x[1] - y[1]) + abs(x[2] - y[2]) for x, y in zip(pa, pb))
    return diff / (len(pa) * 3.0)


def fit_tile(img, tw, th):
    copy = img.convert("RGB")
    copy.thumbnail((tw, th), Image.Resampling.LANCZOS)
    canvas = Image.new("RGB", (tw, th), (240, 242, 246))
    ox = (tw - copy.width) // 2
    oy = (th - copy.height) // 2
    canvas.paste(copy, (ox, oy))
    return canvas


def cmd_stitch(args):
    pairs = [p.split("=") for p in args.pairs.split(",") if "=" in p]
    ref_dir = Path(args.ref_dir) if args.ref_dir else None
    clone_dir = Path(args.clone_dir)
    narrow_dir = Path(args.narrow_dir) if args.narrow_dir else None

    cols = []
    if ref_dir:
        cols.append(("Original", ref_dir, 0))
    cols.append(("Clone (Default)", clone_dir, 1))
    if narrow_dir:
        cols.append(("Clone (Min-Size)", narrow_dir, 2))

    tw, th, hdr_h, pad = 520, 330, 26, 8
    rows_data = []
    for item in pairs:
        label = item[0].strip()
        ref_rel = item[1].strip()
        clone_rel = item[2].strip() if len(item) > 2 else ref_rel
        narrow_rel = item[3].strip() if len(item) > 3 else clone_rel
        paths = [
            (ref_dir / ref_rel) if ref_dir else None,
            clone_dir / clone_rel,
            (narrow_dir / narrow_rel) if narrow_dir else None,
        ]
        rows_data.append((label, paths))

    sheet_w = len(cols) * (tw + pad) + pad
    sheet_h = hdr_h + len(rows_data) * (th + hdr_h + pad) + pad
    sheet = Image.new("RGB", (sheet_w, sheet_h), (232, 235, 240))
    draw = ImageDraw.Draw(sheet)

    for ci, (cname, _, _) in enumerate(cols):
        draw.text((pad + ci * (tw + pad) + 8, 6), cname, fill=(25, 30, 40))

    print("Mode | RefSize | CloneSize | NarrowSize | MAE(Ref,Clone)")
    print("---|---|---|---|---")
    for ri, (label, paths) in enumerate(rows_data):
        y0 = hdr_h + ri * (th + hdr_h + pad)
        draw.text((pad + 4, y0 + 4), label, fill=(27, 130, 210))
        ref_img = Image.open(paths[0]) if paths[0] and paths[0].exists() else None
        clone_img = Image.open(paths[1]) if paths[1] and paths[1].exists() else None
        narrow_img = Image.open(paths[2]) if paths[2] and paths[2].exists() else None

        imgs = []
        if ref_dir:
            imgs.append(ref_img)
        imgs.append(clone_img)
        if narrow_dir:
            imgs.append(narrow_img)

        for ci, im in enumerate(imgs):
            x0 = pad + ci * (tw + pad)
            if im is not None:
                sheet.paste(fit_tile(im, tw, th), (x0, y0 + hdr_h))
            else:
                draw.rectangle([x0, y0 + hdr_h, x0 + tw, y0 + hdr_h + th], outline=(180, 60, 60))
                draw.text((x0 + 12, y0 + hdr_h + 12), "MISSING", fill=(180, 60, 60))

        mae = f"{mae_rgb(ref_img, clone_img):.1f}" if (ref_img and clone_img) else "-"
        rs = f"{ref_img.width}x{ref_img.height}" if ref_img else "-"
        cs = f"{clone_img.width}x{clone_img.height}" if clone_img else "-"
        ns = f"{narrow_img.width}x{narrow_img.height}" if narrow_img else "-"
        print(f"{label} | {rs} | {cs} | {ns} | {mae}")

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)
    print(f"Saved contact sheet: {out_path} ({sheet_w}x{sheet_h})")


def main():
    p = argparse.ArgumentParser()
    sub = p.add_subparsers(dest="cmd", required=True)

    p1 = sub.add_parser("sample-spec")
    p1.add_argument("ref")
    p1.set_defaults(func=cmd_sample_spec)

    p2 = sub.add_parser("stitch")
    p2.add_argument("--ref-dir", default="")
    p2.add_argument("--clone-dir", required=True)
    p2.add_argument("--narrow-dir", default="")
    p2.add_argument("--pairs", required=True, help="Comma-separated label=ref=clone=narrow entries")
    p2.add_argument("--out", required=True)
    p2.set_defaults(func=cmd_stitch)

    args = p.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
