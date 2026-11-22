# Packages `ij.plugin.frame` & `ij.plugin.tool` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 32 | **Inner classes**: 11 | **Total fields**: 708 | **Total methods**: 779

## Class Index

- `ij.plugin.frame.Channels` — 19 fields, 10 methods
- `ij.plugin.frame.ColorCanvas` — 18 fields, 17 methods
- `ij.plugin.frame.ColorGenerator` — 4 fields, 10 methods
- `ij.plugin.frame.ColorPicker` — 10 fields, 4 methods
- `ij.plugin.frame.ColorThresholder` (+1 inner) — 77 fields, 38 methods
- `ij.plugin.frame.Commands` — 9 fields, 8 methods
- `ij.plugin.frame.ContrastAdjuster` — 70 fields, 42 methods
- `ij.plugin.frame.ContrastPlot` — 14 fields, 10 methods
- `ij.plugin.frame.DisplayChangeEvent` — 8 fields, 5 methods
- `ij.plugin.frame.DisplayChangeListener` — 0 fields, 1 methods
- `ij.plugin.frame.Editor` — 77 fields, 91 methods
- `ij.plugin.frame.Fitter` (+1 inner) — 15 fields, 20 methods
- `ij.plugin.frame.IJEventMulticaster` — 0 fields, 4 methods
- `ij.plugin.frame.LineWidthAdjuster` — 11 fields, 11 methods
- `ij.plugin.frame.MemoryMonitor` (+1 inner) — 15 fields, 6 methods
- `ij.plugin.frame.PasteController` — 3 fields, 3 methods
- `ij.plugin.frame.PlugInDialog` — 0 fields, 12 methods
- `ij.plugin.frame.PlugInFrame` — 1 fields, 12 methods
- `ij.plugin.frame.Recorder` (+1 inner) — 26 fields, 65 methods
- `ij.plugin.frame.RoiManager` (+5 inner) — 64 fields, 148 methods
- `ij.plugin.frame.SyncWindows` — 24 fields, 41 methods
- `ij.plugin.frame.ThresholdAdjuster` — 75 fields, 47 methods
- `ij.plugin.frame.ThresholdPlot` — 18 fields, 11 methods
- `ij.plugin.frame.TrimmedLabel` — 1 fields, 3 methods
- `ij.plugin.tool.ArrowTool` — 1 fields, 7 methods
- `ij.plugin.tool.BrushTool` (+1 inner) — 25 fields, 27 methods
- `ij.plugin.tool.MacroToolRunner` — 1 fields, 5 methods
- `ij.plugin.tool.OverlayBrushTool` (+1 inner) — 19 fields, 19 methods
- `ij.plugin.tool.PixelInspectionTool` — 1 fields, 7 methods
- `ij.plugin.tool.PixelInspector` — 42 fields, 29 methods
- `ij.plugin.tool.PlugInTool` — 0 fields, 16 methods
- `ij.plugin.tool.RoiRotationTool` — 27 fields, 9 methods

---

# Subpackage `ij.plugin.frame` (24 top-level classes)

## `Channels`
- **Declaration**: `public class ij.plugin.frame.Channels` extends `ij.plugin.frame.PlugInDialog` implements `ij.plugin.PlugIn`, `java.awt.event.ItemListener`, `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `Channels.java` | Fields: 19 | Methods: 10
- **Key Strings**: `Channels`, `Channel`, `Help`, `CompositeProjection`, `Max`, `max`, `Min`, `min`, `Invert`, `invert`

**Fields:**
- `private static final String[] modes`
- `private static final int COMP` = `0`
- `private static final int COLOR` = `1`
- `private static final int GRAY` = `2`
- `private static final int DIVIDER` = `3`
- `private static final int MAX` = `4`
- `private static final int MIN` = `5`
- `private static final int INVERT` = `6`
- `private static String[] menuItems`
- `private static String moreLabel`
- `public static final String help` = `"<html><h1>Composite Display Modes</h1><font size=+1><ul><li> <u>Composite</u>..."`
- `private java.awt.Choice choice`
- `private java.awt.Checkbox[] checkbox`
- `private java.awt.Button helpButton`
- `private java.awt.Button moreButton`
- `private static ij.plugin.frame.Channels instance`
- `private int id`
- `private static java.awt.Point location`
- `private java.awt.PopupMenu pm`

**Methods:**
- `public Channels()`
- `public void update()`
- `public static void updateChannels()`
- `package void addPopupItem(String)`
- `package ij.CompositeImage getImage()`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public static java.awt.Frame getInstance()`
- `public void close()`
- `package static static {}`

## `ColorCanvas`
- **Declaration**: `class ij.plugin.frame.ColorCanvas` extends `java.awt.Canvas` implements `java.awt.event.MouseListener`, `java.awt.event.MouseMotionListener`
- **Meta**: Java classfile v52.0 | Source: `ColorPicker.java` | Fields: 18 | Methods: 17
- **Key Strings**: `Click to flip foreground and background colors`, `Click to reset foreground to white, background to black`, `Click to switch to background selection mode`, `Click to switch to foreground selection mode`, `Background`, `Foreground`, `Color`, `red=`, `, green=`, `, blue=`

**Fields:**
- `private static java.awt.Cursor defaultCursor`
- `private static java.awt.Cursor crosshairCursor`
- `package int ybase`
- `package java.awt.Rectangle flipperRect`
- `package java.awt.Rectangle resetRect`
- `package java.awt.Rectangle foreground1Rect`
- `package java.awt.Rectangle foreground2Rect`
- `package java.awt.Rectangle background1Rect`
- `package java.awt.Rectangle background2Rect`
- `package int width`
- `package int height`
- `package java.util.Vector colors`
- `package boolean background`
- `package long mouseDownTime`
- `package ij.plugin.frame.ColorGenerator ip`
- `package ij.plugin.frame.ColorPicker cp`
- `package double scale`
- `package String status`

**Methods:**
- `public ColorCanvas(int, int, ij.plugin.frame.ColorPicker, ij.plugin.frame.ColorGenerator, double)`
- `public java.awt.Dimension getPreferredSize()`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `package String pad(int)`
- `package void setDrawingColor(int, int, boolean)`
- `package void editColor()`
- `public void refreshColors()`
- `private void showStatus(String, int)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `package static static {}`

## `ColorGenerator`
- **Declaration**: `class ij.plugin.frame.ColorGenerator` extends `ij.process.ColorProcessor`
- **Meta**: Java classfile v52.0 | Source: `ColorPicker.java` | Fields: 4 | Methods: 10

**Fields:**
- `private int ybase`
- `private int w`
- `private int h`
- `private int[] colors`

**Methods:**
- `public ColorGenerator(int, int, int[])`
- `package void drawColors(int, int, int, int)`
- `package void drawColor(int, int, java.awt.Color)`
- `public void refreshBackground(boolean)`
- `public void refreshForeground(boolean)`
- `private void drawLabel(String, java.awt.Color, int, int)`
- `package void drawSpectrum(double)`
- `package void drawRamp()`
- `package void resetBW()`
- `package void flipper()`

## `ColorPicker`
- **Declaration**: `public class ij.plugin.frame.ColorPicker` extends `ij.plugin.frame.PlugInDialog`
- **Meta**: Java classfile v52.0 | Source: `ColorPicker.java` | Fields: 10 | Methods: 4
- **Key Strings**: `CP`, `cp.loc`

**Fields:**
- `public static int ybase`
- `private int colorWidth`
- `private int colorHeight`
- `private int columns`
- `private int rows`
- `private static final String LOC_KEY` = `"cp.loc"`
- `private static ij.plugin.frame.ColorPicker instance`
- `private ij.plugin.frame.ColorGenerator cg`
- `private java.awt.Canvas colorCanvas`
- `package java.awt.TextField colorField`

**Methods:**
- `public ColorPicker()`
- `public void close()`
- `public static void update()`
- `package static static {}`

## `ColorThresholder`
- **Declaration**: `public class ij.plugin.frame.ColorThresholder` extends `ij.plugin.frame.PlugInFrame` implements `ij.plugin.PlugIn`, `ij.measure.Measurements`, `java.awt.event.ActionListener`, `java.awt.event.AdjustmentListener`, `java.awt.event.FocusListener`, `java.awt.event.ItemListener`, `Runnable`
- **Meta**: Java classfile v52.0 | Source: `ColorThresholder.java` | Fields: 77 | Methods: 38 | Inner classes: 1
- **Key Strings**: `Threshold Color`, `Color Thresholder`, `BandAdjuster`, `Hue`, `Pass`, `Saturation`, `Brightness`, `Thresholding method:`, `Threshold color:`, `Color space:`

**Fields:**
- `private static final int HSB` = `0`
- `private static final int RGB` = `1`
- `private static final int LAB` = `2`
- `private static final int YUV` = `3`
- `private static final String[] colorSpaces`
- `private boolean flag`
- `private int colorSpace`
- `private Thread thread`
- `private static java.awt.Frame instance`
- `private ij.plugin.frame.ColorThresholder$BandPlot plot`
- `private ij.plugin.frame.ColorThresholder$BandPlot splot`
- `private ij.plugin.frame.ColorThresholder$BandPlot bplot`
- `private int sliderRange`
- `private java.awt.Panel panel`
- `private java.awt.Panel panelt`
- `private java.awt.Button originalB`
- `private java.awt.Button filteredB`
- `private java.awt.Button stackB`
- `private java.awt.Button helpB`
- `private java.awt.Button sampleB`
- `private java.awt.Button resetallB`
- `private java.awt.Button newB`
- `private java.awt.Button macroB`
- `private java.awt.Button selectB`
- `private java.awt.Checkbox bandPassH`
- `private java.awt.Checkbox bandPassS`
- `private java.awt.Checkbox bandPassB`
- `private java.awt.Checkbox darkBackground`
- `private java.awt.CheckboxGroup colourMode`
- `private java.awt.Choice colorSpaceChoice`
- `private java.awt.Choice methodChoice`
- `private java.awt.Choice modeChoice`
- `private int previousImageID`
- `private int previousSlice`
- `private ij.ImageJ ij`
- `private int minHue`
- `private int minSat`
- `private int minBri`
- `private int maxHue`
- `private int maxSat`
- `private int maxBri`
- `private java.awt.Scrollbar minSlider`
- `private java.awt.Scrollbar maxSlider`
- `private java.awt.Scrollbar minSlider2`
- `private java.awt.Scrollbar maxSlider2`
- `private java.awt.Scrollbar minSlider3`
- `private java.awt.Scrollbar maxSlider3`
- `private java.awt.Label label1`
- `private java.awt.Label label2`
- `private java.awt.Label label3`
- `private java.awt.Label label4`
- `private java.awt.Label label5`
- `private java.awt.Label label6`
- `private java.awt.Label labelh`
- `private java.awt.Label labels`
- `private java.awt.Label labelb`
- `private java.awt.Label labelf`
- `private boolean done`
- `private byte[] hSource`
- `private byte[] sSource`
- `private byte[] bSource`
- `private boolean applyingStack`
- `private static final int DEFAULT` = `0`
- `private static String[] methodNames`
- `private static String method`
- `private static ij.process.AutoThresholder thresholder`
- `private static final int RED` = `0`
- `private static final int WHITE` = `1`
- `private static final int BLACK` = `2`
- `private static final int BLACK_AND_WHITE` = `3`
- `private static final String[] modes`
- `private static int mode`
- `private int numSlices`
- `private ij.ImageStack stack`
- `private int width`
- `private int height`
- `private int numPixels`

**Methods:**
- `public ColorThresholder()`
- `public void run()`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `public synchronized void itemStateChanged(java.awt.event.ItemEvent)`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package void createSelection()`
- `package void generateMacro()`
- `package void showHelp()`
- `package void sample()`
- `private boolean checkImage()`
- `package boolean setup(ij.ImagePlus)`
- `package void autoSetThreshold()`
- `package void updatePlot()`
- `package void updateLabels()`
- `package void updateNames()`
- `package void updateScrollBars()`
- `package void adjustMinHue(int)`
- `package void adjustMaxHue(int)`
- `package void adjustMinSat(int)`
- `package void adjustMaxSat(int)`
- `package void adjustMinBri(int)`
- `package void adjustMaxBri(int)`
- `package void apply(ij.ImagePlus)`
- `package java.awt.Color thresholdColor()`
- `package void applyStack()`
- `package void reset(ij.ImagePlus)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void close()`
- `public static void getLab(ij.process.ImageProcessor, byte[], byte[], byte[])`
- `public void getYUV(ij.process.ImageProcessor, byte[], byte[], byte[])`
- `public static void RGBtoLab()`
- `private static ij.process.ImageProcessor RGBtoLab(ij.process.ImageProcessor)`
- `public static void RGBtoYUV()`
- `package static void RGBtoYUV(ij.process.ImageProcessor)`
- `package static synthetic int access$000(ij.plugin.frame.ColorThresholder)`
- `package static static {}`

