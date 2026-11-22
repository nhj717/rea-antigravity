# ImageJ 1.54g (`/usr/share/java/ij.jar`) — Exhaustive RE Catalog Summary

## Version & Artifact Metadata
- **JAR Path**: `/usr/share/java/ij.jar` (symlink target: `/usr/share/java/ij-1.52i.jar`)
- **Launcher Wrapper**: `/usr/bin/imagej` (Debian bash wrapper invoking `ij.ImageJ`)
- **ImageJ Version (`ij.ImageJ.VERSION`)**: `1.54g` (Build: ``)
- **Main-Class**: `ij.ImageJ` (`public static void main(String[])`)
- **JAR Manifest**:
```
Manifest-Version: 1.0
Ant-Version: Apache Ant 1.10.15
Created-By: 21.0.10-ea+4-Ubuntu-1 (Ubuntu)
Main-Class: ij.ImageJ
```

## Exhaustive Counts
- **Top-level `.class` files**: **387**
- **Inner/Anonymous `.class` files**: **78**
- **Total `.class` files parsed**: **465**
- **Total fields (all classes)**: **6661**
- **Total methods/constructors (all classes)**: **8322**
- **Bundled non-class resource files**: **31**

## Package Breakdown & Catalog Index

| Catalog File | Packages | Top-Level | Inner | Total Fields | Total Methods |
|---|---|---:|---:|---:|---:|
| [`pkg_ij.md`](./pkg_ij.md) | `ij` | 19 | 5 | 482 | 866 |
| [`pkg_process.md`](./pkg_process.md) | `ij.process` | 35 | 2 | 463 | 1016 |
| [`pkg_io.md`](./pkg_io.md) | `ij.io` | 21 | 4 | 431 | 393 |
| [`pkg_gui.md`](./pkg_gui.md) | `ij.gui` | 52 | 20 | 1268 | 1862 |
| [`pkg_measure.md`](./pkg_measure.md) | `ij.measure` | 8 | 3 | 280 | 274 |
| [`pkg_macro.md`](./pkg_macro.md) | `ij.macro` | 15 | 0 | 468 | 614 |
| [`pkg_plugin.md`](./pkg_plugin.md) | `ij.plugin` | 147 | 25 | 1739 | 1733 |
| [`pkg_plugin_filter.md`](./pkg_plugin_filter.md) | `ij.plugin.filter` | 44 | 5 | 729 | 548 |
| [`pkg_plugin_frame_tool.md`](./pkg_plugin_frame_tool.md) | `ij.plugin.frame`, `ij.plugin.tool` | 32 | 11 | 708 | 779 |
| [`pkg_text_util.md`](./pkg_text_util.md) | `ij.text`, `ij.util` | 14 | 3 | 93 | 237 |
| **TOTAL** | **12 packages** | **387** | **78** | **6661** | **8322** |

### Per-Package Exact Class Counts (12 Packages)

| Package | Top-Level Classes | Inner Classes | Total `.class` |
|---|---:|---:|---:|
| `ij` | 19 | 5 | 24 |
| `ij.gui` | 52 | 20 | 72 |
| `ij.io` | 21 | 4 | 25 |
| `ij.macro` | 15 | 0 | 15 |
| `ij.measure` | 8 | 3 | 11 |
| `ij.plugin` | 147 | 25 | 172 |
| `ij.plugin.filter` | 44 | 5 | 49 |
| `ij.plugin.frame` | 24 | 9 | 33 |
| `ij.plugin.tool` | 8 | 2 | 10 |
| `ij.process` | 35 | 2 | 37 |
| `ij.text` | 4 | 0 | 4 |
| `ij.util` | 10 | 3 | 13 |

## Companion Ground-Truth Documents
- [`commands_and_menus.md`](./commands_and_menus.md) — Complete menu tree, submenus, shortcuts, popup menu, and command-to-plugin mapping from `IJ_Props.txt` + `ij.Menus`.
- [`macro_functions.md`](./macro_functions.md) — Complete macro language specification: tokens, keywords, function IDs, all built-in functions & namespaces from `functions.html` + `ij.macro.MacroConstants`.
- [`algorithms_and_formats.md`](./algorithms_and_formats.md) — Exact constants, enums, equations, file formats, toolbars, LUTs, and measurement bitmasks.
- [`IJ_Props.txt`](./IJ_Props.txt) — Raw extracted ImageJ properties file.
- [`functions.html`](./functions.html) — Raw extracted built-in macro functions reference.
- [`ref_imagej_main.png`](./ref_imagej_main.png) — Reference main ImageJ toolbar window capture.
- [`ref_imagej_with_image.png`](./ref_imagej_with_image.png) — Reference ImageJ image window (256x256 gradient TIFF) capture.

