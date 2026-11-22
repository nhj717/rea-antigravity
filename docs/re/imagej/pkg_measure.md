# Package `ij.measure` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 8 | **Inner classes**: 3 | **Total fields**: 280 | **Total methods**: 274

## Class Index

- `ij.measure.Calibration` — 42 fields, 55 methods
- `ij.measure.CurveFitter` — 68 fields, 56 methods
- `ij.measure.Measurements` — 28 fields, 0 methods
- `ij.measure.Minimizer` (+1 inner) — 36 fields, 41 methods
- `ij.measure.ResultsTable` (+1 inner) — 74 fields, 91 methods
- `ij.measure.ResultsTableMacros` (+1 inner) — 12 fields, 13 methods
- `ij.measure.SplineFitter` — 8 fields, 9 methods
- `ij.measure.UserFunction` — 0 fields, 1 methods

---

## `Calibration`
- **Declaration**: `public class ij.measure.Calibration` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `Calibration.java` | Fields: 42 | Methods: 55
- **Key Strings**: `pixel`, `Gray Value`, `sec`, `um`, `µm`, `pixels`, `micron`, `microns`, `inch`, `inches`

**Fields:**
- `public static final int STRAIGHT_LINE` = `0`
- `public static final int POLY2` = `1`
- `public static final int POLY3` = `2`
- `public static final int POLY4` = `3`
- `public static final int EXPONENTIAL` = `4`
- `public static final int POWER` = `5`
- `public static final int LOG` = `6`
- `public static final int RODBARD` = `7`
- `public static final int GAMMA_VARIATE` = `8`
- `public static final int LOG2` = `9`
- `public static final int RODBARD2` = `10`
- `public static final int EXP_WITH_OFFSET` = `11`
- `public static final int GAUSSIAN` = `12`
- `public static final int EXP_RECOVERY` = `13`
- `public static final int NONE` = `20`
- `public static final int UNCALIBRATED_OD` = `21`
- `public static final int CUSTOM` = `22`
- `public static final String DEFAULT_VALUE_UNIT` = `"Gray Value"`
- `private static final int UNKNOWN` = `0`
- `public double pixelWidth`
- `public double pixelHeight`
- `public double pixelDepth`
- `public double frameInterval`
- `public double fps`
- `private static boolean loopBackAndForth`
- `public boolean loop`
- `public double xOrigin`
- `public double yOrigin`
- `public double zOrigin`
- `public String info`
- `private double[] coefficients`
- `private String unit`
- `private String yunit`
- `private String zunit`
- `private String valueUnit`
- `private String timeUnit`
- `private int function`
- `private float[] cTable`
- `private boolean invertedLut`
- `private int bitDepth`
- `private boolean zeroClip`
- `private boolean invertY`

**Methods:**
- `public Calibration(ij.ImagePlus)`
- `public Calibration()`
- `public boolean scaled()`
- `public boolean scaledOrOffset()`
- `public void setUnit(String)`
- `public void setXUnit(String)`
- `public void setYUnit(String)`
- `public void setZUnit(String)`
- `private static String sanitizeUnit(String)`
- `public String getUnit()`
- `public String getXUnit()`
- `public String getYUnit()`
- `public String getZUnit()`
- `private static String pluralForm(String)`
- `public String getUnits()`
- `public String getXUnits()`
- `public String getYUnits()`
- `public String getZUnits()`
- `public void setTimeUnit(String)`
- `public String getTimeUnit()`
- `public double getX(double)`
- `public double getY(double)`
- `public double getY(double, int)`
- `public double getZ(double)`
- `public double getRawX(double)`
- `public double getRawY(double)`
- `public double getRawZ(double)`
- `public double getRawY(double, int)`
- `public void setFunction(int, double[], String)`
- `public void setFunction(int, double[], String, boolean)`
- `public void setImage(ij.ImagePlus)`
- `public void disableDensityCalibration()`
- `public String getValueUnit()`
- `public void setValueUnit(String)`
- `public double[] getCoefficients()`
- `public boolean calibrated()`
- `public int getFunction()`
- `public float[] getCTable()`
- `public void setCTable(float[], String)`
- `package void makeCTable()`
- `package void make16BitCTable()`
- `package double od(double)`
- `public double getCValue(int)`
- `public double getCValue(double)`
- `public double getRawValue(double)`
- `public ij.measure.Calibration copy()`
- `public synchronized Object clone()`
- `public boolean equals(ij.measure.Calibration)`
- `public boolean isSigned16Bit()`
- `public void setSigned16BitCalibration()`
- `public boolean zeroClip()`
- `public void setInvertY(boolean)`
- `public boolean getInvertY()`
- `public static void setLoopBackAndForth(boolean)`
- `public String toString()`

