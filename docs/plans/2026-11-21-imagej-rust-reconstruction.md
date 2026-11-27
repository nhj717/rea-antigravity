# Active Plan
Task-ID: 2026-11-21-imagej-rust-reconstruction

## Tooling
- Rust toolchain: `rustc 1.100.0`, `cargo` (offline sandbox, zero external crates, `edition = "2021"`).
- Reference Oracle: `/usr/share/java/ij.jar` (`1.54g`), `/usr/bin/imagej`, `python3` + `PIL`.
- GUI & Visual Diff: `xvfb-run`, `xwininfo`, `xwd`, `.agents/scripts/visual_diff.py`, system `libgtk-3.so.0`/`libcairo.so.2`/`libpango-1.0.so.0`.

## Ground-Truth File Map
- `docs/re/imagej/spec.md` — 12-package Rust architecture, CLI, formats, algorithms, macro VM, oracle plan.
- `docs/re/imagej/ui_spec.md` — `609x78` main & `W+10xH+21` image window geometry, palette, canvas, dialogs.
- `docs/re/imagej/{catalog_summary,algorithms_and_formats,commands_and_menus,macro_functions}.md` — Extracted JAR ground truth.
- `docs/re/imagej/{ref_imagej_main.png,ref_imagej_with_image.png}` — Reference visual captures.
- `reconstructed/imagej/` — Target Pure-Rust crate (`Cargo.toml`, `src/**`, `tests/oracle_diff.py`).

## Phase Gate
- [x] Phase 1: Triage & Exhaustive JAR Mining (`docs/re/imagej/*`)
- [x] Phase 2: Architecture & UI Specification (`spec.md`, `ui_spec.md`)
- [x] Phase 3: Engine, CLI, Macro VM & Cached Differential Oracle (`oracle_diff.py`)
- [x] Phase 4: Native `dlopen` GTK3/Cairo GUI & Visual Parity (`visual_diff.py`)
- [x] Phase 5: Verifier Gate (zero stubs, `<=350` lines/file, `--deep` oracle + visual parity)

## Active Execution Plan
- [x] Track A (`src/core/`, `src/io/`, `src/roi/`): `Cargo.toml`, `ImageProcessor` (`u8/u16/f32/rgb`), `ImageStack`/`CompositeImage`, `LUT` (16 built-ins), `TiffDecoder`/`TiffEncoder`, `RoiDecoder`/`RoiEncoder`, PNG/BMP/PGM/FITS/Raw/GIF/JPEG/DICOM/ZIP (44 files <=350L, 11/11 tests).
- [x] Track B (`src/measure/`, `src/process/`): `Measurements`, `ImageStatistics`, `AutoThresholder` (17), `CurveFitter` (25) + `Minimizer`, `GaussianBlur`, `Convolver`, `RankFilters`, `Binary`/`EDM`, `MaximumFinder`, `ParticleAnalyzer`, `BackgroundSubtracter`, `FHT`, `ImageMath`/`ZProjector` (35 files <=348L, 19/19 tests).
- [x] Track C (`src/macro_lang/`, `src/commands/`, `src/cli.rs`, `src/main.rs`): Macro VM, `IJ_Props` 378-command registry, CLI parity (`cargo test` 22/22, `oracle_diff.py --deep` 109/109 in 0.08s, 116 files <=348L).
- [x] Track D (`src/gui/`): `dlopen` GTK3/GDK/Cairo FFI (18 files <=336L), `609x78` main (`+0,+0`, MAE 23.0) & `266x277` image (`+0,+0`, MAE 1.4), live dialogs & interactive canvas.
- [x] Track E (`tests/oracle_diff.py` & `visual_diff.py`): 109/109 `--deep` oracle pass + `visual_diff_main.png` & `visual_diff_image.png` verified by Phase 5 `verifier` gate.

## Verification Checks
- `cargo build --release` in `reconstructed/imagej/` — 0 errors, zero external crates in `Cargo.toml`, every `.rs` file `<= 350` lines.
- `python3 reconstructed/imagej/tests/oracle_diff.py --deep` — 100% pass against cached `/usr/share/java/ij.jar` oracle outputs.
- `python3 .agents/scripts/visual_diff.py` on main (`609x78`) and image (`266x277`) modes — exact geometry & low MAE + inspected contact-sheet PNG.
