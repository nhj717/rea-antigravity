# ImageJ 1.54g — Core Algorithms, File Formats, Toolbar, LUTs & Measurement Constants

Ground-truth constants, enums, equations, header layouts, and tables extracted directly from `.class` `ConstantValue` fields, `<clinit>` / method bytecode, and constant pools.

## 1. `ij.process.AutoThresholder` (17 Thresholding Methods)

- **Enum `AutoThresholder$Method` constants (17)**: `Default`, `Huang`, `Intermodes`, `IsoData`, `IJ_IsoData`, `Li`, `MaxEntropy`, `Mean`, `MinError`, `Minimum`, `Moments`, `Otsu`, `Percentile`, `RenyiEntropy`, `Shanbhag`, `Triangle`, `Yen`
- **Implemented methods**: `getMethods()`, `getThreshold()`, `getThreshold()`, `defaultIsoData()`, `IJIsoData()`, `bilevel()`, `IJDefault()`, `Huang()`, `Huang2()`, `bimodalTest()`, `Intermodes()`, `IsoData()`, `Li()`, `MaxEntropy()`, `Mean()`, `MinErrorI()`, `A()`, `B()`, `C()`, `Minimum()`, `Moments()`, `Otsu()`, `Percentile()`, `partialSum()`, `RenyiEntropy()`, `Shanbhag()`, `Triangle()`, `Yen()`, `setBilevelSubractOne()`

| # | Enum Constant | Method Implementation |
|---:|---|---|
| 0 | `Default` | `ij.process.AutoThresholder.IJDefault(int[])` |
| 1 | `Huang` | `ij.process.AutoThresholder.Huang(int[])` |
| 2 | `Intermodes` | `ij.process.AutoThresholder.Intermodes(int[])` |
| 3 | `IsoData` | `ij.process.AutoThresholder.IsoData(int[])` |
| 4 | `IJ_IsoData` | `ij.process.AutoThresholder.IJIsoData(int[])` |
| 5 | `Li` | `ij.process.AutoThresholder.Li(int[])` |
| 6 | `MaxEntropy` | `ij.process.AutoThresholder.MaxEntropy(int[])` |
| 7 | `Mean` | `ij.process.AutoThresholder.Mean(int[])` |
| 8 | `MinError` | `ij.process.AutoThresholder.MinErrorI(int[])` |
| 9 | `Minimum` | `ij.process.AutoThresholder.Minimum(int[])` |
| 10 | `Moments` | `ij.process.AutoThresholder.Moments(int[])` |
| 11 | `Otsu` | `ij.process.AutoThresholder.Otsu(int[])` |
| 12 | `Percentile` | `ij.process.AutoThresholder.Percentile(int[])` |
| 13 | `RenyiEntropy` | `ij.process.AutoThresholder.RenyiEntropy(int[])` |
| 14 | `Shanbhag` | `ij.process.AutoThresholder.Shanbhag(int[])` |
| 15 | `Triangle` | `ij.process.AutoThresholder.Triangle(int[])` |
| 16 | `Yen` | `ij.process.AutoThresholder.Yen(int[])` |

## 2. `ij.measure.CurveFitter` (Built-in Curve Fit Models & Equations)

### Static Final Constants
| Constant | Type | Value |
|---|---|---|
| `STRAIGHT_LINE` | `int` | `0` |
| `POLY2` | `int` | `1` |
| `POLY3` | `int` | `2` |
| `POLY4` | `int` | `3` |
| `EXPONENTIAL` | `int` | `4` |
| `POWER` | `int` | `5` |
| `LOG` | `int` | `6` |
| `RODBARD` | `int` | `7` |
| `GAMMA_VARIATE` | `int` | `8` |
| `LOG2` | `int` | `9` |
| `RODBARD2` | `int` | `10` |
| `EXP_WITH_OFFSET` | `int` | `11` |
| `GAUSSIAN` | `int` | `12` |
| `EXP_RECOVERY` | `int` | `13` |
| `INV_RODBARD` | `int` | `14` |
| `EXP_REGRESSION` | `int` | `15` |
| `POWER_REGRESSION` | `int` | `16` |
| `POLY5` | `int` | `17` |
| `POLY6` | `int` | `18` |
| `POLY7` | `int` | `19` |
| `POLY8` | `int` | `20` |
| `GAUSSIAN_NOOFFSET` | `int` | `21` |
| `EXP_RECOVERY_NOOFFSET` | `int` | `22` |
| `CHAPMAN` | `int` | `23` |
| `ERF` | `int` | `24` |
| `IterFactor` | `int` | `500` |
| `CUSTOM` | `int` | `100` |
| `GAUSSIAN_INTERNAL` | `int` | `101` |
| `RODBARD_INTERNAL` | `int` | `102` |

