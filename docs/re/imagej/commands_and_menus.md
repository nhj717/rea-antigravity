# ImageJ 1.54g — Complete Menus, Commands & Shortcuts Catalog

Ground-truth extraction from `ij/Menus.class` (`addMenuBar()` bytecode trace) and `IJ_Props.txt`.

- **Hardcoded `Menus.addMenuBar()` menu/item entries**: 129
- **Hardcoded `Menus.addMenuBar()` keyboard shortcuts**: 25
- **Total `IJ_Props.txt` command/property entries**: 378
- **`IJ_Props.txt` shortcuts (`[key]`)**: 34
- **Distinct `IJ_Props.txt` groups**: 33

## 1. Hardcoded Menu Bar Structure (`ij.Menus.addMenuBar()`)

| Top Menu | Item / Submenu | Shortcut | Command / Plugin Target | Kind |
|---|---|---|---|---|
| File | **Menu/Submenu: `File`** |  |  |  |
| File | **Menu/Submenu: `File>New`** |  |  |  |
| File | Open... | `Ctrl+O` | `ij.plugin.Commands("open")` | plugin |
| File | Open Next | `Ctrl+Shift+O` | `ij.plugin.NextImageOpener` | plugin |
| File | **Menu/Submenu: `File>Open Samples`** |  |  |  |
| File | --- |  |  | separator |
| File | Cache Sample Images  |  | `ij.plugin.URLOpener("cache")` | plugin |
| File | **Submenu: `Open Recent`** |  | (dynamic) | submenu |
| File | **Menu/Submenu: `File>Import`** |  |  |  |
| File | Image |  | `ij.plugin.SimpleCommands("showdirImage")` | plugin |
| File | Plugins |  | `ij.plugin.SimpleCommands("showdirPlugins")` | plugin |
| File | Macros |  | `ij.plugin.SimpleCommands("showdirMacros")` | plugin |
| File | LUTs |  | `ij.plugin.SimpleCommands("showdirLuts")` | plugin |
| File | ImageJ |  | `ij.plugin.SimpleCommands("showdirImageJ")` | plugin |
| File | temp |  | `ij.plugin.SimpleCommands("showdirTemp")` | plugin |
| File | Home |  | `ij.plugin.SimpleCommands("showdirHome")` | plugin |
| File | --- |  |  | separator |
| File | Close | `Ctrl+W` | `ij.plugin.Commands("close")` | plugin |
| File | Close All | `Ctrl+Shift+W` | `ij.plugin.Commands("close-all")` | plugin |
| File | Save | `Ctrl+S` | `ij.plugin.Commands("save")` | plugin |
| File | **Menu/Submenu: `File>Save As`** |  |  |  |
| File | Revert | `Ctrl+Shift+R` | `ij.plugin.Commands("revert")` | plugin |
| File | --- |  |  | separator |
| File | Page Setup... |  | `ij.plugin.filter.Printer("setup")` | plugin |
| File | Print... | `Ctrl+P` | `ij.plugin.filter.Printer("print")` | plugin |
| Edit | **Menu/Submenu: `Edit`** |  |  |  |
| Edit | Undo | `Ctrl+Z` | `ij.plugin.Commands("undo")` | plugin |
| Edit | --- |  |  | separator |
| Edit | Cut | `Ctrl+X` | `ij.plugin.Clipboard("cut")` | plugin |
| Edit | Copy | `Ctrl+C` | `ij.plugin.Clipboard("copy")` | plugin |
| Edit | Copy to System |  | `ij.plugin.Clipboard("scopy")` | plugin |
| Edit | Paste | `Ctrl+V` | `ij.plugin.Clipboard("paste")` | plugin |
| Edit | Paste Control... |  | `ij.plugin.frame.PasteController` | plugin |
| Edit | --- |  |  | separator |
| Edit | Clear |  | `ij.plugin.filter.Filler("clear")` | plugin |
| Edit | Clear Outside |  | `ij.plugin.filter.Filler("outside")` | plugin |
| Edit | Fill | `Ctrl+F` | `ij.plugin.filter.Filler("fill")` | plugin |
| Edit | Draw | `Ctrl+D` | `ij.plugin.filter.Filler("draw")` | plugin |
| Edit | Invert | `Ctrl+Shift+I` | `ij.plugin.filter.Filters("invert")` | plugin |
| Edit | --- |  |  | separator |
| Edit | **Menu/Submenu: `Edit>Selection`** |  |  |  |
| Edit | **Menu/Submenu: `Edit>Options`** |  |  |  |
| Image | **Menu/Submenu: `Image`** |  |  |  |
| Image | **Menu/Submenu: `Image>Type`** |  |  |  |
| Image | 8-bit |  | `ij.plugin.Converter("8-bit")` | checkbox |
| Image | 16-bit |  | `ij.plugin.Converter("16-bit")` | checkbox |
| Image | 32-bit |  | `ij.plugin.Converter("32-bit")` | checkbox |
| Image | 8-bit Color |  | `ij.plugin.Converter("8-bit Color")` | checkbox |
| Image | RGB Color |  | `ij.plugin.Converter("RGB Color")` | checkbox |
| Image | RGB Stack |  | `ij.plugin.Converter("RGB Stack")` | checkbox |
| Image | HSB Stack |  | `ij.plugin.Converter("HSB Stack")` | checkbox |
| Image | HSB (32-bit) |  | `ij.plugin.Converter("HSB (32-bit)")` | checkbox |
| Image | Lab Stack |  | `ij.plugin.Converter("Lab Stack")` | checkbox |
| Image | --- |  |  | separator |
| Image | **Menu/Submenu: `Image>Adjust`** |  |  |  |
| Image | Show Info... | `Ctrl+I` | `ij.plugin.ImageInfo` | plugin |
| Image | Properties... | `Ctrl+Shift+P` | `ij.plugin.filter.ImageProperties` | plugin |
| Image | **Menu/Submenu: `Image>Color`** |  |  |  |
| Image | **Menu/Submenu: `Image>Stacks`** |  |  |  |
| Image | **Menu/Submenu: `Image>Stacks>Animation_`** |  |  |  |
| Image | **Menu/Submenu: `Image>Stacks>Tools_`** |  |  |  |
| Image | **Menu/Submenu: `Image>Hyperstacks`** |  |  |  |
| Image | --- |  |  | separator |
| Image | Crop | `Ctrl+Shift+X` | `ij.plugin.Resizer("crop")` | plugin |
| Image | Duplicate... | `Ctrl+Shift+D` | `ij.plugin.Duplicator` | plugin |
| Image | Rename... |  | `ij.plugin.SimpleCommands("rename")` | plugin |
| Image | Scale... | `Ctrl+E` | `ij.plugin.Scaler` | plugin |
| Image | **Menu/Submenu: `Image>Transform`** |  |  |  |
| Image | **Menu/Submenu: `Image>Zoom`** |  |  |  |
| Image | **Menu/Submenu: `Image>Overlay`** |  |  |  |
| Image | --- |  |  | separator |
| Image | **Menu/Submenu: `Image>Lookup Tables`** |  |  |  |
| Process | **Menu/Submenu: `Process`** |  |  |  |
| Process | Smooth | `Ctrl+Shift+S` | `ij.plugin.filter.Filters("smooth")` | plugin |
| Process | Sharpen |  | `ij.plugin.filter.Filters("sharpen")` | plugin |
| Process | Find Edges |  | `ij.plugin.filter.Filters("edge")` | plugin |
| Process | Find Maxima... |  | `ij.plugin.filter.MaximumFinder` | plugin |
| Process | Enhance Contrast... |  | `ij.plugin.ContrastEnhancer` | plugin |
| Process | **Menu/Submenu: `Process>Noise`** |  |  |  |
| Process | **Menu/Submenu: `Process>Shadows`** |  |  |  |
| Process | **Menu/Submenu: `Process>Binary`** |  |  |  |
| Process | **Menu/Submenu: `Process>Math`** |  |  |  |
| Process | **Menu/Submenu: `Process>FFT`** |  |  |  |
| Process | **Menu/Submenu: `Process>Filters`** |  |  |  |
| Process | --- |  |  | separator |
| Process | **Menu/Submenu: `Process>Batch`** |  |  |  |
| Process | Image Calculator... |  | `ij.plugin.ImageCalculator` | plugin |
| Process | Subtract Background... |  | `ij.plugin.filter.BackgroundSubtracter` | plugin |
| Process | Repeat Command | `Ctrl+R` | (internal) | item |
| Analyze | **Menu/Submenu: `Analyze`** |  |  |  |
| Analyze | Measure | `Ctrl+M` | `ij.plugin.filter.Analyzer` | plugin |
| Analyze | Analyze Particles... |  | `ij.plugin.filter.ParticleAnalyzer` | plugin |
| Analyze | Summarize |  | `ij.plugin.filter.Analyzer("sum")` | plugin |
| Analyze | Distribution... |  | `ij.plugin.Distribution` | plugin |
| Analyze | Label |  | `ij.plugin.filter.Filler("label")` | plugin |
| Analyze | Clear Results |  | `ij.plugin.filter.Analyzer("clear")` | plugin |
| Analyze | Set Measurements... |  | `ij.plugin.filter.Analyzer("set")` | plugin |
| Analyze | --- |  |  | separator |
| Analyze | Set Scale... |  | `ij.plugin.filter.ScaleDialog` | plugin |
| Analyze | Calibrate... |  | `ij.plugin.filter.Calibrator` | plugin |
| Analyze | Histogram |  | `ij.plugin.Histogram` | plugin |
| Analyze | Histogram | `Ctrl+H` | `ij.plugin.Histogram` | plugin |
| Analyze | Plot Profile | `Ctrl+K` | `ij.plugin.Profiler("plot")` | plugin |
| Analyze | Surface Plot... |  | `ij.plugin.SurfacePlotter` | plugin |
| Analyze | **Menu/Submenu: `Analyze>Gels`** |  |  |  |
| Analyze | **Menu/Submenu: `Analyze>Tools`** |  |  |  |
| Window | **Menu/Submenu: `Window`** |  |  |  |
| Window | Show All | `Ctrl+]` | `ij.plugin.WindowOrganizer("show")` | plugin |
| Window | <toString:> |  | `ij.plugin.WindowOrganizer("imagej")` | plugin |
| Window | Put Behind [tab] |  | `ij.plugin.Commands("tab")` | plugin |
| Window | Cascade |  | `ij.plugin.WindowOrganizer("cascade")` | plugin |
| Window | Tile |  | `ij.plugin.WindowOrganizer("tile")` | plugin |
| Window | --- |  |  | separator |
| Help | **Menu/Submenu: `Help`** |  |  |  |
| Help | ImageJ Website... |  | `ij.plugin.BrowserLauncher` | plugin |
| Help | --- |  |  | separator |
| Help | Dev. Resources... |  | `ij.plugin.BrowserLauncher("http://imagej.net/ij/developer/index.html")` | plugin |
| Help | Macro Functions... |  | `ij.plugin.BrowserLauncher("https://wsr.imagej.net/developer/macro/functions.html")` | plugin |
| Help | **Submenu: `Examples`** |  | (bundled examples) | submenu |
| Help | Open as Panel |  | `ij.plugin.SimpleCommands("opencp")` | plugin |
| Help | --- |  |  | separator |
| Help | Update ImageJ... |  | `ij.plugin.ImageJ_Updater` | plugin |
| Help | Release Notes... |  | `ij.plugin.BrowserLauncher("https://wsr.imagej.net/notes.html")` | plugin |
| Help | Refresh Menus |  | `ij.plugin.ImageJ_Updater("menus")` | plugin |
| Help | --- |  |  | separator |
| Help | **Menu/Submenu: `Help>About Plugins`** |  |  |  |
| Help | About ImageJ... |  | `ij.plugin.AboutBox` | plugin |
| Help | --- |  |  | separator |
| Help | Quit |  | `ij.plugin.Commands("quit")` | plugin |