## `CurveFitter`
- **Declaration**: `public class ij.measure.CurveFitter` implements `ij.measure.UserFunction`
- **Meta**: Java classfile v52.0 | Source: `CurveFitter.java` | Fields: 68 | Methods: 56
- **Key Strings**: `Invalid fit type`, `No custom formula!`, `var x, a, b, c, d, e, f;\nfunction dummy() {}`, `Macro canceled`, `(defined in plugin)`, `CurveFitter: offsetParam and slopeParam/factorParam must be different`, `Formula:`, `Macro code:`, `Status:`, `Number of completed minimizations:`

**Fields:**
- `public static final int STRAIGHT_LINE` = `0`
- `public static final int POLY2` = `1`
- `public static final int POLY3` = `2`
- `public static final int POLY4` = `3`
- `public static final int EXPONENTIAL` = `4`
- `public static final int POWER` = `5`
- `public static final int LOG` = `6`
- `public static final int RODBARD` = `7`
- `public static final int GAMMA_VARIATE` = `8`
- `public static final int LOG2` = `9`
- `public static final int RODBARD2` = `10`
- `public static final int EXP_WITH_OFFSET` = `11`
- `public static final int GAUSSIAN` = `12`
- `public static final int EXP_RECOVERY` = `13`
- `public static final int INV_RODBARD` = `14`
- `public static final int EXP_REGRESSION` = `15`
- `public static final int POWER_REGRESSION` = `16`
- `public static final int POLY5` = `17`
- `public static final int POLY6` = `18`
- `public static final int POLY7` = `19`
- `public static final int POLY8` = `20`
- `public static final int GAUSSIAN_NOOFFSET` = `21`
- `public static final int EXP_RECOVERY_NOOFFSET` = `22`
- `public static final int CHAPMAN` = `23`
- `public static final int ERF` = `24`
- `public static final int[] sortedTypes`
- `public static final String[] fitList`
- `public static final String[] fList`
- `public static final String[] fMacro`
- `public static final int IterFactor` = `500`
- `private static final int CUSTOM` = `100`
- `private static final int GAUSSIAN_INTERNAL` = `101`
- `private static final int RODBARD_INTERNAL` = `102`
- `private int fitType`
- `private double[] xData`
- `private double[] yData`
- `private double[] weights`
- `private double[] xDataSave`
- `private double[] yDataSave`
- `private int numPoints`
- `private double ySign`
- `private double sumY`
- `private double sumY2`
- `private double sumWeights`
- `private int numParams`
- `private double[] initialParams`
- `private double[] initialParamVariations`
- `private double[] minimizerInitialParams`
- `private double[] minimizerInitialParamVariations`
- `private double maxRelError`
- `private long time`
- `private int customParamCount`
- `private String customFormula`
- `private ij.measure.UserFunction userFunction`
- `private ij.macro.Interpreter macro`
- `private int macroStartProgramCounter`
- `private int numRegressionParams`
- `private int offsetParam`
- `private int factorParam`
- `private boolean hasSlopeParam`
- `private double[] finalParams`
- `private boolean linearRegressionUsed`
- `private boolean restrictPower`
- `private ij.measure.Minimizer minimizer`
- `private int minimizerStatus`
- `private String errorString`
- `private static String[] sortedFitList`
- `private static java.util.Hashtable namesTable`