### Fit Names, Equations & Macro Expressions (`fitList` [25], `fList` [25], `fMacro` [25])

| Fit ID | Display Name (`fitList`) | Equation (`fList`) | Macro Formula (`fMacro`) |
|---:|---|---|---|
| `0` | `Straight Line` | `y = a+bx` | `y = a+x*b` |
| `1` | `2nd Degree Polynomial` | `y = a+bx+cx^2` | `y = a+x*(b+x*c)` |
| `2` | `3rd Degree Polynomial` | `y = a+bx+cx^2+dx^3` | `y = a+x*(b+x*(c+x*d))` |
| `3` | `4th Degree Polynomial` | `y = a+bx+cx^2+dx^3+ex^4` | `y = a+x*(b+x*(c+x*(d+x*e)))` |
| `4` | `Exponential` | `y = a*exp(bx)` | `y = a*Math.exp(b*x)` |
| `5` | `Power` | `y = a*x^b` | `y = a*Math.pow(x,b)` |
| `6` | `Log` | `y = a*ln(bx)` | `y = a*Math.log(b*x)` |
| `7` | `Rodbard` | `y = d+(a-d)/(1+(x/c)^b)` | `y = d+(a-d)/(1+Math.pow(x/c,b))` |
| `8` | `Gamma Variate` | `y = b*(x-a)^c*exp(-(x-a)/d)` | `y = b*Math.pow(x-a,c)*Math.exp(-(x-a)/d)` |
| `9` | `y = a+b*ln(x-c)` | `y = a+b*ln(x-c)` | `y = a+b*Math.log(x-c)` |
| `10` | `Rodbard (NIH Image)` | `x = d+(a-d)/(1+(y/c)^b) [y = c*((x-a)/(d-x))^(1/b)]` | `y = c*Math.pow((x-a)/(d-x),1/b)` |
| `11` | `Exponential with Offset` | `y = a*exp(-bx) + c` | `y = a*Math.exp(-b*x)+c` |
| `12` | `Gaussian` | `y = a + (b-a)*exp(-(x-c)*(x-c)/(2*d*d))` | `y = a+(b-a)*Math.exp(-(x-c)*(x-c)/(2*d*d))` |
| `13` | `Exponential Recovery` | `y = a*(1-exp(-b*x)) + c` | `y = a*(1-Math.exp(-b*x))+c` |
| `14` | `Inverse Rodbard` | `y = c*((x-a)/(d-x))^(1/b)` | `y = c*Math.pow((x-a)/(d-x),1/b)` |
| `15` | `Exponential (linear regression)` | `y = a*exp(bx)` | `y = a*Math.exp(b*x)` |
| `16` | `Power (linear regression)` | `y = a*x^b` | `y = a*Math.pow(x,b)` |
| `17` | `5th Degree Polynomial` | `y = a+bx+cx^2+dx^3+ex^4+fx^5` | `y = a+x*(b+x*(c+x*(d+x*(e+x*f))))` |
| `18` | `6th Degree Polynomial` | `y = a+bx+cx^2+dx^3+ex^4+fx^5+gx^6` | `y = a+x*(b+x*(c+x*(d+x*(e+x*(f+x*g)))))` |
| `19` | `7th Degree Polynomial` | `y = a+bx+cx^2+dx^3+ex^4+fx^5+gx^6+hx^7` | `y = a+x*(b+x*(c+x*(d+x*(e+x*(f+x*(g+x*h))))))` |
| `20` | `8th Degree Polynomial` | `y = a+bx+cx^2+dx^3+ex^4+fx^5+gx^6+hx^7+ix^8` | `y = a+x*(b+x*(c+x*(d+x*(e+x*(f+x*(g+x*(h+x*i)))))))` |
| `21` | `Gaussian (no offset)` | `y = a*exp(-(x-b)*(x-b)/(2*c*c)))` | `y = a*Math.exp(-(x-b)*(x-b)/(2*c*c))` |
| `22` | `Exponential Recovery (no offset)` | `y = a*(1-exp(-b*x))` | `y = a*(1-Math.exp(-b*x))` |
| `23` | `Chapman-Richards` | `y = a*(1-exp(-b*x))^c` | `y = a*Math.pow(1-Math.exp(-b*x),c)` |
| `24` | `Error Function` | `y = a+b*erf((x-c)/d)` | `y = a+b*Math.erf((x-c)/d)` |

- **`sortedTypes` display order**: `[0, 1, 2, 3, 17, 18, 19, 20, 5, 16, 4, 15, 11, 13, 22, 6, 9, 12, 21, 24, 7, 10, 14, 8, 23]`

