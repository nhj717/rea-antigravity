# ImageJ 1.54g Pure-Rust Reconstruction Specification

Target workspace: `reconstructed/imagej/` (`Cargo.toml` with `edition = "2021"`, **zero external crates**, `rustc 1.100.0` offline).
Reference oracle: `/usr/share/java/ij.jar` (`ij.ImageJ`, `1.54g`) and `/usr/bin/imagej` wrapper.
Hard modularity rule: every `.rs` source file strictly `<= 350` lines; no `git init`.

## 1. Complete 12-Package Java-to-Rust Module Mapping

| Java Package (`ij.jar` Classes) | Rust Module(s) (`reconstructed/imagej/src/`) | Key Responsibilities |
|---|---|---|
| `ij` (19 + 5) | `core/image_plus.rs`, `core/stack.rs`, `core/composite.rs`, `core/lut.rs`, `core/prefs.rs`, `core/undo.rs`, `core/context.rs`, `core/window_mgr.rs`, `commands/menus.rs` | `ImagePlus`, `ImageStack`, `VirtualStack`, `CompositeImage`, `LookUpTable`, `Prefs`, `Undo`, `IJ`, `Executer`, `Menus`, `WindowManager`, `OtherInstance` socket lock |
| `ij.process` (35 + 2) | `core/processor.rs`, `core/byte_proc.rs`, `core/short_proc.rs`, `core/float_proc.rs`, `core/color_proc.rs`, `core/blitter.rs`, `core/converter.rs`, `core/polygon_filler.rs`, `core/flood_filler.rs`, `process/auto_threshold.rs`, `process/stats.rs`, `process/ellipse_fitter.rs`, `process/fht.rs` | `ImageProcessor` trait/enum + 8/16/32/RGB processors, `Blitter` (15 modes), `TypeConverter`/`ImageConverter`/`StackConverter`, `ColorSpaceConverter`, `MedianCut`, `AutoThresholder`, `ImageStatistics`, `FHT` |
| `ij.io` (21 + 4) | `io/file_info.rs`, `io/tiff_dec.rs`, `io/tiff_enc.rs`, `io/roi_io.rs`, `io/image_io.rs`, `io/raw_text.rs`, `io/opener.rs`, `io/zlib_ffi.rs` | `FileInfo`, `TiffDecoder`/`TiffEncoder` (`IJIJ` metadata), `RoiDecoder`/`RoiEncoder`, `Opener`, `FileOpener`/`FileSaver`, `ImageReader`/`ImageWriter`, `BitBuffer`, `RandomAccessStream` |
| `ij.gui` (52 + 20) | `roi/mod.rs`, `roi/shapes.rs`, `roi/polygon.rs`, `roi/shape_roi.rs`, `roi/overlay.rs`, `roi/wand.rs`, `gui/toolbar.rs`, `gui/image_window.rs`, `gui/canvas.rs`, `gui/generic_dialog.rs`, `gui/plot.rs`, `gui/histogram_win.rs` | `Roi` hierarchy (Rect, RoundedRect, RotatedRect, Oval, Ellipse, Polygon, Freehand, Line, Arrow, Point, Text, Image, ShapeRoi), `Overlay`, `Wand`, `Toolbar`, `ImageWindow`/`StackWindow`, `ImageCanvas`, `GenericDialog`, `Plot`/`PlotWindow`, `HistogramWindow` |
| `ij.measure` (8 + 3) | `measure/mod.rs`, `measure/calibration.rs`, `measure/results_table.rs`, `measure/curve_fitter.rs`, `measure/minimizer.rs`, `measure/spline.rs` | `Measurements` bitmask, `Calibration` (spatial + density), `ResultsTable`, `CurveFitter` (25 models), `Minimizer` (Nelder-Mead), `SplineFitter` |
| `ij.macro` (15 + 0) | `macro_lang/tokens.rs`, `macro_lang/lexer.rs`, `macro_lang/parser.rs`, `macro_lang/vm.rs`, `macro_lang/builtins_void.rs`, `macro_lang/builtins_num.rs`, `macro_lang/builtins_str.rs`, `macro_lang/builtins_arr.rs`, `macro_lang/namespaces.rs`, `macro_lang/macro_opts.rs` | `Tokenizer`, `Program`, `Interpreter`, `Functions`, `MacroConstants` (255 IDs), 15 keywords, 210 built-ins + 17 namespaces (687 signatures), macro options parser |
| `ij.plugin` (147 + 25) | `commands/mod.rs`, `commands/file_cmds.rs`, `commands/edit_cmds.rs`, `commands/image_cmds.rs`, `commands/stack_cmds.rs`, `commands/color_cmds.rs`, `commands/analyze_cmds.rs`, `commands/lut_loader.rs`, `commands/roi_ops.rs`, `io/extra_formats.rs`, `process/fft_ops.rs`, `process/geom.rs` | Registry for `IJ_Props.txt` commands (`Commands`, `Duplicator`, `Resizer`, `Scaler`, `ChannelSplitter`, `RGBStackMerge`, `ZProjector`, `ImageCalculator`, `ContrastEnhancer`, `LutLoader`, `Histogram`, `Profiler`, `Selection`, `OverlayCommands`, `GelAnalyzer`, `BatchProcessor`, BMP/GIF/FITS/PGM/DICOM/AVI/ZIP) |
| `ij.plugin.filter` (44 + 5) | `process/filters.rs`, `process/convolver.rs`, `process/rank_filters.rs`, `process/gaussian.rs`, `process/math_ops.rs`, `process/binary.rs`, `process/edm.rs`, `process/max_finder.rs`, `process/bg_sub.rs`, `measure/analyzer.rs`, `measure/particle_analyzer.rs` | `GaussianBlur`, `Convolver`, `RankFilters`, `UnsharpMask`, `Filters`, `Shadows`, `ImageMath`, `Binary`, `EDM` (distance/ultimate pts/watershed/voronoi), `MaximumFinder`, `BackgroundSubtracter`, `Analyzer`, `ParticleAnalyzer`, `ThresholdToSelection`, `Rotator`, `Translator`, `Transformer` |
| `ij.plugin.frame` (24 + 9) | `gui/dialogs/contrast.rs`, `gui/dialogs/threshold.rs`, `gui/dialogs/roi_manager.rs`, `gui/dialogs/channels.rs`, `gui/dialogs/color_picker.rs`, `gui/dialogs/line_width.rs`, `gui/dialogs/editor.rs`, `gui/dialogs/recorder.rs`, `gui/dialogs/fitter_win.rs` | `ContrastAdjuster`, `ThresholdAdjuster`, `ColorThresholder`, `RoiManager`, `Channels`, `ColorPicker`, `LineWidthAdjuster`, `PasteController`, `Editor`, `Recorder`, `Fitter`, `SyncWindows`, `MemoryMonitor`, `Commands` |
| `ij.plugin.tool` (8 + 2) | `gui/tools.rs`, `roi/brush.rs` | `PlugInTool`, `ArrowTool`, `BrushTool`, `OverlayBrushTool`, `PixelInspectionTool`/`PixelInspector`, `RoiRotationTool`, `MacroToolRunner` |
| `ij.text` (4 + 0) | `gui/text_window.rs`, `measure/text_table.rs` | `TextWindow`, `TextPanel`, `TextCanvas` (Results, Log, macro editor/output views, TSV/CSV export) |
| `ij.util` (10 + 3) | `core/util.rs` | `Tools`, `StringSorter`, `WildcardMatch`, `FloatArray`, `ArrayUtil`, `DicomTools`, `IJMath`, `ThreadUtil` (std `thread::scope` pool) |