## 2. Complete `IJ_Props.txt` Submenu & Command-to-Plugin Tables

### File

#### File > New (prefix `new`, 5 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `new01` | Image... | `n` | `ij.plugin.Commands` | `new` |
| `new02` | Hyperstack... |  | `ij.plugin.HyperStackMaker` |  |
| `new03` | Text Window | `N` | `ij.plugin.NewPlugin` | `text` |
| `new04` | Internal Clipboard |  | `ij.plugin.Clipboard` | `show` |
| `new05` | System Clipboard | `V` | `ij.plugin.Clipboard` | `showsys` |

#### File > Import (prefix `import`, 12 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `import01` | Image Sequence... |  | `ij.plugin.FolderOpener` |  |
| `import02` | Raw... |  | `ij.plugin.Raw` |  |
| `import03` | LUT...  |  | `ij.plugin.LutLoader` |  |
| `import04` | Text Image...  |  | `ij.plugin.TextReader` |  |
| `import05` | Text File...  |  | `ij.plugin.TextFileReader` |  |
| `import06` | Results...  |  | `ij.plugin.SimpleCommands` | `import` |
| `import07` | Table...  |  | `ij.plugin.SimpleCommands` | `table` |
| `import08` | URL... |  | `ij.plugin.URLOpener` |  |
| `import09` | Stack From List... |  | `ij.plugin.ListVirtualStack` |  |
| `import10` | TIFF Virtual Stack... |  | `ij.plugin.FileInfoVirtualStack` |  |
| `import11` | AVI... |  | `ij.plugin.AVI_Reader` |  |
| `import12` | XY Coordinates...  |  | `ij.plugin.XY_Reader` |  |

