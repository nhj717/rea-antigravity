# ImageJ 1.54g Pure-Rust GUI Specification

Native Linux GTK3 + GDK + Cairo + Pango frontend loaded strictly via runtime `dlopen`/`dlsym` (`libgtk-3.so.0`, `libgdk-3.so.0`, `libglib-2.0.so.0`, `libgobject-2.0.so.0`, `libcairo.so.2`, `libpango-1.0.so.0`, `libpangocairo-1.0.so.0`). Zero external Rust crates.
Visual ground truth: `docs/re/imagej/ref_imagej_main.png` and `docs/re/imagej/ref_imagej_with_image.png`.

## 1. Visual Theme, Palette & Typography

- **Window & Panel Background**: `#EDEDED` (`rgb(237, 237, 237)`)
- **Menu / Button Highlight & Active Bevel**: `#FFFFFF` / `#F4F4F4` top-left bevel; `#B8B8B8` / `#808080` bottom-right bevel; `#E4E4E4` hover / `#CCCCCC` pressed/selected toolbar slot background
- **Menu Bar Bottom Divider & Borders**: `1px` solid `#B8B8B8`
- **Text Foreground**: `#000000` (active), `#7A7A7A` (disabled)
- **Red Dropdown Triangle & More-Tools (`>>`) Accent**: `#990000` / `#A00000`
- **Progress Bar**: Background `#E4E4E4`, 1px `#808080`/`#FFFFFF` inset border, fill `#000080` or classic ImageJ blue `#336699`
- **Font**: System Sans (`Sans 9.5pt` / `12px` for menu, toolbar `Dev`, status bar, and image subtitle header; `Monospace 10pt` for Macro Editor / Log / Results when monospaced)

## 2. Main `ImageJ` Window (`609 x 78` Content Geometry)

Exact vertical stack inside a non-resizable (width-fixed) top-level `GtkWindow` (`title = "ImageJ"`):

1. **Menu Bar (`609 x 27`, `y = 0..26`)**:
   - Horizontal menu strip (`#EDEDED` bg, `1px` `#B8B8B8` bottom rule).
   - 7 left-aligned top menus: `File`, `Edit`, `Image`, `Process`, `Analyze`, `Plugins`, `Window`.
   - 1 right-aligned top menu: `Help` (flush right with ~12px padding).
   - Populates all 129 hardcoded items (`Menus.addMenuBar`) and 378 `IJ_Props.txt` submenu entries, displaying right-aligned shortcut hints (`Ctrl+O`, `[C]`, etc.).
   - Dynamic `Window` menu appends open image & auxiliary window titles; `File > Open Recent` tracks recent paths.

2. **Toolbar (`609 x 31`, `y = 27..57`)**:
   - Cairo `GtkDrawingArea` (`609 x 31`), rendering `20` visible buttons (`BUTTON_WIDTH = 30`, `SIZE = 28`, `BUTTON_HEIGHT = 31`) separated by a `GAP_SIZE = 9` vertical divider gap after slot `11` (`12 * 30 + 9 + 8 * 30 = 609 px`).
   - Slot layout (matching `ref_imagej_main.png` left-to-right):
     - `0`: Rectangle / Rounded Rect / Rotated Rect (red dropdown arrow)
     - `1`: Oval / Elliptical / Selection Brush (red dropdown arrow)
     - `2`: Polygon
     - `3`: Freehand
     - `4`: Straight Line / Segmented Line / Freehand Line / Arrow (red dropdown arrow)
     - `5`: Angle
     - `6`: Multi-point / Point (red dropdown arrow)
     - `7`: Wand (tracing)
     - `8`: Text (`A`)
     - `9`: Magnifying Glass (red dropdown arrow)
     - `10`: Scrolling Hand
     - `11`: Color Picker / Dropper (red dropdown arrow)
     - *[9px gap w/ 1px etched vertical divider]*
     - `12`: `Dev` Developer Menu tool (red dropdown arrow)
     - `13`: Paintbrush
     - `14`: Flood Fill
     - `15`: Arrow tool
     - `16..18`: 3 spare custom macro tool slots (blank until installed)
     - `19`: `>>` More Tools menu button (double red chevron `C900T0d18>T6d18>`)
   - **Icon Vector DSL Interpreter**: Parses ImageJ's icon string commands (`C<rgb>`, `L<x1><y1><x2><y2>`, `R<x><y><w><h>`, `F<x><y><w><h>`, `O<x><y><w><h>`, `o<x><y><w><h>`, `D<x><y>`, `P<pts>0`, `T<x><y><sz><ch>`, `B<xy>`, `G<pts>`) onto a `16x16` / `28x28` Cairo surface.
   - **Interaction**: Single-click selects tool; right-click or long-click (`>300ms`) on slots with red dropdown triangles opens tool-variant popup menu; double-click (`<=650ms`) opens the tool's options dialog (`ArrowToolOptions`, `PointToolOptions`, `WandToolOptions`, `RectToolOptions`, `LineWidthAdjuster`, `ColorPicker`, `Fonts`).

3. **Status Bar (`609 x 20`, `y = 58..77`)**:
   - `#EDEDED` bg. Left region (`x = 4..488`): single-line status readout (startup: `ImageJ 1.54g; Rust <ver> [64-bit]; <N> commands; <M> macros`; hover/drag on image: `x=<x>, y=<y>, value=<v>`, or active ROI bounds `x=.., y=.., w=.., h=..`).
   - Right region (`x = 489..608`, `120 x 20`): Cairo `ProgressBar` drawing fractional progress (`0.0..1.0`) or hidden/idle state.