Entrypoints: `src/main.rs` (dispatches headless vs GTK3 GUI + single-instance socket), `src/cli.rs` (CLI argument parser).
FFI bindings: `src/gui/ffi_gtk.rs`, `src/gui/ffi_gdk_cairo.rs`, `src/gui/dlopen.rs` (runtime `dlopen`/`dlsym` via `libc` symbol lookup through raw `extern "C" fn` declarations to `libdl.so.2`, `libgtk-3.so.0`, `libgdk-3.so.0`, `libglib-2.0.so.0`, `libgobject-2.0.so.0`, `libcairo.so.2`, `libpango-1.0.so.0`, and optional `libz.so.1` / `libjpeg.so.8`).

## 2. CLI Flag Parity

### Wrapper Mode (`/usr/bin/imagej`) & Direct `ij.ImageJ` Mode
- `-h` / `--help`: Print ImageJ wrapper/CLI help and exit 0.
- `-o`: Open subsequent image paths in an existing running ImageJ instance (Unix/TCP socket on port `DEFAULT_PORT = 52778` + `~/.imagej/` lockfile).
- `-p <N>`: Target existing instance port offset `<N>`; `-port<N>` (`-port0` disables listener).
- `-x <MB>`, `-c`, `-d`, `-v` / `-vv` / `-vvv`: Accepted for wrapper parity (heap limit informational/no-op in native Rust, verbosity sets log level).
- `-ijpath <path>`: Override ImageJ home / plugins / macros / `IJ_Prefs.txt` directory.
- `-i <image>` or positional `<file1> <file2> ...`: Open images (`.tif`, `.png`, `.jpg`, `.gif`, `.bmp`, `.pgm`, `.fits`, `.dcm`, `.avi`, `.zip`, `.raw`, `.txt`, `.roi`, `.lut`) or macros (`.ijm`, `.txt`).
- `-b <macro> [arg]` / `-batch <path> [arg]`: Headless batch execution (`Interpreter` with `batchMode = true`, no GUI window, exits 0 on completion or non-zero on macro error).
- `-batchnoexit <path> [arg]`: Run headless batch macro without immediate process exit.
- `-m <macro> [arg]` / `-macro <path> [arg]`: Open GUI (unless headless) and execute macro file with `getArgument()`.
- `-e '<code>'` / `-eval '<code>'`: Evaluate inline macro string.
- `-r '<cmd>'` / `-run '<cmd>'`: Execute registered ImageJ menu command string.
- `-debug`, `-noextend`: Enable `IJ.debugMode` (`TiffDecoder` tag dumps, etc.) / skip macro extension registration.