#### File > Save As (prefix `save`, 17 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `save01` | Tiff... |  | `ij.plugin.filter.Writer` | `tiff` |
| `save02` | Gif... |  | `ij.plugin.filter.Writer` | `gif` |
| `save03` | Jpeg... |  | `ij.plugin.filter.Writer` | `jpeg` |
| `save04` | Text Image... |  | `ij.plugin.filter.Writer` | `text` |
| `save05` | ZIP... |  | `ij.plugin.filter.Writer` | `zip` |
| `save06` | Raw Data... |  | `ij.plugin.filter.Writer` | `raw` |
| `save07` | Image Sequence...  |  | `ij.plugin.StackWriter` |  |
| `save08` | AVI...  |  | `ij.plugin.filter.AVI_Writer` |  |
| `save09` | BMP... |  | `ij.plugin.filter.Writer` | `bmp` |
| `save10` | PNG... |  | `ij.plugin.filter.Writer` | `png` |
| `save11` | PGM... |  | `ij.plugin.filter.Writer` | `pgm` |
| `save12` | FITS... |  | `ij.plugin.filter.Writer` | `fits` |
| `save13` | LUT... |  | `ij.plugin.filter.Writer` | `lut` |
| `save14` | Selection... |  | `ij.plugin.filter.RoiWriter` |  |
| `save15` | XY Coordinates... |  | `ij.plugin.filter.XYWriter` |  |
| `save16` | Results... |  | `ij.plugin.MeasurementsWriter` |  |
| `save17` | Text... |  | `ij.plugin.TextWriter` |  |

#### File > Open Samples (prefix `open`, 30 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `open01` | AuPbSn 40 |  | `ij.plugin.URLOpener` | `AuPbSn40.jpg` |
| `open02` | Bat Cochlea Volume |  | `ij.plugin.URLOpener` | `bat-cochlea-volume.zip` |
| `open03` | Bat Cochlea Renderings |  | `ij.plugin.URLOpener` | `bat-cochlea-renderings.zip` |
| `open04` | Blobs | `B` | `ij.plugin.URLOpener` | `blobs.gif` |
| `open05` | Boats |  | `ij.plugin.URLOpener` | `boats.gif` |
| `open06` | Cardio (RGB DICOM) |  | `ij.plugin.URLOpener` | `cardio.dcm.zip` |
| `open07` | Cell Colony |  | `ij.plugin.URLOpener` | `Cell_Colony.jpg` |
| `open08` | Clown |  | `ij.plugin.URLOpener` | `clown.jpg` |
| `open09` | Confocal Series |  | `ij.plugin.URLOpener` | `confocal-series.zip` |
| `open10` | CT (16-bit DICOM) |  | `ij.plugin.URLOpener` | `ct.dcm.zip` |
| `open11` | Dot Blot |  | `ij.plugin.URLOpener` | `Dot_Blot.jpg` |
| `open12` | Embryos |  | `ij.plugin.URLOpener` | `embryos.jpg` |
| `open13` | Fluorescent Cells |  | `ij.plugin.URLOpener` | `FluorescentCells.zip` |
| `open14` | Fly Brain |  | `ij.plugin.URLOpener` | `flybrain.zip` |
| `open15` | Gel |  | `ij.plugin.URLOpener` | `gel.gif` |
| `open16` | HeLa Cells (48-bit RGB) |  | `ij.plugin.URLOpener` | `hela-cells.zip` |
| `open17` | Image with Overlay |  | `ij.plugin.URLOpener` | `ImageWithOverlay.zip` |
| `open18` | Leaf |  | `ij.plugin.URLOpener` | `leaf.jpg` |
| `open19` | Line Graph |  | `ij.plugin.URLOpener` | `LineGraph.jpg` |
| `open20` | Mitosis (5D stack) |  | `ij.plugin.URLOpener` | `Spindly-GFP.zip` |
| `open21` | MRI Stack |  | `ij.plugin.URLOpener` | `mri-stack.zip` |
| `open22` | M51 Galaxy (16-bits) |  | `ij.plugin.URLOpener` | `m51.zip` |
| `open23` | Neuron (5 channels) |  | `ij.plugin.URLOpener` | `Rat_Hippocampal_Neuron.zip` |
| `open24` | Nile Bend |  | `ij.plugin.URLOpener` | `NileBend.jpg` |
| `open25` | Organ of Corti (4D stack) |  | `ij.plugin.URLOpener` | `organ-of-corti.zip` |
| `open26` | Particles |  | `ij.plugin.URLOpener` | `particles.gif` |
| `open27` | T1 Head (16-bits) |  | `ij.plugin.URLOpener` | `t1-head.zip` |
| `open28` | T1 Head Renderings |  | `ij.plugin.URLOpener` | `t1-rendering.zip` |
| `open29` | TEM Filter |  | `ij.plugin.URLOpener` | `TEM_filter_sample.jpg` |
| `open30` | Tree Rings |  | `ij.plugin.URLOpener` | `Tree_Rings.jpg` |

#### Sample Images Base URLs (prefix `images.location`, 2 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `images.location` | http://imagej.net/images/ |  |  |  |
| `images.location2` | http://imagej.net/images/ |  |  |  |

### Edit

#### Edit > Selection (prefix `selection`, 26 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `selection01` | Select All | `a` | `ij.plugin.Selection` | `all` |
| `selection02` | Select None | `A` | `ij.plugin.Selection` | `none` |
| `selection03` | Restore Selection | `E` | `ij.plugin.Selection` | `restore` |
| `selection04` | Fit Spline |  | `ij.plugin.Selection` | `spline` |
| `selection05` | Fit Circle |  | `ij.plugin.Selection` | `circle` |
| `selection06` | Fit Ellipse |  | `ij.plugin.Selection` | `ellipse` |
| `selection07` | Fit Rectangle |  | `ij.plugin.Selection` | `rect` |
| `selection08` | Interpolate |  | `ij.plugin.Selection` | `interpolate` |
| `selection09` | Convex Hull |  | `ij.plugin.Selection` | `hull` |
| `selection10` | Make Inverse |  | `ij.plugin.Selection` | `inverse` |
| `selection11` | Create Selection |  | `ij.plugin.Selection` | `from` |
| `selection12` | Create Mask |  | `ij.plugin.Selection` | `mask` |
| `selection13` | - |  |  |  |
| `selection14` | Properties... | `y` | `ij.plugin.Selection` | `properties` |
| `selection15` | Scale...  |  | `ij.plugin.RoiScaler` |  |
| `selection16` | Rotate... |  | `ij.plugin.Selection` | `rotate` |
| `selection17` | Translate...  |  | `ij.plugin.Selection` | `translate` |
| `selection18` | Enlarge... |  | `ij.plugin.RoiEnlarger` |  |
| `selection19` | Make Band... |  | `ij.plugin.Selection` | `band` |
| `selection20` | Specify... |  | `ij.plugin.SpecifyROI` |  |
| `selection21` | Straighten... |  | `ij.plugin.Straightener` |  |
| `selection22` | To Bounding Box |  | `ij.plugin.Selection` | `tobox` |
| `selection23` | Line to Area |  | `ij.plugin.Selection` | `toarea` |
| `selection24` | Area to Line |  | `ij.plugin.Selection` | `toline` |
| `selection25` | Image to Selection... |  | `ij.plugin.OverlayCommands` | `image-roi` |
| `selection26` | Add to Manager | `t` | `ij.plugin.Selection` | `add` |