## 3. `ij.io.RoiDecoder` & `ij.io.RoiEncoder` (ImageJ `.roi` Binary Format)

- **Magic Header**: `Iout` (4 ASCII bytes: `0x49 0x6F 0x75 0x74`, offset `0..3`)
- **Header Size**: `64` bytes (`HEADER_SIZE`), followed by coordinate arrays and optional `HEADER2` (`HEADER2_SIZE = 64` bytes)

### `RoiDecoder` Header Offsets, ROI Types, Subtypes & Option Flags
| Constant | Type | Decimal | Hex |
|---|---|---:|---|
| `VERSION_OFFSET` | `int` | `4` | `0x4` |
| `TYPE` | `int` | `6` | `0x6` |
| `TOP` | `int` | `8` | `0x8` |
| `LEFT` | `int` | `10` | `0xA` |
| `BOTTOM` | `int` | `12` | `0xC` |
| `RIGHT` | `int` | `14` | `0xE` |
| `N_COORDINATES` | `int` | `16` | `0x10` |
| `X1` | `int` | `18` | `0x12` |
| `Y1` | `int` | `22` | `0x16` |
| `X2` | `int` | `26` | `0x1A` |
| `Y2` | `int` | `30` | `0x1E` |
| `XD` | `int` | `18` | `0x12` |
| `YD` | `int` | `22` | `0x16` |
| `WIDTHD` | `int` | `26` | `0x1A` |
| `HEIGHTD` | `int` | `30` | `0x1E` |
| `SIZE` | `int` | `18` | `0x12` |
| `STROKE_WIDTH` | `int` | `34` | `0x22` |
| `SHAPE_ROI_SIZE` | `int` | `36` | `0x24` |
| `STROKE_COLOR` | `int` | `40` | `0x28` |
| `FILL_COLOR` | `int` | `44` | `0x2C` |
| `SUBTYPE` | `int` | `48` | `0x30` |
| `OPTIONS` | `int` | `50` | `0x32` |
| `ARROW_STYLE` | `int` | `52` | `0x34` |
| `FLOAT_PARAM` | `int` | `52` | `0x34` |
| `POINT_TYPE` | `int` | `52` | `0x34` |
| `ARROW_HEAD_SIZE` | `int` | `53` | `0x35` |
| `ROUNDED_RECT_ARC_SIZE` | `int` | `54` | `0x36` |
| `POSITION` | `int` | `56` | `0x38` |
| `HEADER2_OFFSET` | `int` | `60` | `0x3C` |
| `COORDINATES` | `int` | `64` | `0x40` |
| `C_POSITION` | `int` | `4` | `0x4` |
| `Z_POSITION` | `int` | `8` | `0x8` |
| `T_POSITION` | `int` | `12` | `0xC` |
| `NAME_OFFSET` | `int` | `16` | `0x10` |
| `NAME_LENGTH` | `int` | `20` | `0x14` |
| `OVERLAY_LABEL_COLOR` | `int` | `24` | `0x18` |
| `OVERLAY_FONT_SIZE` | `int` | `28` | `0x1C` |
| `GROUP` | `int` | `30` | `0x1E` |
| `IMAGE_OPACITY` | `int` | `31` | `0x1F` |
| `IMAGE_SIZE` | `int` | `32` | `0x20` |
| `FLOAT_STROKE_WIDTH` | `int` | `36` | `0x24` |
| `ROI_PROPS_OFFSET` | `int` | `40` | `0x28` |
| `ROI_PROPS_LENGTH` | `int` | `44` | `0x2C` |
| `COUNTERS_OFFSET` | `int` | `48` | `0x30` |
| `TEXT` | `int` | `1` | `0x1` |
| `ARROW` | `int` | `2` | `0x2` |
| `ELLIPSE` | `int` | `3` | `0x3` |
| `IMAGE` | `int` | `4` | `0x4` |
| `ROTATED_RECT` | `int` | `5` | `0x5` |
| `SPLINE_FIT` | `int` | `1` | `0x1` |
| `DOUBLE_HEADED` | `int` | `2` | `0x2` |
| `OUTLINE` | `int` | `4` | `0x4` |
| `OVERLAY_LABELS` | `int` | `8` | `0x8` |
| `OVERLAY_NAMES` | `int` | `16` | `0x10` |
| `OVERLAY_BACKGROUNDS` | `int` | `32` | `0x20` |
| `OVERLAY_BOLD` | `int` | `64` | `0x40` |
| `SUB_PIXEL_RESOLUTION` | `int` | `128` | `0x80` |
| `DRAW_OFFSET` | `int` | `256` | `0x100` |
| `ZERO_TRANSPARENT` | `int` | `512` | `0x200` |
| `SHOW_LABELS` | `int` | `1024` | `0x400` |
| `SCALE_LABELS` | `int` | `2048` | `0x800` |
| `PROMPT_BEFORE_DELETING` | `int` | `4096` | `0x1000` |
| `SCALE_STROKE_WIDTH` | `int` | `8192` | `0x2000` |
| `polygon` | `int` | `0` | `0x0` |
| `rect` | `int` | `1` | `0x1` |
| `oval` | `int` | `2` | `0x2` |
| `line` | `int` | `3` | `0x3` |
| `freeline` | `int` | `4` | `0x4` |
| `polyline` | `int` | `5` | `0x5` |
| `noRoi` | `int` | `6` | `0x6` |
| `freehand` | `int` | `7` | `0x7` |
| `traced` | `int` | `8` | `0x8` |
| `angle` | `int` | `9` | `0x9` |
| `point` | `int` | `10` | `0xA` |

