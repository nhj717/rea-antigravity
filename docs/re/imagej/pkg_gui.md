# Package `ij.gui` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 52 | **Inner classes**: 20 | **Total fields**: 1268 | **Total methods**: 1862

## Class Index

- `ij.gui.Arrow` — 24 fields, 37 methods
- `ij.gui.ColorChooser` — 11 fields, 5 methods
- `ij.gui.ColorPanel` — 4 fields, 5 methods
- `ij.gui.DialogListener` — 0 fields, 1 methods
- `ij.gui.EllipseRoi` — 6 fields, 17 methods
- `ij.gui.FreehandRoi` — 0 fields, 5 methods
- `ij.gui.GUI` — 5 fields, 28 methods
- `ij.gui.GenericDialog` (+5 inner) — 63 fields, 125 methods
- `ij.gui.HTMLDialog` (+2 inner) — 3 fields, 18 methods
- `ij.gui.HistogramPlot` — 37 fields, 18 methods
- `ij.gui.HistogramWindow` — 51 fields, 43 methods
- `ij.gui.ImageCanvas` (+1 inner) — 66 fields, 105 methods
- `ij.gui.ImageLayout` — 4 fields, 8 methods
- `ij.gui.ImagePanel` — 1 fields, 4 methods
- `ij.gui.ImageRoi` — 6 fields, 15 methods
- `ij.gui.ImageWindow` — 35 fields, 49 methods
- `ij.gui.Line` (+1 inner) — 19 fields, 40 methods
- `ij.gui.MessageDialog` — 3 fields, 13 methods
- `ij.gui.MultiLineLabel` — 9 fields, 11 methods
- `ij.gui.NewImage` — 30 fields, 21 methods
- `ij.gui.NonBlockingGenericDialog` (+2 inner) — 2 fields, 11 methods
- `ij.gui.OvalRoi` — 0 fields, 19 methods
- `ij.gui.Overlay` (+1 inner) — 10 fields, 60 methods
- `ij.gui.Plot` — 124 fields, 214 methods
- `ij.gui.PlotCanvas` — 6 fields, 21 methods
- `ij.gui.PlotContentsDialog` — 52 fields, 26 methods
- `ij.gui.PlotDialog` (+1 inner) — 33 fields, 11 methods
- `ij.gui.PlotMaker` — 0 fields, 2 methods
- `ij.gui.PlotObject` — 39 fields, 25 methods
- `ij.gui.PlotProperties` — 11 fields, 6 methods
- `ij.gui.PlotVirtualStack` — 2 fields, 10 methods
- `ij.gui.PlotWindow` (+1 inner) — 80 fields, 57 methods
- `ij.gui.PointRoi` (+1 inner) — 45 fields, 82 methods
- `ij.gui.PolygonRoi` — 21 fields, 74 methods
- `ij.gui.ProfilePlot` — 14 fields, 19 methods
- `ij.gui.ProgressBar` — 19 fields, 11 methods
- `ij.gui.Roi` (+1 inner) — 105 fields, 205 methods
- `ij.gui.RoiBrush` — 8 fields, 6 methods
- `ij.gui.RoiDefaultsDialog` — 1 fields, 5 methods
- `ij.gui.RoiListener` — 6 fields, 1 methods
- `ij.gui.RoiProperties` — 17 fields, 16 methods
- `ij.gui.RotatedRectRoi` — 4 fields, 18 methods
- `ij.gui.SaveChangesDialog` — 5 fields, 8 methods
- `ij.gui.ScrollbarWithLabel` (+1 inner) — 4 fields, 25 methods
- `ij.gui.ShapeRoi` — 22 fields, 59 methods
- `ij.gui.StackWindow` (+2 inner) — 15 fields, 21 methods
- `ij.gui.TextRoi` — 26 fields, 62 methods
- `ij.gui.Toolbar` (+1 inner) — 124 fields, 109 methods
- `ij.gui.TrimmedButton` — 1 fields, 3 methods
- `ij.gui.WaitForUserDialog` — 6 fields, 12 methods
- `ij.gui.Wand` — 20 fields, 14 methods
- `ij.gui.YesNoCancelDialog` — 6 fields, 17 methods

---

## `Arrow`
- **Declaration**: `public class ij.gui.Arrow` extends `ij.gui.Line`
- **Meta**: Java classfile v52.0 | Source: `Arrow.java` | Fields: 24 | Methods: 37
- **Key Strings**: `notched`, `open`, `headless`, `bar`, `outline`, `double`, `small`, `large`, `Filled`, `Notched`

**Fields:**
- `public static final String STYLE_KEY` = `"arrow.style"`
- `public static final String WIDTH_KEY` = `"arrow.width"`
- `public static final String SIZE_KEY` = `"arrow.size"`
- `public static final String DOUBLE_HEADED_KEY` = `"arrow.double"`
- `public static final String OUTLINE_KEY` = `"arrow.outline"`
- `public static final int FILLED` = `0`
- `public static final int NOTCHED` = `1`
- `public static final int OPEN` = `2`
- `public static final int HEADLESS` = `3`
- `public static final int BAR` = `4`
- `public static final String[] styles`
- `private static int defaultStyle`
- `private static float defaultWidth`
- `private static double defaultHeadSize`
- `private static boolean defaultDoubleHeaded`
- `private static boolean defaultOutline`
- `private int style`
- `private double headSize`
- `private boolean doubleHeaded`
- `private boolean outline`
- `private float[] points`
- `private java.awt.geom.GeneralPath path`
- `private static java.awt.Stroke defaultStroke`
- `package double headShaftRatio`

**Methods:**
- `public Arrow(double, double, double, double)`
- `public Arrow(int, int, ij.ImagePlus)`
- `public void draw(java.awt.Graphics)`
- `private void flipEnds()`
- `private java.awt.Shape getPath()`
- `private void calculatePoints()`
- `private java.awt.Shape getShape()`
- `private ij.gui.ShapeRoi getShapeRoi()`
- `public ij.process.ImageProcessor getMask()`
- `private double getOutlineWidth()`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public boolean contains(int, int)`
- `public java.awt.Rectangle getBounds()`
- `protected void handleMouseDown(int, int)`
- `protected int clipRectMargin()`
- `public boolean isDrawingTool()`
- `public static void setDefaultWidth(double)`
- `public static double getDefaultWidth()`
- `public void setStyle(int)`
- `public void setStyle(String)`
- `public int getStyle()`
- `public static void setDefaultStyle(int)`
- `public static int getDefaultStyle()`
- `public void setHeadSize(double)`
- `public double getHeadSize()`
- `public static void setDefaultHeadSize(double)`
- `public static double getDefaultHeadSize()`
- `public void setDoubleHeaded(boolean)`
- `public boolean getDoubleHeaded()`
- `public static void setDefaultDoubleHeaded(boolean)`
- `public static boolean getDefaultDoubleHeaded()`
- `public void setOutline(boolean)`
- `public boolean getOutline()`
- `public static void setDefaultOutline(boolean)`
- `public static boolean getDefaultOutline()`
- `public void copyAttributes(ij.gui.Roi)`
- `package static static {}`

## `ColorChooser`
- **Declaration**: `public class ij.gui.ColorChooser` implements `java.awt.event.TextListener`, `java.awt.event.AdjustmentListener`
- **Meta**: Java classfile v52.0 | Source: `ColorChooser.java` | Fields: 11 | Methods: 5
- **Key Strings**: `Red:`, `Green:`, `Blue:`

**Fields:**
- `package java.util.Vector colors`
- `package java.util.Vector sliders`
- `package ij.gui.ColorPanel panel`
- `package java.awt.Color initialColor`
- `package int red`
- `package int green`
- `package int blue`
- `package boolean useHSB`
- `package String title`
- `package java.awt.Frame frame`
- `package double scale`

**Methods:**
- `public ColorChooser(String, java.awt.Color, boolean)`
- `public ColorChooser(String, java.awt.Color, boolean, java.awt.Frame)`
- `public java.awt.Color getColor()`
- `public void textValueChanged(java.awt.event.TextEvent)`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`

## `ColorPanel`
- **Declaration**: `class ij.gui.ColorPanel` extends `java.awt.Panel`
- **Meta**: Java classfile v52.0 | Source: `ColorChooser.java` | Fields: 4 | Methods: 5
- **Key Strings**: `Monospaced`

**Fields:**
- `private int width`
- `private int height`
- `private java.awt.Font font`
- `private java.awt.Color c`

**Methods:**
- `package ColorPanel(java.awt.Color, double)`
- `public java.awt.Dimension getPreferredSize()`
- `package void setColor(java.awt.Color)`
- `public java.awt.Dimension getMinimumSize()`
- `public void paint(java.awt.Graphics)`

## `DialogListener`
- **Declaration**: `public interface ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `DialogListener.java` | Fields: 0 | Methods: 1

**Methods:**
- `public abstract boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`

## `EllipseRoi`
- **Declaration**: `public class ij.gui.EllipseRoi` extends `ij.gui.PolygonRoi`
- **Meta**: Java classfile v52.0 | Source: `EllipseRoi.java` | Fields: 6 | Methods: 17
- **Key Strings**: `major=`, `, minor=`, `, angle=`, `imp.setRoi(new EllipseRoi(`, `));`, `makeEllipse`

**Fields:**
- `private static final int vertices` = `72`
- `private static double defaultRatio`
- `private double xstart`
- `private double ystart`
- `private double aspectRatio`
- `private int[] handle`

**Methods:**
- `public EllipseRoi(double, double, double, double, double)`
- `public EllipseRoi(int, int, ij.ImagePlus)`
- `public void draw(java.awt.Graphics)`
- `protected void grow(int, int)`
- `package void makeEllipse(double, double, double, double)`
- `public void showStatus()`
- `public void nudgeCorner(int)`
- `package void makePolygonRelative()`
- `protected void handleMouseUp(int, int)`
- `protected void moveHandle(int, int)`
- `package void updateRatio(double, double, double, double, double)`
- `public int isHandle(int, int)`
- `public double getLength()`
- `public double[] getParams()`
- `public double[] getFeretValues()`
- `public boolean subPixelResolution()`
- `package static static {}`

## `FreehandRoi`
- **Declaration**: `public class ij.gui.FreehandRoi` extends `ij.gui.PolygonRoi`
- **Meta**: Java classfile v52.0 | Source: `FreehandRoi.java` | Fields: 0 | Methods: 5

**Methods:**
- `public FreehandRoi(int, int, ij.ImagePlus)`
- `protected void grow(int, int)`
- `private void growFloat(int, int)`
- `package void drawLine()`
- `protected void handleMouseUp(int, int)`

## `GUI`
- **Declaration**: `public class ij.gui.GUI`
- **Meta**: Java classfile v52.0 | Source: `GUI.java` | Fields: 5 | Methods: 28
- **Key Strings**: `Channel`, `of this color composite image will be processed.`, `SansSerif`, `List.font`, `Table.font`, `Label.font`, `os.name`, `unknown`

**Fields:**
- `private static final java.awt.Font DEFAULT_FONT`
- `private static java.awt.Color lightGray`
- `private static boolean isWindows8`
- `private static java.awt.Color scrollbarBackground`
- `private static java.awt.Frame frame`

**Methods:**
- `public GUI()`
- `public static void center(java.awt.Window, java.awt.Component)`
- `public static void centerOnImageJScreen(java.awt.Window)`
- `public static void center(java.awt.Window)`
- `private static java.util.List getScreenConfigs()`
- `public static java.awt.Rectangle getScreenBounds(java.awt.Point, boolean)`
- `public static java.awt.Rectangle getScreenBounds(java.awt.Component, boolean)`
- `public static java.awt.Rectangle getScreenBounds(java.awt.Point)`
- `public static java.awt.Rectangle getScreenBounds(java.awt.Component)`
- `public static java.awt.Rectangle getScreenBounds()`
- `public static java.awt.Rectangle getMaxWindowBounds(java.awt.Point)`
- `public static java.awt.Rectangle getMaxWindowBounds(java.awt.Component)`
- `public static java.awt.Rectangle getMaxWindowBounds()`
- `private static java.awt.Rectangle shrinkByInsets(java.awt.Rectangle, java.awt.Insets)`
- `public static java.awt.Rectangle getZeroBasedMaxBounds()`
- `public static java.awt.Rectangle getUnionOfBounds()`
- `public static java.awt.Image createBlankImage(int, int)`
- `public static void fix(java.awt.Scrollbar)`
- `public static boolean showCompositeAdvisory(ij.ImagePlus, String)`
- `public static void scale(java.awt.Component)`
- `private static void scaleComponents(java.awt.Container, float)`
- `private static void scaleComponent(java.awt.Component, float)`
- `public static void scalePopupMenu(java.awt.PopupMenu)`
- `public static boolean scale(javax.swing.JComponent)`
- `public static final void fixScrollbar(java.awt.Scrollbar)`
- `public static ij.gui.GenericDialog newNonBlockingDialog(String)`
- `public static ij.gui.GenericDialog newNonBlockingDialog(String, ij.ImagePlus)`
- `package static static {}`

## `GenericDialog`
- **Declaration**: `public class ij.gui.GenericDialog` extends `java.awt.Dialog` implements `java.awt.event.ActionListener`, `java.awt.event.TextListener`, `java.awt.event.FocusListener`, `java.awt.event.ItemListener`, `java.awt.event.KeyListener`, `java.awt.event.AdjustmentListener`, `java.awt.event.WindowListener`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 63 | Methods: 125 | Inner classes: 5
- **Key Strings**: `Help`, `Preview`, `OK`, `Cancel`, `_0`, `Browse`, `dir`, `file`, `SansSerif`, `West`

**Fields:**
- `protected java.util.Vector numberField`
- `protected java.util.Vector stringField`
- `protected java.util.Vector checkbox`
- `protected java.util.Vector choice`
- `protected java.util.Vector slider`
- `protected java.util.Vector radioButtonGroups`
- `protected java.awt.TextArea textArea1`
- `protected java.awt.TextArea textArea2`
- `protected java.util.Vector defaultValues`
- `protected java.util.Vector defaultText`
- `protected java.util.Vector defaultStrings`
- `protected java.util.Vector defaultChoiceIndexes`
- `protected java.awt.Component theLabel`
- `private java.awt.Button okay`
- `private java.awt.Button cancel`
- `private java.awt.Button no`
- `private java.awt.Button help`
- `private String helpLabel`
- `private boolean wasCanceled`
- `private boolean wasOKed`
- `private int nfIndex`
- `private int sfIndex`
- `private int cbIndex`
- `private int choiceIndex`
- `private int textAreaIndex`
- `private int radioButtonIndex`
- `private java.awt.GridBagConstraints c`
- `private boolean firstNumericField`
- `private boolean firstSlider`
- `private boolean invalidNumber`
- `private String errorMessage`
- `private java.util.Hashtable labels`
- `private boolean macro`
- `private String macroOptions`
- `private boolean addToSameRow`
- `private boolean addToSameRowCalled`
- `private int topInset`
- `private int leftInset`
- `private int bottomInset`
- `private boolean customInsets`
- `private java.util.Vector sliderIndexes`
- `private java.util.Vector sliderScales`
- `private java.util.Vector sliderDigits`
- `private java.awt.Checkbox previewCheckbox`
- `private java.util.Vector dialogListeners`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private String previewLabel`
- `private static final String previewRunning` = `"wait..."`
- `private boolean recorderOn`
- `private char echoChar`
- `private boolean hideCancelButton`
- `private boolean centerDialog`
- `private String helpURL`
- `private boolean smartRecording`
- `private java.util.Vector imagePanels`
- `protected static ij.gui.GenericDialog instance`
- `private boolean firstPaint`
- `private boolean fontSizeSet`
- `private boolean showDialogCalled`
- `private boolean optionsRecorded`
- `private java.awt.Label lastLabelAdded`
- `private int[] windowIDs`
- `private String[] windowTitles`

**Methods:**
- `public GenericDialog(String)`
- `private static java.awt.Frame getParentFrame()`
- `public GenericDialog(String, java.awt.Frame)`
- `public void addNumericField(String, double)`
- `public void addNumericField(String, double, int)`
- `public void addNumericField(String, double, int, int, String)`
- `private java.awt.Label makeLabel(String)`
- `private void saveLabel(Object, String)`
- `private boolean hasLabel(String)`
- `public void addStringField(String, String)`
- `public void addStringField(String, String, int)`
- `public void setEchoChar(char)`
- `public void addDirectoryField(String, String)`
- `public void addDirectoryField(String, String, int)`
- `public void addFileField(String, String)`
- `public void addFileField(String, String, int)`
- `public void addButton(String, java.awt.event.ActionListener)`
- `public void addImageChoice(String, String)`
- `public ij.ImagePlus getNextImage()`
- `public void addEnumChoice(String, Enum)`
- `public void addEnumChoice(String, Enum[], Enum)`
- `public Enum getNextEnumChoice(Class)`
- `public void addCheckbox(String, boolean)`
- `private void addCheckbox(String, boolean, boolean)`
- `public void addPreviewCheckbox(ij.plugin.filter.PlugInFilterRunner)`
- `public void addPreviewCheckbox(ij.plugin.filter.PlugInFilterRunner, String)`
- `public void addCheckboxGroup(int, int, String[], boolean[])`
- `public void addCheckboxGroup(int, int, String[], boolean[], String[])`
- `public void addRadioButtonGroup(String, String[], int, int, String)`
- `public void addChoice(String, String[], String)`
- `public void addMessage(String)`
- `public void addMessage(String, java.awt.Font)`
- `public void addMessage(String, java.awt.Font, java.awt.Color)`
- `public void addTextAreas(String, String, int, int)`
- `public void addSlider(String, double, double, double)`
- `public void addSlider(String, double, double, double, double)`
- `private static int digits(double)`
- `private void addSlider(String, double, double, double, double, int)`
- `private java.awt.TextField newTextField(String, int)`
- `public void addPanel(java.awt.Panel)`
- `public void addPanel(java.awt.Panel, int, java.awt.Insets)`
- `public void addImage(ij.ImagePlus)`
- `public void setInsets(int, int, int)`
- `public void addToSameRow()`
- `public void setOKLabel(String)`
- `public void setCancelLabel(String)`
- `public void setHelpLabel(String)`
- `public void setSmartRecording(boolean)`
- `public void enableYesNoCancel()`
- `public void enableYesNoCancel(String, String)`
- `public void hideCancelButton()`
- `package java.awt.Insets getInsets(int, int, int, int)`
- `public void addDialogListener(ij.gui.DialogListener)`
- `public boolean wasCanceled()`
- `public boolean wasOKed()`
- `public double getNextNumber()`
- `private String trim(String)`
- `private void recordOption(Object, String)`
- `private void recordCheckboxOption(java.awt.Checkbox)`
- `protected Double getValue(String)`
- `public double parseDouble(String)`
- `public boolean invalidNumber()`
- `public String getErrorMessage()`
- `public String getNextString()`
- `public boolean getNextBoolean()`
- `package boolean isMatch(String, String)`
- `public String getNextChoice()`
- `public int getNextChoiceIndex()`
- `public String getNextRadioButton()`
- `private String getChoiceVariable(String)`
- `public String getNextText()`
- `public void showDialog()`
- `package void finalizeRecording()`
- `public void setFont(java.awt.Font)`
- `public void resetCounters()`
- `public java.util.Vector getNumericFields()`
- `public java.util.Vector getStringFields()`
- `public java.util.Vector getCheckboxes()`
- `public java.util.Vector getChoices()`
- `public java.util.Vector getSliders()`
- `public java.util.Vector getRadioButtonGroups()`
- `public java.awt.TextArea getTextArea1()`
- `public java.awt.TextArea getTextArea2()`
- `public java.awt.Component getMessage()`
- `public java.awt.Checkbox getPreviewCheckbox()`
- `public boolean isPreviewActive()`
- `public java.awt.Button[] getButtons()`
- `public void previewRunning(boolean)`
- `public void centerDialog(boolean)`
- `public void setLocation(int, int)`
- `public void setDefaultString(int, String)`
- `protected void setup()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void textValueChanged(java.awt.event.TextEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `package void accessTextFields()`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public java.awt.Insets getInsets()`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `private void notifyListeners(java.awt.AWTEvent)`
- `public void repaint()`
- `public void paint(java.awt.Graphics)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void addHelp(String)`
- `package void showHelp()`
- `protected boolean isMacro()`
- `public static ij.gui.GenericDialog getInstance()`
- `public void dispose()`
- `public java.awt.Label getLabel()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
- `package static String getString(java.awt.dnd.DropTargetDropEvent) throws java.io.IOException, java.awt.datatransfer.UnsupportedFlavorException`
- `package static String stripSuffix(String, String)`
- `package static synthetic java.util.Vector access$000(ij.gui.GenericDialog)`
- `package static synthetic java.util.Vector access$100(ij.gui.GenericDialog)`
- `package static synthetic java.util.Vector access$200(ij.gui.GenericDialog)`
- `package static synthetic boolean access$302(ij.gui.GenericDialog, boolean)`

### `GenericDialog$1`
- **Declaration**: `class ij.gui.GenericDialog$1` implements `java.awt.event.MouseWheelListener`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.GenericDialog this$0`