**Methods:**
- `public CurveFitter(double[], double[])`
- `public void doFit(int)`
- `public void doFit(int, boolean)`
- `public int doCustomFit(String, double[], boolean)`
- `public void doCustomFit(ij.measure.UserFunction, int, String, double[], double[], boolean)`
- `public void setInitialParameters(double[])`
- `public void setWeights(double[])`
- `public ij.measure.Minimizer getMinimizer()`
- `public void setOffsetMultiplySlopeParams(int, int, int)`
- `public int getNumParams()`
- `public static int getNumParams(int)`
- `public static int getNumParams(String)`
- `public final double f(double)`
- `public final double f(double[], double)`
- `public static double f(int, double[], double)`
- `public double[] getParams()`
- `public double[] getResiduals()`
- `public double getSumResidualsSqr()`
- `public double getSD()`
- `public double getRSquared()`
- `public double getFitGoodness()`
- `public int getStatus()`
- `public String getStatusString()`
- `public String getResultString()`
- `public void setRestarts(int)`
- `public void setMaxError(double)`
- `public void setStatusAndEsc(String, boolean)`
- `public int getIterations()`
- `public int getMaxIterations()`
- `public void setMaxIterations(int)`
- `public int getRestarts()`
- `public double[] getXPoints()`
- `public double[] getYPoints()`
- `public int getFit()`
- `public String getName()`
- `public String getFormula()`
- `public String getMacroCode()`
- `public static String[] getSortedFitList()`
- `public static int getFitCode(String)`
- `public final double userFunction(double[], double)`
- `private void minimizerParamsToFullParams(double[], boolean)`
- `private void doRegression(double[])`
- `private double fullParamsToMinimizerParams(double[])`
- `private void modifyInitialParamsAndVariations()`
- `private boolean makeInitialParamsAndVariations(int)`
- `private void getOffsetAndFactorParams()`
- `private void calculateSumYandY2()`
- `private boolean isModifiedFitType(int)`
- `private boolean prepareModifiedFitType(int)`
- `private void postProcessModifiedFitType(int)`
- `private final double sqr(double)`
- `private void settingsDialog()`
- `public static int getMax(double[])`
- `public ij.gui.Plot getPlot()`
- `public ij.gui.Plot getPlot(int)`
- `package static static {}`