## 4. `ij.io.TiffDecoder` & `ij.io.TiffEncoder` (TIFF / ImageJ Metadata Format)

- **Byte Order Magic**: `II` (`0x4949` little-endian) or `MM` (`0x4D4D` big-endian) + `42` (`0x002A`)
- **ImageJ MetaData Magic**: `IJIJ` (`0x494A494A`), sub-types: `info`, `labl`, `rang`, `luts`, `plot`, `roi `, `over`, `prop`

### `TiffDecoder` Static Tag & Metadata Constants
| Constant | Type | Decimal | Hex |
|---|---|---:|---|
| `NEW_SUBFILE_TYPE` | `int` | `254` | `0xFE` |
| `IMAGE_WIDTH` | `int` | `256` | `0x100` |
| `IMAGE_LENGTH` | `int` | `257` | `0x101` |
| `BITS_PER_SAMPLE` | `int` | `258` | `0x102` |
| `COMPRESSION` | `int` | `259` | `0x103` |
| `PHOTO_INTERP` | `int` | `262` | `0x106` |
| `IMAGE_DESCRIPTION` | `int` | `270` | `0x10E` |
| `STRIP_OFFSETS` | `int` | `273` | `0x111` |
| `ORIENTATION` | `int` | `274` | `0x112` |
| `SAMPLES_PER_PIXEL` | `int` | `277` | `0x115` |
| `ROWS_PER_STRIP` | `int` | `278` | `0x116` |
| `STRIP_BYTE_COUNT` | `int` | `279` | `0x117` |
| `X_RESOLUTION` | `int` | `282` | `0x11A` |
| `Y_RESOLUTION` | `int` | `283` | `0x11B` |
| `PLANAR_CONFIGURATION` | `int` | `284` | `0x11C` |
| `RESOLUTION_UNIT` | `int` | `296` | `0x128` |
| `SOFTWARE` | `int` | `305` | `0x131` |
| `DATE_TIME` | `int` | `306` | `0x132` |
| `ARTIST` | `int` | `315` | `0x13B` |
| `HOST_COMPUTER` | `int` | `316` | `0x13C` |
| `PREDICTOR` | `int` | `317` | `0x13D` |
| `COLOR_MAP` | `int` | `320` | `0x140` |
| `TILE_WIDTH` | `int` | `322` | `0x142` |
| `SAMPLE_FORMAT` | `int` | `339` | `0x153` |
| `JPEG_TABLES` | `int` | `347` | `0x15B` |
| `METAMORPH1` | `int` | `33628` | `0x835C` |
| `METAMORPH2` | `int` | `33629` | `0x835D` |
| `IPLAB` | `int` | `34122` | `0x854A` |
| `NIH_IMAGE_HDR` | `int` | `43314` | `0xA932` |
| `META_DATA_BYTE_COUNTS` | `int` | `50838` | `0xC696` |
| `META_DATA` | `int` | `50839` | `0xC697` |
| `UNSIGNED` | `int` | `1` | `0x1` |
| `SIGNED` | `int` | `2` | `0x2` |
| `FLOATING_POINT` | `int` | `3` | `0x3` |
| `SHORT` | `int` | `3` | `0x3` |
| `LONG` | `int` | `4` | `0x4` |
| `MAGIC_NUMBER` | `int` | `1229605194` | `0x494A494A` |
| `INFO` | `int` | `1768842863` | `0x696E666F` |
| `LABELS` | `int` | `1818321516` | `0x6C61626C` |
| `RANGES` | `int` | `1918987879` | `0x72616E67` |
| `LUTS` | `int` | `1819636851` | `0x6C757473` |
| `PLOT` | `int` | `1886154612` | `0x706C6F74` |
| `ROI` | `int` | `1919904032` | `0x726F6920` |
| `OVERLAY` | `int` | `1870030194` | `0x6F766572` |
| `PROPERTIES` | `int` | `1886547824` | `0x70726F70` |