**Methods:**
- `package GenericDialog$1(ij.gui.GenericDialog)`
- `public void mouseWheelMoved(java.awt.event.MouseWheelEvent)`


### `GenericDialog$2`
- **Declaration**: `class ij.gui.GenericDialog$2` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.GenericDialog this$0`

**Methods:**
- `package GenericDialog$2(ij.gui.GenericDialog)`
- `public void run()`


### `GenericDialog$BrowseButtonListener`
- **Declaration**: `class ij.gui.GenericDialog$BrowseButtonListener` implements `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 4 | Methods: 2
- **Key Strings**: `dir`, `Select a Folder`, `Select a File`, `\\`

**Fields:**
- `private String label`
- `private java.awt.TextField textField`
- `private String mode`
- `package final synthetic ij.gui.GenericDialog this$0`

**Methods:**
- `public GenericDialog$BrowseButtonListener(ij.gui.GenericDialog, String, java.awt.TextField, String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`


### `GenericDialog$TextDropTarget`
- **Declaration**: `class ij.gui.GenericDialog$TextDropTarget` extends `java.awt.dnd.DropTargetAdapter`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 2 | Methods: 2

**Fields:**
- `package java.awt.TextField text`
- `package java.awt.datatransfer.DataFlavor flavor`

**Methods:**
- `public GenericDialog$TextDropTarget(java.awt.TextField)`
- `public void drop(java.awt.dnd.DropTargetDropEvent)`


### `GenericDialog$TrimmedTextField`
- **Declaration**: `class ij.gui.GenericDialog$TrimmedTextField` extends `java.awt.TextField`
- **Meta**: Java classfile v52.0 | Source: `GenericDialog.java` | Fields: 1 | Methods: 3

**Fields:**
- `package final synthetic ij.gui.GenericDialog this$0`

**Methods:**
- `public GenericDialog$TrimmedTextField(ij.gui.GenericDialog, String, int)`
- `public java.awt.Dimension getMinimumSize()`
- `public java.awt.Dimension getPreferredSize()`


## `HTMLDialog`
- **Declaration**: `public class ij.gui.HTMLDialog` extends `javax.swing.JDialog` implements `java.awt.event.ActionListener`, `java.awt.event.KeyListener`, `javax.swing.event.HyperlinkListener`, `java.awt.event.WindowListener`
- **Meta**: Java classfile v52.0 | Source: `HTMLDialog.java` | Fields: 3 | Methods: 18 | Inner classes: 2
- **Key Strings**: `text/html`, `h1{font-size:18pt;}`, `h2{font-size:15pt;}`, `dl dt{font-face:bold;}`, `insert-break`, `OK`, `South`, `Channels`, `run('URL...', 'url=`, `');`

**Fields:**
- `private boolean escapePressed`
- `private javax.swing.JEditorPane editorPane`
- `private boolean modal`

**Methods:**
- `public HTMLDialog(String, String)`
- `public HTMLDialog(java.awt.Dialog, String, String)`
- `public HTMLDialog(String, String, boolean)`
- `private void init(String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public boolean escapePressed()`
- `public void hyperlinkUpdate(javax.swing.event.HyperlinkEvent)`
- `public void dispose()`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`

### `HTMLDialog$1`
- **Declaration**: `class ij.gui.HTMLDialog$1` extends `javax.swing.AbstractAction`
- **Meta**: Java classfile v52.0 | Source: `HTMLDialog.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.HTMLDialog this$0`

**Methods:**
- `package HTMLDialog$1(ij.gui.HTMLDialog)`
- `public void actionPerformed(java.awt.event.ActionEvent)`


### `HTMLDialog$2`
- **Declaration**: `class ij.gui.HTMLDialog$2` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `HTMLDialog.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic javax.swing.JScrollBar val$verticalScrollBar`
- `package final synthetic ij.gui.HTMLDialog this$0`

**Methods:**
- `package HTMLDialog$2(ij.gui.HTMLDialog, javax.swing.JScrollBar)`
- `public void run()`


## `HistogramPlot`
- **Declaration**: `public class ij.gui.HistogramPlot` extends `ij.ImagePlus`
- **Meta**: Java classfile v52.0 | Source: `HistogramPlot.java` | Fields: 37 | Methods: 18
- **Key Strings**: `SansSerif`, `Histogram`, `imp2`, `Histogram of`, `Intensity (weighted)`, `Intensity (unweighted)`, `R+G+B`, `Red`, `Green`, `Blue`

**Fields:**
- `package static final double SCALE`
- `package static final int HIST_WIDTH`
- `package static final int HIST_HEIGHT`
- `package static final int XMARGIN`
- `package static final int YMARGIN`
- `package static final int WIN_WIDTH`
- `package static final int WIN_HEIGHT`
- `package static final int BAR_HEIGHT`
- `package static final int INTENSITY1` = `0`
- `package static final int INTENSITY2` = `1`
- `package static final int RGB` = `2`
- `package static final int RED` = `3`
- `package static final int GREEN` = `4`
- `package static final int BLUE` = `5`
- `package static final java.awt.Color frameColor`
- `package int rgbMode`
- `package ij.process.ImageStatistics stats`
- `package boolean stackHistogram`
- `package ij.measure.Calibration cal`
- `package long[] histogram`
- `package ij.LookUpTable lut`
- `package int decimalPlaces`
- `package int digits`
- `package long newMaxCount`
- `package boolean logScale`
- `package int yMax`
- `package int srcImageID`
- `package java.awt.Rectangle frame`
- `package java.awt.Font font`
- `package boolean showBins`
- `package int col1`
- `package int col2`
- `package int row1`
- `package int row2`
- `package int row3`
- `package int row4`
- `package int row5`

**Methods:**
- `public HistogramPlot()`
- `public void draw(String, ij.ImagePlus, int)`
- `public void draw(ij.ImagePlus, int, double, double, int)`
- `private ij.process.ImageStatistics RGBHistogram(ij.ImagePlus, int, double, double)`
- `public void draw(ij.ImagePlus, ij.process.ImageStatistics)`
- `protected void drawHistogram(ij.process.ImageProcessor, boolean)`
- `package void drawHistogram(ij.ImagePlus, ij.process.ImageProcessor, boolean, double, double)`
- `package void drawAlignedColorBar(ij.ImagePlus, double, double, ij.process.ImageProcessor, int, int, int, int)`
- `package int scaleDown(ij.process.ImageProcessor, double)`
- `package void drawPlot(long, ij.process.ImageProcessor)`
- `package void drawLogPlot(long, ij.process.ImageProcessor)`
- `package void drawText(ij.process.ImageProcessor, int, int, boolean)`
- `private String d2s(double)`
- `package int getWidth(double, ij.process.ImageProcessor)`
- `public int[] getHistogram()`
- `public double[] getXValues()`
- `public void show()`
- `package static static {}`

## `HistogramWindow`
- **Declaration**: `public class ij.gui.HistogramWindow` extends `ij.gui.ImageWindow` implements `ij.measure.Measurements`, `java.awt.event.ActionListener`, `java.awt.datatransfer.ClipboardOwner`, `ij.ImageListener`, `ij.gui.RoiListener`, `Runnable`
- **Meta**: Java classfile v52.0 | Source: `HistogramWindow.java` | Fields: 51 | Methods: 43
- **Key Strings**: `SansSerif`, `Histogram of`, `imp2`, `imp==null`, `List`, `Copy`, `Log`, `Live`, `RGB`, `Intensity (weighted)`

**Fields:**
- `private static final double SCALE`
- `package static final int HIST_WIDTH`
- `package static final int HIST_HEIGHT`
- `package static final int XMARGIN`
- `package static final int YMARGIN`
- `package static final int WIN_WIDTH`
- `package static final int WIN_HEIGHT`
- `package static final int BAR_HEIGHT`
- `package static final int INTENSITY1` = `0`
- `package static final int INTENSITY2` = `1`
- `package static final int RGB` = `2`
- `package static final int RED` = `3`
- `package static final int GREEN` = `4`
- `package static final int BLUE` = `5`
- `protected ij.process.ImageStatistics stats`
- `protected long[] histogram`
- `protected ij.LookUpTable lut`
- `protected java.awt.Rectangle frame`
- `protected java.awt.Button list`
- `protected java.awt.Button save`
- `protected java.awt.Button copy`
- `protected java.awt.Button log`
- `protected java.awt.Button live`
- `protected java.awt.Button rgb`
- `protected java.awt.Label value`
- `protected java.awt.Label count`
- `protected static String defaultDirectory`
- `protected int decimalPlaces`
- `protected int digits`
- `protected long newMaxCount`
- `protected int plotScale`
- `protected boolean logScale`
- `protected ij.measure.Calibration cal`
- `protected int yMax`
- `public static int nBins`
- `private int srcImageID`
- `private ij.ImagePlus srcImp`
- `private Thread bgThread`
- `private boolean doUpdate`
- `private int rgbMode`
- `private String blankLabel`
- `private boolean stackHistogram`
- `private java.awt.Font font`
- `private boolean showBins`
- `private int col1`
- `private int col2`
- `private int row1`
- `private int row2`
- `private int row3`
- `private int row4`
- `private int row5`

**Methods:**
- `public HistogramWindow(ij.gui.HistogramPlot, ij.ImagePlus)`
- `public HistogramWindow(ij.ImagePlus)`
- `public HistogramWindow(String, ij.ImagePlus, int)`
- `public HistogramWindow(String, ij.ImagePlus, int, double, double)`
- `public HistogramWindow(String, ij.ImagePlus, int, double, double, int)`
- `public HistogramWindow(String, ij.ImagePlus, ij.process.ImageStatistics)`
- `public void showHistogram(ij.ImagePlus, int)`
- `public void showHistogram(ij.ImagePlus, int, double, double)`
- `private ij.process.ImageStatistics RGBHistogram(ij.ImagePlus, int, double, double)`
- `public void showHistogram(ij.ImagePlus, ij.process.ImageStatistics)`
- `private void setup(ij.ImagePlus)`
- `public void setup()`
- `public void mouseMoved(int, int)`
- `protected void drawHistogram(ij.process.ImageProcessor, boolean)`
- `package void drawHistogram(ij.ImagePlus, ij.process.ImageProcessor, boolean, double, double)`
- `package void drawAlignedColorBar(ij.ImagePlus, double, double, ij.process.ImageProcessor, int, int, int, int)`
- `package int scaleDown(ij.process.ImageProcessor, double)`
- `package void drawPlot(long, ij.process.ImageProcessor)`
- `package void drawLogPlot(long, ij.process.ImageProcessor)`
- `package void drawText(ij.process.ImageProcessor, int, int, boolean)`
- `private void drawValueAndCount(ij.process.ImageProcessor, double, long)`
- `private String d2s(double)`
- `package int getWidth(double, ij.process.ImageProcessor)`
- `public ij.measure.ResultsTable getResultsTable()`
- `protected void showList()`
- `protected void copyToClipboard()`
- `package void replot()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void lostOwnership(java.awt.datatransfer.Clipboard, java.awt.datatransfer.Transferable)`
- `public int[] getHistogram()`
- `public double[] getXValues()`
- `private void toggleLiveMode()`
- `private void changeChannel()`
- `private boolean liveMode()`
- `private void enableLiveMode()`
- `public void imageOpened(ij.ImagePlus)`
- `public synchronized void imageUpdated(ij.ImagePlus)`
- `public synchronized void roiModified(ij.ImagePlus, int)`
- `public void imageClosed(ij.ImagePlus)`
- `public void run()`
- `private void createListeners()`
- `private void removeListeners()`
- `package static static {}`

## `ImageCanvas`
- **Declaration**: `public class ij.gui.ImageCanvas` extends `java.awt.Canvas` implements `java.awt.event.MouseListener`, `java.awt.event.MouseMotionListener`, `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `ImageCanvas.java` | Fields: 66 | Methods: 105 | Inner classes: 1
- **Key Strings**: `setSourceRect:`, `Paint`, `flatten~canvas`, `SansSerif`, `fps`, `Arrow Tool`, `setForegroundColor`, `setBackgroundColor`, `smooth`, `IJ.doWand(imp,`

**Fields:**
- `protected static java.awt.Cursor defaultCursor`
- `protected static java.awt.Cursor handCursor`
- `protected static java.awt.Cursor moveCursor`
- `protected static java.awt.Cursor crosshairCursor`
- `public static boolean usePointer`
- `protected ij.ImagePlus imp`
- `protected boolean imageUpdated`
- `protected java.awt.Rectangle srcRect`
- `protected int imageWidth`
- `protected int imageHeight`
- `protected int xMouse`
- `protected int yMouse`
- `private boolean showCursorStatus`
- `private int sx2`
- `private int sy2`
- `private boolean disablePopupMenu`
- `private static java.awt.Color zoomIndicatorColor`
- `private static java.awt.Font smallFont`
- `private static java.awt.Font largeFont`
- `private java.awt.Font font`
- `private java.awt.Rectangle[] labelRects`
- `private boolean maxBoundsReset`
- `private ij.gui.Overlay showAllOverlay`
- `private static final int LIST_OFFSET` = `100000`
- `private static java.awt.Color showAllColor`
- `private java.awt.Color defaultColor`
- `private static java.awt.Color labelColor`
- `private static java.awt.Color bgColor`
- `private int resetMaxBoundsCount`
- `private ij.gui.Roi currentRoi`
- `private int mousePressedX`
- `private int mousePressedY`
- `private long mousePressedTime`
- `private boolean overOverlayLabel`
- `protected static final int MAX_MOUSEMOVE_ZOOM` = `10`
- `protected int lastZoomSX`
- `protected int lastZoomSY`
- `protected int zoomTargetOX`
- `protected int zoomTargetOY`
- `protected ij.ImageJ ij`
- `protected double magnification`
- `protected int dstWidth`
- `protected int dstHeight`
- `protected int xMouseStart`
- `protected int yMouseStart`
- `protected int xSrcStart`
- `protected int ySrcStart`
- `protected int flags`
- `private java.awt.Image offScreenImage`
- `private int offScreenWidth`
- `private int offScreenHeight`
- `private boolean mouseExited`
- `private boolean customRoi`
- `private boolean drawNames`
- `private java.util.concurrent.atomic.AtomicBoolean paintPending`
- `private boolean scaleToFit`
- `private boolean painted`
- `private boolean hideZoomIndicator`
- `private boolean flattening`
- `private java.util.Timer pressTimer`
- `private java.awt.PopupMenu roiPopupMenu`
- `private static int longClickDelay`
- `package long firstFrame`
- `package int frames`
- `package int fps`
- `private static final double[] zoomLevels`