## `Measurements`
- **Declaration**: `public interface ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `Measurements.java` | Fields: 28 | Methods: 0

**Fields:**
- `public static final int AREA` = `1`
- `public static final int MEAN` = `2`
- `public static final int STD_DEV` = `4`
- `public static final int MODE` = `8`
- `public static final int MIN_MAX` = `16`
- `public static final int CENTROID` = `32`
- `public static final int CENTER_OF_MASS` = `64`
- `public static final int PERIMETER` = `128`
- `public static final int LIMIT` = `256`
- `public static final int RECT` = `512`
- `public static final int LABELS` = `1024`
- `public static final int ELLIPSE` = `2048`
- `public static final int INVERT_Y` = `4096`
- `public static final int CIRCULARITY` = `8192`
- `public static final int SHAPE_DESCRIPTORS` = `8192`
- `public static final int FERET` = `16384`
- `public static final int INTEGRATED_DENSITY` = `32768`
- `public static final int MEDIAN` = `65536`
- `public static final int SKEWNESS` = `131072`
- `public static final int KURTOSIS` = `262144`
- `public static final int AREA_FRACTION` = `524288`
- `public static final int SLICE` = `1048576`
- `public static final int STACK_POSITION` = `1048576`
- `public static final int SCIENTIFIC_NOTATION` = `2097152`
- `public static final int ADD_TO_OVERLAY` = `4194304`
- `public static final int NaN_EMPTY_CELLS` = `8388608`
- `public static final int MAX_STANDARDS` = `20`
- `public static final int ALL_STATS` = `1043199`

## `Minimizer`
- **Declaration**: `public class ij.measure.Minimizer`
- **Meta**: Java classfile v52.0 | Source: `Minimizer.java` | Fields: 36 | Methods: 41 | Inner classes: 1
- **Key Strings**: `Minimizer-1`, `ABORTED`, `max)`, `ESC to stop`, `Warning: Initial Parameter[`, `] is NaN`, `Warning: Initial Parameters yield NaN:`, `Error: Could not find initial parameters not yielding NaN:`, `Error: Could not make simplex vertices not yielding NaN`, `Minimizer:`

**Fields:**
- `public static final int SUCCESS` = `0`
- `public static final int INITIALIZATION_FAILURE` = `1`
- `public static final int ABORTED` = `2`
- `public static final int REINITIALIZATION_FAILURE` = `3`
- `public static final int MAX_ITERATIONS_EXCEEDED` = `4`
- `public static final int MAX_RESTARTS_EXCEEDED` = `5`
- `public static final String[] STATUS_STRING`
- `private static final double C_REFLECTION` = `1.0`
- `private static final double C_CONTRACTION` = `0.5`
- `private static final double C_EXPANSION` = `2.0`
- `private static final double C_SHRINK` = `0.5`
- `private static final int ITER_FACTOR` = `750`
- `private static final int WORST` = `0`
- `private static final int NEXT_WORST` = `1`
- `private static final int BEST` = `2`
- `private int numParams`
- `private int numVertices`
- `private int numExtraArrayElements`
- `private ij.measure.UserFunction userFunction`
- `private double maxRelError`
- `private double maxAbsError`
- `private double[] paramResolutions`
- `private int maxIter`
- `private int totalNumIter`
- `private int numCompletedMinimizations`
- `private int maxRestarts`
- `private int randomSeed`
- `private boolean useSingleThread`
- `private int status`
- `private boolean wasInitialized`
- `private double[] result`
- `private java.util.Vector resultsVector`
- `private String ijStatusString`
- `private boolean checkEscape`
- `private int nextIterationForStatus`
- `private long startTime`

**Methods:**
- `public Minimizer()`
- `public void setFunction(ij.measure.UserFunction, int)`
- `public int minimize(double[], double[])`
- `public int minimizeOnce(double[], double[])`
- `public double[] getParams()`
- `public double getFunctionValue()`
- `public int getIterations()`
- `public void setMaxIterations(int)`
- `public int getMaxIterations()`
- `public void setMaxRestarts(int)`
- `public int getMaxRestarts()`
- `public int getCompletedMinimizations()`
- `public void setRandomSeed(int)`
- `public void setMaxError(double)`
- `public void setMaxError(double, double)`
- `public void setParamResolutions(double[])`
- `public void setMaximumThreads(int)`
- `public void abort()`
- `public void setStatusAndEsc(String, boolean)`
- `public void setExtraArrayElements(int)`
- `private void minimizeOnce(double[], double[], int)`
- `private int minimize(double[][])`
- `private void getVertexAndEvaluate(double[], double[], double, double[])`
- `private void getCenter(double[][], int, double[])`
- `private void shrinkSimplexAndEvaluate(double[][], int)`
- `private boolean belowErrorLimit(double, double, double)`
- `private double[][] makeSimplex(double[], double[], java.util.Random)`
- `private boolean belowResolutionLimit(double[][], int)`
- `private boolean belowResolutionLimit(double[], double[])`
- `private void findValidInitalParams(double[], double[], java.util.Random)`
- `private boolean reInitializeSimplex(double[][], int, double[], java.util.Random)`
- `private boolean initializeSimplex(double[][], double[], java.util.Random)`
- `private double[] makeNewParamVariations(double[][], int, double[], double[])`
- `private void evaluate(double[])`
- `private double value(double[])`
- `package void copyVertex(double[], double[])`
- `private void order(double[][], int[])`
- `private synchronized void showSimplex(double[][], String)`
- `private synchronized void showVertex(double[], String)`
- `package static synthetic void access$000(ij.measure.Minimizer, double[], double[], int)`
- `package static static {}`

### `Minimizer$1`
- **Declaration**: `class ij.measure.Minimizer$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `Minimizer.java` | Fields: 4 | Methods: 2