### `TiffEncoder` Static Constants
| Constant | Type | Value |
|---|---|---|
| `HDR_SIZE` | `int` | `8` |
| `MAP_SIZE` | `int` | `768` |
| `BPS_DATA_SIZE` | `int` | `6` |
| `SCALE_DATA_SIZE` | `int` | `16` |

### `ij.io.FileInfo` Pixel Format & Compression Constants
| Constant | Type | Value |
|---|---|---|
| `GRAY8` | `int` | `0` |
| `GRAY16_SIGNED` | `int` | `1` |
| `GRAY16_UNSIGNED` | `int` | `2` |
| `GRAY32_INT` | `int` | `3` |
| `GRAY32_FLOAT` | `int` | `4` |
| `COLOR8` | `int` | `5` |
| `RGB` | `int` | `6` |
| `RGB_PLANAR` | `int` | `7` |
| `BITMAP` | `int` | `8` |
| `ARGB` | `int` | `9` |
| `BGR` | `int` | `10` |
| `GRAY32_UNSIGNED` | `int` | `11` |
| `RGB48` | `int` | `12` |
| `GRAY12_UNSIGNED` | `int` | `13` |
| `GRAY24_UNSIGNED` | `int` | `14` |
| `BARG` | `int` | `15` |
| `GRAY64_FLOAT` | `int` | `16` |
| `RGB48_PLANAR` | `int` | `17` |
| `ABGR` | `int` | `18` |
| `CMYK` | `int` | `19` |
| `GRAY10_UNSIGNED` | `int` | `20` |
| `UNKNOWN` | `int` | `0` |
| `RAW` | `int` | `1` |
| `TIFF` | `int` | `2` |
| `GIF_OR_JPG` | `int` | `3` |
| `FITS` | `int` | `4` |
| `BMP` | `int` | `5` |
| `DICOM` | `int` | `6` |
| `ZIP_ARCHIVE` | `int` | `7` |
| `PGM` | `int` | `8` |
| `IMAGEIO` | `int` | `9` |
| `COMPRESSION_UNKNOWN` | `int` | `0` |
| `COMPRESSION_NONE` | `int` | `1` |
| `LZW` | `int` | `2` |
| `LZW_WITH_DIFFERENCING` | `int` | `3` |
| `JPEG` | `int` | `4` |
| `PACK_BITS` | `int` | `5` |
| `ZIP` | `int` | `6` |
| `ZIP_WITH_DIFFERENCING` | `int` | `7` |

## 5. `ij.gui.Toolbar` (Tools, IDs, Names & Icon Macros)

### Tool IDs & Layout Constants
| Constant | Type | Value |
|---|---|---|
| `RECTANGLE` | `int` | `0` |
| `OVAL` | `int` | `1` |
| `POLYGON` | `int` | `2` |
| `FREEROI` | `int` | `3` |
| `LINE` | `int` | `4` |
| `POLYLINE` | `int` | `5` |
| `FREELINE` | `int` | `6` |
| `POINT` | `int` | `7` |
| `CROSSHAIR` | `int` | `7` |
| `WAND` | `int` | `8` |
| `TEXT` | `int` | `9` |
| `UNUSED` | `int` | `10` |
| `MAGNIFIER` | `int` | `11` |
| `HAND` | `int` | `12` |
| `DROPPER` | `int` | `13` |
| `ANGLE` | `int` | `14` |
| `CUSTOM1` | `int` | `15` |
| `CUSTOM2` | `int` | `16` |
| `CUSTOM3` | `int` | `17` |
| `CUSTOM4` | `int` | `18` |
| `CUSTOM5` | `int` | `19` |
| `CUSTOM6` | `int` | `20` |
| `CUSTOM7` | `int` | `21` |
| `DOUBLE_CLICK_THRESHOLD` | `int` | `650` |
| `RECT_ROI` | `int` | `0` |
| `ROUNDED_RECT_ROI` | `int` | `1` |
| `ROTATED_RECT_ROI` | `int` | `2` |
| `OVAL_ROI` | `int` | `0` |
| `ELLIPSE_ROI` | `int` | `1` |
| `BRUSH_ROI` | `int` | `2` |
| `NUM_TOOLS` | `int` | `23` |
| `MAX_EXTRA_TOOLS` | `int` | `8` |
| `MAX_TOOLS` | `int` | `31` |
| `NUM_BUTTONS` | `int` | `21` |
| `BUTTON_WIDTH` | `int` | `30` |
| `BUTTON_HEIGHT` | `int` | `31` |
| `SIZE` | `int` | `28` |
| `GAP_SIZE` | `int` | `9` |
| `OFFSET` | `int` | `7` |
| `BRUSH_SIZE` | `String` | `"toolbar.brush.size"` |
| `CORNER_DIAMETER` | `String` | `"toolbar.arc.size"` |
| `SPARE1` | `int` | `10` |
| `SPARE2` | `int` | `15` |
| `SPARE3` | `int` | `16` |
| `SPARE4` | `int` | `17` |
| `SPARE5` | `int` | `18` |
| `SPARE6` | `int` | `19` |
| `SPARE7` | `int` | `20` |
| `SPARE8` | `int` | `21` |
| `SPARE9` | `int` | `22` |