## 3. File Format Specifications

1. **TIFF (`TiffDecoder` / `TiffEncoder`)**:
   - Byte orders `II` (`0x4949` LE) and `MM` (`0x4D4D` BE) + magic `42` (`0x002A`); IFD chains for 2D/3D/hyperstacks.
   - Tags: `254..347` (`IMAGE_WIDTH`, `IMAGE_LENGTH`, `BITS_PER_SAMPLE`, `COMPRESSION` `1`=none/`2`=LZW?/`3`=LZW+diff/`4`=JPEG/`5`=PackBits/`6`=ZIP/`7`=ZIP+diff, `PHOTO_INTERP`, `IMAGE_DESCRIPTION`, `STRIP_OFFSETS`, `SAMPLES_PER_PIXEL`, `ROWS_PER_STRIP`, `STRIP_BYTE_COUNT`, `X/Y_RESOLUTION`, `PLANAR_CONFIGURATION`, `RESOLUTION_UNIT`, `PREDICTOR`, `COLOR_MAP`, `SAMPLE_FORMAT`, `META_DATA_BYTE_COUNTS=50838`, `META_DATA=50839`).
   - ImageJ `ImageDescription` key=value header (`ImageJ=1.54g\nimages=...\nchannels=...\nslices=...\nframes=...\nhyperstack=true\nmode=...\nmin=...\nmax=...`) and `IJIJ` (`0x494A494A`) metadata blocks: `info`, `labl`, `rang`, `luts`, `plot`, `roi `, `over`, `prop`.
2. **ROI (`.roi` & `.zip` ROI sets)**:
   - Magic `Iout` (`0..3`), `64`-byte header (`VERSION_OFFSET=4`, `TYPE=6` `[0..10]`, `TOP/LEFT/BOTTOM/RIGHT=8..14`, `N_COORDINATES=16`, `X1/Y1/X2/Y2` or `XD/YD/WIDTHD/HEIGHTD=18..30`, `STROKE_WIDTH=34`, `SHAPE_ROI_SIZE=36`, `STROKE_COLOR=40`, `FILL_COLOR=44`, `SUBTYPE=48` `[1=TEXT,2=ARROW,3=ELLIPSE,4=IMAGE,5=ROTATED_RECT]`, `OPTIONS=50`, `ARROW_STYLE/POINT_TYPE=52`, `ARROW_HEAD_SIZE=53`, `ROUNDED_RECT_ARC_SIZE=54`, `POSITION=56`, `HEADER2_OFFSET=60`).
   - Big-endian relative `i16` coordinate arrays at offset `64` (plus optional float coords when `SUB_PIXEL_RESOLUTION=128`), followed by `64`-byte `HEADER2` (`C/Z/T_POSITION`, `NAME_OFFSET/LENGTH`, `OVERLAY_LABEL_COLOR/FONT_SIZE`, `GROUP`, `FLOAT_STROKE_WIDTH`, `ROI_PROPS`, `COUNTERS`).
   - `.zip` archives (`ZIP_ARCHIVE`) store multiple `.roi` entries decoded/encoded via Store/Deflate (`libz.so.1` or pure-Rust RFC 1951 deflate/inflate).
