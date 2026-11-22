# Packages `ij.text` & `ij.util` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 14 | **Inner classes**: 3 | **Total fields**: 93 | **Total methods**: 237

## Class Index

- `ij.text.TableListener` — 0 fields, 1 methods
- `ij.text.TextCanvas` — 6 fields, 8 methods
- `ij.text.TextPanel` — 41 fields, 73 methods
- `ij.text.TextWindow` — 18 fields, 27 methods
- `ij.util.ArrayUtil` — 3 fields, 12 methods
- `ij.util.DicomTools` — 2 fields, 13 methods
- `ij.util.FloatArray` — 2 fields, 12 methods
- `ij.util.FontUtil` — 0 fields, 4 methods
- `ij.util.IJMath` — 9 fields, 4 methods
- `ij.util.Java2` — 0 fields, 8 methods
- `ij.util.StringSorter` — 0 fields, 6 methods
- `ij.util.ThreadUtil` (+1 inner) — 1 fields, 9 methods
- `ij.util.Tools` (+2 inner) — 1 fields, 33 methods
- `ij.util.WildcardMatch` — 7 fields, 15 methods

---

# Subpackage `ij.text` (4 top-level classes)

## `TableListener`
- **Declaration**: `public interface ij.text.TableListener`
- **Meta**: Java classfile v52.0 | Source: `TableListener.java` | Fields: 0 | Methods: 1

**Methods:**
- `public abstract void TableUpdated(ij.text.TextPanel, String, int)`

## `TextCanvas`
- **Declaration**: `class ij.text.TextCanvas` extends `java.awt.Canvas`
- **Meta**: Java classfile v52.0 | Source: `TextCanvas.java` | Fields: 6 | Methods: 8
- **Key Strings**: `start=`, `, chars.length=`

**Fields:**
- `package ij.text.TextPanel tp`
- `package java.awt.Font fFont`
- `package java.awt.FontMetrics fMetrics`
- `package java.awt.Graphics gImage`
- `package java.awt.Image iImage`
- `package boolean antialiased`

**Methods:**
- `package TextCanvas(ij.text.TextPanel)`
- `public void setBounds(int, int, int, int)`
- `public void update(java.awt.Graphics)`
- `public void paint(java.awt.Graphics)`
- `package void makeImage(int, int)`
- `package void drawColumnLabels(int)`
- `package synchronized char[] getChars(int, int)`
- `package void calcAutoWidth(int)`

## `TextPanel`
- **Declaration**: `public class ij.text.TextPanel` extends `java.awt.Panel` implements `java.awt.event.AdjustmentListener`, `java.awt.event.MouseListener`, `java.awt.event.MouseMotionListener`, `java.awt.event.KeyListener`, `java.awt.datatransfer.ClipboardOwner`, `java.awt.event.ActionListener`, `java.awt.event.MouseWheelListener`, `Runnable`
- **Meta**: Java classfile v52.0 | Source: `TextPanel.java` | Fields: 41 | Methods: 73
- **Key Strings**: `Center`, `South`, `East`, `Results`, `(Results)`, `Clear Results`, `Summarize`, `Distribution...`, `Set Measurements...`, `Save As...`

**Fields:**
- `package static final int DOUBLE_CLICK_THRESHOLD` = `650`
- `package int iGridWidth`
- `package int iGridHeight`
- `package int iX`
- `package int iY`
- `package String[] sColHead`
- `package java.util.Vector vData`
- `package int[] iColWidth`
- `package int iColCount`
- `package int iRowCount`
- `package int iRowHeight`
- `package int iFirstRow`
- `package java.awt.Scrollbar sbHoriz`
- `package java.awt.Scrollbar sbVert`
- `package int iSbWidth`
- `package int iSbHeight`
- `package boolean bDrag`
- `package int iXDrag`
- `package int iColDrag`
- `package boolean headings`
- `package String title`
- `package String labels`
- `package java.awt.event.KeyListener keyListener`
- `package java.awt.Cursor resizeCursor`
- `package java.awt.Cursor defaultCursor`
- `package int selStart`
- `package int selEnd`
- `package int selOrigin`
- `package int selLine`
- `package ij.text.TextCanvas tc`
- `package java.awt.PopupMenu pm`
- `package boolean columnsManuallyAdjusted`
- `package long mouseDownTime`
- `package String filePath`
- `package ij.measure.ResultsTable rt`
- `package boolean unsavedLines`
- `package String searchString`
- `package java.awt.Menu fileMenu`
- `package java.awt.Menu editMenu`
- `package boolean menusExtended`
- `package boolean saveAsCSV`