### Tool Names & Descriptions in `ij/gui/Toolbar.class`
- `Rectangle`
- `Rounded Rectangle`
- `Rotated Rectangle`
- `Oval selections`
- `Elliptical selections`
- `Selection Brush Tool`
- `Point Tool`
- `Multi-point Tool`
- `Straight Line`
- `Segmented Line`
- `Freehand Line`
- `Arrow tool`
- `Color Picker...`
- `Rectangle, *rounded rect* or rotated rect`
- `Rectangle, rounded rect or *rotated rect*`
- `*Rectangle*, rounded rect or rotated rect`
- `Oval, elliptical or *brush* selections`
- `Oval, *elliptical* or brush selections`
- `*Oval*, elliptical or brush selections`
- `Polygon selections`
- `Freehand selections`
- `*Multi-point* or point`
- `*Point* or multi-point`
- `Wand (tracing) tool`
- `Text tool (double-click to configure)`
- `Magnifying glass (or "+" and "-" keys; alt or long click for menu)`
- `Scrolling tool (or press space bar and drag)`
- `Angle tool`
- `Arrow Tool...`
- `ij.plugin.frame.LineWidthAdjuster`
- `Point Tool...`
- `Wand Tool...`
- `Color Picker`
- `Selection Brush`
- `Angle Tool`
- `Arrow`
- `Overlay Brush`
- `OverlayBrush`
- `Brush`
- `Paintbrush`
- `Pencil`
- `Flood Fill`
- `/macros/FloodFillTool.txt`
- `Spray Can`
- `/macros/SprayCanTool.txt`
- `Developer Menu`
- `/macros/DeveloperMenuTool.txt`
- `Stacks Menu`
- `/macros/StacksMenuTool.txt`
- `LUT Menu`
- `/macros/LUTMenuTool.txt`
- `Flood Filler`
- `Paintbrush Tool`
- `Flood Fill Tool`

### Built-in Vector Icon Strings (`Toolbar`, `ij.plugin.tool.*`, `macros/*Tool*.txt`)
- `Toolbar` More Tools (`>>`) icon: `C900T0d18>T6d18>`
- `ArrowTool`: `C037L0ff0L74f0Lb8f0L74b8`
- `BrushTool`: `C037L4990L90b0Lc1c3L82a4Lb58bL7c4fDb4L494fC123L5a5dL6b6cD7b`
- `OverlayBrushTool`: `C037La077Ld098L6859L4a2fL2f4fL3f99L5e9bL9b98L6888L5e8dL888cC123P2f7f9ebdcaf70`
- `PixelInspectionTool`: `Cb00T3b09PT8b09xC037L2e0cL0c02L0220L20d0Pd0f2fcde2e0BccP125665210`
- `PixelInspector`: `CCCCCC`, `Radius:`
- `PlugInTool`: `C037T5f16`
- `RoiRotationTool`: `C037D06D15D16D24D25D26D27D28D29D2aD33D34D35D36D37D3bD3cD42D43D44D45D46D47D48D4cD4dDb1Db2Db6Db7Db8Db9DbaDbbDbcDc2Dc3Dc7Dc8Dc9DcaDcbDd4Dd5Dd6Dd7Dd8Dd9DdaDe8De9Df8CabcD05D14D17D18D19D1aD23D2bD2cD32D3dD41D51D52D53D54D55D56D57D58Da6Da7Da8Da9DaaDabDacDadDbdDc1DccDd2Dd3DdbDe4De5De6De7DeaDf9`
- `macros/Circle_Tool.txt`: `Circle Tool - C00cO11cc`
- `macros/CommandFinderTool.txt`: `Command Finder Action Tool - C037T0e17CTce17F`
- `macros/DeveloperMenuTool.txt`: `Developer Menu Tool - C037T0b14DT9b12eTfb12v`
- `macros/LUTMenuTool.txt`: `LUT Menu Tool - C037T0b10LT6b10UTeb10T`
- `macros/Label_Tool.txt`: `Label Tool (double click for options) - C037o0d55L3d65L65f5T830ca`
- `macros/MagicMontageTools.txt`: `Auto Montage Action Tool - C66fF0077C6f6F9977Cf66F9077C888F0977`
- `macros/MagicMontageTools.txt`: `Select Panels Tool - Cf44R0077R9077C888R9977R0977`
- `macros/MagicMontageTools.txt`: `Montage Shuffler Tool - C888R0077R9977C44fR0977R9077`
- `macros/MagicMontageTools.txt`: `Annotation Tool - C700 T2709A T8709B T1f09C T8f09D`
- `macros/MagicMontageTools.txt`: `Montage Sync Tool - C800L07f7L707fG`
- `macros/MagicMontageTools.txt`: `Magic Montage Menu Tool - C800G027ff200`
- `macros/MagicMontageTools.txt`: `Magic Montage Help Action Tool - C911T4e18?`
- `macros/Overlay Editing Tools.txt`: `Move Overlay Tool - C037O33aaL03f3L303f`
- `macros/Overlay Editing Tools.txt`: `Select Overlay Tool - Ce00R22fbC0e0o0044C037L77ffL777aL77a7`
- `macros/Overlay Editing Tools.txt`: `Align Overlay Menu Tool - C037L00f0R2244R8248`
- `macros/Overlay Editing Tools.txt`: `Delete Overlay Tool - C037R00ddB58Cd00L0088L0880`
- `macros/Overlay Editing Tools.txt`: `Overlay Toolset Help Action Tool - C037T3f18?`
- `macros/RoiMenuTool.txt`: `ROI Menu Tool - C037T0d15RT8c12oTfc12i`
- `macros/StacksMenuTool.txt`: `Stacks Menu Tool - C037T0b11ST8b09tTcb09k`