#### Edit > Options (prefix `options`, 21 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `options01` | Appearance... |  | `ij.plugin.AppearanceOptions` |  |
| `options02` | Arrow Tool... |  | `ij.plugin.ArrowToolOptions` |  |
| `options03` | Colors... |  | `ij.plugin.Colors` |  |
| `options04` | Compiler... |  | `ij.plugin.Compiler` | `options` |
| `options05` | Conversions... |  | `ij.plugin.Options` | `conv` |
| `options06` | DICOM... |  | `ij.plugin.Options` | `dicom` |
| `options07` | Fonts... |  | `ij.plugin.SimpleCommands` | `fonts` |
| `options08` | Input/Output... |  | `ij.plugin.Options` | `io` |
| `options09` | Line Width... |  | `ij.plugin.Options` | `line` |
| `options10` | Memory & Threads... |  | `ij.plugin.Memory` |  |
| `options11` | Misc... |  | `ij.plugin.Options` | `misc` |
| `options12` | Plots... |  | `ij.plugin.Profiler` | `set` |
| `options13` | Point Tool... |  | `ij.plugin.PointToolOptions` |  |
| `options14` | Proxy Settings... |  | `ij.plugin.ProxySettings` |  |
| `options15` | Roi Defaults... |  | `ij.gui.RoiDefaultsDialog` |  |
| `options16` | Rounded Rect Tool... |  | `ij.plugin.RectToolOptions` |  |
| `options17` | Startup... |  | `ij.plugin.Startup` |  |
| `options18` | Wand Tool... |  | `ij.plugin.WandToolOptions` |  |
| `options19` | - |  |  |  |
| `options20` | Fresh Start |  | `ij.plugin.Options` | `fresh-start` |
| `options21` | Reset...  |  | `ij.plugin.Options` | `reset` |

### Image

#### Image > Adjust (prefix `adjust`, 9 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `adjust01` | Brightness/Contrast... | `C` | `ij.plugin.frame.ContrastAdjuster` |  |
| `adjust02` | Window/Level... |  | `ij.plugin.frame.ContrastAdjuster` | `wl` |
| `adjust03` | Color Balance... |  | `ij.plugin.frame.ContrastAdjuster` | `balance` |
| `adjust04` | Threshold... | `T` | `ij.plugin.frame.ThresholdAdjuster` |  |
| `adjust05` | Color Threshold... |  | `ij.plugin.frame.ColorThresholder` |  |
| `adjust06` | Size... |  | `ij.plugin.Resizer` |  |
| `adjust07` | Canvas Size... |  | `ij.plugin.CanvasResizer` |  |
| `adjust08` | Line Width...  |  | `ij.plugin.frame.LineWidthAdjuster` |  |
| `adjust09` | Coordinates... |  | `ij.plugin.Coordinates` |  |

#### Image > Color (prefix `color`, 12 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `color01` | Split Channels |  | `ij.plugin.ChannelSplitter` |  |
| `color02` | Merge Channels... |  | `ij.plugin.RGBStackMerge` |  |
| `color03` | Arrange Channels... |  | `ij.plugin.ChannelArranger` |  |
| `color04` | Invert LUTs |  | `ij.plugin.SimpleCommands` | `invert` |
| `color05` | Channels Tool... | `Z` | `ij.plugin.frame.Channels` |  |
| `color06` | - |  |  |  |
| `color07` | Stack to RGB |  | `ij.plugin.RGBStackConverter` |  |
| `color08` | Make Composite |  | `ij.plugin.CompositeConverter` |  |
| `color09` | Show LUT |  | `ij.plugin.filter.LutViewer` |  |
| `color10` | Display LUTs |  | `ij.plugin.SimpleCommands` | `display` |
| `color11` | Edit LUT... |  | `ij.plugin.LUT_Editor` |  |
| `color12` | Color Picker... | `K` | `ij.plugin.frame.ColorPicker` |  |

#### Image > Stacks (prefix `stacks`, 17 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `stacks01` | Add Slice |  | `ij.plugin.StackEditor` | `add` |
| `stacks02` | Delete Slice |  | `ij.plugin.StackEditor` | `delete` |
| `stacks03` | Next Slice | `>` | `ij.plugin.Animator` | `next` |
| `stacks04` | Previous Slice | `<` | `ij.plugin.Animator` | `previous` |
| `stacks05` | Set Slice... |  | `ij.plugin.Animator` | `set` |
| `stacks06` | - |  |  |  |
| `stacks07` | Images to Stack |  | `ij.plugin.ImagesToStack` |  |
| `stacks08` | Stack to Images |  | `ij.plugin.StackEditor` | `toimages` |
| `stacks09` | Make Montage... |  | `ij.plugin.MontageMaker` |  |
| `stacks10` | Reslice [/]... |  | `ij.plugin.Slicer` |  |
| `stacks11` | Orthogonal Views | `H` | `ij.plugin.Orthogonal_Views` |  |
| `stacks12` | Z Project... |  | `ij.plugin.ZProjector` |  |
| `stacks13` | 3D Project... |  | `ij.plugin.Projector` |  |
| `stacks14` | Plot Z-axis Profile |  | `ij.plugin.ZAxisProfiler` |  |
| `stacks15` | Measure Stack... |  | `ij.plugin.SimpleCommands` | `measure` |
| `stacks16` | Label... |  | `ij.plugin.filter.StackLabeler` |  |
| `stacks17` | Statistics |  | `ij.plugin.Stack_Statistics` |  |

#### Image > Stacks > Animation (prefix `animation_`, 3 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `animation_01` | Start Animation | `\\` | `ij.plugin.Animator` | `start` |
| `animation_02` | Stop Animation |  | `ij.plugin.Animator` | `stop` |
| `animation_03` | Animation Options... |  | `ij.plugin.Animator` | `options` |