3. **Other Image & Table Formats**:
   - **PNG** (pure-Rust chunk parser/writer + zlib via `libz.so.1` or pure-Rust deflate), **JPEG** (`libjpeg.so.8` via `dlopen`), **GIF** (pure-Rust LZW + `NeuQuant`), **BMP** (`BMPDecoder`/`BMP_Writer`), **PGM/PNM** (`P2`/`P5`/`P6`), **FITS** (`FitsDecoder`/`FITS_Writer`), **DICOM** (`DicomDecoder` + `DicomDictionary`), **Raw** (`ImageReader` 8/16/32/64/RGB/planar/offset/gap/endian), **Text Image** (`TextReader`/TSV), **LUT** (`768`-byte binary RGB planar & 256x3 ASCII text + 15 built-ins incl. 32-pt interpolated `fire` & `ice`), **Results CSV/TSV** (`ResultsTable`).

## 4. Algorithm Parity Specifications

- **Pixel Buffers & Display**: `ByteProcessor` (`u8`), `ShortProcessor` (`u16` with `0..65535`, signed-16 calibration offset `-32768`), `FloatProcessor` (`f32`), `ColorProcessor` (`u32` `0xAARRGGBB`). Display mapping uses `min`/`max` linear clamp (`255.0 * (v - min) / (max - min)`) + 256-entry `LUT`.
- **Auto-Threshold (`AutoThresholder`)**: Exact port of all 17 histogram methods (`Default`/`IJDefault`, `Huang`, `Intermodes`, `IsoData`, `IJ_IsoData`, `Li`, `MaxEntropy`, `Mean`, `MinError`, `Minimum`, `Moments`, `Otsu`, `Percentile`, `RenyiEntropy`, `Shanbhag`, `Triangle`, `Yen`) over 256-bin histograms (or 16-bit mapped histograms).
- **Measurements & Particle Analysis**:
  - `Measurements` bitmask `0x00000001..0x00800000` (`ALL_STATS = 0x000FEAFF`).
  - `ImageStatistics`: `area`, `mean`, `std_dev`, `mode`, `min`, `max`, `centroid`, `center_of_mass`, `perimeter`, `bounding_rect`, `ellipse` (`EllipseFitter` 2nd-order moments `major`, `minor`, `angle`), `circularity` (`4*pi*area/perim^2`), `feret` (rotating calipers `Feret`, `FeretAngle`, `MinFeret`, `FeretX`, `FeretY`), `int_den`, `raw_int_den`, `median`, `skewness`, `kurtosis`, `area_fraction`, `solidity`, `aspect_ratio`, `roundness`.
  - `ParticleAnalyzer`: threshold/mask scan, 4- or 8-connected flood/wand boundary trace (`Wand`), size/circularity filter, hole inclusion/exclusion, `ResultsTable` population, `Overlay`/ROI Manager export, summary row.
- **Filters, Morphology, FFT & Math**:
  - `GaussianBlur` (exact sigma-to-kernel truncation `k = ceil(sigma * sqrt(-2*ln(0.002)))` separable 1D), `Convolver` (text/array kernel + normalize), `RankFilters` (circular mask radius `r`, histogram/fast median, mean, min, max, variance, despeckle, remove outliers/NaNs, top hat), `UnsharpMask`, `BackgroundSubtracter` (rolling ball / sliding paraboloid), `Binary` (erode/dilate/open/close/median/outline/fill holes/Zhang-Suen skeletonize), `EDM` (8-point Euclidean distance map, ultimate eroded points, Meyer watershed, Voronoi), `MaximumFinder` (prominence-based maxima + segmented particles), `FHT` (radix-2 Fast Hartley Transform, power spectrum log magnitude, bandpass, swap quadrants, FD math), `ImageMath` (19 unary/binary ops + expression evaluator), `ImageCalculator` (Add/Sub/Mul/Div/AND/OR/XOR/Min/Max/Diff/Avg/Copy/Transparent + 32-bit float option), `ZProjector` (Avg, Max, Min, Sum, StdDev, Median).