**Fields:**
- `package final synthetic double[] val$initialParams`
- `package final synthetic double[] val$initialParamVariations`
- `package final synthetic int val$seed`
- `package final synthetic ij.measure.Minimizer this$0`

**Methods:**
- `package Minimizer$1(ij.measure.Minimizer, double[], double[], int)`
- `public final void run()`


## `ResultsTable`
- **Declaration**: `public class ij.measure.ResultsTable` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `ResultsTable.java` | Fields: 74 | Methods: 91 | Inner classes: 1
- **Key Strings**: `Results`, `Column out of range`, `Column is null`, `Label`, `Counter==0`, `row>=counter`, `" column not found`, `Index out of range:`, `Column not defined:`, `Row out of range`

**Fields:**
- `public static final int MAX_COLUMNS` = `150`
- `public static final int COLUMN_NOT_FOUND` = `-1`
- `public static final int COLUMN_IN_USE` = `-2`
- `public static final int TABLE_FULL` = `-3`
- `public static final short AUTO_FORMAT` = `-32768`
- `private static final char commaSubstitute` = `2227`
- `public static final int AREA` = `0`
- `public static final int MEAN` = `1`
- `public static final int STD_DEV` = `2`
- `public static final int MODE` = `3`
- `public static final int MIN` = `4`
- `public static final int MAX` = `5`
- `public static final int X_CENTROID` = `6`
- `public static final int Y_CENTROID` = `7`
- `public static final int X_CENTER_OF_MASS` = `8`
- `public static final int Y_CENTER_OF_MASS` = `9`
- `public static final int PERIMETER` = `10`
- `public static final int ROI_X` = `11`
- `public static final int ROI_Y` = `12`
- `public static final int ROI_WIDTH` = `13`
- `public static final int ROI_HEIGHT` = `14`
- `public static final int MAJOR` = `15`
- `public static final int MINOR` = `16`
- `public static final int ANGLE` = `17`
- `public static final int CIRCULARITY` = `18`
- `public static final int FERET` = `19`
- `public static final int INTEGRATED_DENSITY` = `20`
- `public static final int MEDIAN` = `21`
- `public static final int SKEWNESS` = `22`
- `public static final int KURTOSIS` = `23`
- `public static final int AREA_FRACTION` = `24`
- `public static final int RAW_INTEGRATED_DENSITY` = `25`
- `public static final int CHANNEL` = `26`
- `public static final int SLICE` = `27`
- `public static final int FRAME` = `28`
- `public static final int FERET_X` = `29`
- `public static final int FERET_Y` = `30`
- `public static final int FERET_ANGLE` = `31`
- `public static final int MIN_FERET` = `32`
- `public static final int ASPECT_RATIO` = `33`
- `public static final int ROUNDNESS` = `34`
- `public static final int SOLIDITY` = `35`
- `public static final int MIN_THRESHOLD` = `36`
- `public static final int MAX_THRESHOLD` = `37`
- `public static final int LAST_HEADING` = `37`
- `private static final String[] defaultHeadings`
- `private int maxRows`
- `private int maxColumns`
- `private String[] headings`
- `private boolean[] keep`
- `private short[] decimalPlaces`
- `private int counter`
- `private double[][] columns`
- `private String[] rowLabels`
- `private int lastColumn`
- `private StringBuilder sb`
- `private short precision`
- `private String rowLabelHeading`
- `private char delimiter`
- `private boolean headingSet`
- `private boolean showRowNumbers`
- `private boolean showRowNumbersSet`
- `private int baseRowNumber`
- `private java.util.Hashtable stringColumns`
- `private boolean NaNEmptyCells`
- `private boolean quoteCommas`
- `private String title`
- `private boolean columnDeleted`
- `private boolean renameWhenSaving`
- `private boolean saveColumnHeaders`
- `public boolean isResultsTable`
- `private static java.text.DecimalFormat[] df`
- `private static java.text.DecimalFormat[] sf`
- `private static java.text.DecimalFormatSymbols dfs`