**Methods:**
- `public ImageCanvas(ij.ImagePlus)`
- `package void updateImage(ij.ImagePlus)`
- `package void update(ij.gui.ImageCanvas)`
- `public void setSourceRect(java.awt.Rectangle)`
- `package void setSrcRect(java.awt.Rectangle)`
- `public java.awt.Rectangle getSrcRect()`
- `public void setDrawingSize(int, int)`
- `public void setSize(int, int)`
- `public void setImageUpdated()`
- `public void setPaintPending(boolean)`
- `public boolean getPaintPending()`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `private void setInterpolation(java.awt.Graphics, boolean)`
- `private void drawRoi(ij.gui.Roi, java.awt.Graphics)`
- `public int getSliceNumber(String)`
- `private void drawOverlay(ij.gui.Overlay, java.awt.Graphics)`
- `package void drawOverlay(java.awt.Graphics)`
- `private void initGraphics(ij.gui.Overlay, java.awt.Graphics, java.awt.Color, java.awt.Color)`
- `package void drawRoi(java.awt.Graphics, ij.gui.Roi, int)`
- `package void drawRoiLabel(java.awt.Graphics, int, ij.gui.Roi)`
- `package void drawZoomIndicator(java.awt.Graphics)`
- `package void paintDoubleBuffered(java.awt.Graphics)`
- `public void resetDoubleBuffer()`
- `package void showFrameRate(java.awt.Graphics)`
- `public java.awt.Dimension getPreferredSize()`
- `public java.awt.Point getCursorLoc()`
- `public boolean cursorOverImage()`
- `public int getModifiers()`
- `public ij.ImagePlus getImage()`
- `public void setCursor(int, int, int, int)`
- `private boolean overOverlayLabel(int, int, int, int)`
- `public int offScreenX(int)`
- `public int offScreenY(int)`
- `public int offScreenX2(int)`
- `public int offScreenY2(int)`
- `public double offScreenXD(int)`
- `public double offScreenYD(int)`
- `public int screenX(int)`
- `public int screenY(int)`
- `public int screenXD(double)`
- `public int screenYD(double)`
- `public double getMagnification()`
- `public void setMagnification(double)`
- `package void setMagnification2(double)`
- `package void resizeCanvas(int, int)`
- `public void fitToWindow()`
- `package void setMaxBounds()`
- `package void resetMaxBounds()`
- `public static double getLowerZoomLevel(double)`
- `public static double getHigherZoomLevel(double)`
- `public void zoomIn(int, int)`
- `package void adjustSourceRect(double, int, int)`
- `protected java.awt.Dimension canEnlarge(int, int)`
- `public void zoomOut(int, int)`
- `package int sqr(int)`
- `public void unzoom()`
- `public void zoom100Percent()`
- `protected void scroll(int, int)`
- `package java.awt.Color getColor(int)`
- `public void setDrawingColor(int, int, boolean)`
- `private void setForegroundColor(java.awt.Color)`
- `private void setBackgroundColor(java.awt.Color)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `private boolean drawingTool()`
- `package void zoomToSelection(int, int)`
- `protected void setupScroll(int, int)`
- `protected void handlePopupMenu(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `protected void handleRoiMouseDown(java.awt.event.MouseEvent)`
- `package void setRoiModState(java.awt.event.MouseEvent, ij.gui.Roi, int)`
- `public void disablePopupMenu(boolean)`
- `public void setShowAllList(ij.gui.Overlay)`
- `public ij.gui.Overlay getShowAllList()`
- `public void setShowAllROIs(boolean)`
- `public boolean getShowAllROIs()`
- `public static java.awt.Color getShowAllColor()`
- `public static void setShowAllColor(java.awt.Color)`
- `public static void setCursor(java.awt.Cursor, int)`
- `public void setOverlay(ij.gui.Overlay)`
- `public ij.gui.Overlay getOverlay()`
- `public void setDisplayList(java.util.Vector)`
- `public void setDisplayList(java.awt.Shape, java.awt.Color, java.awt.BasicStroke)`
- `public void setDisplayList(ij.gui.Roi, java.awt.Color)`
- `public java.util.Vector getDisplayList()`
- `public void setCustomRoi(boolean)`
- `public boolean getCustomRoi()`
- `public void setShowCursorStatus(boolean)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `private boolean activateOverlayRoi(int, int)`
- `public boolean roiManagerSelect(ij.gui.Roi, boolean)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void setScaleToFit(boolean)`
- `public boolean getScaleToFit()`
- `public boolean hideZoomIndicator(boolean)`
- `public void repaintOverlay()`
- `public static void setLongClickDelay(int)`
- `package void addRoiPopupMenu()`
- `private void addPopupItem(String, String, java.awt.PopupMenu, ij.ImageJ)`
- `package static synthetic java.util.Timer access$000(ij.gui.ImageCanvas)`
- `package static synthetic java.util.Timer access$002(ij.gui.ImageCanvas, java.util.Timer)`
- `package static static {}`

### `ImageCanvas$1`
- **Declaration**: `class ij.gui.ImageCanvas$1` extends `java.util.TimerTask`
- **Meta**: Java classfile v52.0 | Source: `ImageCanvas.java` | Fields: 6 | Methods: 2

**Fields:**
- `package final synthetic java.awt.Rectangle val$r1`
- `package final synthetic int val$size1`
- `package final synthetic java.awt.Point val$cursorLoc`
- `package final synthetic ij.gui.Roi val$roi1`
- `package final synthetic java.awt.event.MouseEvent val$e`
- `package final synthetic ij.gui.ImageCanvas this$0`

**Methods:**
- `package ImageCanvas$1(ij.gui.ImageCanvas, java.awt.Rectangle, int, java.awt.Point, ij.gui.Roi, java.awt.event.MouseEvent)`
- `public void run()`


## `ImageLayout`
- **Declaration**: `public class ij.gui.ImageLayout` implements `java.awt.LayoutManager`
- **Meta**: Java classfile v52.0 | Source: `ImageLayout.java` | Fields: 4 | Methods: 8

**Fields:**
- `package int hgap`
- `package int vgap`
- `package ij.gui.ImageCanvas ic`
- `package boolean ignoreNonImageWidths`

**Methods:**
- `public ImageLayout(ij.gui.ImageCanvas)`
- `public void addLayoutComponent(String, java.awt.Component)`
- `public void removeLayoutComponent(java.awt.Component)`
- `public java.awt.Dimension preferredLayoutSize(java.awt.Container)`
- `public java.awt.Dimension minimumLayoutSize(java.awt.Container)`
- `public void ignoreNonImageWidths(boolean)`
- `private void moveComponents(java.awt.Container, int, int, int, int, int)`
- `public void layoutContainer(java.awt.Container)`

## `ImagePanel`
- **Declaration**: `public class ij.gui.ImagePanel` extends `java.awt.Panel`
- **Meta**: Java classfile v52.0 | Source: `ImagePanel.java` | Fields: 1 | Methods: 4

**Fields:**
- `private ij.ImagePlus img`

**Methods:**
- `public ImagePanel(ij.ImagePlus)`
- `public java.awt.Dimension getPreferredSize()`
- `public java.awt.Dimension getMinimumSize()`
- `public void paint(java.awt.Graphics)`

## `ImageRoi`
- **Declaration**: `public class ij.gui.ImageRoi` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `ImageRoi.java` | Fields: 6 | Methods: 15

**Fields:**
- `private java.awt.Image img`
- `private java.awt.Composite composite`
- `private double opacity`
- `private double angle`
- `private boolean zeroTransparent`
- `private ij.process.ImageProcessor ip`

**Methods:**
- `public ImageRoi(int, int, java.awt.image.BufferedImage)`
- `public ImageRoi(int, int, ij.process.ImageProcessor)`
- `public void draw(java.awt.Graphics)`
- `public void setComposite(java.awt.Composite)`
- `public void setOpacity(double)`
- `public byte[] getSerializedImage()`
- `public double getOpacity()`
- `public void rotate(double)`
- `public void setAngle(double)`
- `public void setZeroTransparent(boolean)`
- `public boolean getZeroTransparent()`
- `private ij.process.ImageProcessor makeZeroTransparent(ij.process.ImageProcessor, boolean)`
- `public synchronized Object clone()`
- `public ij.process.ImageProcessor getProcessor()`
- `public void setProcessor(ij.process.ImageProcessor)`

## `ImageWindow`
- **Declaration**: `public class ij.gui.ImageWindow` extends `java.awt.Frame` implements `java.awt.event.FocusListener`, `java.awt.event.WindowListener`, `java.awt.event.WindowStateListener`, `java.awt.event.MouseWheelListener`
- **Meta**: Java classfile v52.0 | Source: `ImageWindow.java` | Fields: 35 | Methods: 49
- **Key Strings**: `ij.gui.ImageWindow`, `image.loc`, `SansSerif`, `Slice_Label`, `...`, `";`, `);`, `pixels;`, `8-bit`, `16-bit`

**Fields:**
- `public static final int MIN_WIDTH` = `128`
- `public static final int MIN_HEIGHT` = `32`
- `public static final int HGAP` = `5`
- `public static final int VGAP` = `5`
- `public static final String LOC_KEY` = `"image.loc"`
- `protected ij.ImagePlus imp`
- `protected ij.ImageJ ij`
- `protected ij.gui.ImageCanvas ic`
- `private double initialMagnification`
- `private int newWidth`
- `private int newHeight`
- `protected boolean closed`
- `private boolean newCanvas`
- `private boolean unzoomWhenMinimizing`
- `package java.awt.Rectangle maxWindowBounds`
- `package java.awt.Rectangle maxBounds`
- `package long setMaxBoundsTime`
- `private int sliderHeight`
- `private static final int XINC` = `12`
- `private static final int YINC` = `16`
- `private final double SCALE`
- `private int TEXT_GAP`
- `private static int xbase`
- `private static int ybase`
- `private static int xloc`
- `private static int yloc`
- `private static int count`
- `private static boolean centerOnScreen`
- `private static java.awt.Point nextLocation`
- `public static long setMenuBarTime`
- `private int textGap`
- `private int screenHeight`
- `private int screenWidth`
- `public boolean running`
- `public boolean running2`

**Methods:**
- `public ImageWindow(String)`
- `public ImageWindow(ij.ImagePlus)`
- `public ImageWindow(ij.ImagePlus, ij.gui.ImageCanvas)`
- `private void setLocationAndSize(boolean)`
- `package java.awt.Rectangle getMaxWindow(int, int)`
- `public double getInitialMagnification()`
- `public java.awt.Insets getInsets()`
- `public java.awt.Insets getInsets(boolean)`
- `public void drawInfo(java.awt.Graphics)`
- `public String createSubtitle()`
- `public static String getImageSize(ij.ImagePlus)`
- `private String d2s(double)`
- `public void paint(java.awt.Graphics)`
- `public boolean close()`
- `public ij.ImagePlus getImagePlus()`
- `public void setImage(ij.ImagePlus)`
- `public void updateImage(ij.ImagePlus)`
- `public ij.gui.ImageCanvas getCanvas()`
- `package static ij.ImagePlus getClipboard()`
- `public java.awt.Rectangle getMaximumBounds()`
- `package java.awt.Dimension getExtraSize()`
- `public java.awt.Component add(java.awt.Component)`
- `public void maximize()`
- `public void minimize()`
- `public boolean isClosed()`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void windowStateChanged(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public synchronized void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `public void copy(boolean)`
- `public void paste()`
- `public void mouseMoved(int, int)`
- `public String toString()`
- `public static void centerNextImage()`
- `public static void setNextLocation(java.awt.Point)`
- `public static void setNextLocation(int, int)`
- `public void setLocationAndSize(int, int, int, int)`
- `public void setLocation(int, int)`
- `public void setSliderHeight(int)`
- `public int getSliderHeight()`
- `public static void setImageJMenuBar(ij.gui.ImageWindow)`
- `package static static {}`

## `Line`
- **Declaration**: `public class ij.gui.Line` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `Line.java` | Fields: 19 | Methods: 40 | Inner classes: 1
- **Key Strings**: `makeArrow`, `makeLine`, `, angle=`, `, length=`

**Fields:**
- `public int x1`
- `public int y1`
- `public int x2`
- `public int y2`
- `public double x1d`
- `public double y1d`
- `public double x2d`
- `public double y2d`
- `protected double x1R`
- `protected double y1R`
- `protected double x2R`
- `protected double y2R`
- `protected double startxd`
- `protected double startyd`
- `package static boolean widthChanged`
- `private boolean dragged`
- `private int mouseUpCount`
- `private static final double[] PI_SEARCH`
- `private static final double[] PI_MULT`

**Methods:**
- `public Line(int, int, int, int)`
- `public Line(double, double, double, double)`
- `public static ij.gui.Line create(double, double, double, double)`
- `public Line(int, int, ij.ImagePlus)`
- `public Line(int, int, int, int, ij.ImagePlus)`
- `protected void grow(int, int)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `protected void handleMouseUp(int, int)`
- `protected void drawLine(int, int)`
- `package void move(int, int)`
- `protected void moveHandle(int, int)`
- `protected void mouseDownInHandle(int, int, int)`
- `package void updateCoordinates(double, double, double, double)`
- `public void draw(java.awt.Graphics)`
- `public void showStatus()`
- `public double getAngle()`
- `public double getLength()`
- `public double getRawLength()`
- `public double[] getPixels()`
- `public java.awt.Polygon getPoints()`
- `public ij.process.FloatPolygon getFloatPoints()`
- `public java.awt.Polygon getPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon(double)`
- `public int size()`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public boolean contains(int, int)`
- `protected void handleMouseDown(int, int)`
- `public int isHandle(int, int)`
- `public static int getWidth()`
- `public static void setWidth(int)`
- `public void setStrokeWidth(float)`
- `protected int clipRectMargin()`
- `public void nudgeCorner(int)`
- `public boolean subPixelResolution()`
- `public void setLocation(int, int)`
- `public void setLocation(double, double)`
- `public ij.process.FloatPolygon getRotationCenter()`
- `public java.util.Iterator iterator()`
- `package static static {}`

### `Line$PointIterator`
- **Declaration**: `public class ij.gui.Line$PointIterator` implements `java.util.Iterator`
- **Meta**: Java classfile v52.0 | Source: `Line.java` | Fields: 12 | Methods: 7

**Fields:**
- `private double x1`
- `private double y1`
- `private final int n`
- `private final double xinc`
- `private final double yinc`
- `private double x`
- `private double y`
- `private int u`
- `private int v`
- `private int u_prev`
- `private int v_prev`
- `private int i`

**Methods:**
- `public Line$PointIterator(ij.gui.Line)`
- `public Line$PointIterator(double, double, double, double)`
- `public boolean hasNext()`
- `public java.awt.Point next()`
- `private void moveToNext()`
- `public void remove()`
- `public bridge synthetic Object next()`


## `MessageDialog`
- **Declaration**: `public class ij.gui.MessageDialog` extends `java.awt.Dialog` implements `java.awt.event.ActionListener`, `java.awt.event.KeyListener`, `java.awt.event.WindowListener`
- **Meta**: Java classfile v52.0 | Source: `MessageDialog.java` | Fields: 3 | Methods: 13
- **Key Strings**: `SansSerif`, `Center`, `OK`, `South`

**Fields:**
- `protected java.awt.Button button`
- `protected ij.gui.MultiLineLabel label`
- `private boolean escapePressed`

**Methods:**
- `public MessageDialog(java.awt.Frame, String, String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public boolean escapePressed()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`

## `MultiLineLabel`
- **Declaration**: `public class ij.gui.MultiLineLabel` extends `java.awt.Canvas`
- **Meta**: Java classfile v52.0 | Source: `MultiLineLabel.java` | Fields: 9 | Methods: 11

**Fields:**
- `package String[] lines`
- `package int num_lines`
- `package int margin_width`
- `package int margin_height`
- `package int line_height`
- `package int line_ascent`
- `package int[] line_widths`
- `package int min_width`
- `package int max_width`

**Methods:**
- `public MultiLineLabel(String)`
- `public MultiLineLabel(String, int)`
- `private void init(String)`
- `protected void measure()`
- `public void setText(String)`
- `public void setFont(java.awt.Font)`
- `public void addNotify()`
- `public java.awt.Dimension getPreferredSize()`
- `public java.awt.Dimension getMinimumSize()`
- `public void paint(java.awt.Graphics)`
- `package void setAntialiasedText(java.awt.Graphics)`

## `NewImage`
- **Declaration**: `public class ij.gui.NewImage`
- **Meta**: Java classfile v52.0 | Source: `NewImage.java` | Fields: 30 | Methods: 21
- **Key Strings**: `MB (`, `Insufficient Memory`, `There is not enough free memory to allocate a`, `stack.\n \nMemory available:`, `MB\nMemory in use:`, `http://imagej.net/ij`, `/docs/install/".`, `32-bit int`, `Allocating`, `. Press 'Esc' to abort.`

**Fields:**
- `public static final int GRAY8` = `0`
- `public static final int GRAY16` = `1`
- `public static final int GRAY32` = `2`
- `public static final int RGB` = `3`
- `public static final int FILL_BLACK` = `1`
- `public static final int FILL_RAMP` = `2`
- `public static final int FILL_NOISE` = `3`
- `public static final int FILL_RANDOM` = `3`
- `public static final int FILL_WHITE` = `4`
- `public static final int CHECK_AVAILABLE_MEMORY` = `8`
- `public static final int SIGNED_INT` = `16`
- `private static final int OLD_FILL_WHITE` = `0`
- `package static final String TYPE` = `"new.type"`
- `package static final String FILL` = `"new.fill"`
- `package static final String WIDTH` = `"new.width"`
- `package static final String HEIGHT` = `"new.height"`
- `package static final String SLICES` = `"new.slices"`
- `private static String name`
- `private static int staticWidth`
- `private static int staticHeight`
- `private static int staticSlices`
- `private static int staticType`
- `private static int staticFillWith`
- `private static String[] types`
- `private static String[] fill`
- `private int gwidth`
- `private int gheight`
- `private int gslices`
- `private int gtype`
- `private int gfill`

**Methods:**
- `public NewImage()`
- `package static boolean createStack(ij.ImagePlus, ij.process.ImageProcessor, int, int, int)`
- `package static int getFill(int)`
- `public static ij.ImagePlus createByteImage(String, int, int, int, int)`
- `private static void fillNoiseByte(ij.process.ImageProcessor)`
- `public static ij.ImagePlus createRGBImage(String, int, int, int, int)`
- `public static ij.ImagePlus createIntImage(String, int, int, int, int)`
- `private static void fillNoiseRGB(ij.process.ColorProcessor, boolean)`
- `private static void fillNoiseInt(ij.process.ImageProcessor)`
- `public static ij.ImagePlus createShortImage(String, int, int, int, int)`
- `private static void fillNoiseShort(ij.process.ImageProcessor)`
- `public static ij.ImagePlus createUnsignedShortImage(String, int, int, int, int)`
- `public static ij.ImagePlus createFloatImage(String, int, int, int, int)`
- `private static void fillNoiseFloat(ij.process.ImageProcessor)`
- `private static int getSize(int, int)`
- `public static void open(String, int, int, int, int, int)`
- `public static ij.ImagePlus createImage(String, int, int, int, int, int)`
- `package boolean showDialog()`
- `package void openImage()`
- `public static void savePreferences(java.util.Properties)`
- `package static static {}`

## `NonBlockingGenericDialog`
- **Declaration**: `public class ij.gui.NonBlockingGenericDialog` extends `ij.gui.GenericDialog`
- **Meta**: Java classfile v52.0 | Source: `NonBlockingGenericDialog.java` | Fields: 2 | Methods: 11 | Inner classes: 2

**Fields:**
- `package ij.ImagePlus imp`
- `package java.awt.event.WindowListener windowListener`

**Methods:**
- `public NonBlockingGenericDialog(String)`
- `public synchronized void showDialog()`
- `private void cancelDialogAndClose()`
- `public synchronized void actionPerformed(java.awt.event.ActionEvent)`
- `public synchronized void keyPressed(java.awt.event.KeyEvent)`
- `public synchronized void windowClosing(java.awt.event.WindowEvent)`
- `public void dispose()`
- `public static ij.gui.GenericDialog newDialog(String, ij.ImagePlus)`
- `public static ij.gui.GenericDialog newDialog(String)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `package static synthetic void access$000(ij.gui.NonBlockingGenericDialog)`

### `NonBlockingGenericDialog$1`
- **Declaration**: `class ij.gui.NonBlockingGenericDialog$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `NonBlockingGenericDialog.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.NonBlockingGenericDialog val$thisDialog`
- `package final synthetic ij.gui.NonBlockingGenericDialog this$0`

**Methods:**
- `package NonBlockingGenericDialog$1(ij.gui.NonBlockingGenericDialog, ij.gui.NonBlockingGenericDialog)`
- `public void run()`


### `NonBlockingGenericDialog$2`
- **Declaration**: `class ij.gui.NonBlockingGenericDialog$2` extends `java.awt.event.WindowAdapter`
- **Meta**: Java classfile v52.0 | Source: `NonBlockingGenericDialog.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.NonBlockingGenericDialog this$0`

**Methods:**
- `package NonBlockingGenericDialog$2(ij.gui.NonBlockingGenericDialog)`
- `public void windowClosed(java.awt.event.WindowEvent)`


## `OvalRoi`
- **Declaration**: `public class ij.gui.OvalRoi` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `OvalRoi.java` | Fields: 0 | Methods: 19

**Methods:**
- `public OvalRoi(int, int, int, int)`
- `public OvalRoi(double, double, double, double)`
- `public static ij.gui.OvalRoi create(double, double, double, double)`
- `public OvalRoi(int, int, ij.ImagePlus)`
- `public OvalRoi(int, int, int, int, ij.ImagePlus)`
- `public double[] getFeretValues()`
- `protected void moveHandle(int, int)`
- `public void draw(java.awt.Graphics)`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public java.awt.Polygon getPolygon()`
- `package java.awt.Polygon getPolygon(boolean)`
- `public ij.process.FloatPolygon getFloatPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon4()`
- `public int size()`
- `public boolean contains(int, int)`
- `public boolean containsPoint(double, double)`
- `public int isHandle(int, int)`
- `public ij.process.ImageProcessor getMask()`
- `public double getLength()`

## `Overlay`
- **Declaration**: `public class ij.gui.Overlay` implements `Iterable`
- **Meta**: Java classfile v52.0 | Source: `Overlay.java` | Fields: 10 | Methods: 60 | Inner classes: 1
- **Key Strings**: `set: index out of range`, `\|GRID\|`, `scale`, `bold`, `back`, `SansSerif`, `Overlay[size=`, `ImageJ`, `Delete`, `element overlay?`

**Fields:**
- `private java.util.Vector list`
- `private boolean label`
- `private boolean drawNames`
- `private boolean drawBackgrounds`
- `private java.awt.Color labelColor`
- `private java.awt.Font labelFont`
- `private boolean scalableLabels`
- `private boolean isCalibrationBar`
- `private boolean selectable`
- `private boolean draggable`

**Methods:**
- `public Overlay()`
- `public Overlay(ij.gui.Roi)`
- `public void add(ij.gui.Roi)`
- `public void add(ij.gui.Roi, String)`
- `public ij.gui.Overlay add(ij.gui.Overlay)`
- `public void addElement(ij.gui.Roi)`
- `public void set(ij.gui.Roi, int)`
- `public void remove(int)`
- `public void remove(ij.gui.Roi)`
- `public void remove(String)`
- `public void clear()`
- `public ij.gui.Roi get(int)`
- `public ij.gui.Roi get(String)`
- `public int getIndex(String)`
- `public int indexAt(int, int)`
- `private boolean contains(ij.gui.Roi, int, int)`
- `public boolean contains(ij.gui.Roi)`
- `public int size()`
- `public ij.gui.Roi[] toArray()`
- `public ij.gui.Roi[] toArray(int[])`
- `public void setStrokeColor(java.awt.Color)`
- `public void setStrokeWidth(Double)`
- `public void setFillColor(java.awt.Color)`
- `public void translate(int, int)`
- `public void translate(double, double)`
- `public ij.measure.ResultsTable measure(ij.ImagePlus)`
- `public ij.gui.Overlay crop(java.awt.Rectangle)`
- `public void crop(int, int)`
- `public void crop(int, int, int, int, int, int)`
- `public ij.gui.Roi xor(int[])`
- `public ij.gui.Overlay create()`
- `public ij.gui.Overlay duplicate()`
- `public ij.gui.Overlay scale(double, double)`
- `public ij.gui.Overlay rotate(double, double, double)`
- `public void drawLabels(boolean)`
- `public boolean getDrawLabels()`
- `public void drawNames(boolean)`
- `public boolean getDrawNames()`
- `public void drawBackgrounds(boolean)`
- `public boolean getDrawBackgrounds()`
- `public void setLabelColor(java.awt.Color)`
- `public java.awt.Color getLabelColor()`
- `public void setLabelFont(java.awt.Font)`
- `public void setLabelFont(java.awt.Font, boolean)`
- `public void setLabelFontSize(int, String)`
- `public java.awt.Font getLabelFont()`
- `public void setIsCalibrationBar(boolean)`
- `public boolean isCalibrationBar()`
- `public void fill(ij.ImagePlus, java.awt.Color, java.awt.Color)`
- `package void setVector(java.util.Vector)`
- `package java.util.Vector getVector()`
- `public void selectable(boolean)`
- `public boolean isSelectable()`
- `public void setDraggable(boolean)`
- `public boolean isDraggable()`
- `public boolean scalableLabels()`
- `public String toString()`
- `public static void updateTableOverlay(ij.ImagePlus, int, int, int)`
- `public static ij.gui.Overlay createStackOverlay(ij.gui.Roi[])`
- `public java.util.Iterator iterator()`

### `Overlay$1`
- **Declaration**: `class ij.gui.Overlay$1` implements `java.util.Iterator`
- **Meta**: Java classfile v52.0 | Source: `Overlay.java` | Fields: 3 | Methods: 5

**Fields:**
- `private int index`
- `package final synthetic ij.gui.Overlay val$overlay`
- `package final synthetic ij.gui.Overlay this$0`

**Methods:**
- `package Overlay$1(ij.gui.Overlay, ij.gui.Overlay)`
- `public boolean hasNext()`
- `public ij.gui.Roi next()`
- `public void remove()`
- `public bridge synthetic Object next()`


## `Plot`
- **Declaration**: `public class ij.gui.Plot` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `Plot.java` | Fields: 124 | Methods: 214
- **Key Strings**: `Arial`, `Untitled Plot`, `thePlot`, `curve`, `line`, `connected`, `filled`, `circle`, `box`, `triangle`

**Fields:**
- `public static final int LEFT` = `0`
- `public static final int CENTER` = `1`
- `public static final int RIGHT` = `2`
- `public static final int TOP_LEFT` = `144`
- `public static final int TOP_RIGHT` = `160`
- `public static final int BOTTOM_LEFT` = `176`
- `public static final int BOTTOM_RIGHT` = `192`
- `public static final int AUTO_POSITION` = `128`
- `package static final int LEGEND_POSITION_MASK` = `240`
- `public static final int LEGEND_BOTTOM_UP` = `256`
- `public static final int LEGEND_TRANSPARENT` = `512`
- `public static final int CIRCLE` = `0`
- `public static final int X` = `1`
- `public static final int LINE` = `2`
- `public static final int BOX` = `3`
- `public static final int TRIANGLE` = `4`
- `public static final int CROSS` = `5`
- `public static final int DOT` = `6`
- `public static final int CONNECTED_CIRCLES` = `7`
- `public static final int DIAMOND` = `8`
- `public static final int CUSTOM` = `9`
- `public static final int FILLED` = `10`
- `public static final int BAR` = `11`
- `public static final int SEPARATED_BAR` = `12`
- `package static final String[] SHAPE_NAMES`
- `package static final String[] SORTED_SHAPES`
- `public static final int X_NUMBERS` = `1`
- `public static final int Y_NUMBERS` = `2`
- `public static final int X_TICKS` = `4`
- `public static final int Y_TICKS` = `8`
- `public static final int X_GRID` = `16`
- `public static final int Y_GRID` = `32`
- `public static final int X_FORCE2GRID` = `64`
- `public static final int Y_FORCE2GRID` = `128`
- `public static final int X_MINOR_TICKS` = `256`
- `public static final int Y_MINOR_TICKS` = `512`
- `public static final int X_LOG_NUMBERS` = `1024`
- `public static final int Y_LOG_NUMBERS` = `2048`
- `public static final int X_LOG_TICKS` = `4096`
- `public static final int Y_LOG_TICKS` = `8192`
- `public static final int DEFAULT_FLAGS` = `12339`
- `public static final int X_RANGE` = `1`
- `public static final int Y_RANGE` = `2`
- `package static final int ALL_AXES_RANGE` = `3`
- `public static final int COPY_SIZE` = `16`
- `public static final int COPY_LABELS` = `32`
- `public static final int COPY_LEGEND` = `64`
- `public static final int COPY_AXIS_STYLE` = `128`
- `public static final int COPY_CONTENTS_STYLE` = `256`
- `public static final int COPY_EXTRA_OBJECTS` = `512`
- `public static final int LEFT_MARGIN` = `65`
- `public static final int RIGHT_MARGIN` = `18`
- `public static final int TOP_MARGIN` = `15`
- `public static final int BOTTOM_MARGIN` = `40`
- `public static final int MIN_FRAMEWIDTH` = `160`
- `public static final int MIN_FRAMEHEIGHT` = `90`
- `public static final String PROPERTY_KEY` = `"thePlot"`
- `package static final float DEFAULT_FRAME_LINE_WIDTH` = `1.000100016593933`
- `private static final int MIN_X_GRIDSPACING` = `45`
- `private static final int MIN_Y_GRIDSPACING` = `30`
- `private final double MIN_LOG_RATIO` = `3.0`
- `private static final int LEGEND_PADDING` = `4`
- `private static final int LEGEND_LINELENGTH` = `20`
- `private static final int USUALLY_ENLARGE` = `1`
- `private static final int ALWAYS_ENLARGE` = `2`
- `private static final double RELATIVE_ARROWHEAD_SIZE` = `0.2`
- `private static final int MIN_ARROWHEAD_LENGTH` = `3`
- `private static final int MAX_ARROWHEAD_LENGTH` = `20`
- `private static final String MULTIPLY_SYMBOL` = `"·"`
- `package ij.gui.PlotProperties pp`
- `package ij.gui.PlotProperties ppSnapshot`
- `package java.util.Vector allPlotObjects`
- `package java.util.Vector allPlotObjectsSnapshot`
- `private ij.gui.PlotVirtualStack stack`
- `package float scale`
- `package java.awt.Rectangle frame`
- `package int leftMargin`
- `package int rightMargin`
- `package int topMargin`
- `package int bottomMargin`
- `package int frameWidth`
- `package int frameHeight`
- `package int preferredPlotWidth`
- `package int preferredPlotHeight`
- `package double xMin`
- `package double xMax`
- `package double yMin`
- `package double yMax`
- `package double[] currentMinMax`
- `package double[] defaultMinMax`
- `package double[] savedMinMax`
- `package int[] enlargeRange`
- `package boolean logXAxis`
- `package boolean logYAxis`
- `package int templateFlags`
- `private int dsize`
- `package java.awt.Font defaultFont`
- `package java.awt.Font currentFont`
- `private double xScale`
- `private double yScale`
- `private int xBasePxl`
- `private int yBasePxl`
- `private int maxIntervals`
- `private int tickLength`
- `private int minorTickLength`
- `private java.awt.Color gridColor`
- `private ij.process.ImageProcessor ip`
- `private ij.ImagePlus imp`
- `private String title`
- `private boolean invertedLut`
- `private boolean plotDrawn`
- `package ij.gui.PlotMaker plotMaker`
- `private java.awt.Color currentColor`
- `private java.awt.Color currentColor2`
- `package float currentLineWidth`
- `private int currentJustification`
- `private boolean ignoreForce2Grid`
- `private static double SEPARATED_BAR_WIDTH`
- `package double[] steps`
- `private int objectToReplace`
- `private java.awt.geom.Point2D$Double textLoc`
- `private int textIndex`
- `package static final int MIN_SCIENTIFIC_DIGITS` = `4`
- `package static final double MIN_FLOAT_PRECISION` = `1e-05`

**Methods:**
- `public Plot(String, String, String)`
- `public Plot(String, String, String, float[], float[])`
- `public Plot(String, String, String, double[], double[])`
- `public Plot(String, String, String, int)`
- `public Plot(String, String, String, float[], float[], int)`
- `public Plot(String, String, String, double[], double[], int)`
- `public Plot(ij.ImagePlus, java.io.InputStream) throws java.io.IOException, ClassNotFoundException`
- `public Plot(String, String, String, String, float[], float[])`
- `package void toStream(java.io.OutputStream) throws java.io.IOException`
- `public byte[] toByteArray()`
- `public String getTitle()`
- `public void setLimits(double, double, double, double)`
- `package void setLimitsNoUpdate(double, double, double, double)`
- `package void makeLimitsDefault()`
- `public double[] getLimits()`
- `public void setLimits(double[])`
- `public void setOptions(String)`
- `public void setSize(int, int)`
- `public java.awt.Dimension getSize()`
- `public void setFrameSize(int, int)`
- `public void setWindowSize(int, int)`
- `public java.awt.Dimension getMinimumSize()`
- `public void useTemplate(ij.gui.Plot)`
- `public void useTemplate(ij.gui.Plot, int)`
- `public void setScale(float)`
- `public void setXYLabels(String, String)`
- `public void setMaxIntervals(int)`
- `public void setTickLength(int)`
- `public void setMinorTickLength(int)`
- `public void setFormatFlags(int)`
- `public int getFlags()`
- `public void setAxisXLog(boolean)`
- `public void setAxisYLog(boolean)`
- `public void setXTicks(boolean)`
- `public void setYTicks(boolean)`
- `public void setXMinorTicks(boolean)`
- `public void setYMinorTicks(boolean)`
- `public void setAxes(boolean, boolean, boolean, boolean, boolean, boolean, int, int)`
- `public void setLogScaleX()`
- `public void setLogScaleY()`
- `public static int getDefaultFlags()`
- `public void add(String, double[], double[])`
- `public void replace(int, String, double[], double[])`
- `public void add(String, double[])`
- `public void addPoints(float[], float[], float[], int, String)`
- `public void addPoints(float[], float[], int)`
- `public void addPoints(double[], double[], int)`
- `public static int toShape(String)`
- `public void addPoints(java.util.ArrayList, java.util.ArrayList, int)`
- `public void addPoints(double[], double[], double[], int)`
- `public void addPoints(java.util.ArrayList, java.util.ArrayList, java.util.ArrayList, int)`
- `public double[] getDoubleFromArrayList(java.util.ArrayList)`
- `public void drawVectors(double[], double[], double[], double[])`
- `public void drawShapes(String, java.util.ArrayList)`
- `public static double calculateDistance(int, int, int, int)`
- `public void drawVectors(java.util.ArrayList, java.util.ArrayList, java.util.ArrayList, java.util.ArrayList)`
- `public void addErrorBars(float[])`
- `public void addErrorBars(double[])`
- `public void addHorizontalErrorBars(float[])`
- `public void addHorizontalErrorBars(double[])`
- `public void addLabel(double, double, String)`
- `public void addText(String, double, double)`
- `public void addLegend(String)`
- `public void addLegend(String, String)`
- `public void setLegend(String, int)`
- `public void setLabel(int, String)`
- `public void removeNaNs()`
- `public String[] getTypes()`
- `public void setJustification(int)`
- `public void setColor(java.awt.Color)`
- `public void setColor(String)`
- `public void setColor(java.awt.Color, java.awt.Color)`
- `public void setColor(String, String)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setBackgroundColor(String)`
- `public void setLineWidth(int)`
- `public void setLineWidth(float)`
- `public void drawLine(double, double, double, double)`
- `public void drawNormalizedLine(double, double, double, double)`
- `public void drawDottedLine(double, double, double, double, int)`
- `public void setFontSize(int)`
- `public void setFont(java.awt.Font)`
- `public void setFont(int, float)`
- `public void setAxisLabelFont(int, float)`
- `public void setXLabelFont(java.awt.Font)`
- `public void setYLabelFont(java.awt.Font)`
- `public void setAntialiasedText(boolean)`
- `public java.awt.Font getCurrentFont()`
- `public java.awt.Font getDefaultFont()`
- `public java.awt.Font getFont(char)`
- `public void setFont(char, java.awt.Font)`
- `public String getLabel(char)`
- `public int getObjectFlags(char)`
- `public float[] getXValues()`
- `public float[] getYValues()`
- `public float[][] getDataObjectArrays(int)`
- `public String[] getPlotObjectDesignations()`
- `public String[] getDataObjectDesignations()`
- `public int getNumPlotObjects()`
- `package int getNumPlotObjects(int, boolean)`
- `package String[] getPlotObjectDesignations(int, boolean)`
- `public int addObjectFromPlot(ij.gui.Plot, int)`
- `public String getPlotObjectStyle(int)`
- `package String getPlotObjectStyle(ij.gui.PlotObject)`
- `public String getPlotObjectLabel(int)`
- `public void setPlotObjectLabel(int, String)`
- `public void setStyle(int, String)`
- `public void setPlotObjectStyle(int, String)`
- `package void setPlotObjectStyle(ij.gui.PlotObject, String)`
- `public int getPlotObjectIndex(float[][])`
- `package int getPlotObjectIndex(int, float[][])`
- `public void savePlotObjects()`
- `public void restorePlotObjects()`
- `public void killPlotObjectsSnapshot()`
- `public void savePlotPlotProperties()`
- `public void restorePlotProperties()`
- `public void killPlotPropertiesSnapshot()`
- `private void copyPlotObjectsVector(java.util.Vector, java.util.Vector)`
- `package ij.gui.PlotObject getPlotObjectDeepClone(int)`
- `public void setLimitsToDefaults(boolean)`
- `public void setLimitsToFit(boolean)`
- `public void setPreviousMinMax()`
- `public ij.process.ImageProcessor getProcessor()`
- `public ij.ImagePlus getImagePlus()`
- `public void setImagePlus(ij.ImagePlus)`
- `public void adjustCalibration(ij.measure.Calibration)`
- `public ij.gui.PlotWindow show()`
- `public void addToStack()`
- `public void appendToStack()`
- `public ij.gui.PlotVirtualStack getStack()`
- `public void draw()`
- `public void setFrozen(boolean)`
- `public boolean isFrozen()`
- `public void update()`
- `public void updateImage()`
- `public java.awt.Rectangle getDrawingFrame()`
- `public ij.ImagePlus makeHighResolution(String, float, boolean, boolean)`
- `public void dispose()`
- `public double descaleX(int)`
- `public double descaleY(int)`
- `public double scaleXtoPxl(double)`
- `public double scaleYtoPxl(double)`
- `private int scaleX(double)`
- `private int scaleY(double)`
- `private int scaleXWithOverflow(double)`
- `private int scaleYWithOverflow(double)`
- `package int sc(float)`
- `package java.awt.Font scFont(java.awt.Font)`
- `package boolean isColored()`
- `package boolean isColored(java.awt.Color)`
- `package void drawContents(ij.process.ImageProcessor)`
- `package ij.process.ImageProcessor getBlankProcessor()`
- `package void makeMarginValues()`
- `package double[] makeRangeGetSteps()`
- `public void redrawGrid()`
- `package void getInitialMinAndMax()`
- `package double[] getMinAndMax(boolean, int)`
- `package void fitRangeToLastPlotObject()`
- `package void getMinAndMax(double[], int[], ij.gui.PlotObject, int)`
- `package void getMinAndMax(double[], int[], int, int, float[], float[], boolean)`
- `package void saveMinMax()`
- `package void enlargeRange(double[])`
- `package java.awt.Font nonNullFont(java.awt.Font, java.awt.Font)`
- `package void zoomToRect(java.awt.Rectangle)`
- `package void zoomOnRangeArrow(int)`
- `package void zoom(int, int, double)`
- `package void scroll(int, int)`
- `private boolean simpleXAxis()`
- `private boolean simpleYAxis()`
- `package void drawAxesTicksGridNumbers(double[])`
- `package String[] labelsInBraces(char)`
- `package double niceNumber(double)`
- `package int drawExpString(double, int, int, int, int, int, java.awt.Font, java.awt.Font, String)`
- `package String getMultiplySymbol()`
- `package ij.process.ByteProcessor stringToPixels(String)`
- `package static int getDigits(double, double, int, int)`
- `package static int getDigits(double, double, double, int, int)`
- `package static int getDigits2(double, double, int, int)`
- `package static boolean isInteger(double)`
- `private void drawPlotObject(ij.gui.PlotObject, ij.process.ImageProcessor)`
- `package void drawBarChart(ij.gui.PlotObject)`
- `package void drawShape(ij.gui.PlotObject, int, int, int, int, int)`
- `package void fillShape(int, int, int, int)`
- `public void drawArrow(int, int, int, int, double)`
- `private void drawVerticalErrorBars(float[], float[], float[])`
- `private void drawHorizontalErrorBars(float[], float[], float[])`
- `package void drawFloatPolyline(ij.process.ImageProcessor, float[], float[], int)`
- `package void drawFloatPolyLineFilled(ij.process.ImageProcessor, float[], float[], int)`
- `package java.util.Vector getIndexedPlotObjects()`
- `package void drawLegend(ij.gui.PlotObject, ij.process.ImageProcessor)`
- `package java.awt.Rectangle legendRect(int, int, int, int)`
- `package int autoLegendPosition(int, int, int)`
- `package String getCoordinates(int, int)`
- `private ij.gui.PlotObject getMainCurveObject()`
- `private ij.gui.PlotObject getLastCurveObject()`
- `private boolean hasMultiplePlots()`
- `public void setPlotMaker(ij.gui.PlotMaker)`
- `package ij.gui.PlotMaker getPlotMaker()`
- `package String getDataLabels()`
- `public ij.measure.ResultsTable getResultsTable()`
- `public ij.measure.ResultsTable getResultsTable(boolean)`
- `public ij.measure.ResultsTable getResultsTableWithLabels()`
- `package ij.measure.ResultsTable getResultsTable(boolean, boolean)`
- `package void addToLists(java.util.ArrayList, java.util.ArrayList, ij.gui.PlotObject, int, boolean, boolean, boolean, boolean)`
- `package static String replaceSpacesEtc(String)`
- `package static int getPrecision(float[])`
- `package boolean hasFlag(int)`
- `public void addPoints(String, float[], float[], int)`
- `public void addHistogram(double[])`
- `public void addHistogram(double[], double)`
- `public void addHistogram(double[], double, double)`
- `public void addErrorBars(String, float[])`
- `public void changeFont(java.awt.Font)`
- `package static static {}`

## `PlotCanvas`
- **Declaration**: `public class ij.gui.PlotCanvas` extends `ij.gui.ImageCanvas`
- **Meta**: Java classfile v52.0 | Source: `PlotCanvas.java` | Fields: 6 | Methods: 21
- **Key Strings**: `in`, `out`, `orig`, `100%`, `to`, `set`, `max`, `scale`

**Fields:**
- `package ij.gui.Plot plot`
- `package int xScrolled`
- `package int yScrolled`
- `package int oldWidth`
- `package int oldHeight`
- `package int rangeArrowIndexWhenPressed`

**Methods:**
- `public PlotCanvas(ij.ImagePlus)`
- `public void setPlot(ij.gui.Plot)`
- `public ij.gui.Plot getPlot()`
- `public boolean isFrozen()`
- `public void zoom(String)`
- `public void zoomIn(int, int)`
- `public void zoomOut(int, int)`
- `package void zoom(int, int, double)`
- `public void unzoom()`
- `public void zoom100Percent()`
- `public void fitToWindow()`
- `package void resizeCanvas(int, int)`
- `public void setMagnification(double)`
- `public void setSourceRect(java.awt.Rectangle)`
- `package void resetMagnification()`
- `protected void setupScroll(int, int)`
- `protected void scroll(int, int)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `package int getRangeArrowIndex(java.awt.event.MouseEvent)`

## `PlotContentsDialog`
- **Declaration**: `public class ij.gui.PlotContentsDialog` implements `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `PlotContentsDialog.java` | Fields: 52 | Methods: 26
- **Key Strings**: `Cant Create Plot`, `No (results) table or no data in`, `Plot of`, `Empty Plot`, `Item:`, `Select Plot:`, `Item to Add:`, `Select Table:`, `No Data For Fitting`, `Fit Data Set:`

**Fields:**
- `public static final int ERROR` = `-1`
- `public static final int STYLE` = `0`
- `public static final int ADD_FROM_PLOT` = `1`
- `public static final int ADD_FROM_TABLE` = `2`
- `public static final int ADD_FROM_ARRAYS` = `3`
- `public static final int ADD_FIT` = `4`
- `private static final String[] HEADINGS`
- `private ij.gui.Plot plot`
- `private int dialogType`
- `private double[] savedLimits`
- `package ij.gui.GenericDialog gd`
- `private int currentObjectIndex`
- `private java.awt.Choice objectChoice`
- `private java.awt.Choice symbolChoice`
- `private java.awt.TextField colorField`
- `private java.awt.TextField color2Field`
- `private java.awt.TextField labelField`
- `private java.awt.TextField widthField`
- `private java.awt.Checkbox visibleCheckbox`
- `private boolean creatingPlot`
- `private java.awt.Choice plotChoice`
- `private ij.gui.Plot[] allPlots`
- `private String[] allPlotNames`
- `private static ij.gui.Plot previousPlot`
- `private static int previousPlotObjectIndex`
- `private int defaultPlotIndex`
- `private int defaultObjectIndex`
- `private int currentPlotNumObjects`
- `private java.awt.Choice tableChoice`
- `package static final int N_COLUMNS` = `4`
- `private int nColumnsToUse`
- `private java.awt.Choice[] columnChoice`
- `private static final String[] COLUMN_NAMES`
- `private static final boolean[] COLUMN_ALLOW_NONE`
- `private ij.measure.ResultsTable[] allTables`
- `private String[] allTableNames`
- `private static String previousTableName`
- `private static int[] previousColumns`
- `private static int defaultTableIndex`
- `private static int[] defaultColumnIndex`
- `private String[] arrayHeadings`
- `private java.util.ArrayList arrayData`
- `private java.awt.Choice fitDataChoice`
- `private java.awt.Choice fitFunctionChoice`
- `private Thread fittingThread`
- `private static String lastFitFunction`
- `private String curveFitterStatusString`
- `private static String previousColor`
- `private static String previousColor2`
- `private static String previousSymbol`
- `private static double previousLineWidth`
- `private static final String[] PLOT_COLORS`

**Methods:**
- `public PlotContentsDialog(ij.gui.Plot, int)`
- `public PlotContentsDialog(String, ij.measure.ResultsTable)`
- `public PlotContentsDialog(String, String[], String[], java.util.ArrayList)`
- `public PlotContentsDialog(ij.gui.Plot, String[], String[], java.util.ArrayList)`
- `public void noErrorBars()`
- `public void showDialog(java.awt.Frame)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `private void setPlotObjectStyle()`
- `private String getStyleString()`
- `private void setDialogStyleFields(int)`
- `private void prepareAddFromPlot()`
- `private void makeSourcePlotObjects()`
- `private void addObjectFromPlot()`
- `private void prepareAddFromTable()`
- `public static boolean tableWindowExists()`
- `private void makeSourceColumns()`
- `private void addObjectFromTable()`
- `private void suggestNewYColumn()`
- `private float[][] getDataArrays()`
- `private void addFitCurve()`
- `private static boolean isValid(ij.measure.ResultsTable)`
- `private void setDefaultColumns(String[])`
- `private static int getIndex(String[], String)`
- `private void suggestColor()`
- `private static int makeBrighter(int)`
- `package static static {}`

## `PlotDialog`
- **Declaration**: `public class ij.gui.PlotDialog` implements `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `PlotDialog.java` | Fields: 33 | Methods: 11 | Inner classes: 1
- **Key Strings**: `Set Axis Limit...`, `...`, `X_From`, `To`, `Fix_X Range While Live`, `Log_X Axis  **`, `Y_From`, `Fix_Y Range While Live`, `Log_Y Axis  **`, `Draw Grid`

**Fields:**
- `public static final int SET_RANGE` = `0`
- `public static final int AXIS_OPTIONS` = `1`
- `public static final int LEGEND` = `2`
- `public static final int HI_RESOLUTION` = `3`
- `public static final int TEMPLATE` = `4`
- `public static final int X_LEFT` = `10`
- `public static final int X_RIGHT` = `11`
- `public static final int Y_BOTTOM` = `12`
- `public static final int Y_TOP` = `13`
- `public static final int X_AXIS` = `14`
- `public static final int Y_AXIS` = `15`
- `private static final String[] HEADINGS`
- `private static final String[] LEGEND_POSITIONS`
- `private static final int[] LEGEND_POSITION_N`
- `private static final String[] TEMPLATE_FLAG_NAMES`
- `private static final int[] TEMPLATE_FLAGS`
- `private ij.gui.Plot plot`
- `private int dialogType`
- `private boolean minMaxSaved`
- `private boolean dialogShowing`
- `private ij.gui.Plot[] templatePlots`
- `private java.awt.Checkbox xLogCheckbox`
- `private java.awt.Checkbox yLogCheckbox`
- `private static int legendPosNumber`
- `private static boolean bottomUp`
- `private static boolean transparentBackground`
- `private static String lastXLabel`
- `private static String lastYLabel`
- `private static float plotFontSize`
- `private static float hiResFactor`
- `private static boolean hiResAntiAliased`
- `private static int templateID`
- `private static int lastTemplateFlags`

**Methods:**
- `public PlotDialog(ij.gui.Plot, int)`
- `public void showDialog(java.awt.Frame)`
- `private boolean setupDialog(ij.gui.GenericDialog)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `private void record()`
- `private void doHighResolutionDialog(java.awt.Frame)`
- `package void enableDisableLogCheckbox(java.awt.Checkbox, double, double)`
- `package boolean getFlag(int, int)`
- `package int setFlag(int, int, boolean)`
- `package java.awt.Checkbox lastCheckboxAdded(ij.gui.GenericDialog)`
- `package static static {}`

### `PlotDialog$1`
- **Declaration**: `class ij.gui.PlotDialog$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `PlotDialog.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic ij.ImagePlus val$hiresImp`
- `package final synthetic ij.gui.PlotDialog this$0`

**Methods:**
- `package PlotDialog$1(ij.gui.PlotDialog, ij.ImagePlus)`
- `public void run()`


## `PlotMaker`
- **Declaration**: `public interface ij.gui.PlotMaker`
- **Meta**: Java classfile v52.0 | Source: `PlotMaker.java` | Fields: 0 | Methods: 2

**Methods:**
- `public abstract ij.gui.Plot getPlot()`
- `public abstract ij.ImagePlus getSourceImage()`

## `PlotObject`
- **Declaration**: `class ij.gui.PlotObject` implements `Cloneable`, `java.io.Serializable`
- **Meta**: Java classfile v52.0 | Source: `Plot.java` | Fields: 39 | Methods: 25
- **Key Strings**: `clone`, `PlotObject type=`, `flags=`, `xV:`, `yV:`, `label=`, `col=`, `fSize=`, `ff=`

**Fields:**
- `package static final long serialVersionUID` = `1`
- `public static final int XY_DATA` = `1`
- `public static final int ARROWS` = `2`
- `public static final int LINE` = `4`
- `public static final int NORMALIZED_LINE` = `8`
- `public static final int DOTTED_LINE` = `16`
- `public static final int LABEL` = `32`
- `public static final int NORMALIZED_LABEL` = `64`
- `public static final int LEGEND` = `128`
- `public static final int AXIS_LABEL` = `256`
- `public static final int FRAME` = `512`
- `public static final int SHAPES` = `1024`
- `package static final int FONT_STYLE_MASK` = `15`
- `public static final int CONSTRUCTOR_DATA` = `4096`
- `public static final int HIDDEN` = `8192`
- `public int type`
- `public int flags`
- `public String options`
- `public float[] xValues`
- `public float[] yValues`
- `public float[] xEValues`
- `public float[] yEValues`
- `public java.util.ArrayList shapeData`
- `public String shapeType`
- `public int shape`
- `public float lineWidth`
- `public java.awt.Color color`
- `public java.awt.Color color2`
- `public double x`
- `public double y`
- `public double xEnd`
- `public double yEnd`
- `public int step`
- `public String label`
- `public int justification`
- `public String macroCode`
- `private transient java.awt.Font font`
- `private String fontFamily`
- `private float fontSize`

**Methods:**
- `package PlotObject(int)`
- `package PlotObject(float[], float[], float[], int, float, java.awt.Color, java.awt.Color, String)`
- `package PlotObject(float[], float[], float[], float[], float, java.awt.Color)`
- `package PlotObject(String, java.util.ArrayList, float, java.awt.Color, java.awt.Color)`
- `package PlotObject(double, double, double, double, float, int, java.awt.Color, int)`
- `package PlotObject(String, double, double, int, java.awt.Font, java.awt.Color, int)`
- `package PlotObject(float, java.awt.Font, java.awt.Color, int)`
- `package PlotObject(float)`
- `package boolean hasFlag(int)`
- `package void setFlag(int)`
- `package void unsetFlag(int)`
- `package boolean hasCurve()`
- `package boolean hasMarker()`
- `package boolean hasFilledMarker()`
- `package int getMarkerSize()`
- `package void setFont(java.awt.Font)`
- `package java.awt.Font getFont()`
- `package float getFontSize()`
- `package float[][] getAllDataValues()`
- `public ij.gui.PlotObject clone()`
- `public ij.gui.PlotObject deepClone()`
- `private java.util.ArrayList cloneArrayList(java.util.ArrayList)`
- `package void updateType()`
- `public String toString()`
- `public bridge synthetic Object clone() throws CloneNotSupportedException`

## `PlotProperties`
- **Declaration**: `class ij.gui.PlotProperties` implements `Cloneable`, `java.io.Serializable`
- **Meta**: Java classfile v52.0 | Source: `Plot.java` | Fields: 11 | Methods: 6

**Fields:**
- `package static final long serialVersionUID` = `1`
- `package ij.gui.PlotObject frame`
- `package ij.gui.PlotObject xLabel`
- `package ij.gui.PlotObject yLabel`
- `package ij.gui.PlotObject legend`
- `package int width`
- `package int height`
- `package int axisFlags`
- `package double[] rangeMinMax`
- `package boolean antialiasedText`
- `package boolean isFrozen`

**Methods:**
- `package PlotProperties()`
- `package ij.gui.PlotObject[] getAllPlotObjects()`
- `package ij.gui.PlotObject getPlotObject(char)`
- `public ij.gui.PlotProperties clone()`
- `public ij.gui.PlotProperties deepClone()`
- `public bridge synthetic Object clone() throws CloneNotSupportedException`

## `PlotVirtualStack`
- **Declaration**: `public class ij.gui.PlotVirtualStack` extends `ij.VirtualStack`
- **Meta**: Java classfile v52.0 | Source: `PlotVirtualStack.java` | Fields: 2 | Methods: 10
- **Key Strings**: `Argument out of range:`

**Fields:**
- `private java.util.Vector plots`
- `private int bitDepth`

**Methods:**
- `public PlotVirtualStack(int, int)`
- `public void addPlot(ij.gui.Plot)`
- `public Object getPixels(int)`
- `public ij.process.ImageProcessor getProcessor(int)`
- `public int getSize()`
- `public int getBitDepth()`
- `public void setBitDepth(int)`
- `public String getSliceLabel(int)`
- `public void setPixels(Object, int)`
- `public void deleteSlice(int)`

## `PlotWindow`
- **Declaration**: `public class ij.gui.PlotWindow` extends `ij.gui.ImageWindow` implements `java.awt.event.ActionListener`, `java.awt.event.ItemListener`, `java.awt.datatransfer.ClipboardOwner`, `ij.ImageListener`, `ij.gui.RoiListener`, `Runnable`
- **Meta**: Java classfile v52.0 | Source: `PlotWindow.java` | Fields: 80 | Methods: 57 | Inner classes: 1
- **Key Strings**: `List`, `Live`, `Monospaced`, `Save Data...`, `Copy 1st Data Set`, `Copy All Data`, `List (Simple Headings)`, `Add from Table...`, `Add from Plot...`, `Add Fit...`

**Fields:**
- `private static final int WIDTH` = `600`
- `private static final int HEIGHT` = `340`
- `private static final int FONT_SIZE` = `14`
- `private static final String PREFS_WIDTH` = `"pp.width"`
- `private static final String PREFS_HEIGHT` = `"pp.height"`
- `private static final String PREFS_FONT_SIZE` = `"pp.fontsize"`
- `public static final int CIRCLE` = `0`
- `public static final int X` = `1`
- `public static final int BOX` = `3`
- `public static final int TRIANGLE` = `4`
- `public static final int CROSS` = `5`
- `public static final int LINE` = `2`
- `public static boolean saveXValues`
- `public static boolean autoClose`
- `public static boolean listValues`
- `public static boolean interpolate`
- `private static int defaultFontSize`
- `public static int plotWidth`
- `public static int plotHeight`
- `public static int fontSize`
- `public static boolean noGridLines`
- `public static boolean noTicks`
- `private static final String OPTIONS` = `"pp.options"`
- `private static final int SAVE_X_VALUES` = `1`
- `private static final int AUTO_CLOSE` = `2`
- `private static final int LIST_VALUES` = `4`
- `private static final int INTERPOLATE` = `8`
- `private static final int NO_GRID_LINES` = `16`
- `private static final int NO_TICKS` = `32`
- `private static String moreButtonLabel`
- `private static String dataButtonLabel`
- `package boolean wasActivated`
- `private java.awt.Button list`
- `private java.awt.Button data`
- `private java.awt.Button more`
- `private java.awt.Button live`
- `private java.awt.PopupMenu dataPopupMenu`
- `private java.awt.PopupMenu morePopupMenu`
- `private static final int NUM_MENU_ITEMS` = `20`
- `private java.awt.MenuItem[] menuItems`
- `private java.awt.Label statusLabel`
- `private String userStatusText`
- `private static String defaultDirectory`
- `private static int options`
- `private int defaultDigits`
- `private int markSize`
- `private static ij.gui.Plot staticPlot`
- `private ij.gui.Plot plot`
- `private ij.gui.PlotMaker plotMaker`
- `private ij.ImagePlus srcImp`
- `private Thread bgThread`
- `private boolean doUpdate`
- `private ij.gui.Roi[] rangeArrowRois`
- `private boolean rangeArrowsVisible`
- `private int activeRangeArrow`
- `private static java.awt.Color inactiveRangeArrowColor`
- `private static java.awt.Color inactiveRangeRectColor`
- `private static java.awt.Color activeRangeArrowColor`
- `private static java.awt.Color activeRangeRectColor`
- `private static int SAVE`
- `private static int COPY`
- `private static int COPY_ALL`
- `private static int LIST_SIMPLE`
- `private static int ADD_FROM_TABLE`
- `private static int ADD_FROM_PLOT`
- `private static int ADD_FIT`
- `private static int SET_RANGE`
- `private static int PREV_RANGE`
- `private static int RESET_RANGE`
- `private static int FIT_RANGE`
- `private static int ZOOM_SELECTION`
- `private static int AXIS_OPTIONS`
- `private static int LEGEND`
- `private static int STYLE`
- `private static int TEMPLATE`
- `private static int RESET_PLOT`
- `private static int FREEZE`
- `private static int HI_RESOLUTION`
- `private static int PROFILE_PLOT_OPTIONS`
- `private static int[] DISABLED_WHEN_FROZEN`

**Methods:**
- `public PlotWindow(String, String, String, float[], float[])`
- `public PlotWindow(String, String, String, double[], double[])`
- `public PlotWindow(ij.ImagePlus, ij.gui.Plot)`
- `package PlotWindow(ij.gui.Plot)`
- `package static ij.ImagePlus createImage(String, String, String, float[], float[])`
- `public void setLimits(double, double, double, double)`
- `public void addPoints(float[], float[], int)`
- `public void addPoints(double[], double[], int)`
- `public void addErrorBars(float[])`
- `public void addLabel(double, double, String)`
- `public void setColor(java.awt.Color)`
- `public void setLineWidth(int)`
- `public void changeFont(java.awt.Font)`
- `public void draw()`
- `public void setPlot(ij.gui.Plot)`
- `public void dispose()`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `package void canvasResized()`
- `package void maximizeCoordinatesLabelWidth()`
- `public void showStatus(String)`
- `package java.awt.PopupMenu getDataPopupMenu()`
- `package java.awt.PopupMenu getMorePopupMenu()`
- `package java.awt.MenuItem addPopupItem(java.awt.PopupMenu, String)`
- `package java.awt.MenuItem addPopupItem(java.awt.PopupMenu, String, boolean)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `private void enableDisableMenuItems()`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void mouseMoved(int, int)`
- `package void mouseExited(java.awt.event.MouseEvent)`
- `public synchronized void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `package void showRangeArrows()`
- `public void hideRangeArrows()`
- `package int getRangeArrowIndex(int, int)`
- `package void showList(boolean)`
- `public ij.measure.ResultsTable getResultsTable()`
- `private String getValuesAsString()`
- `package void saveAsText()`
- `package void copyToClipboard(boolean)`
- `public void lostOwnership(java.awt.datatransfer.Clipboard, java.awt.datatransfer.Transferable)`
- `public float[] getXValues()`
- `public float[] getYValues()`
- `public void drawPlot(ij.gui.Plot)`
- `public static void savePreferences(java.util.Properties)`
- `public void enableLivePlot(boolean)`
- `private void toggleLivePlot()`
- `private void enableLivePlot()`
- `private void disableLivePlot()`
- `public synchronized void roiModified(ij.ImagePlus, int)`
- `public void imageOpened(ij.ImagePlus)`
- `public synchronized void imageUpdated(ij.ImagePlus)`
- `public void imageClosed(ij.ImagePlus)`
- `public void run()`
- `public ij.gui.Plot getPlot()`
- `public static void freeze()`
- `public static void setDefaultFontSize(int)`
- `public static int getDefaultFontSize()`
- `package static static {}`

### `PlotWindow$1`
- **Declaration**: `class ij.gui.PlotWindow$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `PlotWindow.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.PlotWindow this$0`

**Methods:**
- `package PlotWindow$1(ij.gui.PlotWindow)`
- `public void run()`


## `PointRoi`
- **Declaration**: `public class ij.gui.PointRoi` extends `ij.gui.PolygonRoi`
- **Meta**: Java classfile v52.0 | Source: `PointRoi.java` | Fields: 45 | Methods: 82 | Inner classes: 1
- **Key Strings**: `add`, `imp.setRoi(new PointRoi(`, `,"`, `"));`, `makePoint`, `tiny`, `medium`, `extra`, `large`, `xxxl`

**Fields:**
- `public static final String[] sizes`
- `public static final String[] types`
- `public static final int HYBRID` = `0`
- `public static final int CROSS` = `1`
- `public static final int CROSSHAIR` = `1`
- `public static final int DOT` = `2`
- `public static final int CIRCLE` = `3`
- `private static final String TYPE_KEY` = `"point.type"`
- `private static final String SIZE_KEY` = `"point.size"`
- `private static final String CROSS_COLOR_KEY` = `"point.cross.color"`
- `private static final int TINY` = `1`
- `private static final int SMALL` = `3`
- `private static final int MEDIUM` = `5`
- `private static final int LARGE` = `7`
- `private static final int EXTRA_LARGE` = `11`
- `private static final int XXL` = `17`
- `private static final int XXXL` = `25`
- `private static final java.awt.BasicStroke twoPixelsWide`
- `private static final java.awt.BasicStroke threePixelsWide`
- `private static final java.awt.BasicStroke fivePixelsWide`
- `private static int defaultType`
- `private static int defaultSize`
- `private static java.awt.Font font`
- `private static java.awt.Color defaultCrossColor`
- `private static int fontSize`
- `public static final int MAX_COUNTERS` = `100`
- `private static String[] counterChoices`
- `private static java.awt.Color[] colors`
- `private boolean showLabels`
- `private int type`
- `private int size`
- `private static int defaultCounter`
- `private int counter`
- `private int nCounters`
- `private short[] counters`
- `private int[] positions`
- `private int[] counts`
- `private ij.measure.ResultsTable rt`
- `private long lastPointTime`
- `private int[] counterInfo`
- `private boolean promptBeforeDeleting`
- `private boolean promptBeforeDeletingCalled`
- `private int nMarkers`
- `private boolean addToOverlay`
- `public static ij.gui.PointRoi savedPoints`

**Methods:**
- `public PointRoi()`
- `public PointRoi(int[], int[], int)`
- `public PointRoi(float[], float[], int)`
- `public PointRoi(float[], float[])`
- `public PointRoi(float[], float[], String)`
- `public PointRoi(ij.process.FloatPolygon)`
- `public PointRoi(java.awt.Polygon)`
- `public PointRoi(double, double, String)`
- `public PointRoi(int, int)`
- `public PointRoi(double, double)`
- `public PointRoi(int, int, ij.ImagePlus)`
- `public void setOptions(String)`
- `package static float[] itof(int[])`
- `package static float[] makeXorYArray(double, ij.ImagePlus, boolean)`
- `package void handleMouseMove(int, int)`
- `protected void handleMouseUp(int, int)`
- `public void draw(java.awt.Graphics)`
- `package void drawPoint(java.awt.Graphics, int, int, int)`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public void addPoint(ij.ImagePlus, double, double)`
- `public void addUserPoint(ij.ImagePlus, double, double)`
- `private void addPoint2(ij.ImagePlus, double, double)`
- `public ij.gui.PointRoi addPoint(double, double)`
- `public void addPoint(double, double, int)`
- `protected void deletePoint(int)`
- `private synchronized void incrementCounter(ij.ImagePlus)`
- `public int getCounter()`
- `public int getCount(int)`
- `public int getLastCounter()`
- `public int getNCounters()`
- `public int getCounter(int)`
- `public void resetCounters()`
- `public ij.gui.PointRoi subtractPoints(ij.gui.Roi)`
- `public ij.gui.PointRoi containedPoints(ij.gui.Roi)`
- `package ij.gui.PointRoi checkContained(ij.gui.Roi, boolean)`
- `public ij.process.ImageProcessor getMask()`
- `public boolean contains(int, int)`
- `public void setShowLabels(boolean)`
- `public boolean getShowLabels()`
- `public static void setDefaultType(int)`
- `public static int getDefaultType()`
- `public void setPointType(int)`
- `public int getPointType()`
- `public static void setDefaultSize(int)`
- `public static int getDefaultSize()`
- `public void setSize(int)`
- `public int getSize()`
- `private static int convertSizeToIndex(int)`
- `private static int convertIndexToSize(int)`
- `public boolean subPixelResolution()`
- `private static ij.gui.PointRoi getPointRoiInstance()`
- `public void setCounter(int)`
- `public boolean promptBeforeDeleting()`
- `public void promptBeforeDeleting(Boolean)`
- `public static void setDefaultCounter(int)`
- `public int[] getCounters()`
- `public void setCounters(int[])`
- `public void updateCounts()`
- `public int getPointPosition(int)`
- `public void displayCounts()`
- `private void debug()`
- `private String getCountsTitle()`
- `public static synchronized String[] getCounterChoices()`
- `private static java.awt.Color getColor(int)`
- `public int isHandle(int, int)`
- `public java.awt.Point[] getContainedPoints()`
- `public ij.process.FloatPolygon getContainedFloatPoints()`
- `public java.util.Iterator iterator()`
- `protected int getClosestPoint(double, double, ij.process.FloatPolygon)`
- `public synchronized Object clone()`
- `public ij.gui.PointRoi crop(ij.gui.Roi)`
- `public void copyAttributes(ij.gui.Roi)`
- `public void setCounterInfo(int[])`
- `public int[] getCounterInfo()`
- `public boolean addToOverlay()`
- `public String toString()`
- `public void setHideLabels(boolean)`
- `public static void setDefaultMarkerSize(String)`
- `public static String getDefaultMarkerSize()`
- `public static void setDefaultCrossColor(java.awt.Color)`
- `public static java.awt.Color getDefaultCrossColor()`
- `package static static {}`

### `PointRoi$1`
- **Declaration**: `class ij.gui.PointRoi$1` implements `java.util.Iterator`
- **Meta**: Java classfile v52.0 | Source: `PointRoi.java` | Fields: 4 | Methods: 5

**Fields:**
- `package final java.awt.Point[] pnts`
- `package final int n`
- `package int next`
- `package final synthetic ij.gui.PointRoi this$0`

**Methods:**
- `package PointRoi$1(ij.gui.PointRoi)`
- `public boolean hasNext()`
- `public java.awt.Point next()`
- `public void remove()`
- `public bridge synthetic Object next()`


## `PolygonRoi`
- **Declaration**: `public class ij.gui.PolygonRoi` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `PolygonRoi.java` | Fields: 21 | Methods: 74
- **Key Strings**: `PolygonRoi: Invalid type`, `, length=`, `, angle=`, `Polygon Tool`, `Complete the selection?`, `PolygonRoi:`, `points ->`, `ROI Debug Properties`, `bounds:`, `x,y,w,h:`

**Fields:**
- `protected int maxPoints`
- `protected int[] xp`
- `protected int[] yp`
- `protected float[] xpf`
- `protected float[] ypf`
- `protected int[] xp2`
- `protected int[] yp2`
- `protected int nPoints`
- `protected float[] xSpline`
- `protected float[] ySpline`
- `protected int splinePoints`
- `package java.awt.Rectangle clip`
- `private double angle1`
- `private double degrees`
- `private int xClipMin`
- `private int yClipMin`
- `private int xClipMax`
- `private int yClipMax`
- `private boolean userCreated`
- `private int boxSize`
- `package long mouseUpTime`

**Methods:**
- `public PolygonRoi(int[], int[], int, int)`
- `public PolygonRoi(float[], float[], int, int)`
- `public PolygonRoi(float[], float[], int)`
- `private void init1(int, int) throws IllegalArgumentException`
- `private void init2(int)`
- `public PolygonRoi(java.awt.Polygon, int)`
- `public PolygonRoi(ij.process.FloatPolygon, int)`
- `public PolygonRoi(int[], int[], int, ij.ImagePlus, int)`
- `public PolygonRoi(int, int, ij.ImagePlus)`
- `private void drawStartBox(java.awt.Graphics)`
- `public void draw(java.awt.Graphics)`
- `private void drawSpline(java.awt.Graphics, float[], float[], int, boolean, boolean, boolean)`
- `public void drawPixels(ij.process.ImageProcessor)`
- `protected void grow(int, int)`
- `protected void updatePolygon()`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `protected void wipeBack()`
- `package void drawRubberBand(int, int)`
- `package void finishPolygon()`
- `public void exitConstructingMode()`
- `protected void moveHandle(int, int)`
- `package void updateClipRectAndDraw()`
- `protected void resetBoundingRect()`
- `private void resetSubPixelBoundingRect()`
- `private void resetSplineFitBoundingRect()`
- `package String getAngleAsString()`
- `protected void mouseDownInHandle(int, int, int)`
- `public void deleteHandle(double, double)`
- `protected void deletePoint(int)`
- `package void addHandle(double, double)`
- `private void setPolygon(ij.process.FloatPolygon)`
- `protected int getClosestPoint(double, double, ij.process.FloatPolygon)`
- `public void fitSpline(int)`
- `package void setSpline(float[], float[])`
- `package float[][] getSpline(int, float[], float[])`
- `public void fitSpline()`
- `public void removeSplineFit()`
- `public boolean isSplineFit()`
- `public void fitSplineForStraightening()`
- `package static float[][] getEquidistantPoints(float[], float[], int, double, ij.ImagePlus)`
- `protected void handleMouseUp(int, int)`
- `protected void addOffset()`
- `public boolean contains(int, int)`
- `public boolean containsPoint(double, double)`
- `public int isHandle(int, int)`
- `public ij.process.ImageProcessor getMask()`
- `package double getSmoothedLineLength(ij.ImagePlus)`
- `package double getFloatSmoothedLineLength(ij.ImagePlus)`
- `package double getSmoothedPerimeter(ij.ImagePlus)`
- `package double getFloatSmoothedPerimeter(ij.ImagePlus)`
- `package double getTracedPerimeter(ij.ImagePlus)`
- `public double getLength()`
- `public double getUncalibratedLength()`
- `package double getLength(ij.ImagePlus)`
- `private boolean isTraced()`
- `package static double getLength(int[], int[], int, boolean, ij.ImagePlus)`
- `package static double getLength(float[], float[], int, boolean, ij.ImagePlus)`
- `public double getAngle()`
- `public int getNCoordinates()`
- `public int[] getXCoordinates()`
- `public int[] getYCoordinates()`
- `public java.awt.Polygon getNonSplineCoordinates()`
- `public ij.process.FloatPolygon getNonSplineFloatPolygon()`
- `public java.awt.Polygon getPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon()`
- `public int size()`
- `public ij.process.FloatPolygon getInterpolatedPolygon(double, boolean)`
- `protected int clipRectMargin()`
- `public synchronized Object clone()`
- `package void enlargeArrays()`
- `package void enlargeArrays(int)`
- `public void setLocation(double, double)`
- `public void enableSubPixelResolution()`
- `public String getDebugInfo()`

## `ProfilePlot`
- **Declaration**: `public class ij.gui.ProfilePlot`
- **Meta**: Java classfile v52.0 | Source: `ProfilePlot.java` | Fields: 14 | Methods: 19
- **Key Strings**: `Profile Plot`, `Selection required.`, `Line or rectangular selection required.`, `Distance (`, `Plot of`

**Fields:**
- `package static final int MIN_WIDTH` = `350`
- `package static final double ASPECT_RATIO` = `0.5`
- `private double min`
- `private double max`
- `private boolean minAndMaxCalculated`
- `private static double fixedMin`
- `private static double fixedMax`
- `protected ij.ImagePlus imp`
- `protected double[] profile`
- `protected double magnification`
- `protected double xInc`
- `protected String units`
- `protected String yLabel`
- `protected float[] xValues`

**Methods:**
- `public ProfilePlot()`
- `public ProfilePlot(ij.ImagePlus)`
- `public ProfilePlot(ij.ImagePlus, boolean)`
- `public java.awt.Dimension getPlotSize()`
- `public void createWindow()`
- `public ij.gui.Plot getPlot()`
- `package String getShortTitle(ij.ImagePlus)`
- `public double[] getProfile()`
- `public double getMin()`
- `public double getMax()`
- `public static void setMinAndMax(double, double)`
- `public static double getFixedMin()`
- `public static double getFixedMax()`
- `package double[] getStraightLineProfile(ij.gui.Roi, ij.measure.Calibration, ij.process.ImageProcessor)`
- `package double[] getRowAverageProfile(java.awt.Rectangle, ij.measure.Calibration, ij.process.ImageProcessor)`
- `public static double[] getColumnAverageProfile(java.awt.Rectangle, ij.process.ImageProcessor)`
- `package double[] getIrregularProfile(ij.gui.Roi, ij.process.ImageProcessor, ij.measure.Calibration)`
- `package double[] getWideLineProfile(ij.ImagePlus, int)`
- `package void findMinAndMax()`

## `ProgressBar`
- **Declaration**: `public class ij.gui.ProgressBar` extends `java.awt.Canvas`
- **Meta**: Java classfile v52.0 | Source: `ProgressBar.java` | Fields: 19 | Methods: 11

**Fields:**
- `public static final int WIDTH` = `120`
- `public static final int HEIGHT` = `20`
- `private int canvasWidth`
- `private int canvasHeight`
- `private int x`
- `private int y`
- `private int width`
- `private int height`
- `private long lastTime`
- `private boolean showBar`
- `private boolean batchMode`
- `private java.awt.Color barColor`
- `private java.awt.Color fillColor`
- `private java.awt.Color backgroundColor`
- `private java.awt.Color frameBrighter`
- `private java.awt.Color frameDarker`
- `private boolean dualDisplay`
- `private double slowX`
- `private double fastX`

**Methods:**
- `public ProgressBar(int, int)`
- `public void init(int, int)`
- `package void fill3DRect(java.awt.Graphics, int, int, int, int)`
- `public void show(double)`
- `public void show(double, boolean)`
- `public void show(int, int)`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `package void drawBar(java.awt.Graphics)`
- `public java.awt.Dimension getPreferredSize()`
- `public void setBatchMode(boolean)`

## `Roi`
- **Declaration**: `public class ij.gui.Roi` implements `Cloneable`, `java.io.Serializable`, `Iterable`
- **Meta**: Java classfile v52.0 | Source: `Roi.java` | Fields: 105 | Methods: 205 | Inner classes: 1
- **Key Strings**: `close`, `Interval must be >= 0.01`, `makeOval`, `makeRectangle`, `imp.setRoi(new Roi(`, `));`, `update`, `, value=`, `, w=`, `), h=`

**Fields:**
- `public static final int CONSTRUCTING` = `0`
- `public static final int MOVING` = `1`
- `public static final int RESIZING` = `2`
- `public static final int NORMAL` = `3`
- `public static final int MOVING_HANDLE` = `4`
- `public static final int RECTANGLE` = `0`
- `public static final int OVAL` = `1`
- `public static final int POLYGON` = `2`
- `public static final int FREEROI` = `3`
- `public static final int TRACED_ROI` = `4`
- `public static final int LINE` = `5`
- `public static final int POLYLINE` = `6`
- `public static final int FREELINE` = `7`
- `public static final int ANGLE` = `8`
- `public static final int COMPOSITE` = `9`
- `public static final int POINT` = `10`
- `public static final int HANDLE_SIZE` = `5`
- `public static final int NOT_PASTING` = `-1`
- `public static final int FERET_ARRAYSIZE` = `16`
- `public static final int FERET_ARRAY_POINTOFFSET` = `8`
- `private static final String NAMES_KEY` = `"group.names"`
- `package static final int NO_MODS` = `0`
- `package static final int ADD_TO_ROI` = `1`
- `package static final int SUBTRACT_FROM_ROI` = `2`
- `package int startX`
- `package int startY`
- `package int x`
- `package int y`
- `package int width`
- `package int height`
- `package double startXD`
- `package double startYD`
- `package java.awt.geom.Rectangle2D$Double bounds`
- `package int activeHandle`
- `package int state`
- `package int modState`
- `package int cornerDiameter`
- `package int previousSX`
- `package int previousSY`
- `public static final java.awt.BasicStroke onePixelWide`
- `protected static java.awt.Color ROIColor`
- `protected static int pasteMode`
- `protected static int lineWidth`
- `protected static java.awt.Color defaultFillColor`
- `private static java.util.Vector listeners`
- `private static ij.process.LUT glasbeyLut`
- `private static int defaultGroup`
- `private static java.awt.Color groupColor`
- `private static double defaultStrokeWidth`
- `private static String groupNamesString`
- `private static String[] groupNames`
- `private static boolean groupNamesChanged`
- `public static ij.gui.Roi previousRoi`
- `protected int type`
- `protected int xMax`
- `protected int yMax`
- `protected ij.ImagePlus imp`
- `private int imageID`
- `protected ij.gui.ImageCanvas ic`
- `protected int oldX`
- `protected int oldY`
- `protected int oldWidth`
- `protected int oldHeight`
- `protected int clipX`
- `protected int clipY`
- `protected int clipWidth`
- `protected int clipHeight`
- `protected ij.ImagePlus clipboard`
- `protected boolean constrain`
- `protected boolean center`
- `protected boolean aspect`
- `protected boolean updateFullWindow`
- `protected double mag`
- `protected double asp_bk`
- `protected ij.process.ImageProcessor cachedMask`
- `protected java.awt.Color handleColor`
- `protected java.awt.Color strokeColor`
- `protected java.awt.Color instanceColor`
- `protected java.awt.Color fillColor`
- `protected java.awt.BasicStroke stroke`
- `protected boolean nonScalable`
- `protected boolean overlay`
- `protected boolean wideLine`
- `protected boolean ignoreClipRect`
- `protected double flattenScale`
- `protected static java.awt.Color defaultColor`
- `private String name`
- `private int position`
- `private int channel`
- `private int slice`
- `private int frame`
- `private boolean hyperstackPosition`
- `private ij.gui.Overlay prototypeOverlay`
- `private boolean subPixel`
- `private boolean activeOverlayRoi`
- `private java.util.Properties props`
- `private boolean isCursor`
- `private double xcenter`
- `private double ycenter`
- `private boolean listenersNotified`
- `private boolean antiAlias`
- `private int group`
- `private static int defaultHandleSize`
- `private int handleSize`
- `private boolean scaleStrokeWidth`

**Methods:**
- `public Roi(int, int, int, int)`
- `public Roi(double, double, double, double)`
- `public Roi(int, int, int, int, int)`
- `public Roi(double, double, double, double, int)`
- `public Roi(java.awt.Rectangle)`
- `public Roi(int, int, ij.ImagePlus)`
- `public Roi(int, int, ij.ImagePlus, int)`
- `public static ij.gui.Roi create(double, double, double, double)`
- `public static ij.gui.Roi create(double, double, double, double, int)`
- `public Roi(int, int, int, int, ij.ImagePlus)`
- `public void setLocation(int, int)`
- `public void setLocation(double, double)`
- `public void translate(double, double)`
- `public void setImage(ij.ImagePlus)`
- `public ij.ImagePlus getImage()`
- `public int getImageID()`
- `public int getType()`
- `public int getState()`
- `public double getLength()`
- `public double getFeretsDiameter()`
- `public double[] getFeretValues()`
- `public java.awt.Polygon getConvexHull()`
- `public ij.process.FloatPolygon getFloatConvexHull()`
- `package double getFeretBreadth(java.awt.Shape, double, double, double, double, double)`
- `public java.awt.Rectangle getBounds()`
- `public java.awt.geom.Rectangle2D$Double getFloatBounds()`
- `public void setBounds(java.awt.geom.Rectangle2D$Double)`
- `package void setIntBounds(java.awt.geom.Rectangle2D$Double)`
- `public java.awt.Rectangle getBoundingRect()`
- `public java.awt.Polygon getPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon(String)`
- `public ij.process.FloatPolygon getInterpolatedPolygon()`
- `public ij.process.FloatPolygon getInterpolatedPolygon(double, boolean)`
- `protected ij.process.FloatPolygon getInterpolatedPolygon(ij.process.FloatPolygon, double, boolean)`
- `public java.awt.Point[] getContainedPoints()`
- `public ij.process.FloatPolygon getContainedFloatPoints()`
- `public static double[] lineCircleIntersection(double, double, double, double, double, double, double, boolean)`
- `public synchronized Object clone()`
- `public void abortModification(ij.ImagePlus)`
- `protected void grow(int, int)`
- `private void growConstrained(int, int)`
- `protected void moveHandle(int, int)`
- `package void move(int, int)`
- `public void nudge(int)`
- `public void nudgeCorner(int)`
- `protected void updateClipRect()`
- `protected int clipRectMargin()`
- `protected void handleMouseDrag(int, int, int)`
- `public void draw(java.awt.Graphics)`
- `public void drawOverlay(java.awt.Graphics)`
- `package void drawPreviousRoi(java.awt.Graphics)`
- `private static double defaultStrokeWidth()`
- `public int getHandleSize()`
- `public void setHandleSize(int)`
- `public static int getDefaultHandleSize()`
- `public static void resetDefaultHandleSize()`
- `package void drawHandle(java.awt.Graphics, int, int)`
- `public void drawPixels()`
- `public void drawPixels(ij.process.ImageProcessor)`
- `private void drawRoundedRect(ij.process.ImageProcessor)`
- `public boolean contains(int, int)`
- `public boolean containsPoint(double, double)`
- `public ij.gui.Roi getInverse(ij.ImagePlus)`
- `public int isHandle(int, int)`
- `protected void mouseDownInHandle(int, int, int)`
- `protected void handleMouseDown(int, int)`
- `protected void handleMouseUp(int, int)`
- `package void modifyRoi()`
- `package void addPoint()`
- `package void subtractPoints()`
- `public void update(boolean, boolean)`
- `public void showStatus()`
- `public ij.process.ImageProcessor getMask()`
- `public void startPaste(ij.ImagePlus)`
- `package void updatePaste()`
- `public void endPaste()`
- `public void abortPaste()`
- `public static double getDefaultStrokeWidth()`
- `public static void setDefaultStrokeWidth(double)`
- `public static int getDefaultGroup()`
- `public static void setDefaultGroup(int)`
- `public int getGroup()`
- `public static String getGroupName(int)`
- `public static synchronized void setGroupName(int, String)`
- `public static synchronized void saveGroupNames()`
- `public static String getGroupNames()`
- `public static void setGroupNames(String)`
- `public void setGroup(int)`
- `private static java.awt.Color getGroupColor(int)`
- `public double getAngle(int, int, int, int)`
- `public double getFloatAngle(double, double, double, double)`
- `public static void setColor(java.awt.Color)`
- `public static java.awt.Color getColor()`
- `public void setStrokeColor(java.awt.Color)`
- `public java.awt.Color getStrokeColor()`
- `public static void setDefaultColor(java.awt.Color)`
- `public void setFillColor(java.awt.Color)`
- `public java.awt.Color getFillColor()`
- `public static void setDefaultFillColor(java.awt.Color)`
- `public static java.awt.Color getDefaultFillColor()`
- `public void setAntiAlias(boolean)`
- `public boolean getAntiAlias()`
- `protected void setRenderingHint(java.awt.Graphics2D)`
- `public void copyAttributes(ij.gui.Roi)`
- `public void setInstanceColor(java.awt.Color)`
- `public void setLineWidth(int)`
- `public void updateWideLine(float)`
- `public void setNonScalable(boolean)`
- `public void setStrokeWidth(float)`
- `public void setStrokeWidth(double)`
- `public void setUnscalableStrokeWidth(double)`
- `public float getStrokeWidth()`
- `public void setStroke(java.awt.BasicStroke)`
- `public java.awt.BasicStroke getStroke()`
- `public boolean getScaleStrokeWidth()`
- `protected java.awt.BasicStroke getScaledStroke()`
- `public String getName()`
- `public void setName(String)`
- `public static void setPasteMode(int)`
- `public void setCornerDiameter(int)`
- `public int getCornerDiameter()`
- `public void setRoundRectArcSize(int)`
- `public int getRoundRectArcSize()`
- `public void setPosition(int)`
- `public int getPosition()`
- `public void setPosition(int, int, int)`
- `public boolean hasHyperStackPosition()`
- `public void setPosition(ij.ImagePlus)`
- `public final int getCPosition()`
- `public final int getZPosition()`
- `public final int getTPosition()`
- `public void setPrototypeOverlay(ij.gui.Overlay)`
- `public ij.gui.Overlay getPrototypeOverlay()`
- `public int getPasteMode()`
- `public static int getCurrentPasteMode()`
- `public boolean isArea()`
- `public boolean isLine()`
- `public boolean isLineOrPoint()`
- `public boolean isDrawingTool()`
- `protected double getMagnification()`
- `public String getTypeAsString()`
- `public boolean isVisible()`
- `public boolean subPixelResolution()`
- `public boolean getDrawOffset()`
- `public void setDrawOffset(boolean)`
- `public void setIgnoreClipRect(boolean)`
- `public final boolean isActiveOverlayRoi()`
- `public boolean equals(Object)`
- `protected int offScreenX(int)`
- `protected int offScreenY(int)`
- `protected double offScreenXD(int)`
- `protected double offScreenYD(int)`
- `protected boolean useLineSubpixelConvention()`
- `protected boolean magnificationForSubPixel()`
- `protected static boolean magnificationForSubPixel(double)`
- `protected int screenXD(double)`
- `protected int screenYD(double)`
- `protected int screenX(int)`
- `protected int screenY(int)`
- `public static int[] toInt(float[])`
- `public static int[] toInt(float[], int[], int)`
- `public static int[] toIntR(float[])`
- `public static float[] toFloat(int[])`
- `public static boolean isInteger(double)`
- `public void setProperty(String, String)`
- `public String getProperty(String)`
- `public void setProperties(String)`
- `public String getProperties()`
- `public int getPropertyCount()`
- `public String toString()`
- `public void temporarilyHide()`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public double getXBase()`
- `public double getYBase()`
- `public double getFloatWidth()`
- `public double getFloatHeight()`
- `public double getAngle()`
- `public void enableSubPixelResolution()`
- `public void setIsCursor(boolean)`
- `public boolean isCursor()`
- `public String getDebugInfo()`
- `public ij.process.ImageStatistics getStatistics()`
- `public ij.process.FloatPolygon getRotationCenter()`
- `public void setRotationCenter(double, double)`
- `public int size()`
- `public static void setPreviousRoi(ij.gui.Roi)`
- `public static ij.gui.Roi getPreviousRoi()`
- `public double[] getContourCentroid()`
- `public ij.gui.Roi convertToPolygon()`
- `public static ij.gui.Roi convertLineToArea(ij.gui.Roi)`
- `package static double length(double, double)`
- `package static double sqr(double)`
- `private static void transferProperties(ij.gui.Roi, ij.gui.Roi)`
- `public int getHashCode()`
- `public void setFlattenScale(double)`
- `public void notifyListeners(int)`
- `public static ij.gui.Roi xor(ij.gui.Roi[])`
- `public static void addRoiListener(ij.gui.RoiListener)`
- `public static void removeRoiListener(ij.gui.RoiListener)`
- `public static java.util.Vector getListeners()`
- `public java.util.Iterator iterator()`
- `package static static {}`

### `Roi$RoiPointsIteratorMask`
- **Declaration**: `class ij.gui.Roi$RoiPointsIteratorMask` implements `java.util.Iterator`
- **Meta**: Java classfile v52.0 | Source: `Roi.java` | Fields: 7 | Methods: 6

**Fields:**
- `private ij.process.ImageProcessor mask`
- `private final java.awt.Rectangle bounds`
- `private final int xbase`
- `private final int ybase`
- `private final int n`
- `private int next`
- `package final synthetic ij.gui.Roi this$0`

**Methods:**
- `package Roi$RoiPointsIteratorMask(ij.gui.Roi)`
- `public boolean hasNext()`
- `public java.awt.Point next()`
- `public void remove()`
- `private void findNext(int)`
- `public bridge synthetic Object next()`


## `RoiBrush`
- **Declaration**: `class ij.gui.RoiBrush` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `RoiBrush.java` | Fields: 8 | Methods: 6
- **Key Strings**: `RoiBrush`

**Fields:**
- `package static int ADD`
- `package static int SUBTRACT`
- `package static int leftClick`
- `package static int alt`
- `package static int shift`
- `private java.awt.Polygon poly`
- `private java.awt.Point previousP`
- `private int mode`

**Methods:**
- `package RoiBrush()`
- `public void run()`
- `package void addCircle(ij.ImagePlus, int, int, int)`
- `package void subtractCircle(ij.ImagePlus, int, int, int)`
- `package ij.gui.ShapeRoi getCircularRoi(int, int, int)`
- `package static static {}`

## `RoiDefaultsDialog`
- **Declaration**: `public class ij.gui.RoiDefaultsDialog` implements `ij.plugin.PlugIn`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `RoiDefaultsDialog.java` | Fields: 1 | Methods: 5
- **Key Strings**: `yellow`, `ROI Defaults`, `Color:`, `Stroke width:`, `Group:`, `Name:`, `Color predefined if group>0`, `0 = no group`, `unnamed`

**Fields:**
- `private boolean nameChanges`

**Methods:**
- `public RoiDefaultsDialog()`
- `public void run(String)`
- `private void showDialog()`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `private String getGroupName(int)`

## `RoiListener`
- **Declaration**: `public interface ij.gui.RoiListener`
- **Meta**: Java classfile v52.0 | Source: `RoiListener.java` | Fields: 6 | Methods: 1

**Fields:**
- `public static final int CREATED` = `1`
- `public static final int MOVED` = `2`
- `public static final int MODIFIED` = `3`
- `public static final int EXTENDED` = `4`
- `public static final int COMPLETED` = `5`
- `public static final int DELETED` = `6`

**Methods:**
- `public abstract void roiModified(ij.ImagePlus, int)`

## `RoiProperties`
- **Declaration**: `public class ij.gui.RoiProperties` implements `java.awt.event.TextListener`, `java.awt.event.WindowListener`
- **Meta**: Java classfile v52.0 | Source: `RoiProperties.java` | Fields: 17 | Methods: 16
- **Key Strings**: `ROI is null`, `Prop`, `Add to Overlay`, `Overlay Options`, `range:`, `Range:`, `Name:`, `none`, `Position:`, `Position (c,s,f):`

**Fields:**
- `private ij.ImagePlus imp`
- `private ij.gui.Roi roi`
- `private ij.gui.Overlay overlay`
- `private String title`
- `private boolean showName`
- `private boolean showListCoordinates`
- `private boolean addToOverlay`
- `private boolean overlayOptions`
- `private boolean setPositions`
- `private boolean listCoordinates`
- `private boolean listProperties`
- `private boolean showPointCounts`
- `private static final String[] justNames`
- `private int nProperties`
- `private java.awt.TextField groupField`
- `private java.awt.TextField colorField`
- `private java.awt.Label groupName`

**Methods:**
- `public RoiProperties(String, ij.gui.Roi)`
- `public boolean showDialog()`
- `private void setPosition(ij.gui.Roi, String, String)`
- `private void setGroup(ij.gui.Roi, String, String)`
- `public boolean showImageDialog(String)`
- `package void listCoordinates(ij.gui.Roi)`
- `package void listProperties(ij.gui.Roi)`
- `public void textValueChanged(java.awt.event.TextEvent)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
- `package static static {}`

## `RotatedRectRoi`
- **Declaration**: `public class ij.gui.RotatedRectRoi` extends `ij.gui.PolygonRoi`
- **Meta**: Java classfile v52.0 | Source: `RotatedRectRoi.java` | Fields: 4 | Methods: 18
- **Key Strings**: `RotatedRectRoi:`, `length=`, `, width=`, `, angle=`, `imp.setRoi(new RotatedRectRoi(`, `));`, `makeRotatedRectangle`

**Fields:**
- `private double xstart`
- `private double ystart`
- `private static double DefaultRectWidth`
- `private double rectWidth`

**Methods:**
- `public RotatedRectRoi(double, double, double, double, double)`
- `public RotatedRectRoi(int, int, ij.ImagePlus)`
- `public void draw(java.awt.Graphics)`
- `private int hxs(int)`
- `private int hys(int)`
- `private double hx(int)`
- `private double hy(int)`
- `protected void grow(int, int)`
- `package void makeRectangle(double, double, double, double)`
- `public void showStatus()`
- `public void nudgeCorner(int)`
- `package void makePolygonRelative()`
- `protected void handleMouseUp(int, int)`
- `protected void moveHandle(int, int)`
- `public int isHandle(int, int)`
- `public double[] getParams()`
- `public boolean subPixelResolution()`
- `package static static {}`

## `SaveChangesDialog`
- **Declaration**: `public class ij.gui.SaveChangesDialog` extends `java.awt.Dialog` implements `java.awt.event.ActionListener`, `java.awt.event.KeyListener`
- **Meta**: Java classfile v52.0 | Source: `SaveChangesDialog.java` | Fields: 5 | Methods: 8
- **Key Strings**: `Save?`, `Save`, `Save changes to\n"`, `"?`, `Save changes to "`, `Dialog`, `Center`, `Save`, `Cancel`, `Don't Save`

**Fields:**
- `private java.awt.Button dontSave`
- `private java.awt.Button cancel`
- `private java.awt.Button save`
- `private boolean cancelPressed`
- `private boolean savePressed`

**Methods:**
- `public SaveChangesDialog(java.awt.Frame, String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public boolean cancelPressed()`
- `public boolean savePressed()`
- `package void closeDialog()`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`

## `ScrollbarWithLabel`
- **Declaration**: `public class ij.gui.ScrollbarWithLabel` extends `java.awt.Panel` implements `java.awt.Adjustable`, `java.awt.event.AdjustmentListener`
- **Meta**: Java classfile v52.0 | Source: `ScrollbarWithLabel.java` | Fields: 4 | Methods: 25 | Inner classes: 1
- **Key Strings**: `West`, `Center`

**Fields:**
- `package java.awt.Scrollbar bar`
- `private ij.gui.ScrollbarWithLabel$Icon icon`
- `private ij.gui.StackWindow stackWindow`
- `package transient java.awt.event.AdjustmentListener adjustmentListener`

**Methods:**
- `public ScrollbarWithLabel()`
- `public ScrollbarWithLabel(ij.gui.StackWindow, int, int, int, int, char)`
- `public java.awt.Dimension getPreferredSize()`
- `public java.awt.Dimension getMinimumSize()`
- `public synchronized void addKeyListener(java.awt.event.KeyListener)`
- `public synchronized void removeKeyListener(java.awt.event.KeyListener)`
- `public synchronized void addAdjustmentListener(java.awt.event.AdjustmentListener)`
- `public int getBlockIncrement()`
- `public int getMaximum()`
- `public int getMinimum()`
- `public int getOrientation()`
- `public int getUnitIncrement()`
- `public int getValue()`
- `public int getVisibleAmount()`
- `public synchronized void removeAdjustmentListener(java.awt.event.AdjustmentListener)`
- `public void setBlockIncrement(int)`
- `public void setMaximum(int)`
- `public void setMinimum(int)`
- `public void setUnitIncrement(int)`
- `public void setValue(int)`
- `public void setVisibleAmount(int)`
- `public void setFocusable(boolean)`
- `public void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `public void updatePlayPauseIcon()`
- `package static synthetic ij.gui.StackWindow access$000(ij.gui.ScrollbarWithLabel)`

### `ScrollbarWithLabel$Icon`
- **Declaration**: `class ij.gui.ScrollbarWithLabel$Icon` extends `java.awt.Canvas` implements `java.awt.event.MouseListener`
- **Meta**: Java classfile v52.0 | Source: `ScrollbarWithLabel.java` | Fields: 7 | Methods: 11
- **Key Strings**: `Animation Options...`, `Start Animation [\]`

**Fields:**
- `private final double SCALE`
- `private final int WIDTH`
- `private final int HEIGHT`
- `private java.awt.BasicStroke stroke`
- `private char type`
- `private java.awt.Image image`
- `package final synthetic ij.gui.ScrollbarWithLabel this$0`

**Methods:**
- `public ScrollbarWithLabel$Icon(ij.gui.ScrollbarWithLabel, char)`
- `public java.awt.Dimension getPreferredSize()`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `private void drawLetter(java.awt.Graphics)`
- `private void drawPlayPauseButton(java.awt.Graphics2D)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`


## `ShapeRoi`
- **Declaration**: `public class ij.gui.ShapeRoi` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `ShapeRoi.java` | Fields: 22 | Methods: 59
- **Key Strings**: `Roi type not supported`, `Invalid Segment Type:`, `separate`, `close`

**Fields:**
- `package static final int NO_TYPE` = `128`
- `package static final double MAXERROR` = `0.001`
- `package static final double FLATNESS` = `0.1`
- `package static final double FILL_FLATNESS` = `0.01`
- `private static final int MAXPOLY` = `10`
- `private static final int OR` = `0`
- `private static final int AND` = `1`
- `private static final int XOR` = `2`
- `private static final int NOT` = `3`
- `private java.awt.Shape shape`
- `private double maxerror`
- `private double flatness`
- `private int maxPoly`
- `private boolean flatten`
- `private boolean forceTrace`
- `private boolean forceAngle`
- `private java.util.Vector savedRois`
- `private static java.awt.Stroke defaultStroke`
- `package static final int ALL_ROIS` = `0`
- `package static final int ONE_ROI` = `1`
- `package static final int GET_LENGTH` = `2`
- `package static final int NO_SEGMENT_ANY_MORE` = `-1`

**Methods:**
- `public ShapeRoi(ij.gui.Roi)`
- `public ShapeRoi(java.awt.Shape)`
- `public ShapeRoi(int, int, java.awt.Shape)`
- `package ShapeRoi(ij.gui.Roi, double, double, boolean, boolean, boolean, int)`
- `public ShapeRoi(float[])`
- `public synchronized Object clone()`
- `package static java.awt.Shape cloneShape(java.awt.Shape)`
- `public ij.gui.ShapeRoi or(ij.gui.ShapeRoi)`
- `public ij.gui.ShapeRoi and(ij.gui.ShapeRoi)`
- `public ij.gui.ShapeRoi xor(ij.gui.ShapeRoi)`
- `public ij.gui.ShapeRoi not(ij.gui.ShapeRoi)`
- `package ij.gui.ShapeRoi unaryOp(ij.gui.ShapeRoi, int)`
- `private java.awt.Shape roiToShape(ij.gui.Roi)`
- `package static java.awt.geom.GeneralPath makeShapeFromArray(float[])`
- `private static int getSegment(float[], float[], int)`
- `private static int nCoords(int)`
- `package void saveRoi(ij.gui.Roi)`
- `public ij.gui.Roi[] getRois()`
- `public ij.gui.Roi shapeToRoi()`
- `public ij.gui.Roi trySimplify()`
- `private int guessType(int, double, boolean, boolean, boolean)`
- `private ij.gui.Roi createRoi(float[], float[], int)`
- `public boolean contains(int, int)`
- `public boolean containsPoint(double, double)`
- `public double getLength()`
- `package java.awt.geom.PathIterator getFlatteningPathIterator(java.awt.Shape, double)`
- `package double cplength(java.awt.geom.CubicCurve2D$Double)`
- `package double qplength(java.awt.geom.QuadCurve2D$Double)`
- `package double cclength(java.awt.geom.CubicCurve2D$Double)`
- `package double qclength(java.awt.geom.QuadCurve2D$Double)`
- `package double cBezLength(java.awt.geom.CubicCurve2D$Double)`
- `package double qBezLength(java.awt.geom.QuadCurve2D$Double)`
- `package java.awt.geom.CubicCurve2D$Double[] cBezSplit(java.awt.geom.CubicCurve2D$Double)`
- `package java.awt.geom.QuadCurve2D$Double[] qBezSplit(java.awt.geom.QuadCurve2D$Double)`
- `package void scaleCoords(double[], int, double, double)`
- `package static void addOffset(float[], int, float, float)`
- `public float[] getShapeAsArray()`
- `package static float[] getShapeAsArray(java.awt.Shape, float, float)`
- `package double parsePath(java.awt.geom.PathIterator, int, java.util.ArrayList)`
- `public void draw(java.awt.Graphics)`
- `public void drawRoiBrush(java.awt.Graphics)`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public ij.process.ImageProcessor getMask()`
- `public java.awt.Shape getShape()`
- `package boolean setShape(java.awt.Shape)`
- `private int min(int[])`
- `private int max(int[])`
- `package static ij.gui.ShapeRoi getCircularRoi(int, int, int)`
- `public int isHandle(int, int)`
- `public ij.process.FloatPolygon getSelectionCoordinates()`
- `public ij.process.FloatPolygon getFloatPolygon(double, boolean, boolean, boolean)`
- `public ij.process.FloatPolygon getFloatPolygon(java.awt.Shape, double, boolean, boolean, boolean)`
- `public ij.process.FloatPolygon getFloatConvexHull()`
- `public java.awt.Polygon getPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon()`
- `public ij.process.FloatPolygon getFloatPolygon(String)`
- `public int size()`
- `package boolean allInteger(float[])`
- `package static static {}`

## `StackWindow`
- **Declaration**: `public class ij.gui.StackWindow` extends `ij.gui.ImageWindow` implements `Runnable`, `java.awt.event.AdjustmentListener`, `java.awt.event.ActionListener`, `java.awt.event.MouseWheelListener`
- **Meta**: Java classfile v52.0 | Source: `StackWindow.java` | Fields: 15 | Methods: 21 | Inner classes: 2
- **Key Strings**: `Image5D`, `zSelector`, `Unknownsource:`, `Next Slice [>]`, `Previous Slice [<]`, `c:`, `z:`, `t:`, `ch:`, `Image is locked`

**Fields:**
- `protected java.awt.Scrollbar sliceSelector`
- `protected ij.gui.ScrollbarWithLabel cSelector`
- `protected ij.gui.ScrollbarWithLabel zSelector`
- `protected ij.gui.ScrollbarWithLabel tSelector`
- `protected Thread thread`
- `protected volatile boolean done`
- `protected volatile int slice`
- `protected ij.gui.ScrollbarWithLabel animationSelector`
- `package boolean hyperStack`
- `package int nChannels`
- `package int nSlices`
- `package int nFrames`
- `package int c`
- `package int z`
- `package int t`

**Methods:**
- `public StackWindow(ij.ImagePlus)`
- `public StackWindow(ij.ImagePlus, ij.gui.ImageCanvas)`
- `package void addScrollbars(ij.ImagePlus)`
- `public synchronized void setSlidersEnabled(boolean)`
- `public synchronized void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `private void syncWindows(Object)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `public boolean close()`
- `public void showSlice(int)`
- `public void updateSliceSelector()`
- `public void run()`
- `public String createSubtitle()`
- `public boolean isHyperStack()`
- `public void setPosition(int, int, int)`
- `private void setSlice(ij.ImagePlus, int)`
- `public boolean validDimensions()`
- `public void setAnimate(boolean)`
- `public boolean getAnimate()`
- `public int getNScrollbars()`
- `package void removeScrollbars()`

### `StackWindow$1`
- **Declaration**: `class ij.gui.StackWindow$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `StackWindow.java` | Fields: 2 | Methods: 2

**Fields:**
- `package final synthetic boolean val$b`
- `package final synthetic ij.gui.StackWindow this$0`

**Methods:**
- `package StackWindow$1(ij.gui.StackWindow, boolean)`
- `public void run()`


### `StackWindow$2`
- **Declaration**: `class ij.gui.StackWindow$2` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `StackWindow.java` | Fields: 1 | Methods: 2

**Fields:**
- `package final synthetic ij.gui.StackWindow this$0`

**Methods:**
- `package StackWindow$2(ij.gui.StackWindow)`
- `public void run()`


## `TextRoi`
- **Declaration**: `public class ij.gui.TextRoi` extends `ij.gui.Roi`
- **Meta**: Java classfile v52.0 | Source: `TextRoi.java` | Fields: 26 | Methods: 62
- **Key Strings**: `TextRoi`, `Enter text, then press`, `ctrl+b to add to overlay`, `or ctrl+d to draw.`, `Enter text...`, `Fonts`, `draw:`, `Add`, `ip = imp.getProcessor();`, `Font.PLAIN`

**Fields:**
- `public static final int LEFT` = `0`
- `public static final int CENTER` = `1`
- `public static final int RIGHT` = `2`
- `package static final int MAX_LINES` = `50`
- `private static final String line1` = `"Enter text, then press"`
- `private static final String line2` = `"ctrl+b to add to overlay"`
- `private static final String line3` = `"or ctrl+d to draw."`
- `private static final String line1a` = `"Enter text..."`
- `private String[] theText`
- `private static String name`
- `private static int style`
- `private static int size`
- `private java.awt.Font font`
- `private static boolean antialiasedText`
- `private static int globalJustification`
- `private static java.awt.Color defaultFillColor`
- `private int justification`
- `private double previousMag`
- `private boolean firstChar`
- `private boolean firstMouseUp`
- `private double angle`
- `private static double defaultAngle`
- `private static boolean firstTime`
- `private ij.gui.Roi previousRoi`
- `private java.awt.Graphics fontGraphics`
- `private static java.awt.Font defaultFont`

**Methods:**
- `public TextRoi(int, int, String)`
- `public TextRoi(String, double, double, java.awt.Font)`
- `public TextRoi(double, double, String)`
- `public TextRoi(int, int, String, java.awt.Font)`
- `public TextRoi(double, double, String, java.awt.Font)`
- `public TextRoi(double, double, double, double, String, java.awt.Font)`
- `public static ij.gui.TextRoi create(String, double, double, java.awt.Font)`
- `public static ij.gui.TextRoi create(double, double, String, java.awt.Font)`
- `private void init(String, java.awt.Font)`
- `public TextRoi(int, int, String, java.awt.Font, java.awt.Color)`
- `public TextRoi(int, int, ij.ImagePlus)`
- `public void addChar(char)`
- `package java.awt.Font getScaledFont()`
- `public void drawPixels(ij.process.ImageProcessor)`
- `public void draw(java.awt.Graphics)`
- `public void drawOverlay(java.awt.Graphics)`
- `package void drawText(java.awt.Graphics)`
- `public static String getDefaultFontName()`
- `public static int getDefaultFontSize()`
- `public static int getDefaultFontStyle()`
- `public void setFont(java.awt.Font)`
- `public void setFontSize(int)`
- `public java.awt.Font getCurrentFont()`
- `public static boolean isAntialiased()`
- `public static void setAntialiasedText(boolean)`
- `public void setAntialiased(boolean)`
- `public boolean getAntialiased()`
- `public static void setGlobalJustification(int)`
- `public static int getGlobalJustification()`
- `public void setJustification(int)`
- `public int getJustification()`
- `public static void setFont(String, int, int)`
- `public static void setFont(String, int, int, boolean)`
- `public static void setDefaultFont(java.awt.Font)`
- `public static void setDefaultFontSize(int)`
- `public static void setDefaultFillColor(java.awt.Color)`
- `public static void setDefaultAngle(double)`
- `protected void handleMouseUp(int, int)`
- `private void updateBounds()`
- `private java.awt.Graphics getFontGraphics(java.awt.Font)`
- `package void updateText()`
- `package double stringWidth(String, java.awt.FontMetrics, java.awt.Graphics)`
- `public String getMacroCode(String, ij.ImagePlus)`
- `private String text()`
- `private String getAddSelectionScript(String)`
- `private String getColorArgs(java.awt.Color)`
- `public String getText()`
- `public void setText(String)`
- `public boolean isDrawingTool()`
- `public void clear(ij.process.ImageProcessor)`
- `public void setLocation(int, int)`
- `public synchronized Object clone()`
- `public double getAngle()`
- `public void setAngle(double)`
- `public boolean getDrawStringMode()`
- `public void setDrawStringMode(boolean)`
- `public void setPreviousTextRoi(ij.gui.Roi)`
- `public static String getFont()`
- `public static int getSize()`
- `public static int getStyle()`
- `public void setCurrentFont(java.awt.Font)`
- `package static static {}`

## `Toolbar`
- **Declaration**: `public class ij.gui.Toolbar` extends `java.awt.Canvas` implements `java.awt.event.MouseListener`, `java.awt.event.MouseMotionListener`, `java.awt.event.ItemListener`, `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `Toolbar.java` | Fields: 124 | Methods: 109 | Inner classes: 1
- **Key Strings**: `Startup Macros`, `"More Tools" menu (switch toolsets or add tools)`, `C900T0d18>T6d18>`, `Rectangle`, `Rounded Rectangle`, `Rotated Rectangle`, `Oval selections`, `Elliptical selections`, `Selection Brush Tool`, `Point Tool`

**Fields:**
- `public static final int RECTANGLE` = `0`
- `public static final int OVAL` = `1`
- `public static final int POLYGON` = `2`
- `public static final int FREEROI` = `3`
- `public static final int LINE` = `4`
- `public static final int POLYLINE` = `5`
- `public static final int FREELINE` = `6`
- `public static final int POINT` = `7`
- `public static final int CROSSHAIR` = `7`
- `public static final int WAND` = `8`
- `public static final int TEXT` = `9`
- `public static final int UNUSED` = `10`
- `public static final int MAGNIFIER` = `11`
- `public static final int HAND` = `12`
- `public static final int DROPPER` = `13`
- `public static final int ANGLE` = `14`
- `public static final int CUSTOM1` = `15`
- `public static final int CUSTOM2` = `16`
- `public static final int CUSTOM3` = `17`
- `public static final int CUSTOM4` = `18`
- `public static final int CUSTOM5` = `19`
- `public static final int CUSTOM6` = `20`
- `public static final int CUSTOM7` = `21`
- `public static final int DOUBLE_CLICK_THRESHOLD` = `650`
- `public static final int RECT_ROI` = `0`
- `public static final int ROUNDED_RECT_ROI` = `1`
- `public static final int ROTATED_RECT_ROI` = `2`
- `public static final int OVAL_ROI` = `0`
- `public static final int ELLIPSE_ROI` = `1`
- `public static final int BRUSH_ROI` = `2`
- `public static final String[] builtInTools`
- `private static final String[] builtInTools2`
- `private static final int NUM_TOOLS` = `23`
- `private static final int MAX_EXTRA_TOOLS` = `8`
- `private static final int MAX_TOOLS` = `31`
- `private static final int NUM_BUTTONS` = `21`
- `private static final int BUTTON_WIDTH` = `30`
- `private static final int BUTTON_HEIGHT` = `31`
- `private static final int SIZE` = `28`
- `private static final int GAP_SIZE` = `9`
- `private static final int OFFSET` = `7`
- `private static final String BRUSH_SIZE` = `"toolbar.brush.size"`
- `public static final String CORNER_DIAMETER` = `"toolbar.arc.size"`
- `public static String TOOL_KEY`
- `private java.awt.Dimension ps`
- `private boolean[] down`
- `private static int current`
- `private int previousTool`
- `private int x`
- `private int y`
- `private int xOffset`
- `private int yOffset`
- `private long mouseDownTime`
- `private java.awt.Graphics g`
- `private static ij.gui.Toolbar instance`
- `private int mpPrevious`
- `private String[] names`
- `private String[] icons`
- `private ij.plugin.tool.PlugInTool[] tools`
- `private java.awt.PopupMenu[] menus`
- `private int nExtraTools`
- `private ij.plugin.MacroInstaller macroInstaller`
- `private boolean addingSingleTool`
- `private boolean installingStartupTool`
- `private boolean doNotSavePrefs`
- `private int pc`
- `private String icon`
- `private int startupTime`
- `private java.awt.PopupMenu rectPopup`
- `private java.awt.PopupMenu ovalPopup`
- `private java.awt.PopupMenu pointPopup`
- `private java.awt.PopupMenu linePopup`
- `private java.awt.PopupMenu zoomPopup`
- `private java.awt.PopupMenu pickerPopup`
- `private java.awt.PopupMenu switchPopup`
- `private java.awt.CheckboxMenuItem rectItem`
- `private java.awt.CheckboxMenuItem roundRectItem`
- `private java.awt.CheckboxMenuItem rotatedRectItem`
- `private java.awt.CheckboxMenuItem ovalItem`
- `private java.awt.CheckboxMenuItem ellipseItem`
- `private java.awt.CheckboxMenuItem brushItem`
- `private java.awt.CheckboxMenuItem pointItem`
- `private java.awt.CheckboxMenuItem multiPointItem`
- `private java.awt.CheckboxMenuItem straightLineItem`
- `private java.awt.CheckboxMenuItem polyLineItem`
- `private java.awt.CheckboxMenuItem freeLineItem`
- `private java.awt.CheckboxMenuItem arrowItem`
- `private String currentSet`
- `private java.util.Timer pressTimer`
- `private static int longClickDelay`
- `private boolean disableRecording`
- `private static java.awt.Color foregroundColor`
- `private static java.awt.Color backgroundColor`
- `private static double foregroundValue`
- `private static double backgroundValue`
- `private static int ovalType`
- `private static int rectType`
- `private static boolean multiPointMode`
- `private static boolean arrowMode`
- `private static int brushSize`
- `private static int arcSize`
- `private int lineType`
- `private static boolean legacyMode`
- `private static double dscale`
- `private static int scale`
- `private static int buttonWidth`
- `private static int buttonHeight`
- `private static int gapSize`
- `private static int offset`
- `private java.awt.Color gray`
- `private java.awt.Color brighter`
- `private java.awt.Color darker`
- `private java.awt.Color evenDarker`
- `private java.awt.Color triangleColor`
- `private java.awt.Color toolColor`
- `public static final int SPARE1` = `10`
- `public static final int SPARE2` = `15`
- `public static final int SPARE3` = `16`
- `public static final int SPARE4` = `17`
- `public static final int SPARE5` = `18`
- `public static final int SPARE6` = `19`
- `public static final int SPARE7` = `20`
- `public static final int SPARE8` = `21`
- `public static final int SPARE9` = `22`

**Methods:**
- `public Toolbar()`
- `public void init()`
- `package void addPopupMenus()`
- `private java.awt.PopupMenu newPopupMenu()`
- `private void addMenuItem(java.awt.PopupMenu, String)`
- `public static int getToolId()`
- `public int getToolId(String)`
- `public static ij.gui.Toolbar getInstance()`
- `private void drawButtons(java.awt.Graphics)`
- `private void setStrokeWidth(java.awt.Graphics2D)`
- `private void fill3DRect(java.awt.Graphics, int, int, int, int, boolean)`
- `private void drawButton(java.awt.Graphics, int)`
- `package void drawTriangle(int, int)`
- `package void drawDot(int, int)`
- `package void drawPoint(int, int)`
- `package void drawIcon(java.awt.Graphics, int, int, int)`
- `package int v()`
- `private void showMessage(int)`
- `private void m(int, int)`
- `private void d(int, int)`
- `private void dot(int, int)`
- `private varargs void polyline(int[])`
- `private varargs void polygon(int[])`
- `private void resetButtons()`
- `public void paint(java.awt.Graphics)`
- `public boolean setTool(String)`
- `public static String getToolName()`
- `package String getName(int)`
- `public void setTool(int)`
- `private void setTool2(int)`
- `package boolean isValidTool(int)`
- `public java.awt.Color getColor()`
- `public void setColor(java.awt.Color)`
- `public static java.awt.Color getForegroundColor()`
- `public static void setForegroundColor(java.awt.Color)`
- `public static java.awt.Color getBackgroundColor()`
- `public static void setBackgroundColor(java.awt.Color)`
- `public static double getForegroundValue()`
- `public static void setForegroundValue(double)`
- `public static double getBackgroundValue()`
- `public static void setBackgroundValue(double)`
- `private static void setRoiColor(java.awt.Color)`
- `public static int getBrushSize()`
- `public static void setBrushSize(int)`
- `public static int getRoundRectArcSize()`
- `public static void setRoundRectArcSize(int)`
- `public static boolean getMultiPointMode()`
- `public static int getRectToolType()`
- `public static int getOvalToolType()`
- `public static int getButtonSize()`
- `public static void repaintTool(int)`
- `package int toolIndex(int)`
- `private int toolID(int)`
- `private boolean inGap(int)`
- `public void triggerPopupMenu(int, java.awt.event.MouseEvent, boolean, boolean)`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `package void showSwitchPopupMenu(java.awt.event.MouseEvent)`
- `private void addPluginTools()`
- `private void addBuiltInTool(String)`
- `private void addPluginTool(String)`
- `private void addItem(String)`
- `package void drawTool(int, boolean)`
- `package boolean isLine(int)`
- `public void restorePreviousTool()`
- `package boolean isMacroTool(int)`
- `package boolean isPlugInTool(int)`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `private void removeTools()`
- `private void resetPrefs()`
- `public static void restoreTools()`
- `private void installStartupMacros()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `private void setAndRecordForgroundColor(java.awt.Color)`
- `private void setAndRecordBackgroundColor(java.awt.Color)`
- `public java.awt.Dimension getPreferredSize()`
- `public java.awt.Dimension getMinimumSize()`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `public int addTool(String)`
- `package void installMenu(int)`
- `public void addMacroTool(String, ij.plugin.MacroInstaller, int)`
- `private void resetTools()`
- `public void addMacroTool(String, ij.plugin.MacroInstaller)`
- `private void setPrefs(int)`
- `private boolean isBuiltInTool(String)`
- `public static void removeMacroTools()`
- `public static void addPlugInTool(ij.plugin.tool.PlugInTool)`
- `public static ij.plugin.tool.PlugInTool getPlugInTool()`
- `package void runMacroTool(int)`
- `package void showBrushDialog()`
- `package void showAngleDialog()`
- `public void installStartupTools()`
- `private boolean installToolsetTool(String)`
- `private boolean installBuiltinTool(String)`
- `private void showSource(String)`
- `private void installMacroFromJar(String)`
- `public static void showCode(String, String)`
- `private boolean isMacroSet(int)`
- `public static boolean installStartupMacrosTools()`
- `public int getNumTools()`
- `public static void setLongClickDelay(int)`
- `public static void setIcon(String, String)`
- `package static synthetic java.util.Timer access$000(ij.gui.Toolbar)`
- `package static synthetic java.util.Timer access$002(ij.gui.Toolbar, java.util.Timer)`
- `package static static {}`

### `Toolbar$1`
- **Declaration**: `class ij.gui.Toolbar$1` extends `java.util.TimerTask`
- **Meta**: Java classfile v52.0 | Source: `Toolbar.java` | Fields: 3 | Methods: 2

**Fields:**
- `package final synthetic int val$newTool`
- `package final synthetic java.awt.event.MouseEvent val$e`
- `package final synthetic ij.gui.Toolbar this$0`

**Methods:**
- `package Toolbar$1(ij.gui.Toolbar, int, java.awt.event.MouseEvent)`
- `public void run()`


## `TrimmedButton`
- **Declaration**: `public class ij.gui.TrimmedButton` extends `java.awt.Button`
- **Meta**: Java classfile v52.0 | Source: `TrimmedButton.java` | Fields: 1 | Methods: 3
- **Key Strings**: `Mac OS X`

**Fields:**
- `private int trim`

**Methods:**
- `public TrimmedButton(String, int)`
- `public java.awt.Dimension getMinimumSize()`
- `public java.awt.Dimension getPreferredSize()`

## `WaitForUserDialog`
- **Declaration**: `public class ij.gui.WaitForUserDialog` extends `java.awt.Dialog` implements `java.awt.event.ActionListener`, `java.awt.event.KeyListener`
- **Meta**: Java classfile v52.0 | Source: `WaitForUserDialog.java` | Fields: 6 | Methods: 12
- **Key Strings**: `IJ:`, `enable interrupts`, `OK`, `Cancel`, `Action Required`, `Cancel`

**Fields:**
- `protected java.awt.Button button`
- `protected java.awt.Button cancelButton`
- `protected ij.gui.MultiLineLabel label`
- `protected static int xloc`
- `protected static int yloc`
- `private boolean escPressed`

**Methods:**
- `public WaitForUserDialog(String, String)`
- `public WaitForUserDialog(String)`
- `public void show()`
- `public void close()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public boolean escPressed()`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public java.awt.Button getButton()`
- `public static void setNextLocation(int, int)`
- `package static static {}`

## `Wand`
- **Declaration**: `public class ij.gui.Wand`
- **Meta**: Java classfile v52.0 | Source: `Wand.java` | Fields: 20 | Methods: 14
- **Key Strings**: `Wand Malfunction`, `line`, `blob`

**Fields:**
- `public static final int FOUR_CONNECTED` = `4`
- `public static final int EIGHT_CONNECTED` = `8`
- `public static final int LEGACY_MODE` = `1`
- `public int npoints`
- `private int maxPoints`
- `public int[] xpoints`
- `public int[] ypoints`
- `private static final int THRESHOLDED_MODE` = `256`
- `private ij.process.ImageProcessor ip`
- `private byte[] bpixels`
- `private int[] cpixels`
- `private short[] spixels`
- `private float[] fpixels`
- `private int width`
- `private int height`
- `private float lowerThreshold`
- `private float upperThreshold`
- `private int xmin`
- `private boolean exactPixelValue`
- `private static boolean allPoints`

**Methods:**
- `public Wand(ij.process.ImageProcessor)`
- `public void autoOutline(int, int, double, double, int)`
- `public void autoOutline(int, int, double, double)`
- `public void autoOutline(int, int, int, int)`
- `public void autoOutline(int, int)`
- `public void autoOutline(int, int, double, int)`
- `private boolean traceEdge(int, int, boolean)`
- `private void addPoint(int, int)`
- `private boolean inside(int, int)`
- `private boolean inside(int, int, int)`
- `private float getPixel(int, int)`
- `private boolean isLine(int, int)`
- `public static void setAllPoints(boolean)`
- `public static boolean allPoints()`

## `YesNoCancelDialog`
- **Declaration**: `public class ij.gui.YesNoCancelDialog` extends `java.awt.Dialog` implements `java.awt.event.ActionListener`, `java.awt.event.KeyListener`, `java.awt.event.WindowListener`
- **Meta**: Java classfile v52.0 | Source: `YesNoCancelDialog.java` | Fields: 6 | Methods: 17
- **Key Strings**: `Yes`, `No`, `Dialog`, `North`, `Save`, `Save`, `Don't Save`, `Cancel`, `Cancel`, `South`

**Fields:**
- `private java.awt.Button yesB`
- `private java.awt.Button noB`
- `private java.awt.Button cancelB`
- `private boolean cancelPressed`
- `private boolean yesPressed`
- `private boolean firstPaint`

**Methods:**
- `public YesNoCancelDialog(java.awt.Frame, String, String)`
- `public YesNoCancelDialog(java.awt.Frame, String, String, String, String)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public boolean cancelPressed()`
- `public boolean yesPressed()`
- `package void closeDialog()`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void paint(java.awt.Graphics)`
- `public void windowClosing(java.awt.event.WindowEvent)`
- `public void windowActivated(java.awt.event.WindowEvent)`
- `public void windowOpened(java.awt.event.WindowEvent)`
- `public void windowClosed(java.awt.event.WindowEvent)`
- `public void windowIconified(java.awt.event.WindowEvent)`
- `public void windowDeiconified(java.awt.event.WindowEvent)`
- `public void windowDeactivated(java.awt.event.WindowEvent)`