- **Curve Fitting (`CurveFitter`)**: All 25 models (`0..24`), linear/polynomial QR/Gaussian elimination solver + `Minimizer` (Nelder-Mead simplex, `IterFactor = 500`) + `R^2` / `goodnessOfFit` + `SplineFitter` (natural cubic spline).

## 5. Macro Interpreter & Command Registry

- **Macro Engine (`ij.macro`)**:
  - Lexer/Tokenizer packing token tag (`TOK_MASK = 0xFFF`) and symbol/literal index (`<< 12`); `//` and `/* */` comments; string escapes; `PI`, `NaN`, `true`, `false`.
  - Bytecode/AST `Program` + stack-frame `Interpreter`: 15 keywords (`200..214`), `macro "Name" { ... }` blocks, user `function` definitions with local `var` scope & recursion, dynamic `newArray` / auto-expanding arrays, `for`/`while`/`do..while`/`if..else`/`break`/`continue`/`return`.
  - Built-in dispatch: 103 void (`300..403`), 60 numeric (`1000..1059`), 33 string (`2000..2032`), 8 array (`3000..3007`), 6 table/roi/prop/image/color (`4000..4005`) plus dot-namespace methods (`Array.*`, `Color.*`, `Dialog.*`, `File.*`, `Fit.*`, `IJ.*`, `Image.*`, `List.*`, `Math.*`, `Overlay.*`, `Plot.*`, `Property.*`, `Roi.*`, `RoiManager.*`, `Stack.*`, `String.*`, `Table.*` — 687 signatures).
  - Macro options string (`run("Cmd", "arg1=val flag ...")`): `GenericDialog` automatically consumes `Macro::getOptions()` in macro/batch mode without popping GTK windows.
- **Command Registry**: Compile-time static table generated from all 378 `IJ_Props.txt` command entries (33 groups), 129 `Menus` bar items, 25 `Ctrl` shortcuts, 34 single-key bracket shortcuts, and 11 right-click popup items, plus `StartupMacros.txt` & `plugins/` `.ijm` installation.

## 6. Differential Oracle Verification Plan (`tests/oracle_diff.py`)

- **Cache-First Oracle (`tests/ref_oracle_cache.json`)**:
  - Run `java -jar /usr/share/java/ij.jar -batch ...` ONCE per test case to record ground-truth numeric arrays, TIFF/PNG pixel checksums/MAEs, `ResultsTable` CSVs, macro stdout/logs, and `.roi` bytes into `tests/ref_oracle_cache.json`.
  - Subsequent `oracle_diff.py` invocations read the cache (zero JVM spawns unless `--refresh-cache` is passed) and execute `reconstructed/imagej/target/release/imagej -batch ...`.
- **CLI Modes**:
  - `--fast`: Smoke suite (~15 cases: CLI flags, 8/16/32/RGB New+Measure, 5 thresholds, Gaussian+FFT, TIFF/ROI roundtrip, core macro arithmetic/loops/arrays) — `< 5s`.
  - `--cat <io|roi|measure|process|macro|cli|commands>`: Category-scoped suite covering every algorithm/command group.
  - `--deep`: Exhaustive suite (~120+ cases: all 17 `AutoThresholder` methods, all 25 `CurveFitter` models, all 15 LUTs, all `ImageMath`/`Binary`/`EDM`/`RankFilters`/`FHT`/`ParticleAnalyzer` modes, multi-slice stacks, all 17 macro namespaces).
- **Tolerance Policy**: Exact byte/integer match for LUTs, `.roi`, `AutoThresholder`, `ResultsTable` counts, and macro strings; `<= 1e-5` relative / `<= 1 ULP` float tolerance for `f32`/`f64` statistics, `FHT`, `GaussianBlur`, and `CurveFitter`.