### `ColorThresholder$BandPlot`
- **Declaration**: `class ij.plugin.frame.ColorThresholder$BandPlot` extends `java.awt.Canvas` implements `ij.measure.Measurements`, `java.awt.event.MouseListener`
- **Meta**: Java classfile v52.0 | Source: `ColorThresholder.java` | Fields: 14 | Methods: 11

**Fields:**
- `package final int WIDTH` = `256`
- `package final int HEIGHT` = `64`
- `package double minHue`
- `package double minSat`
- `package double minBri`
- `package double maxHue`
- `package double maxSat`
- `package double maxBri`
- `package int[] histogram`
- `package java.awt.Color[] hColors`
- `package int hmax`
- `package java.awt.Image os`
- `package java.awt.Graphics osg`
- `package final synthetic ij.plugin.frame.ColorThresholder this$0`

**Methods:**
- `public ColorThresholder$BandPlot(ij.plugin.frame.ColorThresholder)`
- `public java.awt.Dimension getPreferredSize()`
- `package void setHistogram(ij.ImagePlus, int)`
- `package int[] getHistogram()`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`


## `Commands`
- **Declaration**: `public class ij.plugin.frame.Commands` extends `ij.plugin.frame.PlugInFrame` implements `java.awt.event.ActionListener`, `java.awt.event.ItemListener`, `ij.CommandListener`
- **Meta**: Java classfile v52.0 | Source: `Commands.java` | Fields: 9 | Methods: 8
- **Key Strings**: `Commands`, `commands.cmds`, `---------------`, `Edit`, `commands.loc`, `Debug Mode \| Hyperstack \|`, `Cmd`, `OK`, `Reset`, `Are you sure you want to reset?`

**Fields:**
- `public static final String LOC_KEY` = `"commands.loc"`
- `public static final String CMDS_KEY` = `"commands.cmds"`
- `public static final int MAX_COMMANDS` = `20`
- `private static java.awt.Frame instance`
- `private static final String divider` = `"---------------"`
- `private static final String[] commands`
- `private java.awt.List list`
- `private String command`
- `private java.awt.Button button`

**Methods:**
- `public Commands()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public String commandExecuting(String)`
- `private int getDividerIndex()`
- `private void reset()`
- `public void close()`
- `package static static {}`

## `ContrastAdjuster`
- **Declaration**: `public class ij.plugin.frame.ContrastAdjuster` extends `ij.plugin.frame.PlugInDialog` implements `Runnable`, `java.awt.event.ActionListener`, `java.awt.event.AdjustmentListener`, `java.awt.event.ItemListener`
- **Meta**: Java classfile v52.0 | Source: `ContrastAdjuster.java` | Fields: 70 | Methods: 42
- **Key Strings**: `B&C`, `Monospaced`, `--------`, `------------`, `wl`, `balance`, `W&L`, `Color`, `b&c.loc`, `West`

**Fields:**
- `public static final String LOC_KEY` = `"b&c.loc"`
- `public static final String[] sixteenBitRanges`
- `package static final int AUTO_THRESHOLD` = `5000`
- `package static final String[] channelLabels`
- `package static final String[] altChannelLabels`
- `package static final int[] channelConstants`
- `package ij.plugin.frame.ContrastPlot plot`
- `package Thread thread`
- `private static ij.plugin.frame.ContrastAdjuster instance`
- `package int minSliderValue`
- `package int maxSliderValue`
- `package int brightnessValue`
- `package int contrastValue`
- `package int sliderRange`
- `package boolean doAutoAdjust`
- `package boolean doReset`
- `package boolean doSet`
- `package boolean doApplyLut`
- `package java.awt.Panel panel`
- `package java.awt.Panel tPanel`
- `package java.awt.Button autoB`
- `package java.awt.Button resetB`
- `package java.awt.Button setB`
- `package java.awt.Button applyB`
- `package int previousImageID`
- `package int previousType`
- `package int previousSlice`
- `package ij.ImageJ ij`
- `package double min`
- `package double max`
- `package double previousMin`
- `package double previousMax`
- `package double defaultMin`
- `package double defaultMax`
- `package int contrast`
- `package int brightness`
- `package boolean RGBImage`
- `package java.awt.Scrollbar minSlider`
- `package java.awt.Scrollbar maxSlider`
- `package java.awt.Scrollbar contrastSlider`
- `package java.awt.Scrollbar brightnessSlider`
- `package java.awt.Label minLabel`
- `package java.awt.Label maxLabel`
- `package java.awt.Label windowLabel`
- `package java.awt.Label levelLabel`
- `package boolean done`
- `package int autoThreshold`
- `package java.awt.GridBagLayout gridbag`
- `package java.awt.GridBagConstraints c`
- `package int y`
- `package boolean windowLevel`
- `package boolean balance`
- `package java.awt.Font monoFont`
- `package java.awt.Font sanFont`
- `package int channels`
- `package java.awt.Choice choice`
- `private String blankLabel8`
- `private String blankLabel12`
- `private double scale`
- `private int digits`
- `package static final int RESET` = `0`
- `package static final int AUTO` = `1`
- `package static final int SET` = `2`
- `package static final int APPLY` = `3`
- `package static final int THRESHOLD` = `4`
- `package static final int MIN` = `5`
- `package static final int MAX` = `6`
- `package static final int BRIGHTNESS` = `7`
- `package static final int CONTRAST` = `8`
- `package static final int UPDATE` = `9`

**Methods:**
- `public ContrastAdjuster()`
- `public void run(String)`
- `package void addBalanceChoices()`
- `package void addLabel(String, java.awt.Label)`
- `package void setup()`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `public synchronized void actionPerformed(java.awt.event.ActionEvent)`
- `package ij.process.ImageProcessor setup(ij.ImagePlus)`
- `package void setupNewImage(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void setMinAndMax(ij.ImagePlus, double, double)`
- `package void updatePlot()`
- `package void updateLabels(ij.ImagePlus)`
- `package void updateScrollBars(java.awt.Scrollbar, boolean)`
- `package int scaleDown(double)`
- `package void doMasking(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void adjustMin(ij.ImagePlus, ij.process.ImageProcessor, double)`
- `package void adjustMax(ij.ImagePlus, ij.process.ImageProcessor, double)`
- `private void resetRGB(ij.process.ImageProcessor)`
- `package void adjustBrightness(ij.ImagePlus, ij.process.ImageProcessor, double)`
- `package void adjustContrast(ij.ImagePlus, ij.process.ImageProcessor, int)`
- `package void reset(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void plotHistogram(ij.ImagePlus)`
- `package void apply(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void applyRGB(ij.ImagePlus, ij.process.ImageProcessor)`
- `private void applyRGBStack(ij.ImagePlus)`
- `package void setThreshold(ij.process.ImageProcessor)`
- `package void autoAdjust(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void setMinAndMax(ij.ImagePlus, ij.process.ImageProcessor)`
- `private void propagate(ij.ImagePlus)`
- `public static int get16bitRangeIndex()`
- `public static int set16bitRange(int)`
- `public static String[] getSixteenBitRanges()`
- `package void setWindowLevel(ij.ImagePlus, ij.process.ImageProcessor)`
- `public static void recordSetMinAndMax(double, double)`
- `public void run()`
- `package void doUpdate()`
- `public void close()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public synchronized void itemStateChanged(java.awt.event.ItemEvent)`
- `public void updateAndDraw()`
- `public static void update()`
- `package static static {}`

## `ContrastPlot`
- **Declaration**: `class ij.plugin.frame.ContrastPlot` extends `java.awt.Canvas` implements `java.awt.event.MouseListener`
- **Meta**: Java classfile v52.0 | Source: `ContrastAdjuster.java` | Fields: 14 | Methods: 10

**Fields:**
- `package static final int WIDTH` = `128`
- `package static final int HEIGHT` = `64`
- `package double defaultMin`
- `package double defaultMax`
- `package double min`
- `package double max`
- `package int[] histogram`
- `package int hmax`
- `package java.awt.Image os`
- `package java.awt.Graphics osg`
- `package java.awt.Color color`
- `package double scale`
- `package int width`
- `package int height`

**Methods:**
- `public ContrastPlot()`
- `public java.awt.Dimension getPreferredSize()`
- `package void setHistogram(ij.process.ImageStatistics, java.awt.Color)`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`

## `DisplayChangeEvent`
- **Declaration**: `class ij.plugin.frame.DisplayChangeEvent` extends `java.util.EventObject`
- **Meta**: Java classfile v52.0 | Source: `SyncWindows.java` | Fields: 8 | Methods: 5

**Fields:**
- `public static final int X` = `1`
- `public static final int Y` = `2`
- `public static final int Z` = `3`
- `public static final int ZOOM` = `4`
- `public static final int T` = `5`
- `public static final int CHANNEL` = `6`
- `private int type`
- `private int value`

**Methods:**
- `public DisplayChangeEvent(Object, int, int)`
- `public int getType()`
- `public void setType(int)`
- `public int getValue()`
- `public void setValue(int)`

## `DisplayChangeListener`
- **Declaration**: `interface ij.plugin.frame.DisplayChangeListener` implements `java.util.EventListener`
- **Meta**: Java classfile v52.0 | Source: `SyncWindows.java` | Fields: 0 | Methods: 1

**Methods:**
- `public abstract void displayChanged(ij.plugin.frame.DisplayChangeEvent)`

## `Editor`
- **Declaration**: `public class ij.plugin.frame.Editor` extends `ij.plugin.frame.PlugInFrame` implements `java.awt.event.ActionListener`, `java.awt.event.ItemListener`, `java.awt.event.TextListener`, `java.awt.event.KeyListener`, `java.awt.event.MouseListener`, `java.awt.datatransfer.ClipboardOwner`, `ij.macro.MacroConstants`, `Runnable`, `ij.macro.Debugger`
- **Meta**: Java classfile v52.0 | Source: `Editor.java` | Fields: 77 | Methods: 91
- **Key Strings**: `Editor`, `editor.font.size`, `Run`, `SansSerif`, `Install`, `North`, `.ijm`, `.js`, `.bsh`, `.py`

**Fields:**
- `public static String JavaScriptIncludes`
- `private static String JS_EXAMPLES`
- `public static final int MAX_SIZE` = `28000`
- `public static final int XINC` = `10`
- `public static final int YINC` = `18`
- `public static final int MONOSPACED` = `1`
- `public static final int MENU_BAR` = `2`
- `public static final int RUN_BAR` = `4`
- `public static final int INSTALL_BUTTON` = `8`
- `public static final int MACROS_MENU_ITEMS` = `15`
- `public static final String INTERACTIVE_NAME` = `"Interactive Interpreter"`
- `package static final String FONT_SIZE` = `"editor.font.size"`
- `package static final String FONT_MONO` = `"editor.font.mono"`
- `package static final String CASE_SENSITIVE` = `"editor.case-sensitive"`
- `package static final String DEFAULT_DIR` = `"editor.dir"`
- `package static final String INSERT_SPACES` = `"editor.spaces"`
- `package static final String TAB_INC` = `"editor.tab-inc"`
- `private static final int MACRO` = `0`
- `private static final int JAVASCRIPT` = `1`
- `private static final int BEANSHELL` = `2`
- `private static final int PYTHON` = `3`
- `private static final String[] languages`
- `private static final String[] extensions`
- `public static ij.plugin.frame.Editor currentMacroEditor`
- `private java.awt.TextArea ta`
- `private String path`
- `protected boolean changes`
- `private static String searchString`
- `private static boolean caseSensitive`
- `private static int lineNumber`
- `private static int xoffset`
- `private static int yoffset`
- `private static int nWindows`
- `private java.awt.Menu fileMenu`
- `private java.awt.Menu editMenu`
- `private java.util.Properties p`
- `private int[] macroStarts`
- `private String[] macroNames`
- `private java.awt.MenuBar mb`
- `private java.awt.Menu macrosMenu`
- `private int nMacros`
- `private ij.macro.Program pgm`
- `private int eventCount`
- `private String shortcutsInUse`
- `private int inUseCount`
- `private ij.plugin.MacroInstaller installer`
- `private static String defaultDir`
- `private boolean dontShowWindow`
- `private int[] sizes`
- `private int fontSizeIndex`
- `private java.awt.CheckboxMenuItem monospaced`
- `private static boolean wholeWords`
- `private boolean isMacroWindow`
- `private int debugStart`
- `private int debugEnd`
- `private static ij.text.TextWindow debugWindow`
- `private boolean step`
- `private int previousLine`
- `private static ij.plugin.frame.Editor instance`
- `private int runToLine`
- `private String downloadUrl`
- `private boolean downloading`
- `private ij.macro.FunctionFinder functionFinder`
- `private java.util.ArrayList undoBuffer`
- `private boolean performingUndo`
- `private boolean checkForCurlyQuotes`
- `private static int tabInc`
- `private static boolean insertSpaces`
- `private java.awt.CheckboxMenuItem insertSpacesItem`
- `private boolean interactiveMode`
- `private ij.macro.Interpreter interpreter`
- `private ij.plugin.JavaScriptEvaluator evaluator`
- `private int messageCount`
- `private String rejectMacrosMsg`
- `private java.awt.Button runButton`
- `private java.awt.Button installButton`
- `private java.awt.Choice language`

**Methods:**
- `public Editor()`
- `public Editor(String)`
- `public Editor(int, int, int, int)`
- `private static int getOptions(String)`
- `package void addMenuBar(int)`
- `public void positionWindow()`
- `package void setWindowTitle(String)`
- `public void create(String, String)`
- `public void createMacro(String, String)`
- `public void setRejectMacrosMsg(String)`
- `public String getRejectMacrosMsg()`
- `package void installMacros(String, boolean)`
- `public void open(String, String)`
- `public String getText()`
- `public java.awt.TextArea getTextArea()`
- `public void display(String, String)`
- `package void save()`
- `package void compileAndRun()`
- `package final void runMacro(boolean)`
- `public static String doInclude(String)`
- `package void evaluateMacro()`
- `package void evaluateJavaScript()`
- `public void evaluateScript(String)`
- `private void download(String)`
- `package void evaluateLine()`
- `package void print()`
- `package void printString(java.awt.PrintJob, java.awt.Graphics, String)`
- `package String detabLine(String)`
- `package void undo()`
- `package boolean copy()`
- `package void cut()`
- `private void assignToRepeatCommand()`
- `package void paste()`
- `private int offset(int)`
- `package void copyToInfo()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public static boolean openExample(String)`
- `protected void showMacroFunctions()`
- `package final void runToInsertionPoint()`
- `package final int getCurrentLine()`
- `package final void enableDebugging()`
- `package final void setDebugMode(int)`
- `public void textValueChanged(java.awt.event.TextEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `private void showLinePos()`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `private void runMacro(java.awt.event.KeyEvent)`
- `private void changeExtension(String)`
- `private void enterInteractiveMode()`
- `public void insertText(String)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `private void setExtension(String)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void close()`
- `public void saveAs()`
- `protected void revert()`
- `public void updateClassName(String, String)`
- `package void find(String)`
- `package boolean isWholeWordMatch(String, String, int)`
- `package void gotoLine()`
- `private void balance()`
- `private void maskComments(char[])`
- `private void maskQuotes(char[])`
- `private void rmaskComments(char[])`
- `package void zapGremlins()`
- `private void detab()`
- `package void selectAll()`
- `package void changeFontSize(boolean)`
- `package void saveSettings()`
- `package void setFont()`
- `package String getFontName()`
- `public void setFont(java.awt.Font)`
- `public int getFontSize()`
- `public void append(String)`
- `public void setIsMacroWindow(boolean)`
- `public static void setDefaultDirectory(String)`
- `public void lostOwnership(java.awt.datatransfer.Clipboard, java.awt.datatransfer.Transferable)`
- `public int debug(ij.macro.Interpreter, int)`
- `public static ij.plugin.frame.Editor getInstance()`
- `public static String getJSPrefix(String)`
- `public void fixLineEndings()`
- `public void showLogWindow()`
- `public boolean fileChanged()`
- `public void run()`
- `package static static {}`

## `Fitter`
- **Declaration**: `public class ij.plugin.frame.Fitter` extends `ij.plugin.frame.PlugInFrame` implements `ij.plugin.PlugIn`, `java.awt.event.ItemListener`, `java.awt.event.ActionListener`, `java.awt.event.KeyListener`, `java.awt.datatransfer.ClipboardOwner`
- **Meta**: Java classfile v52.0 | Source: `Fitter.java` | Fields: 15 | Methods: 20 | Inner classes: 1
- **Key Strings**: `Curve Fitter`, `*User-defined*`, `Fit`, `Open`, `Apply`, `Show settings`, `North`, `Monospaced`, `Center`, `Optimization: Iteration`

**Fields:**
- `package java.awt.Choice fit`
- `package java.awt.Button doIt`
- `package java.awt.Button open`
- `package java.awt.Button apply`
- `package java.awt.Checkbox settings`
- `package String fitTypeStr`
- `package java.awt.TextArea textArea`
- `package double[] dx`
- `package double[] dy`
- `package double[] x`
- `package double[] y`
- `package static ij.measure.CurveFitter cf`
- `package static int fitType`
- `package static String equation`
- `package static final int USER_DEFINED` = `-1`

**Methods:**
- `public Fitter()`
- `public boolean doFit(int)`
- `package String getEquation()`
- `public static void plot(ij.measure.CurveFitter)`
- `public static void plot(ij.measure.CurveFitter, boolean)`
- `package double sqr(double)`
- `package boolean getData()`
- `package void applyFunction()`
- `package void open()`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package String zapGremlins(String)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `private boolean copy()`
- `private void cut()`
- `private void paste()`
- `public void lostOwnership(java.awt.datatransfer.Clipboard, java.awt.datatransfer.Transferable)`
- `package static static {}`

### `Fitter$1`
- **Declaration**: `class ij.plugin.frame.Fitter$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `Fitter.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic int val$fitType`
- `package final synthetic ij.plugin.frame.Fitter this$0`

**Methods:**
- `package Fitter$1(ij.plugin.frame.Fitter, int)`
- `public final void run()`


## `IJEventMulticaster`
- **Declaration**: `class ij.plugin.frame.IJEventMulticaster` extends `java.awt.AWTEventMulticaster` implements `ij.plugin.frame.DisplayChangeListener`
- **Meta**: Java classfile v52.0 | Source: `SyncWindows.java` | Fields: 0 | Methods: 4

**Methods:**
- `package IJEventMulticaster(java.util.EventListener, java.util.EventListener)`
- `public void displayChanged(ij.plugin.frame.DisplayChangeEvent)`
- `public static ij.plugin.frame.DisplayChangeListener add(ij.plugin.frame.DisplayChangeListener, ij.plugin.frame.DisplayChangeListener)`
- `public static ij.plugin.frame.DisplayChangeListener remove(ij.plugin.frame.DisplayChangeListener, ij.plugin.frame.DisplayChangeListener)`

## `LineWidthAdjuster`
- **Declaration**: `public class ij.plugin.frame.LineWidthAdjuster` extends `ij.plugin.frame.PlugInFrame` implements `ij.plugin.PlugIn`, `Runnable`, `java.awt.event.AdjustmentListener`, `java.awt.event.TextListener`, `java.awt.event.ItemListener`
- **Meta**: Java classfile v52.0 | Source: `LineWidthAdjuster.java` | Fields: 11 | Methods: 11
- **Key Strings**: `Line Width`, `Spline fit`, `Center`, `line.loc`, `LineWidthAdjuster`, `roi = imp.getRoi();`, `roi.setStrokeWidth(`, `);`, `imp.draw();`, `Roi.setStrokeWidth`

**Fields:**
- `public static final String LOC_KEY` = `"line.loc"`
- `package int sliderRange`
- `package java.awt.Scrollbar slider`
- `package int value`
- `package boolean setText`
- `package static ij.plugin.frame.LineWidthAdjuster instance`
- `package Thread thread`
- `package boolean done`
- `package java.awt.TextField tf`
- `package java.awt.Checkbox checkbox`
- `package int lineWidth0`

**Methods:**
- `public LineWidthAdjuster()`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `public synchronized void textValueChanged(java.awt.event.TextEvent)`
- `package void setup()`
- `public void run()`
- `private static void updateRoi()`
- `package boolean isSplineFit()`
- `public void close()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public static void update()`

## `MemoryMonitor`
- **Declaration**: `public class ij.plugin.frame.MemoryMonitor` extends `ij.plugin.frame.PlugInFrame`
- **Meta**: Java classfile v52.0 | Source: `MemoryMonitor.java` | Fields: 15 | Methods: 6 | Inner classes: 1
- **Key Strings**: `Memory`, `memory.loc`, `SansSerif`, `MB`, `<1`, `%)`

**Fields:**
- `private static final double scale`
- `private static final int width`
- `private static final int height`
- `private static final String LOC_KEY` = `"memory.loc"`
- `private static ij.plugin.frame.MemoryMonitor instance`
- `private java.awt.Image image`
- `private java.awt.Graphics2D g`
- `private int frames`
- `private double[] mem`
- `private int index`
- `private long value`
- `private double defaultMax`
- `private double max`
- `private long maxMemory`
- `private boolean done`

**Methods:**
- `public MemoryMonitor()`
- `package void addText()`
- `package void updatePlot()`
- `public void close()`
- `package static synthetic java.awt.Image access$000(ij.plugin.frame.MemoryMonitor)`
- `package static static {}`

### `MemoryMonitor$PlotCanvas`
- **Declaration**: `class ij.plugin.frame.MemoryMonitor$PlotCanvas` extends `java.awt.Canvas`
- **Meta**: Java classfile v52.0 | Source: `MemoryMonitor.java` | Fields: 1 | Methods: 3

**Fields:**
- `package final synthetic ij.plugin.frame.MemoryMonitor this$0`

**Methods:**
- `package MemoryMonitor$PlotCanvas(ij.plugin.frame.MemoryMonitor)`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`


## `PasteController`
- **Declaration**: `public class ij.plugin.frame.PasteController` extends `ij.plugin.frame.PlugInFrame` implements `ij.plugin.PlugIn`, `java.awt.event.ItemListener`
- **Meta**: Java classfile v52.0 | Source: `PasteController.java` | Fields: 3 | Methods: 3
- **Key Strings**: `Paste Control`, `Transfer Mode:`, `Copy`, `Blend`, `Difference`, `Transparent-white`, `Transparent-zero`, `AND`, `OR`, `XOR`

**Fields:**
- `private java.awt.Panel panel`
- `private java.awt.Choice pasteMode`
- `private static java.awt.Frame instance`

**Methods:**
- `public PasteController()`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void close()`

## `PlugInDialog`
- **Declaration**: `public class ij.plugin.frame.PlugInDialog` extends `java.awt.Dialog` implements `ij.plugin.PlugIn`, `java.awt.event.WindowListener`, `java.awt.event.FocusListener`
- **Meta**: Java classfile v52.0 | Source: `PlugInDialog.java` | Fields: 0 | Methods: 12
- **Key Strings**: `run`, `Close`

**Methods:**
- `public PlugInDialog(String)`
- `public void run(String)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void close()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`

## `PlugInFrame`
- **Declaration**: `public class ij.plugin.frame.PlugInFrame` extends `java.awt.Frame` implements `ij.plugin.PlugIn`, `java.awt.event.WindowListener`, `java.awt.event.FocusListener`
- **Meta**: Java classfile v52.0 | Source: `PlugInFrame.java` | Fields: 1 | Methods: 12
- **Key Strings**: `run`, `Close`

**Fields:**
- `package String title`

**Methods:**
- `public PlugInFrame(String)`
- `public void run(String)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void close()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`

## `Recorder`
- **Declaration**: `public class ij.plugin.frame.Recorder` extends `ij.plugin.frame.PlugInFrame` implements `ij.plugin.PlugIn`, `java.awt.event.ActionListener`, `ij.ImageListener`, `java.awt.event.ItemListener`
- **Meta**: Java classfile v52.0 | Source: `Recorder.java` | Fields: 26 | Methods: 65 | Inner classes: 1
- **Key Strings**: `Recorder`, `Record:`, `recorder.mode`, `Plugin`, `Name:`, `Create`, `Run`, `Help`, `North`, `Monospaced`

**Fields:**
- `public static boolean record`
- `public static boolean recordInMacros`
- `private static final int MACRO` = `0`
- `private static final int JAVASCRIPT` = `1`
- `private static final int BEANSHELL` = `2`
- `private static final int PYTHON` = `3`
- `private static final int JAVA` = `4`
- `private static final String[] modes`
- `private java.awt.Choice mode`
- `private java.awt.Button createButton`
- `private java.awt.Button runButton`
- `private java.awt.Button helpButton`
- `private java.awt.TextField fileName`
- `private String fitTypeStr`
- `private static java.awt.TextArea textArea`
- `private static ij.plugin.frame.Recorder instance`
- `private static String commandName`
- `private static String commandOptions`
- `private static String defaultName`
- `private static boolean recordPath`
- `private static boolean scriptMode`
- `private static boolean imageUpdated`
- `private static int imageID`
- `private static boolean fgColorSet`
- `private static boolean bgColorSet`
- `private static boolean bbSet`

**Methods:**
- `public Recorder()`
- `public Recorder(boolean)`
- `public static void record(String)`
- `public static void setCommand(String)`
- `public static String getCommand()`
- `public static String fixPath(String)`
- `public static String fixString(String)`
- `public static void record(String, String)`
- `public static void record(String, String, String)`
- `public static void record(String, String, String, String)`
- `public static void record(String, int)`
- `public static void record(String, int, int)`
- `public static void record(String, int, int, String)`
- `public static void record(String, double, double)`
- `public static void record(String, int, int, int)`
- `public static void record(String, String, int)`
- `public static void record(String, String, int, int)`
- `public static void record(String, int, int, int, int)`
- `public static void record(String, int, int, int, int, int)`
- `public static void record(String, int, int, int, int, double)`
- `public static void record(String, String, String, int, int, int, int, int)`
- `public static void recordString(String)`
- `public static void disableCommandRecording()`
- `public static void recordCall(String)`
- `public static void recordCall(String, boolean)`
- `public static void recordCall(String, String)`
- `public static void recordRoi(ij.gui.Roi)`
- `public static void recordRoi(java.awt.Polygon, int)`
- `public static void recordScriptRoi(java.awt.Polygon, int)`
- `private static boolean javaMode()`
- `public static void recordOption(String, String)`
- `public static void recordOpen(String)`
- `public static void recordPath(String, String)`
- `public static void recordOption(String)`
- `package static void checkForDuplicate(String, String)`
- `package static String trimKey(String)`
- `public static void saveCommand()`
- `private static boolean nonAscii(String)`
- `package static boolean isTextOrTable(String)`
- `package static boolean isSaveAs()`
- `package static void appendNewImage(boolean)`
- `package static String strip(String)`
- `package static String addQuotes(String)`
- `public static String getCommandOptions()`
- `public static void resetCommandOptions()`
- `package void createMacro()`
- `package void createPlugin(String, String)`
- `public static void disablePathRecording()`
- `public static boolean scriptMode()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `package void setFileName()`
- `public void imageUpdated(ij.ImagePlus)`
- `public void imageOpened(ij.ImagePlus)`
- `public void imageClosed(ij.ImagePlus)`
- `package void runCode()`
- `package void showHelp()`
- `public void close()`
- `public String getText()`
- `public static ij.plugin.frame.Recorder getInstance()`
- `public static void setForegroundColor(java.awt.Color)`
- `public static void setBackgroundColor(java.awt.Color)`
- `public static void setBlackBackground()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `package static static {}`

### `Recorder$1`
- **Declaration**: `class ij.plugin.frame.Recorder$1` extends `java.awt.event.KeyAdapter`
- **Meta**: Java classfile v52.0 | Source: `Recorder.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.plugin.frame.Recorder this$0`

**Methods:**
- `package Recorder$1(ij.plugin.frame.Recorder)`
- `public void keyPressed(java.awt.event.KeyEvent)`


## `RoiManager`
- **Declaration**: `public class ij.plugin.frame.RoiManager` extends `ij.plugin.frame.PlugInFrame` implements `java.awt.event.ActionListener`, `java.awt.event.ItemListener`, `java.awt.event.MouseListener`, `java.awt.event.MouseWheelListener`, `javax.swing.event.ListSelectionListener`, `Iterable`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 64 | Methods: 148 | Inner classes: 5
- **Key Strings**: `ROI Manager`, `Show All`, `Labels`, `0000-0000-0000`, `Center`, `Add [t]`, `Update`, `Delete`, `Rename...`, `Measure`

**Fields:**
- `public static final String LOC_KEY` = `"manager.loc"`
- `private static final String MULTI_CROP_DIR` = `"multi-crop.dir"`
- `private static final int BUTTONS` = `11`
- `private static final int DRAW` = `0`
- `private static final int FILL` = `1`
- `private static final int LABEL` = `2`
- `private static final int SHOW_ALL` = `0`
- `private static final int SHOW_NONE` = `1`
- `private static final int LABELS` = `2`
- `private static final int NO_LABELS` = `3`
- `private static final int MENU` = `0`
- `private static final int COMMAND` = `1`
- `private static final int IGNORE_POSITION` = `-999`
- `private static final int CHANNEL` = `0`
- `private static final int SLICE` = `1`
- `private static final int FRAME` = `2`
- `private static final int SHOW_DIALOG` = `3`
- `private static int rows`
- `private static int lastNonShiftClick`
- `private static boolean allowMultipleSelections`
- `private static String moreButtonLabel`
- `private java.awt.Panel panel`
- `private static java.awt.Frame instance`
- `private static int colorIndex`
- `private javax.swing.JList list`
- `private javax.swing.DefaultListModel listModel`
- `private java.util.ArrayList rois`
- `private boolean canceled`
- `private boolean macro`
- `private boolean ignoreInterrupts`
- `private java.awt.PopupMenu pm`
- `private java.awt.Button moreButton`
- `private java.awt.Button colorButton`
- `private java.awt.Checkbox showAllCheckbox`
- `private java.awt.Checkbox labelsCheckbox`
- `private ij.gui.Overlay overlayTemplate`
- `private static boolean measureAll`
- `private static boolean onePerSlice`
- `private static boolean restoreCentered`
- `private int prevID`
- `private boolean noUpdateMode`
- `private int defaultLineWidth`
- `private java.awt.Color defaultColor`
- `private boolean firstTime`
- `private boolean appendResults`
- `private static ij.measure.ResultsTable mmResults`
- `private static ij.measure.ResultsTable mmResults2`
- `private int imageID`
- `private boolean allowRecording`
- `private boolean recordShowAll`
- `private boolean allowDuplicates`
- `private double translateX`
- `private double translateY`
- `private static String errorMessage`
- `private boolean multiCropShow`
- `private boolean multiCropSave`
- `private int multiCropFormatIndex`
- `private static double angle`
- `private static double xscale`
- `private static double yscale`
- `private static boolean scaleCentered`
- `private static boolean channel`
- `private static boolean slice`
- `private static boolean frame`

**Methods:**
- `public RoiManager()`
- `public RoiManager(boolean)`
- `package void showWindow()`
- `package void addButton(String)`
- `package void addPopupMenu()`
- `package void addPopupItem(String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `private void interpolateRois()`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `private boolean okToSet()`
- `package void add(boolean, boolean)`
- `public void addRoi(ij.gui.Roi)`
- `package boolean addRoi(boolean)`
- `package boolean addRoi(ij.gui.Roi, boolean, java.awt.Color, int)`
- `package void recordAdd(java.awt.Color, int)`
- `package String getHex(java.awt.Color)`
- `public void add(ij.gui.Roi, int)`
- `public void add(ij.ImagePlus, ij.gui.Roi, int)`
- `public void setRoi(ij.gui.Roi, int)`
- `package boolean isStandardName(String)`
- `package String getLabel(ij.ImagePlus, ij.gui.Roi, int)`
- `package void addAndDraw(boolean)`
- `package boolean delete(boolean)`
- `private void deleteOnEDT(int)`
- `package boolean update(boolean)`
- `package boolean rename(String)`
- `public void rename(int, String)`
- `package String promptForName(String)`
- `package boolean restore(ij.ImagePlus, int, boolean)`
- `private boolean restoreWithoutUpdate(ij.ImagePlus, int)`
- `public int getSliceNumber(String)`
- `package int getSliceNumber(ij.gui.Roi, String)`
- `public boolean open(String)`
- `package boolean openZip(String)`
- `public boolean save(String)`
- `package boolean saveOne(int[], String)`
- `package boolean saveMultiple(int[], String)`
- `package String getUniqueName(String[], int)`
- `private int getIndex(String[], int, String)`
- `private void listRois()`
- `package boolean measure(ij.ImagePlus)`
- `public ij.measure.ResultsTable multiMeasure(ij.ImagePlus)`
- `package boolean multiMeasure(String)`
- `public static ij.measure.ResultsTable multiMeasure(ij.ImagePlus, ij.gui.Roi[], boolean)`
- `package int getColumnCount(ij.ImagePlus, int)`
- `package void multiPlot()`
- `private void multiCrop()`
- `public void multiCrop(String, String)`
- `public void setGroup(int)`
- `public void setPosition(int)`
- `public void setPosition(int, int, int)`
- `public static void setGroup(String)`
- `package boolean drawOrFill(int)`
- `package void setProperties(java.awt.Color, int, java.awt.Color)`
- `package void flatten()`
- `public boolean getDrawLabels()`
- `private void combine()`
- `private int countPointRois(ij.gui.Roi[])`
- `private void combineRois(ij.ImagePlus, ij.gui.Roi[])`
- `package void combinePoints(ij.ImagePlus, ij.gui.Roi[])`
- `package void and()`
- `package void xor()`
- `package void addParticles()`
- `package void sort()`
- `package void specify()`
- `private void removePositions(int)`
- `private void help()`
- `private void labels()`
- `private void options()`
- `package java.awt.Panel makeButtonPanel(ij.gui.GenericDialog)`
- `package void setShowAllColor()`
- `package void split()`
- `package void showAll(int)`
- `package void updateShowAll()`
- `package int[] getAllIndexes()`
- `package ij.ImagePlus getImage()`
- `package boolean error(String)`
- `public void processWindowEvent(java.awt.event.WindowEvent)`
- `public static ij.plugin.frame.RoiManager getRoiManager()`
- `public static ij.plugin.frame.RoiManager getInstance()`
- `public static ij.plugin.frame.RoiManager getRawInstance()`
- `public static ij.plugin.frame.RoiManager getInstance2()`
- `public java.util.Hashtable getROIs()`
- `public java.awt.List getList()`
- `public int getCount()`
- `public int selected()`
- `public int getRoiIndex(ij.gui.Roi)`
- `public int getSelectedIndex()`
- `public ij.gui.Roi getRoi(int)`
- `public synchronized ij.gui.Roi[] getRoisAsArray()`
- `public ij.gui.Roi[] getSelectedRoisAsArray()`
- `public String getName(int)`
- `public int getIndex(String)`
- `public static String getName(String)`
- `public boolean runCommand(String)`
- `public boolean runCommand(ij.ImagePlus, String)`
- `public boolean runCommand(String, String)`
- `public void reset()`
- `private void scale()`
- `public void scale(double, double, boolean)`
- `private void rotate()`
- `public void rotate(double)`
- `public void rotate(double, double, double)`
- `private void translate()`
- `public void translate(double, double)`
- `private boolean save(String, boolean)`
- `public boolean runCommand(String, String, double)`
- `public void select(int)`
- `public void select(ij.ImagePlus, int)`
- `public void selectAndMakeVisible(ij.ImagePlus, int)`
- `public void select(int, boolean, boolean)`
- `public void selectGroup(int)`
- `public void selectPosition(int, int, int)`
- `public static void selectGroup(String)`
- `public void deselect()`
- `public void deselect(ij.gui.Roi)`
- `public void setEditMode(ij.ImagePlus, boolean)`
- `public void close()`
- `public void moveRoisToOverlay(ij.ImagePlus)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `public void setSelectedIndexes(int[])`
- `public int[] getSelectedIndexes()`
- `public static String getIndexesAsString()`
- `public int[] getIndexes()`
- `public boolean isSelected(int)`
- `private ij.gui.Overlay newOverlay()`
- `private void removeOverlay(ij.ImagePlus)`
- `private void setOverlay(ij.ImagePlus, ij.gui.Overlay)`
- `private boolean record()`
- `private boolean recordInEvent()`
- `public void allowRecording(boolean)`
- `public static void restoreCentered(boolean)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void valueChanged(javax.swing.event.ListSelectionEvent)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public static void resetMultiMeasureResults()`
- `public void setOverlay(ij.gui.Overlay)`
- `public static String getErrorMessage()`
- `public String toString()`
- `public java.util.Iterator iterator()`
- `package static synthetic java.util.ArrayList access$000(ij.plugin.frame.RoiManager)`
- `package static synthetic javax.swing.DefaultListModel access$100(ij.plugin.frame.RoiManager)`
- `package static synthetic ij.measure.ResultsTable access$302(ij.measure.ResultsTable)`
- `package static static {}`

### `RoiManager$1`
- **Declaration**: `class ij.plugin.frame.RoiManager$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.plugin.frame.RoiManager this$0`

**Methods:**
- `package RoiManager$1(ij.plugin.frame.RoiManager)`
- `public void run()`


### `RoiManager$2`
- **Declaration**: `class ij.plugin.frame.RoiManager$2` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic int val$i`
- `package final synthetic ij.plugin.frame.RoiManager this$0`

**Methods:**
- `package RoiManager$2(ij.plugin.frame.RoiManager, int)`
- `public void run()`


### `RoiManager$3`
- **Declaration**: `class ij.plugin.frame.RoiManager$3` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic ij.ImagePlus val$imp`
- `package final synthetic ij.plugin.frame.RoiManager this$0`

**Methods:**
- `package RoiManager$3(ij.plugin.frame.RoiManager, ij.ImagePlus)`
- `public void run()`


### `RoiManager$4`
- **Declaration**: `class ij.plugin.frame.RoiManager$4` implements `java.util.Iterator`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 3 | Methods: 5

**Fields:**
- `private int index`
- `package ij.plugin.frame.RoiManager rm`
- `package final synthetic ij.plugin.frame.RoiManager this$0`

**Methods:**
- `package RoiManager$4(ij.plugin.frame.RoiManager)`
- `public boolean hasNext()`
- `public ij.gui.Roi next()`
- `public void remove()`
- `public bridge synthetic Object next()`


### `RoiManager$MultiMeasureRunner`
- **Declaration**: `class ij.plugin.frame.RoiManager$MultiMeasureRunner` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `RoiManager.java` | Fields: 5 | Methods: 4
- **Key Strings**: `MultiMeasure`, `Results`, `Select None`

**Fields:**
- `private Thread thread`
- `private ij.ImagePlus imp`
- `private ij.gui.Roi[] rois`
- `private boolean appendResults`
- `package final synthetic ij.plugin.frame.RoiManager this$0`

**Methods:**
- `private RoiManager$MultiMeasureRunner(ij.plugin.frame.RoiManager)`
- `public void multiMeasure(ij.ImagePlus, ij.gui.Roi[], boolean)`
- `public void run()`
- `package synthetic RoiManager$MultiMeasureRunner(ij.plugin.frame.RoiManager, ij.plugin.frame.RoiManager$1)`


## `SyncWindows`
- **Declaration**: `public class ij.plugin.frame.SyncWindows` extends `ij.plugin.frame.PlugInFrame` implements `java.awt.event.ActionListener`, `java.awt.event.MouseMotionListener`, `java.awt.event.MouseListener`, `ij.plugin.frame.DisplayChangeListener`, `java.awt.event.ItemListener`, `ij.ImageListener`, `ij.CommandListener`
- **Meta**: Java classfile v52.0 | Source: `SyncWindows.java` | Fields: 24 | Methods: 41
- **Key Strings**: `Synchronize Windows`, `North`, `Center`, `No windows to select.`, `Sync cursor`, `Sync z-slices`, `Sync channels`, `Sync t-frames`, `Image coordinates`, `Image scaling`

**Fields:**
- `protected java.util.Vector vwins`
- `protected int oldX`
- `protected int oldY`
- `protected int x`
- `protected int y`
- `protected java.awt.List wList`
- `protected java.awt.Panel panel`
- `protected java.awt.Checkbox cCursor`
- `protected java.awt.Checkbox cSlice`
- `protected java.awt.Checkbox cChannel`
- `protected java.awt.Checkbox cFrame`
- `protected java.awt.Checkbox cCoords`
- `protected java.awt.Checkbox cScaling`
- `protected java.awt.Button bSyncAll`
- `protected java.awt.Button bUnsyncAll`
- `protected java.util.Vector vListMap`
- `protected final ij.ImageJ ijInstance`
- `private double currentMag`
- `private java.awt.Rectangle currentSrcRect`
- `package static final int RSZ` = `16`
- `package static final int SZ` = `8`
- `package static final int SCALE` = `3`
- `private static ij.plugin.frame.SyncWindows instance`
- `private static java.awt.Point location`

**Methods:**
- `public SyncWindows()`
- `public SyncWindows(String)`
- `public static void setC(ij.gui.ImageWindow, int)`
- `public static void setZ(ij.gui.ImageWindow, int)`
- `public static void setT(ij.gui.ImageWindow, int)`
- `private boolean synced(ij.gui.ImageWindow)`
- `public void displayChanged(ij.plugin.frame.DisplayChangeEvent)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void imageOpened(ij.ImagePlus)`
- `public void imageClosed(ij.ImagePlus)`
- `public void imageUpdated(ij.ImagePlus)`
- `protected java.awt.Panel controlPanel()`
- `protected java.awt.Component buildWindowList()`
- `protected java.awt.Panel buildControlPanel()`
- `protected java.awt.Rectangle boundingRect(int, int, int, int)`
- `protected void updateWindowList()`
- `private void addSelections()`
- `private void addWindows(java.util.Vector)`
- `private void removeAllWindows()`
- `private void removeWindow(Integer)`
- `private void drawSyncCursor(ij.ImagePlus, int, int)`
- `public synchronized void setCursor(ij.ImagePlus, ij.gui.Roi)`
- `private void storeCanvasState(ij.gui.ImageCanvas)`
- `public ij.ImagePlus getImageFromVector(int)`
- `public String getImageTitleFromVector(int)`
- `public int getIndexOfImage(ij.ImagePlus)`
- `protected java.awt.Point getMatchingCoords(ij.gui.ImageCanvas, ij.gui.ImageCanvas, int, int)`
- `private java.awt.event.MouseEvent adaptEvent(java.awt.event.MouseEvent, java.awt.Component, java.awt.Point)`
- `public java.awt.Insets getInsets()`
- `public void close()`
- `public static ij.plugin.frame.SyncWindows getInstance()`
- `public String commandExecuting(String)`

## `ThresholdAdjuster`
- **Declaration**: `public class ij.plugin.frame.ThresholdAdjuster` extends `ij.plugin.frame.PlugInDialog` implements `ij.plugin.PlugIn`, `ij.measure.Measurements`, `Runnable`, `java.awt.event.ActionListener`, `java.awt.event.AdjustmentListener`, `java.awt.event.ItemListener`, `java.awt.event.FocusListener`, `java.awt.event.KeyListener`, `java.awt.event.MouseWheelListener`, `ij.ImageListener`
- **Meta**: Java classfile v52.0 | Source: `ThresholdAdjuster.java` | Fields: 75 | Methods: 47
- **Key Strings**: `Threshold`, `Threshold Adjuster`, `threshold.mode`, `000000`, `threshold.dark`, `Dark background`, `Stack histogram`, `threshold.no-reset`, `threshold.16-bit`, `Don't reset range`

**Fields:**
- `public static final String LOC_KEY` = `"threshold.loc"`
- `public static final String MODE_KEY` = `"threshold.mode"`
- `public static final String DARK_BACKGROUND` = `"threshold.dark"`
- `public static final String NO_RESET` = `"threshold.no-reset"`
- `public static final String RAW_VALUES` = `"threshold.raw"`
- `public static final String SIXTEEN_BIT` = `"threshold.16-bit"`
- `package static final int RED` = `0`
- `package static final int BLACK_AND_WHITE` = `1`
- `package static final int OVER_UNDER` = `2`
- `package static final String[] modes`
- `package static final double defaultMinThreshold` = `0.0`
- `package static final double defaultMaxThreshold` = `255.0`
- `package static final int DEFAULT` = `0`
- `package static boolean fill1`
- `package static boolean fill2`
- `package static boolean useBW`
- `package static boolean backgroundToNaN`
- `package static ij.plugin.frame.ThresholdAdjuster instance`
- `package static int mode`
- `package static String[] methodNames`
- `package static String method`
- `package static ij.process.AutoThresholder thresholder`
- `package ij.plugin.frame.ThresholdPlot plot`
- `package Thread thread`
- `package int minValue`
- `package int maxValue`
- `package int sliderRange`
- `package boolean doAutoAdjust`
- `package boolean doReset`
- `package boolean doApplyLut`
- `package boolean doStateChange`
- `package boolean doSet`
- `package java.awt.Panel panel`
- `package java.awt.Button autoB`
- `package java.awt.Button resetB`
- `package java.awt.Button applyB`
- `package java.awt.Button setB`
- `package int previousImageID`
- `package int previousImageType`
- `package int previousRoiHashCode`
- `package double previousMin`
- `package double previousMax`
- `package int previousSlice`
- `package boolean imageWasUpdated`
- `package ij.ImageJ ij`
- `package double minThreshold`
- `package double maxThreshold`
- `package java.awt.Scrollbar minSlider`
- `package java.awt.Scrollbar maxSlider`
- `package java.awt.TextField minLabel`
- `package java.awt.TextField maxLabel`
- `package java.awt.Label percentiles`
- `package boolean done`
- `package int lutColor`
- `package java.awt.Choice methodChoice`
- `package java.awt.Choice modeChoice`
- `package java.awt.Checkbox darkBackgroundCheckbox`
- `package java.awt.Checkbox stackCheckbox`
- `package java.awt.Checkbox noResetCheckbox`
- `package java.awt.Checkbox rawValues`
- `package java.awt.Checkbox sixteenBitCheckbox`
- `package boolean firstActivation`
- `package boolean setButtonPressed`
- `package boolean noReset`
- `package boolean sixteenBit`
- `package boolean enterPressed`
- `package boolean windowActivated`
- `package static final int RESET` = `0`
- `package static final int AUTO` = `1`
- `package static final int HIST` = `2`
- `package static final int APPLY` = `3`
- `package static final int STATE_CHANGE` = `4`
- `package static final int MIN_THRESHOLD` = `5`
- `package static final int MAX_THRESHOLD` = `6`
- `package static final int SET` = `7`

**Methods:**
- `public ThresholdAdjuster()`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `public synchronized void actionPerformed(java.awt.event.ActionEvent)`
- `public synchronized void focusLost(java.awt.event.FocusEvent)`
- `public synchronized void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `public synchronized void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void imageUpdated(ij.ImagePlus)`
- `public void imageOpened(ij.ImagePlus)`
- `public void imageClosed(ij.ImagePlus)`
- `package void setLutColor(int)`
- `public synchronized void itemStateChanged(java.awt.event.ItemEvent)`
- `package ij.process.ImageProcessor setup(ij.ImagePlus, boolean)`
- `private void resetMinAndMax(ij.process.ImageProcessor)`
- `package boolean entireStack(ij.ImagePlus)`
- `package void autoSetLevels(ij.ImagePlus)`
- `package boolean thresholdHigh(ij.process.ImageProcessor)`
- `package void scaleUpAndSet(ij.process.ImageProcessor, double, double)`
- `package double scaleDown(ij.process.ImageProcessor, double)`
- `package double scaleUp(ij.process.ImageProcessor, double)`
- `package void updatePlot(ij.process.ImageProcessor)`
- `package void updatePercentiles(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void updateLabels(ij.ImagePlus, ij.process.ImageProcessor)`
- `package String d2s(double)`
- `package void updateScrollBars()`
- `package void doMasking(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void adjustMinThreshold(ij.ImagePlus, ij.process.ImageProcessor, double)`
- `package void adjustMaxThreshold(ij.ImagePlus, ij.process.ImageProcessor, int)`
- `package void reset(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void doSet(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void changeState(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void autoThreshold(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void apply(ij.ImagePlus)`
- `package void runThresholdCommand()`
- `public void run()`
- `package void doUpdate()`
- `public void close()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `package int roiHashCode(ij.gui.Roi)`
- `public static void update()`
- `public static boolean isDarkBackground()`
- `public static String getMethod()`
- `public static void setMethod(String)`
- `public static String getMode()`
- `public static void setMode(String)`
- `package static static {}`

## `ThresholdPlot`
- **Declaration**: `class ij.plugin.frame.ThresholdPlot` extends `java.awt.Canvas` implements `ij.measure.Measurements`, `java.awt.event.MouseListener`
- **Meta**: Java classfile v52.0 | Source: `ThresholdAdjuster.java` | Fields: 18 | Methods: 11
- **Key Strings**: `ThresholdAdjuster:setHistogram:`, `min=`, `, max=`, `stats:`

**Fields:**
- `package double scale`
- `package int width`
- `package int height`
- `package int lowerThreshold`
- `package int upperThreshold`
- `package ij.process.ImageStatistics stats`
- `package int[] histogram`
- `package java.awt.Color[] hColors`
- `package int hmax`
- `package java.awt.Image os`
- `package java.awt.Graphics osg`
- `package int mode`
- `package int originalModeCount`
- `package double stackMin`
- `package double stackMax`
- `package int imageID2`
- `package boolean entireStack2`
- `package double mean2`

**Methods:**
- `public ThresholdPlot()`
- `public java.awt.Dimension getPreferredSize()`
- `package ij.process.ImageStatistics setHistogram(ij.ImagePlus, boolean, boolean)`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `package void setThreshold(int, int)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`

## `TrimmedLabel`
- **Declaration**: `class ij.plugin.frame.TrimmedLabel` extends `java.awt.Label`
- **Meta**: Java classfile v52.0 | Source: `ContrastAdjuster.java` | Fields: 1 | Methods: 3

**Fields:**
- `package int trim`

**Methods:**
- `public TrimmedLabel(String)`
- `public java.awt.Dimension getMinimumSize()`
- `public java.awt.Dimension getPreferredSize()`

# Subpackage `ij.plugin.tool` (8 top-level classes)

## `ArrowTool`
- **Declaration**: `public class ij.plugin.tool.ArrowTool` extends `ij.plugin.tool.PlugInTool`
- **Meta**: Java classfile v52.0 | Source: `ArrowTool.java` | Fields: 1 | Methods: 7
- **Key Strings**: `Arrow Tool...`, `C037L0ff0L74f0Lb8f0L74b8`, `Arrow Tool`

**Fields:**
- `package ij.gui.Roi arrow`

**Methods:**
- `public ArrowTool()`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseReleased(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void showOptionsDialog()`
- `public String getToolIcon()`
- `public String getToolName()`

## `BrushTool`
- **Declaration**: `public class ij.plugin.tool.BrushTool` extends `ij.plugin.tool.PlugInTool` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `BrushTool.java` | Fields: 25 | Methods: 27 | Inner classes: 1
- **Key Strings**: `pencil`, `brush.overlay`, `[Brush]`, `Pencil`, `Brush`, `width:`, `Brush Options`, `Pencil Tool`, `Paintbrush Tool`, `C037L4990L90b0Lc1c3L82a4Lb58bL7c4fDb4L494fC123L5a5dL6b6cD7b`

**Fields:**
- `private static final int UNCONSTRAINED` = `0`
- `private static final int HORIZONTAL` = `1`
- `private static final int VERTICAL` = `2`
- `private static final int RESIZING` = `3`
- `private static final int RESIZED` = `4`
- `private static final int IDLE` = `5`
- `private static String BRUSH_WIDTH_KEY`
- `private static String PENCIL_WIDTH_KEY`
- `private static String CIRCLE_NAME`
- `private static final String LOC_KEY` = `"brush.loc"`
- `private static final String OVERLAY_KEY` = `"brush.overlay"`
- `private String widthKey`
- `private int width`
- `private ij.process.ImageProcessor ip`
- `private int mode`
- `private int xStart`
- `private int yStart`
- `private int oldWidth`
- `private boolean isPencil`
- `private ij.gui.Overlay overlay`
- `private ij.plugin.tool.BrushTool$Options options`
- `private ij.gui.GenericDialog gd`
- `private ij.gui.ImageRoi overlayImage`
- `private boolean paintOnOverlay`
- `private static ij.plugin.tool.BrushTool brushInstance`

**Methods:**
- `public BrushTool()`
- `public void run(String)`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `private void checkForOverlay(ij.ImagePlus)`
- `private ij.gui.ImageRoi getOverlayImage(ij.ImagePlus)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseReleased(ij.ImagePlus, java.awt.event.MouseEvent)`
- `private void setWidth(int)`
- `private void setColor(java.awt.Color)`
- `private void showToolSize(int, ij.ImagePlus)`
- `public void showOptionsDialog()`
- `public String getToolName()`
- `public String getToolIcon()`
- `public void run()`
- `public static void setBrushWidth(int)`
- `private String getHelp()`
- `package static synthetic ij.gui.GenericDialog access$000(ij.plugin.tool.BrushTool)`
- `package static synthetic ij.plugin.tool.BrushTool$Options access$102(ij.plugin.tool.BrushTool, ij.plugin.tool.BrushTool$Options)`
- `package static synthetic boolean access$200(ij.plugin.tool.BrushTool)`
- `package static synthetic ij.gui.GenericDialog access$002(ij.plugin.tool.BrushTool, ij.gui.GenericDialog)`
- `package static synthetic int access$300(ij.plugin.tool.BrushTool)`
- `package static synthetic boolean access$400(ij.plugin.tool.BrushTool)`
- `package static synthetic String access$500(ij.plugin.tool.BrushTool)`
- `package static synthetic int access$302(ij.plugin.tool.BrushTool, int)`
- `package static synthetic String access$600(ij.plugin.tool.BrushTool)`
- `package static synthetic boolean access$402(ij.plugin.tool.BrushTool, boolean)`
- `package static static {}`

### `BrushTool$Options`
- **Declaration**: `class ij.plugin.tool.BrushTool$Options` implements `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `BrushTool.java` | Fields: 1 | Methods: 3
- **Key Strings**: `Pencil`, `Brush`, `Options`, `width:`, `Color:`, `Paint on overlay`, `brush.loc`, `Undo`, `brush.overlay`

**Fields:**
- `package final synthetic ij.plugin.tool.BrushTool this$0`

**Methods:**
- `package BrushTool$Options(ij.plugin.tool.BrushTool)`
- `public void showDialog()`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`


## `MacroToolRunner`
- **Declaration**: `public class ij.plugin.tool.MacroToolRunner` extends `ij.plugin.tool.PlugInTool`
- **Meta**: Java classfile v52.0 | Source: `MacroToolRunner.java` | Fields: 1 | Methods: 5

**Fields:**
- `package ij.plugin.MacroInstaller installer`

**Methods:**
- `public MacroToolRunner(ij.plugin.MacroInstaller)`
- `public void runMacroTool(String)`
- `public void runMenuTool(String, String)`
- `public ij.macro.Program getMacroProgram()`
- `public int getMacroCount()`

## `OverlayBrushTool`
- **Declaration**: `public class ij.plugin.tool.OverlayBrushTool` extends `ij.plugin.tool.PlugInTool` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `OverlayBrushTool.java` | Fields: 19 | Methods: 19 | Inner classes: 1
- **Key Strings**: `Overlay Brush width:`, `Brush Options`, `Overlay Brush Tool`, `obrush.width`, `obrush.loc`

**Fields:**
- `private static final int UNCONSTRAINED` = `0`
- `private static final int HORIZONTAL` = `1`
- `private static final int VERTICAL` = `2`
- `private static final int DO_RESIZE` = `3`
- `private static final int RESIZED` = `4`
- `private static final int IDLE` = `5`
- `private static String WIDTH_KEY`
- `private static final String LOC_KEY` = `"obrush.loc"`
- `private static float width`
- `private int transparency`
- `private java.awt.BasicStroke stroke`
- `private java.awt.geom.GeneralPath path`
- `private int mode`
- `private float xStart`
- `private float yStart`
- `private float oldWidth`
- `private boolean newPath`
- `private ij.plugin.tool.OverlayBrushTool$Options options`
- `private ij.gui.GenericDialog gd`

**Methods:**
- `public OverlayBrushTool()`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseReleased(ij.ImagePlus, java.awt.event.MouseEvent)`
- `private void changeBrushSize(float, ij.ImagePlus)`
- `public void showOptionsDialog()`
- `public String getToolName()`
- `public String getToolIcon()`
- `public void run()`
- `public static void setWidth(double)`
- `package static synthetic ij.gui.GenericDialog access$000(ij.plugin.tool.OverlayBrushTool)`
- `package static synthetic ij.plugin.tool.OverlayBrushTool$Options access$102(ij.plugin.tool.OverlayBrushTool, ij.plugin.tool.OverlayBrushTool$Options)`
- `package static synthetic ij.gui.GenericDialog access$002(ij.plugin.tool.OverlayBrushTool, ij.gui.GenericDialog)`
- `package static synthetic float access$200()`
- `package static synthetic int access$300(ij.plugin.tool.OverlayBrushTool)`
- `package static synthetic float access$202(float)`
- `package static synthetic String access$400()`
- `package static synthetic int access$302(ij.plugin.tool.OverlayBrushTool, int)`
- `package static static {}`

### `OverlayBrushTool$Options`
- **Declaration**: `class ij.plugin.tool.OverlayBrushTool$Options` implements `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `OverlayBrushTool.java` | Fields: 1 | Methods: 5
- **Key Strings**: `Options: true`, `Overlay Brush Options`, `Brush width:`, `Transparency:`, `Color:`, `CMD`, `CTRL`, `SHIFT for horizontal or vertical lines\nALT to draw in background color`, `-SHIFT-drag to change brush width`, `-click to change foreground color`

**Fields:**
- `package final synthetic ij.plugin.tool.OverlayBrushTool this$0`

**Methods:**
- `package OverlayBrushTool$Options(ij.plugin.tool.OverlayBrushTool)`
- `package void setWidth(float)`
- `package void setColor(java.awt.Color)`
- `public void showDialog()`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`


## `PixelInspectionTool`
- **Declaration**: `public class ij.plugin.tool.PixelInspectionTool` extends `ij.plugin.tool.PlugInTool`
- **Meta**: Java classfile v52.0 | Source: `PixelInspectionTool.java` | Fields: 1 | Methods: 7
- **Key Strings**: `Pixel Inspector`, `Pixel Inspection Tool`, `Cb00T3b09PT8b09xC037L2e0cL0c02L0220L20d0Pd0f2fcde2e0BccP125665210`

**Fields:**
- `package ij.plugin.tool.PixelInspector pi`

**Methods:**
- `public PixelInspectionTool()`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void showOptionsDialog()`
- `package void drawOutline(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public String getToolName()`
- `public String getToolIcon()`

## `PixelInspector`
- **Declaration**: `class ij.plugin.tool.PixelInspector` extends `ij.plugin.frame.PlugInFrame` implements `ij.ImageListener`, `java.awt.event.KeyListener`, `java.awt.event.MouseListener`, `Runnable`
- **Meta**: Java classfile v52.0 | Source: `PixelInspectionTool.java` | Fields: 42 | Methods: 29
- **Key Strings**: `Pixel Values`, `Prefs`, `pixelinspector.loc`, `Pixel Inspector`, `000000.00`, `000`, `00000`, `000,000,000`, `000.00`, `CCCCCC`

**Fields:**
- `package static final String PREFS_KEY` = `"pixelinspector."`
- `package static int radius`
- `private static final String LOC_KEY` = `"inspector.loc"`
- `package static final int MAX_RADIUS` = `10`
- `package int grayDisplayType`
- `package static final String[] GRAY_DISPLAY_TYPES`
- `package static final int GRAY_RAW` = `0`
- `package static final int GRAY_CAL` = `1`
- `package static final int GRAY_HEX` = `2`
- `package int rgbDisplayType`
- `package static final String[] RGB_DISPLAY_TYPES`
- `package static final int RGB_RGB` = `0`
- `package static final int RGB_GRAY` = `1`
- `package static final int RGB_HEX` = `2`
- `package int copyType`
- `package static final String[] COPY_TYPES`
- `package static final int COPY_DATA` = `0`
- `package static final int COPY_XY` = `1`
- `package static final int COPY_HEADER` = `2`
- `package int colorNumber`
- `package static final String[] COLOR_STRINGS`
- `package static final java.awt.Color[] COLORS`
- `package int fixKey`
- `package static final int KEYCODE_OFFSET` = `65536`
- `private int x0`
- `private int y0`
- `package int nextUpdate`
- `package static final int POSITION_UPDATE` = `1`
- `package static final int FULL_UPDATE` = `2`
- `package static final String TITLE` = `"Pixel Inspector"`
- `package static ij.plugin.tool.PixelInspector instance`
- `package ij.plugin.tool.PixelInspectionTool tool`
- `package ij.ImageJ ij`
- `package ij.ImagePlus imp`
- `package int id`
- `package int bitDepth`
- `package int digits`
- `package boolean expMode`
- `package ij.gui.ImageCanvas canvas`
- `package Thread bgThread`
- `package java.awt.Label[] labels`
- `package java.awt.Label prefsLabel`

**Methods:**
- `public PixelInspector(ij.ImagePlus, ij.plugin.tool.PixelInspectionTool)`
- `private void init()`
- `public void close()`
- `private void removeOutline()`
- `private void addImageListeners()`
- `private void removeImageListeners()`
- `public void imageUpdated(ij.ImagePlus)`
- `public void imageOpened(ij.ImagePlus)`
- `public void imageClosed(ij.ImagePlus)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `package static int getIndex(ij.gui.Overlay, String)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `package void update(ij.ImagePlus, int, int, int)`
- `package synchronized void update(int)`
- `public void run()`
- `package void writeNumbers()`
- `package void initializeLabels()`
- `package void setCalibration()`
- `package String stringOf(float, int, boolean)`
- `package void copyToClipboard()`
- `package void showDialog()`
- `package static String int2hex(int, int)`
- `package static static {}`

## `PlugInTool`
- **Declaration**: `public abstract class ij.plugin.tool.PlugInTool` implements `ij.plugin.PlugIn`
- **Meta**: Java classfile v52.0 | Source: `PlugInTool.java` | Fields: 0 | Methods: 16
- **Key Strings**: `C037T5f16`

**Methods:**
- `public PlugInTool()`
- `public void run(String)`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseReleased(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseClicked(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseMoved(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseEntered(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseExited(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void showPopupMenu(java.awt.event.MouseEvent, ij.gui.Toolbar)`
- `public String getToolName()`
- `public String getToolIcon()`
- `public void showOptionsDialog()`
- `public void runMacroTool(String)`
- `public void runMenuTool(String, String)`
- `public ij.macro.Program getMacroProgram()`

## `RoiRotationTool`
- **Declaration**: `public class ij.plugin.tool.RoiRotationTool` extends `ij.plugin.tool.PlugInTool`
- **Meta**: Java classfile v52.0 | Source: `RoiRotationTool.java` | Fields: 27 | Methods: 9
- **Key Strings**: `No selection`, `// Selection has`, `points, too many to record.`, `PlugInTool MouseRoiRotator Peter Haub dipsystems.de 10'2015`, `Selection Rotator (press alt or shift to move)`

**Fields:**
- `package ij.gui.ImageCanvas ic`
- `package int startX`
- `package int startY`
- `package ij.gui.Roi roi`
- `package ij.gui.Roi newRoi`
- `package int centerX`
- `package int centerY`
- `package int xNew`
- `package int yNew`
- `package int dx1`
- `package int dy1`
- `package int dx2`
- `package int dy2`
- `package double l`
- `package double l1`
- `package double l2`
- `package double dx`
- `package double dy`
- `package double phi`
- `package double phi1`
- `package double phi2`
- `package boolean isImageRoi`
- `package java.awt.Rectangle bounds`
- `package ij.ImagePlus imp2`
- `package static final int UPDOWNROTATION` = `0`
- `package static final int CIRCULARROTATION` = `1`
- `package int defaultRotationMode`

**Methods:**
- `public RoiRotationTool()`
- `public void mousePressed(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseDragged(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void mouseReleased(ij.ImagePlus, java.awt.event.MouseEvent)`
- `public void showOptionsDialog()`
- `public String getToolName()`
- `public String getToolIcon()`
- `package void rotateRoi(int, int)`
- `package void moveRoi(int, int)`