**Methods:**
- `public ResultsTable()`
- `public ResultsTable(Integer)`
- `private void init()`
- `public static ij.measure.ResultsTable getResultsTable()`
- `public static ij.measure.ResultsTable getResultsTable(String)`
- `public static ij.measure.ResultsTable getActiveTable()`
- `public static ij.text.TextWindow getResultsWindow()`
- `public void addRow()`
- `public synchronized void incrementCounter()`
- `public synchronized void addColumns()`
- `public int getCounter()`
- `public int size()`
- `public void addValue(int, double)`
- `public void addValue(String, double)`
- `public void addValue(String, String)`
- `public void addLabel(String)`
- `public void addLabel(String, String)`
- `public void setLabel(String, int)`
- `public void disableRowLabels()`
- `public double[] getColumn(String)`
- `public String[] getColumnAsStrings(String)`
- `public float[] getColumn(int)`
- `public double[] getColumnAsDoubles(int)`
- `public ij.process.ImageProcessor getTableAsImage()`
- `public static ij.measure.ResultsTable createTableFromImage(ij.process.ImageProcessor)`
- `public boolean columnExists(int)`
- `public int getColumnIndex(String)`
- `public int getFreeColumn(String)`
- `public double getValueAsDouble(int, int)`
- `public float getValue(int, int)`
- `public double getValue(String, int)`
- `public boolean columnExists(String)`
- `public String getStringValue(String, int)`
- `public String getStringValue(int, int)`
- `public String getLabel(int)`
- `public void setValue(String, int, double)`
- `public void setValue(int, int, double)`
- `public void setValue(String, int, String)`
- `public void setValue(int, int, String)`
- `public void setValues(String, double[])`
- `public String getColumnHeadings()`
- `public String[] getHeadings()`
- `public String getColumnHeading(int)`
- `public String getRowAsString(int)`
- `public ij.macro.Variable[] getColumnAsVariables(String)`
- `public void setColumn(String, ij.macro.Variable[])`
- `private String getValueAsString(int, int)`
- `private String n(double)`
- `public void setHeading(int, String)`
- `public void setDefaultHeadings()`
- `public synchronized void setPrecision(int)`
- `public void setDecimalPlaces(int, int)`
- `public void setNaNEmptyCells(boolean)`
- `public void showRowNumbers(boolean)`
- `public boolean showRowNumbers()`
- `public void showRowIndexes(boolean)`
- `public void saveColumnHeaders(boolean)`
- `public static String d2s(double, int)`
- `public synchronized void deleteRow(int)`
- `public void deleteRows(int, int)`
- `public void deleteColumn(String)`
- `public void renameColumn(String, String)`
- `public synchronized void reset()`
- `public int getLastColumn()`
- `public void addResults()`
- `public void updateResults()`
- `public void show(String)`
- `public void update(int, ij.ImagePlus, ij.gui.Roi)`
- `package int getMaxColumns()`
- `package String[] getRowLabels()`
- `public static ij.measure.ResultsTable open2(String)`
- `public static ij.measure.ResultsTable open(String) throws java.io.IOException`
- `private static int getTableType(String, String[], int, String)`
- `private static String replaceQuotedCommas(String)`
- `public boolean save(String)`
- `public boolean saveAndRename(String)`
- `public void saveAs(String) throws java.io.IOException`
- `public static String[] getDefaultHeadings()`
- `public static String getDefaultHeading(int)`
- `public synchronized Object clone()`
- `public String toString()`
- `public boolean applyMacro(String)`
- `private int indexOf(String[], String)`
- `public String[] getHeadingsAsVariableNames()`
- `package String[] getHeadingsAsVariableNames(String[])`
- `public String getTitle()`
- `public boolean columnDeleted()`
- `public static boolean selectRow(ij.gui.Roi)`
- `public void sort(String)`
- `public void setIsResultsTable(boolean)`
- `package static static {}`