**Methods:**
- `public TextPanel()`
- `public TextPanel(String)`
- `package void addPopupMenu()`
- `package void addPopupItem(String)`
- `public synchronized void setColumnHeadings(String)`
- `public String getColumnHeadings()`
- `public synchronized void updateColumnHeadings(String)`
- `public void setFont(java.awt.Font, boolean)`
- `public void appendLine(String)`
- `public void append(String)`
- `public void append(java.util.ArrayList)`
- `public void appendWithoutUpdate(String)`
- `public void updateDisplay()`
- `package String getCell(int, int)`
- `package synchronized void adjustVScroll()`
- `package synchronized void adjustHScroll()`
- `public void adjustmentValueChanged(java.awt.event.AdjustmentEvent)`
- `private void showLinePos()`
- `public void mousePressed(java.awt.event.MouseEvent)`
- `package void handleDoubleClick()`
- `private void handleDoubleClickInOverlayList(String)`
- `public void run()`
- `public void mouseExited(java.awt.event.MouseEvent)`
- `public void mouseMoved(java.awt.event.MouseEvent)`
- `public void mouseDragged(java.awt.event.MouseEvent)`
- `public void mouseReleased(java.awt.event.MouseEvent)`
- `public void mouseClicked(java.awt.event.MouseEvent)`
- `public void mouseWheelMoved(java.awt.event.MouseWheelEvent)`
- `public void mouseEntered(java.awt.event.MouseEvent)`
- `private void scroll(int)`
- `public void addKeyListener(java.awt.event.KeyListener)`
- `public void addMouseListener(java.awt.event.MouseListener)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package void doCommand(String)`
- `public void lostOwnership(java.awt.datatransfer.Clipboard, java.awt.datatransfer.Transferable)`
- `private void find(String)`
- `private ij.text.TextWindow getTextWindow()`
- `package void rename(String)`
- `package void duplicate()`
- `private String getNewTitle(String)`
- `package void select(int, int)`
- `package void extendSelection(int, int)`
- `public int rowIndex(int)`
- `public int copySelection()`
- `package int copyAll()`
- `package void cutSelection()`
- `public void doClear()`
- `public void clearSelection()`
- `public synchronized void clear()`
- `public void selectAll()`
- `public void resetSelection()`
- `public void setSelection(int, int)`
- `public void showRow(int)`
- `public void showCell(int, String)`
- `public void save(java.io.PrintWriter)`
- `public boolean saveAs(String)`
- `public synchronized String getText()`
- `public void setTitle(String)`
- `public int getLineCount()`
- `public String getLine(int)`
- `public void setLine(int, String)`
- `public int getSelectionStart()`
- `public int getSelectionEnd()`
- `public void setResultsTable(ij.measure.ResultsTable)`
- `public ij.measure.ResultsTable getResultsTable()`
- `public ij.measure.ResultsTable getOrCreateResultsTable()`
- `private void extendMenus()`
- `public void scrollToTop()`
- `package void flush()`
- `private void sort()`

## `TextWindow`
- **Declaration**: `public class ij.text.TextWindow` extends `java.awt.Frame` implements `java.awt.event.ActionListener`, `java.awt.event.FocusListener`, `java.awt.event.ItemListener`
- **Meta**: Java classfile v52.0 | Source: `TextWindow.java` | Fields: 18 | Methods: 27
- **Key Strings**: `tw.font.size`, `Center`, `Results`, `(Results)`, `results.loc`, `results.width`, `results.height`, `Log`, `log.loc`, `log.width`