## 6. `ij.plugin.LutLoader` (Built-in Lookup Tables & Palette Generators)

- **Built-in LUT arguments in `LutLoader.class`**: `invert`, `3-3-2 rgb`, `3-3-2 RGB`, `red/green`, `redgreen`, `fire`, `grays`, `ice`, `spectrum`, `red`, `green`, `blue`, `cyan`, `magenta`, `yellow`, `RGB images do not use LUTs`
- **Algorithmic palettes**: `grays` (linear 0..255), `primaryColor(color)` (bitmask `4`=R, `2`=G, `1`=B -> `red`, `green`, `blue`, `cyan`, `magenta`, `yellow`), `spectrum` (HSB hue `i/255.0`), `rgb332` (`R=i&0xE0`, `G=(i<<3)&0xE0`, `B=(i<<6)&0xC0`), `redGreen` (0..127 R ramp, 128..255 G ramp), `fire` & `ice` (32 control points linearly interpolated to 256 via `interpolate()`).

### `fire` 32-Point RGB Control Table (interpolated to 256)
- **R**: `[0, 0, 1, 25, 49, 73, 98, 122, 146, 162, 173, 184, 195, 207, 217, 229, 240, 252, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]`
- **G**: `[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 14, 35, 57, 79, 101, 117, 133, 147, 161, 175, 190, 205, 219, 234, 248, 255, 255, 255, 255]`
- **B**: `[0, 61, 96, 130, 165, 192, 220, 227, 210, 181, 151, 122, 93, 64, 35, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 35, 98, 160, 223, 255]`

### `ice` 32-Point RGB Control Table (interpolated to 256)
- **R**: `[0, 0, 0, 0, 0, 0, 19, 29, 50, 48, 79, 112, 134, 158, 186, 201, 217, 229, 242, 250, 250, 250, 250, 251, 250, 250, 250, 250, 251, 251, 243, 230]`
- **G**: `[156, 165, 176, 184, 190, 196, 193, 184, 171, 162, 146, 125, 107, 93, 81, 87, 92, 97, 95, 93, 93, 90, 85, 69, 64, 54, 47, 35, 19, 0, 4, 0]`
- **B**: `[140, 147, 158, 166, 170, 176, 209, 220, 234, 225, 236, 246, 250, 251, 250, 250, 245, 230, 230, 222, 202, 180, 163, 142, 123, 114, 106, 94, 84, 64, 26, 27]`