#### Image > Stacks > Tools (prefix `tools_`, 12 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `tools_01` | Combine... |  | `ij.plugin.StackCombiner` |  |
| `tools_02` | Concatenate... |  | `ij.plugin.Concatenator` |  |
| `tools_03` | Grouped Z Project... |  | `ij.plugin.GroupedZProjector` |  |
| `tools_04` | Insert... |  | `ij.plugin.StackInserter` |  |
| `tools_05` | Magic Montage Tools |  | `ij.plugin.SimpleCommands` | `magic` |
| `tools_06` | Make Substack... |  | `ij.plugin.SubstackMaker` |  |
| `tools_07` | Montage to Stack... |  | `ij.plugin.StackMaker` |  |
| `tools_08` | Plot XY Profile |  | `ij.plugin.StackPlotter` |  |
| `tools_09` | Reduce... |  | `ij.plugin.StackReducer` |  |
| `tools_10` | Remove Slice Labels |  | `ij.plugin.SimpleCommands` | `remove` |
| `tools_11` | Reverse |  | `ij.plugin.StackReverser` |  |
| `tools_12` | Set Label... |  | `ij.plugin.SimpleCommands` | `set` |

#### Image > Hyperstacks (prefix `hyperstacks`, 5 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `hyperstacks01` | New Hyperstack... |  | `ij.plugin.HyperStackMaker` |  |
| `hyperstacks02` | Stack to Hyperstack... |  | `ij.plugin.HyperStackConverter` | `stacktohs` |
| `hyperstacks03` | Hyperstack to Stack |  | `ij.plugin.HyperStackConverter` | `hstostack` |
| `hyperstacks04` | Reduce Dimensionality... |  | `ij.plugin.HyperStackReducer` |  |
| `hyperstacks05` | Make Subset... |  | `ij.plugin.SubstackMaker` |  |

#### Image > Transform (prefix `transform`, 11 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `transform01` | Flip Horizontally |  | `ij.plugin.filter.Transformer` | `fliph` |
| `transform02` | Flip Vertically |  | `ij.plugin.filter.Transformer` | `flipv` |
| `transform03` | Flip Z |  | `ij.plugin.StackReverser` |  |
| `transform04` | Rotate 90 Degrees Right |  | `ij.plugin.filter.Transformer` | `right` |
| `transform05` | Rotate 90 Degrees Left |  | `ij.plugin.filter.Transformer` | `left` |
| `transform06` | Rotate...  |  | `ij.plugin.filter.Rotator` |  |
| `transform07` | Translate... |  | `ij.plugin.filter.Translator` |  |
| `transform08` | Bin... |  | `ij.plugin.Binner` |  |
| `transform09` | - |  |  |  |
| `transform10` | Image to Results |  | `ij.plugin.SimpleCommands` | `itor` |
| `transform11` | Results to Image |  | `ij.plugin.SimpleCommands` | `rtoi` |

#### Image > Zoom (prefix `zoom`, 8 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `zoom01` | In | `+` | `ij.plugin.Zoom` | `in` |
| `zoom02` | Out | `-` | `ij.plugin.Zoom` | `out` |
| `zoom03` | Original Scale | `4` | `ij.plugin.Zoom` | `orig` |
| `zoom04` | View 100% | `5` | `ij.plugin.Zoom` | `100%` |
| `zoom05` | To Selection |  | `ij.plugin.Zoom` | `to` |
| `zoom06` | Scale to Fit |  | `ij.plugin.Zoom` | `scale` |
| `zoom07` | Set...  |  | `ij.plugin.Zoom` | `set` |
| `zoom08` | Maximize |  | `ij.plugin.Zoom` | `max` |

#### Image > Overlay (prefix `overlay`, 13 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `overlay01` | Add Selection... | `b` | `ij.plugin.OverlayCommands` | `add` |
| `overlay02` | Add Image... |  | `ij.plugin.OverlayCommands` | `image` |
| `overlay03` | Hide Overlay |  | `ij.plugin.OverlayCommands` | `hide` |
| `overlay04` | Show Overlay |  | `ij.plugin.OverlayCommands` | `show` |
| `overlay05` | From ROI Manager |  | `ij.plugin.OverlayCommands` | `from` |
| `overlay06` | To ROI Manager |  | `ij.plugin.OverlayCommands` | `to` |
| `overlay07` | Remove Overlay |  | `ij.plugin.OverlayCommands` | `remove` |
| `overlay08` | Toggle Overlay |  | `ij.plugin.OverlayCommands` | `toggle` |
| `overlay09` | List Elements |  | `ij.plugin.OverlayCommands` | `list` |
| `overlay10` | Flatten | `F` | `ij.plugin.OverlayCommands` | `flatten` |
| `overlay11` | Labels... |  | `ij.plugin.OverlayLabels` |  |
| `overlay12` | Measure Overlay |  | `ij.plugin.OverlayCommands` | `measure` |
| `overlay13` | Overlay Options... | `Y` | `ij.plugin.OverlayCommands` | `options` |

#### Image > Lookup Tables (prefix `lookup`, 15 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `lookup01` | Invert LUT |  | `ij.plugin.LutLoader` | `invert` |
| `lookup02` | Apply LUT |  | `ij.plugin.filter.LutApplier` |  |
| `lookup03` | - |  |  |  |
| `lookup04` | Fire |  | `ij.plugin.LutLoader` | `fire` |
| `lookup05` | Grays |  | `ij.plugin.LutLoader` | `grays` |
| `lookup06` | Ice |  | `ij.plugin.LutLoader` | `ice` |
| `lookup07` | Spectrum |  | `ij.plugin.LutLoader` | `spectrum` |
| `lookup08` | 3-3-2 RGB |  | `ij.plugin.LutLoader` | `3-3-2 RGB` |
| `lookup09` | Red |  | `ij.plugin.LutLoader` | `red` |
| `lookup10` | Green |  | `ij.plugin.LutLoader` | `green` |
| `lookup11` | Blue |  | `ij.plugin.LutLoader` | `blue` |
| `lookup12` | Cyan |  | `ij.plugin.LutLoader` | `cyan` |
| `lookup13` | Magenta |  | `ij.plugin.LutLoader` | `magenta` |
| `lookup14` | Yellow |  | `ij.plugin.LutLoader` | `yellow` |
| `lookup15` | Red/Green |  | `ij.plugin.LutLoader` | `redgreen` |

### Process

#### Process > Noise (prefix `noise`, 7 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `noise01` | Add Noise |  | `ij.plugin.filter.Filters` | `add` |
| `noise02` | Add Specified Noise... |  | `ij.plugin.filter.Filters` | `noise` |
| `noise03` | Salt and Pepper |  | `ij.plugin.filter.SaltAndPepper` |  |
| `noise04` | - |  |  |  |
| `noise05` | Despeckle |  | `ij.plugin.filter.RankFilters` | `despeckle` |
| `noise06` | Remove Outliers... |  | `ij.plugin.filter.RankFilters` | `outliers` |
| `noise07` | Remove NaNs... |  | `ij.plugin.filter.RankFilters` | `nan` |