## 3. Image Window (`ImageWindow` & `StackWindow`)

Visual reference: `ref_imagej_with_image.png` (`256x256` 8-bit image -> `266 x 277` content geometry).

- **Geometry**: Content width = `display_w + 10` (min width `160`), content height = `display_h + 21` (plus `18px` per `ScrollbarWithLabel` row for stacks/hyperstacks: `c`, `z`, `t`).
- **Subtitle Header Bar (`y = 0..15`, height `16px`)**: `#EDEDED` background, text at `(5, 2)`:
  - Single image: `<W>x<H> pixels; <type>; <mem>` (e.g. `256x256 pixels; 8-bit; 64K`, `16-bit`, `32-bit`, `RGB`).
  - Stack/Hyperstack: `<slice>/<total> (<label>); <W>x<H> pixels; <type>; <mem>`.
  - Calibrated spatial units replace `pixels` with `<scaledW>x<scaledH> <unit> (<W>x<H>)`.
- **Insets**: `5px` `#EDEDED` border on left (`x = 0..4`), right (`x = display_w+5..display_w+9`), and bottom (`y = display_h+16..display_h+20`).
- **ImageCanvas (`display_w x display_h` at `(5, 16)`)**:
  - Renders `Cairo::ImageSurface` (`FORMAT_ARGB32`) from active slice `ImageProcessor` + `LUT` + B&C `[min, max]` + threshold overlay (`Red`, `Black & White`, `Over/Under`).
  - Zoom levels: ImageJ standard magnification steps (`1/32` .. `32x`), centered on cursor on `+`/`-` or scroll wheel or Magnifier click (`Left` zoom in, `Right`/`Alt` zoom out).
  - Pan: `Hand` tool drag or `Space` + left-drag adjusts `src_rect` viewport.
  - ROI Overlay & Handles: Draws active ROI in yellow (`#FFFF00`, `1px` or `stroke_width`), `7x7` white/black corner/vertex square handles (interactive drag-resize and whole-ROI drag-move), plus `Overlay` items.
  - Right-click Context Popup (`popup01..popup11`): `Show Info...`, `Properties...`, `Rename...`, `Measure`, `Histogram`, `Duplicate Image...`, `Original Scale`, `---`, `Record...`, `Find Commands...`, `Capture Screen`.
- **StackWindow Controls**: `ScrollbarWithLabel` per active axis (`C`, `Z`, `T`) with play/pause toggle button (`>` / `||`) and mouse-wheel slice scrolling.

## 4. Essential Dialogs & Auxiliary Windows

All dialogs use native GTK3 windows/dialogs sharing the `#EDEDED` classic desktop styling:

1. **`NewImage` (`File > New > Image...`, `[n]`)**: Name (`Untitled`), Type (`8-bit`, `16-bit`, `32-bit`, `RGB`), Fill with (`Black`, `White`, `Ramp`, `Random`), Width, Height, Slices -> creates `ImagePlus` + `ImageWindow`.
2. **`ContrastAdjuster` (`Ctrl+Shift+C` / `[C]`)**: Cairo histogram (`256x128`) with overlaid B&C transfer ramp line, 4 range sliders (`Minimum`, `Maximum`, `Brightness`, `Contrast`), readout labels, and buttons (`Auto`, `Reset`, `Set`, `Apply`). Supports `Window/Level` and `Color Balance` modes.
3. **`ThresholdAdjuster` (`[T]`)**: Cairo histogram with red/B&W threshold band, `Lower`/`Upper` sliders, `Method` dropdown (all 17 `AutoThresholder` methods), display mode dropdown (`Red`, `B&W`, `Over/Under`), checkboxes (`Dark background`, `Stack histogram`, `Raw values`), and buttons (`Auto`, `Apply`, `Reset`, `Set`).
4. **`RoiManager` (`Analyze > Tools > ROI Manager...`)**: Scrolled list of named ROIs + right column buttons (`Add [t]`, `Update`, `Delete`, `Rename...`, `Measure`, `Deselect`, `Properties...`, `Flatten [F]`, `More >>`) + bottom checkboxes (`Show All`, `Labels`).
5. **`ResultsTable` & `Log` (`TextWindow`)**: `GtkTreeView` / `TextCanvas` tabular grid for `Results` (columns auto-sized, row selection, `File > Save As...`, `Edit > Clear/Copy`, `Results > Summarize/Set Measurements...`) and scrollable `GtkTextView` for `Log`.
6. **`HistogramWindow` (`Ctrl+H`) & `PlotWindow` (`Ctrl+K`)**: Cairo plot canvas with tick marks, axis labels, stats summary (`Count`, `Mean`, `StdDev`, `Min`, `Max`, `Mode`), and action buttons (`List`, `Copy`, `Log`, `Live`).
7. **`CommandFinder` (`[l]`)**: Search entry with incremental substring/wildcard filter over all 378+ commands showing `Command | Menu Path | Shortcut`, plus `Run` & `Close` buttons (double-click runs command).
8. **`AboutBox` (`Help > About ImageJ...`)**: Branded dialog showing `ImageJ 1.54g (Pure-Rust Reconstruction)`, memory stats, and OK button.
9. **`GenericDialog` / `NonBlockingGenericDialog`**: Reusable GTK3 grid builder supporting `addStringField`, `addNumericField`, `addCheckbox`, `addChoice`, `addSlider`, `addMessage`, `addRadioButtonGroup`, `addDirectoryOrFileField`, `addPreviewCheckbox` (with live `DialogListener` callback), `OK` / `Cancel` / `Help`.