### Built-in LUT Generator Methods
- `public static java.awt.image.IndexColorModel getLut(String)`
- `public void run(String)`
- `private ij.io.FileInfo getBuiltInLut(String)`
- `private void showLut(ij.io.FileInfo, boolean)`
- `private void saveLUTName(ij.ImagePlus, ij.io.FileInfo)`
- `package void invertLut()`
- `package int fire(byte[], byte[], byte[])`
- `package int grays(byte[], byte[], byte[])`
- `package int primaryColor(int, byte[], byte[], byte[])`
- `package int ice(byte[], byte[], byte[])`
- `package int spectrum(byte[], byte[], byte[])`
- `package int rgb332(byte[], byte[], byte[])`
- `package int redGreen(byte[], byte[], byte[])`
- `package void interpolate(byte[], byte[], byte[], int)`
- `public static ij.process.LUT openLut(String)`
- `package boolean openLut(ij.io.FileInfo)`
- `private void error(String)`
- `package int openBinaryLut(ij.io.FileInfo, boolean, boolean)`
- `package int openTextLut(ij.io.FileInfo)`
- `private void createImage(ij.io.FileInfo, boolean)`
- `public static java.awt.image.IndexColorModel open(String)`
- `public static java.awt.image.IndexColorModel open(java.io.InputStream)`
- `public static ij.process.ByteProcessor createImage(java.awt.image.IndexColorModel)`

### Menu LUTs Registered in `IJ_Props.txt` (`lookup*`, 15 items)
- `lookup01="Invert LUT",ij.plugin.LutLoader("invert")`
- `lookup02="Apply LUT",ij.plugin.filter.LutApplier`
- `lookup03=-`
- `lookup04="Fire",ij.plugin.LutLoader("fire")`
- `lookup05="Grays",ij.plugin.LutLoader("grays")`
- `lookup06="Ice",ij.plugin.LutLoader("ice")`
- `lookup07="Spectrum",ij.plugin.LutLoader("spectrum")`
- `lookup08="3-3-2 RGB",ij.plugin.LutLoader("3-3-2 RGB")`
- `lookup09="Red",ij.plugin.LutLoader("red")`
- `lookup10="Green",ij.plugin.LutLoader("green")`
- `lookup11="Blue",ij.plugin.LutLoader("blue")`
- `lookup12="Cyan",ij.plugin.LutLoader("cyan")`
- `lookup13="Magenta",ij.plugin.LutLoader("magenta")`
- `lookup14="Yellow",ij.plugin.LutLoader("yellow")`
- `lookup15="Red/Green",ij.plugin.LutLoader("redgreen")`

## 7. `ij.measure.Measurements` (Bitmask Constants)

| Constant | Decimal | Hex | Bit Position |
|---|---:|---|---|
| `AREA` | `1` | `0x00000001` | `1 << 0` |
| `MEAN` | `2` | `0x00000002` | `1 << 1` |
| `STD_DEV` | `4` | `0x00000004` | `1 << 2` |
| `MODE` | `8` | `0x00000008` | `1 << 3` |
| `MIN_MAX` | `16` | `0x00000010` | `1 << 4` |
| `CENTROID` | `32` | `0x00000020` | `1 << 5` |
| `CENTER_OF_MASS` | `64` | `0x00000040` | `1 << 6` |
| `PERIMETER` | `128` | `0x00000080` | `1 << 7` |
| `LIMIT` | `256` | `0x00000100` | `1 << 8` |
| `RECT` | `512` | `0x00000200` | `1 << 9` |
| `LABELS` | `1024` | `0x00000400` | `1 << 10` |
| `ELLIPSE` | `2048` | `0x00000800` | `1 << 11` |
| `INVERT_Y` | `4096` | `0x00001000` | `1 << 12` |
| `CIRCULARITY` | `8192` | `0x00002000` | `1 << 13` |
| `SHAPE_DESCRIPTORS` | `8192` | `0x00002000` | `1 << 13` |
| `FERET` | `16384` | `0x00004000` | `1 << 14` |
| `INTEGRATED_DENSITY` | `32768` | `0x00008000` | `1 << 15` |
| `MEDIAN` | `65536` | `0x00010000` | `1 << 16` |
| `SKEWNESS` | `131072` | `0x00020000` | `1 << 17` |
| `KURTOSIS` | `262144` | `0x00040000` | `1 << 18` |
| `AREA_FRACTION` | `524288` | `0x00080000` | `1 << 19` |
| `SLICE` | `1048576` | `0x00100000` | `1 << 20` |
| `STACK_POSITION` | `1048576` | `0x00100000` | `1 << 20` |
| `SCIENTIFIC_NOTATION` | `2097152` | `0x00200000` | `1 << 21` |
| `ADD_TO_OVERLAY` | `4194304` | `0x00400000` | `1 << 22` |
| `NaN_EMPTY_CELLS` | `8388608` | `0x00800000` | `1 << 23` |
| `MAX_STANDARDS` | `20` | `0x00000014` | `composite/special` |
| `ALL_STATS` | `1043199` | `0x000FEAFF` | `composite/special` |