### `ResultsTable$ComparableEntry`
- **Declaration**: `class ij.measure.ResultsTable$ComparableEntry` implements `Comparable`
- **Meta**: Java classfile v52.0 | Source: `ResultsTable.java` | Fields: 4 | Methods: 4
- **Key Strings**: `NaN`

**Fields:**
- `package int index`
- `package double dValue`
- `package String sValue`
- `package final synthetic ij.measure.ResultsTable this$0`

**Methods:**
- `package ResultsTable$ComparableEntry(ij.measure.ResultsTable)`
- `package boolean isStr()`
- `public int compareTo(ij.measure.ResultsTable$ComparableEntry)`
- `public bridge synthetic int compareTo(Object)`


## `ResultsTableMacros`
- **Declaration**: `public class ij.measure.ResultsTableMacros` implements `Runnable`, `ij.gui.DialogListener`, `java.awt.event.ActionListener`, `java.awt.event.KeyListener`
- **Meta**: Java classfile v52.0 | Source: `ResultsTableMacros.java` | Fields: 12 | Methods: 13 | Inner classes: 1
- **Key Strings**: `Sin=sin(row*0.1);\nCos=cos(row*0.1);\nSqr=Sin*Sin+Cos*Cos;`, `ResultTableMacros`, `Results Table required`, `Insert...`, `row`, `Apply Macro to`, `Table`, `Run`, `Reset`, `Open`

**Fields:**
- `private static String NAME`
- `private String defaultMacro`
- `private ij.gui.GenericDialog gd`
- `private ij.measure.ResultsTable rt`
- `private ij.measure.ResultsTable rtBackup`
- `private java.awt.Button runButton`
- `private java.awt.Button resetButton`
- `private java.awt.Button openButton`
- `private java.awt.Button saveButton`
- `private String title`
- `private int runCount`
- `private java.awt.TextArea ta`

**Methods:**
- `public ResultsTableMacros(ij.measure.ResultsTable)`
- `private void showDialog()`
- `private void applyMacro()`
- `private String getMacroCode()`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `public void keyPressed(java.awt.event.KeyEvent)`
- `private void updateDisplay()`
- `public void keyReleased(java.awt.event.KeyEvent)`
- `public void keyTyped(java.awt.event.KeyEvent)`
- `private String getMacro()`
- `public void run()`
- `package static static {}`

### `ResultsTableMacros$1`
- **Declaration**: `class ij.measure.ResultsTableMacros$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `ResultsTableMacros.java` | Fields: 4 | Methods: 2

**Fields:**
- `package final synthetic java.awt.TextArea val$textArea`
- `package final synthetic String val$variableName`
- `package final synthetic int val$pos`
- `package final synthetic ij.measure.ResultsTableMacros this$0`

**Methods:**
- `package ResultsTableMacros$1(ij.measure.ResultsTableMacros, java.awt.TextArea, String, int)`
- `public void run()`


## `SplineFitter`
- **Declaration**: `public class ij.measure.SplineFitter`
- **Meta**: Java classfile v52.0 | Source: `SplineFitter.java` | Fields: 8 | Methods: 9

**Fields:**
- `private double[] y2`
- `private static int EXTEND_BY`
- `private int extendBy`
- `private float[] xpoints`
- `private float[] ypoints`
- `private int npoints`
- `private int[] ixpoints`
- `private int[] iypoints`

**Methods:**
- `public SplineFitter(int[], int[], int)`
- `public SplineFitter(float[], float[], int, boolean)`
- `public SplineFitter(float[], float[], int)`
- `private void initSpline(int[], int[], int)`
- `private void initSpline(float[], float[], int, boolean)`
- `public double evalSpline(double)`
- `public double evalSpline(int[], int[], int, double)`
- `public double evalSpline(float[], float[], int, double)`
- `package static static {}`

## `UserFunction`
- **Declaration**: `public interface ij.measure.UserFunction`
- **Meta**: Java classfile v52.0 | Source: `UserFunction.java` | Fields: 0 | Methods: 1

**Methods:**
- `public abstract double userFunction(double[], double)`