#### Process > Shadows (prefix `shadows`, 10 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `shadows01` | North |  | `ij.plugin.filter.Shadows` | `north` |
| `shadows02` | Northeast |  | `ij.plugin.filter.Shadows` | `northeast` |
| `shadows03` | East |  | `ij.plugin.filter.Shadows` | `east` |
| `shadows04` | Southeast |  | `ij.plugin.filter.Shadows` | `southeast` |
| `shadows05` | South |  | `ij.plugin.filter.Shadows` | `south` |
| `shadows06` | Southwest |  | `ij.plugin.filter.Shadows` | `southwest` |
| `shadows07` | West |  | `ij.plugin.filter.Shadows` | `west` |
| `shadows08` | Northwest |  | `ij.plugin.filter.Shadows` | `northwest` |
| `shadows09` | - |  |  |  |
| `shadows10` | Shadows Demo |  | `ij.plugin.filter.Shadows` | `demo` |

#### Process > Binary (prefix `binary`, 19 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `binary01` | Make Binary |  | `ij.plugin.Thresholder` |  |
| `binary02` | Convert to Mask |  | `ij.plugin.Thresholder` | `mask` |
| `binary03` | - |  |  |  |
| `binary04` | Erode |  | `ij.plugin.filter.Binary` | `erode` |
| `binary05` | Dilate |  | `ij.plugin.filter.Binary` | `dilate` |
| `binary06` | Open |  | `ij.plugin.filter.Binary` | `open` |
| `binary07` | Close- |  | `ij.plugin.filter.Binary` | `close` |
| `binary08` | Median |  | `ij.plugin.filter.Binary` | `median` |
| `binary09` | - |  |  |  |
| `binary10` | Outline |  | `ij.plugin.filter.Binary` | `outline` |
| `binary11` | Fill Holes |  | `ij.plugin.filter.Binary` | `fill` |
| `binary12` | Skeletonize |  | `ij.plugin.filter.Binary` | `skel` |
| `binary13` | - |  |  |  |
| `binary14` | Distance Map |  | `ij.plugin.filter.EDM` | `edm` |
| `binary15` | Ultimate Points |  | `ij.plugin.filter.EDM` | `points` |
| `binary16` | Watershed |  | `ij.plugin.filter.EDM` | `watershed` |
| `binary17` | Voronoi |  | `ij.plugin.filter.EDM` | `voronoi` |
| `binary18` | - |  |  |  |
| `binary19` | Options... |  | `ij.plugin.filter.Binary` | `options` |

#### Process > Math (prefix `math`, 19 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `math01` | Add... |  | `ij.plugin.filter.ImageMath` | `add` |
| `math02` | Subtract... |  | `ij.plugin.filter.ImageMath` | `sub` |
| `math03` | Multiply... |  | `ij.plugin.filter.ImageMath` | `mul` |
| `math04` | Divide... |  | `ij.plugin.filter.ImageMath` | `div` |
| `math05` | AND... |  | `ij.plugin.filter.ImageMath` | `and` |
| `math06` | OR... |  | `ij.plugin.filter.ImageMath` | `or` |
| `math07` | XOR... |  | `ij.plugin.filter.ImageMath` | `xor` |
| `math08` | Min... |  | `ij.plugin.filter.ImageMath` | `min` |
| `math09` | Max... |  | `ij.plugin.filter.ImageMath` | `max` |
| `math10` | Gamma... |  | `ij.plugin.filter.ImageMath` | `gamma` |
| `math11` | Set... |  | `ij.plugin.filter.ImageMath` | `set` |
| `math12` | Log |  | `ij.plugin.filter.ImageMath` | `log` |
| `math13` | Exp |  | `ij.plugin.filter.ImageMath` | `exp` |
| `math14` | Square |  | `ij.plugin.filter.ImageMath` | `sqr` |
| `math15` | Square Root |  | `ij.plugin.filter.ImageMath` | `sqrt` |
| `math16` | Reciprocal |  | `ij.plugin.filter.ImageMath` | `reciprocal` |
| `math17` | NaN Background |  | `ij.plugin.filter.ImageMath` | `nan` |
| `math18` | Abs |  | `ij.plugin.filter.ImageMath` | `abs` |
| `math19` | Macro... |  | `ij.plugin.filter.ImageMath` | `macro` |

#### Process > FFT (prefix `fft`, 10 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `fft01` | FFT |  | `ij.plugin.FFT` | `fft` |
| `fft02` | Inverse FFT |  | `ij.plugin.FFT` | `inverse` |
| `fft03` | Redisplay Power Spectrum |  | `ij.plugin.FFT` | `redisplay` |
| `fft04` | FFT Options... |  | `ij.plugin.FFT` | `options` |
| `fft05` | - |  |  |  |
| `fft06` | Bandpass Filter... |  | `ij.plugin.filter.FFTFilter` |  |
| `fft07` | Custom Filter... |  | `ij.plugin.filter.FFTCustomFilter` |  |
| `fft08` | FD Math... |  | `ij.plugin.FFTMath` |  |
| `fft09` | Swap Quadrants |  | `ij.plugin.FFT` | `swap` |
| `fft10` | Make Circular Selection... |  | `ij.plugin.CircularRoiMaker` |  |

#### Process > Filters (prefix `filters`, 18 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `filters01` | Convolve... |  | `ij.plugin.filter.Convolver` |  |
| `filters02` | Gaussian Blur... |  | `ij.plugin.filter.GaussianBlur` |  |
| `filters03` | Median... |  | `ij.plugin.filter.RankFilters` | `median` |
| `filters04` | Mean... |  | `ij.plugin.filter.RankFilters` | `mean` |
| `filters05` | Minimum... |  | `ij.plugin.filter.RankFilters` | `min` |
| `filters06` | Maximum... |  | `ij.plugin.filter.RankFilters` | `max` |
| `filters07` | Unsharp Mask... |  | `ij.plugin.filter.UnsharpMask` |  |
| `filters08` | Variance... |  | `ij.plugin.filter.RankFilters` | `variance` |
| `filters09` | Top Hat... |  | `ij.plugin.filter.RankFilters` | `tophat` |
| `filters10` | - |  |  |  |
| `filters11` | Gaussian Blur 3D... |  | `ij.plugin.GaussianBlur3D` |  |
| `filters12` | Median 3D... |  | `ij.plugin.Filters3D` | `median` |
| `filters13` | Mean 3D... |  | `ij.plugin.Filters3D` | `mean` |
| `filters14` | Minimum 3D... |  | `ij.plugin.Filters3D` | `min` |
| `filters15` | Maximum 3D... |  | `ij.plugin.Filters3D` | `max` |
| `filters16` | Variance 3D... |  | `ij.plugin.Filters3D` | `var` |
| `filters17` | - |  |  |  |
| `filters18` | Show Circular Masks... |  | `ij.plugin.filter.RankFilters` | `masks` |