**Fields:**
- `public static final String LOC_KEY` = `"results.loc"`
- `public static final String WIDTH_KEY` = `"results.width"`
- `public static final String HEIGHT_KEY` = `"results.height"`
- `public static final String LOG_LOC_KEY` = `"log.loc"`
- `public static final String LOG_WIDTH_KEY` = `"log.width"`
- `public static final String LOG_HEIGHT_KEY` = `"log.height"`
- `public static final String DEBUG_LOC_KEY` = `"debug.loc"`
- `package static final String FONT_SIZE` = `"tw.font.size"`
- `package static final String FONT_ANTI` = `"tw.font.anti"`
- `package ij.text.TextPanel textPanel`
- `package java.awt.CheckboxMenuItem monospacedButton`
- `package java.awt.CheckboxMenuItem antialiasedButton`
- `package int[] sizes`
- `package int fontSize`
- `package java.awt.MenuBar mb`
- `private static java.awt.Font font`
- `private static boolean monospaced`
- `private boolean isResultsTable`

**Methods:**
- `public TextWindow(String, String, int, int)`
- `public TextWindow(String, String, String, int, int)`
- `public TextWindow(String, String, java.util.ArrayList, int, int)`
- `private void create(String, ij.text.TextPanel, int, int)`
- `public TextWindow(String, int, int)`
- `package void addMenuBar()`
- `public void append(String)`
- `package void setFont()`
- `private String getFontName()`
- `package boolean openFile(String)`
- `public ij.text.TextPanel getTextPanel()`
- `public ij.measure.ResultsTable getResultsTable()`
- `public void load(java.io.BufferedReader) throws java.io.IOException`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void processWindowEvent(java.awt.event.WindowEvent)`
- `public void itemStateChanged(java.awt.event.ItemEvent)`
- `public void close()`
- `public void close(boolean)`
- `public void rename(String)`
- `package boolean saveContents()`
- `package void changeFontSize(boolean)`
- `public static void setFont(String, int, int)`
- `public static void setMonospaced(boolean)`
- `public static void setAntialiased(boolean)`
- `package void saveSettings()`
- `public void focusGained(java.awt.event.FocusEvent)`
- `public void focusLost(java.awt.event.FocusEvent)`

# Subpackage `ij.util` (10 top-level classes)

## `ArrayUtil`
- **Declaration**: `public class ij.util.ArrayUtil`
- **Meta**: Java classfile v52.0 | Source: `ArrayUtil.java` | Fields: 3 | Methods: 12

**Fields:**
- `private int size`
- `package float[] values`
- `package boolean sorted`

**Methods:**
- `public void setSize(int)`
- `public ArrayUtil(int)`
- `public ArrayUtil(float[])`
- `public boolean putValue(int, float)`
- `public double getMean()`
- `public double medianSort()`
- `public void sort()`
- `public boolean isMaximum(double)`
- `public double getMinimum()`
- `public double getMaximum()`
- `public double getVariance()`
- `public String toString()`

## `DicomTools`
- **Declaration**: `public class ij.util.DicomTools`
- **Meta**: Java classfile v52.0 | Source: `DicomTools.java` | Fields: 2 | Methods: 13
- **Key Strings**: `Sorting by DICOM image number`, `0020,0013`, `tag missing in slice`, `all slices must be part of the same series`, `0028,1053`, `0020,0032`, `\\`, `DicomTools.getVoxelDepth:`, `Info`, `0020,0011`

**Fields:**
- `private static final int MAX_DIGITS` = `5`
- `private static String[] sliceLabels`

**Methods:**
- `public DicomTools()`
- `public static ij.ImageStack sort(ij.ImageStack)`
- `private static ij.ImageStack sortStack(ij.ImageStack, String[])`
- `private static String[] getSortStrings(ij.ImageStack, String)`
- `private static void rescaleSlopeError(ij.ImageStack)`
- `private static String toString(double, int)`
- `private static String getSliceLabel(ij.ImageStack, int)`
- `public static double getVoxelDepth(ij.ImageStack)`
- `public static String getTag(ij.ImagePlus, String)`
- `public static String getTagName(String)`
- `private static double getSeriesNumber(String)`
- `private static double getNumericTag(String, String)`
- `private static String getTag(String, String)`

## `FloatArray`
- **Declaration**: `public class ij.util.FloatArray`
- **Meta**: Java classfile v52.0 | Source: `FloatArray.java` | Fields: 2 | Methods: 12
- **Key Strings**: `Illegal FloatArray Capacity:`, `FloatArray Index out of Bounds:`

**Fields:**
- `private int size`
- `private float[] data`

**Methods:**
- `public FloatArray()`
- `public FloatArray(int)`
- `public int size()`
- `public void clear()`
- `public float[] toArray()`
- `public float get(int)`
- `public float getLast()`
- `public float set(int, float)`
- `public int add(float)`
- `public int add(float[], int)`
- `public void removeLast(int)`
- `public void trimToSize()`

## `FontUtil`
- **Declaration**: `public class ij.util.FontUtil`
- **Meta**: Java classfile v52.0 | Source: `FontUtil.java` | Fields: 0 | Methods: 4
- **Key Strings**: `Times`, `Serif`, `Times New Roman`, `Liberation Serif`, `Arial`, `Helvetica`, `Sans`, `Helvetica Neue`, `Liberation Sans`, `SansSerif`

**Methods:**
- `public FontUtil()`
- `public static java.awt.Font getFont(String, int, float)`
- `private static java.awt.Font getFont(String[], int, int)`
- `public static String[] getSimilarFontsList(String)`

## `IJMath`
- **Declaration**: `public class ij.util.IJMath`
- **Meta**: Java classfile v52.0 | Source: `IJMath.java` | Fields: 9 | Methods: 4

**Fields:**
- `package static double A`
- `package static double B`
- `package static double C`
- `package static double D`
- `package static double E`
- `package static double F`
- `package static double G`
- `package static double H`
- `package static double I`

**Methods:**
- `public IJMath()`
- `public static double erf(double)`
- `package static double sqr(double)`
- `package static static {}`

## `Java2`
- **Declaration**: `public class ij.util.Java2`
- **Meta**: Java classfile v52.0 | Source: `Java2.java` | Fields: 0 | Methods: 8

**Methods:**
- `public Java2()`
- `public static void setAntialiased(java.awt.Graphics, boolean)`
- `public static void setAntialiasedText(java.awt.Graphics, boolean)`
- `public static int getStringWidth(String, java.awt.FontMetrics, java.awt.Graphics)`
- `public static void setBilinearInterpolation(java.awt.Graphics, boolean)`
- `public static void setSystemLookAndFeel()`
- `public static void setLookAndFeel(javax.swing.LookAndFeel)`
- `public static javax.swing.LookAndFeel getLookAndFeel()`

## `StringSorter`
- **Declaration**: `public class ij.util.StringSorter`
- **Meta**: Java classfile v52.0 | Source: `StringSorter.java` | Fields: 0 | Methods: 6

**Methods:**
- `public StringSorter()`
- `public static void sort(String[])`
- `package static void sort(String[], int, int)`
- `package static boolean alreadySorted(String[])`
- `public static String[] sortNumerically(String[])`
- `private static String[] getPaddedNames(String[])`

## `ThreadUtil`
- **Declaration**: `public class ij.util.ThreadUtil`
- **Meta**: Java classfile v52.0 | Source: `ThreadUtil.java` | Fields: 1 | Methods: 9 | Inner classes: 1
- **Key Strings**: `Error in thread called by`

**Fields:**
- `public static java.util.concurrent.ThreadPoolExecutor threadPoolExecutor`

**Methods:**
- `public ThreadUtil()`
- `public static void startAndJoin(Thread[])`
- `public static Thread[] createThreadArray(int)`
- `public static Thread[] createThreadArray()`
- `public static int getNbCpus()`
- `public static java.util.concurrent.Future[] startAndJoin(java.util.concurrent.Callable[])`
- `public static java.util.concurrent.Future[] start(java.util.concurrent.Callable[])`
- `public static void joinAll(java.util.concurrent.Future[])`
- `package static static {}`

### `ThreadUtil$1`
- **Declaration**: `class ij.util.ThreadUtil$1` implements `java.util.concurrent.Future`
- **Meta**: Java classfile v52.0 | Source: `ThreadUtil.java` | Fields: 1 | Methods: 6

**Fields:**
- `package final synthetic Object val$result`

**Methods:**
- `package ThreadUtil$1(Object)`
- `public boolean cancel(boolean)`
- `public Object get()`
- `public Object get(long, java.util.concurrent.TimeUnit)`
- `public boolean isCancelled()`
- `public boolean isDone()`


## `Tools`
- **Declaration**: `public class ij.util.Tools`
- **Meta**: Java classfile v52.0 | Source: `Tools.java` | Fields: 1 | Methods: 33 | Inner classes: 2
- **Key Strings**: `Source file does not exist`, `MD5`, `SHA-256`

**Fields:**
- `public static final char[] hexDigits`

**Methods:**
- `public Tools()`
- `public static String c2hex(java.awt.Color)`
- `public static String f2hex(float)`
- `public static String int2hex(int, int)`
- `public static ij.process.ImageStatistics getStatistics(double[])`
- `public static double[] getMinMax(double[])`
- `public static double[] getMinMax(float[])`
- `public static double[] toDouble(float[])`
- `public static float[] toFloat(double[])`
- `public static void addToArray(float[], float)`
- `public static String fixNewLines(String)`
- `public static double parseDouble(String, double)`
- `public static double parseDouble(String)`
- `public static int getDecimalPlaces(double)`
- `public static int getDecimalPlaces(double, double)`
- `public static String[] split(String)`
- `public static String[] split(String, String)`
- `package static String[] splitLines(String)`
- `public static int[] rank(double[])`
- `public static int[] rank(String[])`
- `public static double[] resampleArray(double[], int)`
- `public static String openFromIJJarAsString(String)`
- `public static String copyFile(String, String)`
- `public static double getNumberFromList(String, String)`
- `public static double getNumberFromList(String, String, double)`
- `public static String getStringFromList(String, String)`
- `public static String getStringFromList(String, String, String)`
- `public static String decodeEscaped(String, char)`
- `private static boolean isDelimiter(char)`
- `private static char withBackslash(char)`
- `public static String getHash(String, boolean, String)`
- `private static String bytesToHex(byte[])`
- `package static static {}`

### `Tools$1`
- **Declaration**: `class ij.util.Tools$1` implements `java.util.Comparator`
- **Meta**: Java classfile v52.0 | Source: `Tools.java` | Fields: 1 | Methods: 3

**Fields:**
- `package final synthetic Double[] val$data`

**Methods:**
- `package Tools$1(Double[])`
- `public int compare(Integer, Integer)`
- `public bridge synthetic int compare(Object, Object)`


### `Tools$2`
- **Declaration**: `class ij.util.Tools$2` implements `java.util.Comparator`
- **Meta**: Java classfile v52.0 | Source: `Tools.java` | Fields: 1 | Methods: 3

**Fields:**
- `package final synthetic String[] val$data`

**Methods:**
- `package Tools$2(String[])`
- `public int compare(Integer, Integer)`
- `public bridge synthetic int compare(Object, Object)`


## `WildcardMatch`
- **Declaration**: `public class ij.util.WildcardMatch`
- **Meta**: Java classfile v52.0 | Source: `WildcardMatch.java` | Fields: 7 | Methods: 15

**Fields:**
- `package boolean preceededByMultipleChar`
- `private char sc`
- `private char mc`
- `private char ec`
- `private boolean caseSensitive`
- `private boolean isEscaped`
- `private int escCnt`

**Methods:**
- `public WildcardMatch()`
- `public WildcardMatch(char, char)`
- `public void setWildcardChars(char, char)`
- `public void setEscapeChar(char)`
- `public char getSingleWildcardChar()`
- `public char getMultipleWildcardChar()`
- `public char getEscapeChar()`
- `public void setCaseSensitive(boolean)`
- `public boolean getCaseSensitive()`
- `public boolean match(String, String)`
- `private String getNextSubString(String)`
- `private boolean isWildcard(char, boolean)`
- `private boolean isSingleWildcardChar(char)`
- `private boolean isWildcard(char)`
- `private int getWildcardOffset(char)`