## CLI Entrypoints
### 1. `/usr/bin/imagej` (Debian Shell Wrapper)
Invokes `$JAVA_HOME/bin/java -mx${mem}m ${jni} ${modules} ij.ImageJ -ijpath ${ij_user_path} -port${count} ${images} ${macrocmd} ${macroargs}`.

Supported wrapper flags:
- `-h`: Print help and options
- `-o`: Open images in an existing ImageJ panel if one exists
- `-p <N>`: Open images/commands in existing ImageJ panel number `<N>` (via socket lockfile port)
- `-x <MB>`: Set JVM max heap memory (`-mx<MB>m`)
- `-c`: Enable plugin compilation within ImageJ
- `-d`: Use development version
- `-v` / `-vv` / `-vvv`: Increase verbosity
- `-i <image>`: Specify input image
- `-b <macro>`: Run macro in batch mode without graphics window (`-batch`)
- `-m <macro>`: Run macro (`-macro`)
- `-e '<Macro Code>'`: Execute inline macro code (`-eval`)
- `-r '<Menu Command>'`: Run menu command (`-run`)

### 2. `ij.ImageJ.main(String[] args)` (Java Entrypoint)
Recognized JVM arguments (extracted from `ij/ImageJ.class` constant pool & `main`):
- `-ijpath <path>`: Set ImageJ home/plugins directory
- `-port<N>`: Single-instance socket port (`-port0` disables socket listener)
- `-macro <path> [arg]`: Run macro file
- `-batch <path> [arg]`: Run macro headlessly (`NO_SHOW`, exits on completion)
- `-batchnoexit <path> [arg]`: Run batch macro without calling `System.exit`
- `-eval '<code>'`: Evaluate inline macro string
- `-run '<command>'`: Run ImageJ menu command
- `-debug`: Enable `IJ.debugMode`
- `-noextend`: Do not extend macro functions
- `<file1> <file2> ...`: Open image/macro/text files directly

## Reference Window Geometry (`xvfb-run` + `xwininfo` + `xwd`)
- **Main `ImageJ` Window (`ref_imagej_main.png`)**: `609 x 78` content geometry (`+528+0`)
  - Menu bar (`XMenuBarPeer`): `609 x 27` at `(+0, +0)`
  - Toolbar (`Toolbar` / `XCanvasPeer`): `609 x 31` at `(+0, +27)`
  - Status bar (`XPanelPeer`): `609 x 20` at `(+0, +58)`, containing `ProgressBar` (`120 x 20` at `(+489, +0)`)
- **`ImageWindow` (`ref_imagej_with_image.png`, 256x256 8-bit TIFF)**: `266 x 277` content geometry (`+528+83`)
  - Subtitle/header info bar (`256x256 pixels; 8-bit; 64K`): `16 px` height (`y = 0..15`), background `#EDEDED` (`rgb(237, 237, 237)`)
  - `ImageCanvas` (`XCanvasPeer`): `256 x 256` at offset `(+5, +16)` (5 px left/right/bottom margins)

## Bundled JAR Resources (31 non-class files)

- `IJ_Props.txt`
- `META-INF/MANIFEST.MF`
- `about.jpg`
- `functions.html`
- `macros/AddParticles.txt`
- `macros/Circle_Tool.txt`
- `macros/CommandFinderTool.txt`
- `macros/ConvertStackToBinary.txt`
- `macros/DeveloperMenuTool.txt`
- `macros/Filter_Plugin.src`
- `macros/FloodFillTool.txt`
- `macros/InvertAllLuts.txt`
- `macros/LUTMenuTool.txt`
- `macros/Label_Tool.txt`
- `macros/MagicMontageTools.txt`
- `macros/MeasureStack.txt`
- `macros/MoveSelection.txt`
- `macros/My_Plugin.src`
- `macros/Overlay Editing Tools.txt`
- `macros/Plugin_Frame.src`
- `macros/Prototype_Tool.src`
- `macros/RoiMenuTool.txt`
- `macros/Search.txt`
- `macros/ShowAllLuts.txt`
- `macros/SmoothWandTool.txt`
- `macros/SprayCanTool.txt`
- `macros/StacksMenuTool.txt`
- `macros/StartupMacros.txt`
- `macros/TimeStamp.ijm`
- `macros/TurtleGraphics.ijm`
- `microscope.gif`