#### Process > Batch (prefix `batch`, 4 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `batch01` | Measure... |  | `ij.plugin.BatchMeasure` |  |
| `batch02` | Convert... |  | `ij.plugin.BatchConverter` |  |
| `batch03` | Macro...  |  | `ij.plugin.BatchProcessor` |  |
| `batch04` | Virtual Stack... |  | `ij.plugin.BatchProcessor` | `stack` |

### Analyze

#### Analyze > Gels (prefix `gels`, 7 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `gels01` | Select First Lane | `1` | `ij.plugin.GelAnalyzer` | `first` |
| `gels02` | Select Next Lane | `2` | `ij.plugin.GelAnalyzer` | `next` |
| `gels03` | Plot Lanes | `3` | `ij.plugin.GelAnalyzer` | `plot` |
| `gels04` | Re-plot Lanes |  | `ij.plugin.GelAnalyzer` | `replot` |
| `gels05` | Reset |  | `ij.plugin.GelAnalyzer` | `reset` |
| `gels06` | Label Peaks |  | `ij.plugin.GelAnalyzer` | `label` |
| `gels07` | Gel Analyzer Options... |  | `ij.plugin.GelAnalyzer` | `options` |

#### Analyze > Tools (prefix `tools`, 9 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `tools01` | Save XY Coordinates... |  | `ij.plugin.XYCoordinates` |  |
| `tools02` | Fractal Box Count... |  | `ij.plugin.filter.FractalBoxCounter` |  |
| `tools03` | Analyze Line Graph |  | `ij.plugin.filter.LineGraphAnalyzer` |  |
| `tools04` | Curve Fitting... |  | `ij.plugin.frame.Fitter` |  |
| `tools05` | ROI Manager... |  | `ij.plugin.frame.RoiManager` |  |
| `tools06` | Scale Bar... |  | `ij.plugin.ScaleBar` |  |
| `tools07` | Calibration Bar... |  | `ij.plugin.CalibrationBar` |  |
| `tools08` | Synchronize Windows |  | `ij.plugin.frame.SyncWindows` |  |
| `tools09` | Grid... |  | `ij.plugin.Grid` |  |

### Plugins

#### Plugins (Built-in Top-Level) (prefix `plug-in`, 6 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `plug-in01` | >"Macros" |  |  |  |
| `plug-in02` | >"Shortcuts" |  |  |  |
| `plug-in03` | >"Utilities" |  |  |  |
| `plug-in04` | >"New_" |  |  |  |
| `plug-in05` | Compile and Run... |  | `ij.plugin.Compiler` |  |
| `plug-in06` | Install... | `M` | `ij.plugin.PluginInstaller` |  |

#### Plugins > Macros (prefix `macros`, 7 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `macros01` | Install... |  | `ij.plugin.MacroInstaller` |  |
| `macros02` | Run... |  | `ij.plugin.Macro_Runner` |  |
| `macros03` | Edit... |  | `ij.plugin.Compiler` | `edit` |
| `macros04` | Startup Macros... |  | `ij.plugin.Commands` | `startup` |
| `macros05` | Interactive Interpreter... | `j` | `ij.plugin.SimpleCommands` | `interactive` |
| `macros06` | Record... | `u` | `ij.plugin.frame.Recorder` |  |
| `macros07` | - |  |  |  |

#### Plugins > Shortcuts (prefix `shortcuts`, 6 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `shortcuts01` | Add Shortcut...  |  | `ij.plugin.Hotkeys` | `install` |
| `shortcuts02` | Add Shortcut by Name...  |  | `ij.plugin.Hotkeys` | `install2` |
| `shortcuts03` | Remove Shortcut... |  | `ij.plugin.Hotkeys` | `remove` |
| `shortcuts04` | List Shortcuts |  | `ij.plugin.CommandLister` | `shortcuts` |
| `shortcuts05` | List Commands |  | `ij.plugin.Hotkeys` | `list` |
| `shortcuts06` | - |  |  |  |

#### Plugins > Utilities (prefix `utilities`, 15 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `utilities01` | Control Panel... | `U` | `ij.plugin.ControlPanel` |  |
| `utilities02` | Find Commands... | `l` | `ij.plugin.CommandFinder` |  |
| `utilities03` | Commands... | `L` | `ij.plugin.frame.Commands` |  |
| `utilities04` | Search... |  | `ij.plugin.SimpleCommands` | `search` |
| `utilities05` | Monitor Events... |  | `ij.plugin.EventListener` |  |
| `utilities06` | Monitor Memory... |  | `ij.plugin.frame.MemoryMonitor` |  |
| `utilities07` | - |  |  |  |
| `utilities08` | Capture Screen | `G` | `ij.plugin.ScreenGrabber` |  |
| `utilities09` | Capture Delayed... |  | `ij.plugin.ScreenGrabber` | `delay` |
| `utilities10` | Capture Image |  | `ij.plugin.ScreenGrabber` | `image` |
| `utilities11` | - |  |  |  |
| `utilities12` | ImageJ Properties |  | `ij.plugin.JavaProperties` |  |
| `utilities13` | Threads |  | `ij.plugin.ThreadLister` |  |
| `utilities14` | Benchmark |  | `ij.plugin.Benchmark` |  |
| `utilities15` | Reset... |  | `ij.plugin.SimpleCommands` | `reset` |

#### Plugins > New (prefix `new_`, 10 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `new_01` | Macro |  | `ij.plugin.NewPlugin` | `macro` |
| `new_02` | Macro Tool |  | `ij.plugin.NewPlugin` | `macro-tool` |
| `new_03` | JavaScript |  | `ij.plugin.NewPlugin` | `javascript` |
| `new_04` | - |  |  |  |
| `new_05` | Plugin |  | `ij.plugin.NewPlugin` | `plugin` |
| `new_06` | Plugin Filter |  | `ij.plugin.NewPlugin` | `filter` |
| `new_07` | Plugin Frame |  | `ij.plugin.NewPlugin` | `frame` |
| `new_08` | Plugin Tool |  | `ij.plugin.NewPlugin` | `plugin-tool` |
| `new_09` | - |  |  |  |
| `new_10` | Text Window... |  | `ij.plugin.NewPlugin` | `text+dialog` |

### Help

#### Help (Top-Level & Links) (prefix `about`, 2 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `about01` | About This Submenu... |  | `ij.plugin.SimpleCommands` | `about` |
| `about02` | - |  |  |  |

