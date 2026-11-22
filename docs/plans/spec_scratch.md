# ImageJ 1.54g Reconstruction — Spec Scratchpad
Task-ID: 2026-11-21-imagej-rust-reconstruction

## Core Contracts & Hypotheses
- **Zero-Crate Pure Rust**: `reconstructed/imagej/Cargo.toml` (`edition = "2021"`, zero `[dependencies]`, `rustc 1.100.0`).
- **Modular Cap**: Every `.rs` file strictly `<= 350` lines; split subsystems into clean submodules.
- **Linux GUI via `dlopen` FFI**: Dynamically load `libgtk-3.so.0`, `libgdk-3.so.0`, `libglib-2.0.so.0`, `libgobject-2.0.so.0`, `libcairo.so.2`, `libpango-1.0.so.0`, `libpangocairo-1.0.so.0`; optional `libz.so.1` / `libjpeg.so.8`.
- **12-Package Mapping**: `ij`, `ij.process`, `ij.io`, `ij.gui`, `ij.measure`, `ij.macro`, `ij.plugin`, `ij.plugin.filter`, `ij.plugin.frame`, `ij.plugin.tool`, `ij.text`, `ij.util` -> `src/{core,io,roi,measure,process,macro_lang,commands,gui}/` + `cli.rs` + `main.rs`.
- **CLI Parity**: Support both `/usr/bin/imagej` flags (`-h/-o/-p/-x/-i/-b/-m/-e/-r`) and `ij.ImageJ.main` flags (`-ijpath/-port/-macro/-batch/-batchnoexit/-eval/-run/-debug/-noextend`).

## Key Constants & Formats
- **TIFF**: `II`/`MM` + `42`; ImageJ `ImageDescription` + `IJIJ` metadata (`info/labl/rang/luts/plot/roi /over/prop`).
- **ROI**: `Iout` + 64B header + `i16` coords + 64B `HEADER2`; types `0..10`, subtypes `1..5`, flags `0x1..0x2000`.
- **LUT**: 768B binary + text + 15 built-ins (`fire`/`ice` 32-pt tables, `spectrum`, `3-3-2 RGB`, primaries).
- **Thresholds & CurveFit**: 17 `AutoThresholder` methods; 25 `CurveFitter` models + Nelder-Mead `Minimizer`.
- **Macro**: 255 `MacroConstants` IDs, 15 keywords, 210 built-in funcs, 17 namespaces (687 signatures), `run(cmd, opts)`.
- **GUI**: Main `609x78` (27px menu w/ 8 menus, 31px toolbar w/ 20 slots + red arrows, 20px status + 120x20 progress, `#EDEDED`); Image `W+10 x H+21` (16px header, 5px insets).

## Verification Strategy
- `tests/oracle_diff.py` + cached `tests/ref_oracle_cache.json` (`--fast`, `--cat`, `--deep`).
- `.agents/scripts/visual_diff.py` headless `xvfb-run` + `xwd` parity on `main` & `with_image` windows.