### Context Popup Menu

#### Right-Click Popup Menu (prefix `popup`, 11 items)

| Key | Command Label | Shortcut | Plugin Class | Argument |
|---|---|---|---|---|
| `popup01` | Show Info... |  |  |  |
| `popup02` | Properties... |  |  |  |
| `popup03` | Rename... |  |  |  |
| `popup04` | Measure |  |  |  |
| `popup05` | Histogram |  |  |  |
| `popup06` | Duplicate Image... |  |  |  |
| `popup07` | Original Scale |  |  |  |
| `popup08` | - |  |  |  |
| `popup09` | Record... |  |  |  |
| `popup10` | Find Commands... |  |  |  |
| `popup11` | Capture Screen |  |  |  |

## 3. Complete Keyboard Shortcuts Table (25 hardcoded + 34 `IJ_Props.txt`)

### Hardcoded `Menus.addMenuBar()` Shortcuts
| Shortcut | Command Label | Menu | Target |
|---|---|---|---|
| `Ctrl+O` | Open... | File | `ij.plugin.Commands("open")` |
| `Ctrl+Shift+O` | Open Next | File | `ij.plugin.NextImageOpener` |
| `Ctrl+W` | Close | File | `ij.plugin.Commands("close")` |
| `Ctrl+Shift+W` | Close All | File | `ij.plugin.Commands("close-all")` |
| `Ctrl+S` | Save | File | `ij.plugin.Commands("save")` |
| `Ctrl+Shift+R` | Revert | File | `ij.plugin.Commands("revert")` |
| `Ctrl+P` | Print... | File | `ij.plugin.filter.Printer("print")` |
| `Ctrl+Z` | Undo | Edit | `ij.plugin.Commands("undo")` |
| `Ctrl+X` | Cut | Edit | `ij.plugin.Clipboard("cut")` |
| `Ctrl+C` | Copy | Edit | `ij.plugin.Clipboard("copy")` |
| `Ctrl+V` | Paste | Edit | `ij.plugin.Clipboard("paste")` |
| `Ctrl+F` | Fill | Edit | `ij.plugin.filter.Filler("fill")` |
| `Ctrl+D` | Draw | Edit | `ij.plugin.filter.Filler("draw")` |
| `Ctrl+Shift+I` | Invert | Edit | `ij.plugin.filter.Filters("invert")` |
| `Ctrl+I` | Show Info... | Image | `ij.plugin.ImageInfo` |
| `Ctrl+Shift+P` | Properties... | Image | `ij.plugin.filter.ImageProperties` |
| `Ctrl+Shift+X` | Crop | Image | `ij.plugin.Resizer("crop")` |
| `Ctrl+Shift+D` | Duplicate... | Image | `ij.plugin.Duplicator` |
| `Ctrl+E` | Scale... | Image | `ij.plugin.Scaler` |
| `Ctrl+Shift+S` | Smooth | Process | `ij.plugin.filter.Filters("smooth")` |
| `Ctrl+R` | Repeat Command | Process | `(internal)` |
| `Ctrl+M` | Measure | Analyze | `ij.plugin.filter.Analyzer` |
| `Ctrl+H` | Histogram | Analyze | `ij.plugin.Histogram` |
| `Ctrl+K` | Plot Profile | Analyze | `ij.plugin.Profiler("plot")` |
| `Ctrl+]` | Show All | Window | `ij.plugin.WindowOrganizer("show")` |

### `IJ_Props.txt` Bracket Shortcuts (`[key]`)
| Shortcut | Command Label | Menu Group | Plugin Class | Arg |
|---|---|---|---|---|
| `n` | Image... | `new` | `ij.plugin.Commands` | `new` |
| `N` | Text Window | `new` | `ij.plugin.NewPlugin` | `text` |
| `V` | System Clipboard | `new` | `ij.plugin.Clipboard` | `showsys` |
| `a` | Select All | `selection` | `ij.plugin.Selection` | `all` |
| `A` | Select None | `selection` | `ij.plugin.Selection` | `none` |
| `E` | Restore Selection | `selection` | `ij.plugin.Selection` | `restore` |
| `y` | Properties... | `selection` | `ij.plugin.Selection` | `properties` |
| `t` | Add to Manager | `selection` | `ij.plugin.Selection` | `add` |
| `C` | Brightness/Contrast... | `adjust` | `ij.plugin.frame.ContrastAdjuster` | `` |
| `T` | Threshold... | `adjust` | `ij.plugin.frame.ThresholdAdjuster` | `` |
| `Z` | Channels Tool... | `color` | `ij.plugin.frame.Channels` | `` |
| `K` | Color Picker... | `color` | `ij.plugin.frame.ColorPicker` | `` |
| `>` | Next Slice | `stacks` | `ij.plugin.Animator` | `next` |
| `<` | Previous Slice | `stacks` | `ij.plugin.Animator` | `previous` |
| `H` | Orthogonal Views | `stacks` | `ij.plugin.Orthogonal_Views` | `` |
| `\\` | Start Animation | `animation_` | `ij.plugin.Animator` | `start` |
| `+` | In | `zoom` | `ij.plugin.Zoom` | `in` |
| `-` | Out | `zoom` | `ij.plugin.Zoom` | `out` |
| `4` | Original Scale | `zoom` | `ij.plugin.Zoom` | `orig` |
| `5` | View 100% | `zoom` | `ij.plugin.Zoom` | `100%` |
| `b` | Add Selection... | `overlay` | `ij.plugin.OverlayCommands` | `add` |
| `F` | Flatten | `overlay` | `ij.plugin.OverlayCommands` | `flatten` |
| `Y` | Overlay Options... | `overlay` | `ij.plugin.OverlayCommands` | `options` |
| `1` | Select First Lane | `gels` | `ij.plugin.GelAnalyzer` | `first` |
| `2` | Select Next Lane | `gels` | `ij.plugin.GelAnalyzer` | `next` |
| `3` | Plot Lanes | `gels` | `ij.plugin.GelAnalyzer` | `plot` |
| `M` | Install... | `plug-in` | `ij.plugin.PluginInstaller` | `` |
| `j` | Interactive Interpreter... | `macros` | `ij.plugin.SimpleCommands` | `interactive` |
| `u` | Record... | `macros` | `ij.plugin.frame.Recorder` | `` |
| `U` | Control Panel... | `utilities` | `ij.plugin.ControlPanel` | `` |
| `l` | Find Commands... | `utilities` | `ij.plugin.CommandFinder` | `` |
| `L` | Commands... | `utilities` | `ij.plugin.frame.Commands` | `` |
| `G` | Capture Screen | `utilities` | `ij.plugin.ScreenGrabber` | `` |
| `B` | Blobs | `open` | `ij.plugin.URLOpener` | `blobs.gif` |
