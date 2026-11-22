# Package `ij.plugin.filter` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 44 | **Inner classes**: 5 | **Total fields**: 729 | **Total methods**: 548

## Class Index

- `ij.plugin.filter.AVI_Writer` (+1 inner) — 30 fields, 20 methods
- `ij.plugin.filter.Analyzer` — 30 fields, 50 methods
- `ij.plugin.filter.BackgroundSubtracter` — 27 fields, 23 methods
- `ij.plugin.filter.Benchmark` — 4 fields, 4 methods
- `ij.plugin.filter.Binary` — 19 fields, 12 methods
- `ij.plugin.filter.Calibrator` — 32 fields, 19 methods
- `ij.plugin.filter.Convolver` — 25 fields, 22 methods
- `ij.plugin.filter.Duplicater` — 1 fields, 5 methods
- `ij.plugin.filter.EDM` — 30 fields, 18 methods
- `ij.plugin.filter.ExtendedPlugInFilter` — 1 fields, 2 methods
- `ij.plugin.filter.FFTCustomFilter` — 10 fields, 10 methods
- `ij.plugin.filter.FFTFilter` — 16 fields, 9 methods
- `ij.plugin.filter.Filler` — 6 fields, 14 methods
- `ij.plugin.filter.Filters` — 6 fields, 5 methods
- `ij.plugin.filter.FractalBoxCounter` — 9 fields, 9 methods
- `ij.plugin.filter.GaussianBlur` (+1 inner) — 12 fields, 25 methods
- `ij.plugin.filter.ImageMath` — 31 fields, 17 methods
- `ij.plugin.filter.ImageProperties` — 26 fields, 9 methods
- `ij.plugin.filter.Info` — 1 fields, 4 methods
- `ij.plugin.filter.LineGraphAnalyzer` (+1 inner) — 3 fields, 6 methods
- `ij.plugin.filter.LutApplier` — 4 fields, 6 methods
- `ij.plugin.filter.LutViewer` — 2 fields, 3 methods
- `ij.plugin.filter.LutWindow` — 2 fields, 4 methods
- `ij.plugin.filter.MaximumFinder` — 43 fields, 33 methods
- `ij.plugin.filter.ParticleAnalyzer` — 127 fields, 38 methods
- `ij.plugin.filter.PlugInFilter` — 21 fields, 2 methods
- `ij.plugin.filter.PlugInFilterRunner` — 21 fields, 18 methods
- `ij.plugin.filter.Printer` — 9 fields, 7 methods
- `ij.plugin.filter.RGBStackSplitter` — 4 fields, 5 methods
- `ij.plugin.filter.RankFilters` (+1 inner) — 36 fields, 36 methods
- `ij.plugin.filter.RoiWriter` — 1 fields, 4 methods
- `ij.plugin.filter.RollingBall` — 3 fields, 2 methods
- `ij.plugin.filter.Rotator` — 16 fields, 10 methods
- `ij.plugin.filter.SaltAndPepper` — 1 fields, 5 methods
- `ij.plugin.filter.ScaleDialog` — 1 fields, 4 methods
- `ij.plugin.filter.SetScaleDialog` — 5 fields, 5 methods
- `ij.plugin.filter.Shadows` — 2 fields, 12 methods
- `ij.plugin.filter.StackLabeler` — 31 fields, 14 methods
- `ij.plugin.filter.ThresholdToSelection` (+1 inner) — 8 fields, 8 methods
- `ij.plugin.filter.Transformer` — 4 fields, 4 methods
- `ij.plugin.filter.Translator` — 11 fields, 7 methods
- `ij.plugin.filter.UnsharpMask` — 4 fields, 8 methods
- `ij.plugin.filter.Writer` — 2 fields, 3 methods
- `ij.plugin.filter.XYWriter` — 1 fields, 4 methods

---

## `AVI_Writer`
- **Declaration**: `public class ij.plugin.filter.AVI_Writer` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `AVI_Writer.java` | Fields: 30 | Methods: 20 | Inner classes: 1
- **Key Strings**: `Save as AVI...`, `.avi`, `AVI Writer`, `Virtual stacks cannot be saved in place.`, `An error occured writing the file.`, `compression=`, `compression=JPEG`, `compression=Uncompressed`, `compression=None`, `Compression:`

**Fields:**
- `public static final int NO_COMPRESSION` = `0`
- `public static final int JPEG_COMPRESSION` = `1196444237`
- `public static final int PNG_COMPRESSION` = `543649392`
- `private static final int FOURCC_00db` = `1650733104`
- `private static final int FOURCC_00dc` = `1667510320`
- `private static final int MAX_INDX_SIZE` = `3072`
- `private static final int JUNK_SIZE_THRESHOLD` = `996147200`
- `private int compressionIndex`
- `private static int jpegQuality`
- `private static final String[] COMPRESSION_STRINGS`
- `private static final int[] COMPRESSION_TYPES`
- `private ij.ImagePlus imp`
- `private java.io.RandomAccessFile raFile`
- `private int xDim`
- `private int yDim`
- `private int zDim`
- `private int bytesPerPixel`
- `private int frameDataSize`
- `private int biCompression`
- `private int linePad`
- `private byte[] bufferWrite`
- `private java.awt.image.BufferedImage bufferedImage`
- `private ij.plugin.filter.AVI_Writer$RaOutputStream raOutputStream`
- `private long[] sizePointers`
- `private int stackPointer`
- `private int endHeadPointer`
- `private long pointer2indx`
- `private int nIndxEntries`
- `private long pointer2indxNEntriesInUse`
- `private long pointer2indxNextEntry`

**Methods:**
- `public AVI_Writer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `private boolean showDialog(ij.ImagePlus)`
- `public void writeImage(ij.ImagePlus, String, int, int) throws java.io.IOException`
- `private void chunkSizeHere() throws java.io.IOException`
- `private void chunkEndWriteSize() throws java.io.IOException`
- `private void writeMainIndxEntry(long, int, int) throws java.io.IOException`
- `private void writeByteFrame(ij.process.ImageProcessor) throws java.io.IOException`
- `private void writeRGBFrame(ij.process.ImageProcessor) throws java.io.IOException`
- `private void writeCompressedFrame(ij.process.ImageProcessor) throws java.io.IOException`
- `private java.awt.image.BufferedImage getBufferedImage(ij.process.ImageProcessor)`
- `private void writeLUT(ij.process.ImageProcessor) throws java.io.IOException`
- `private double getFrameRate(ij.ImagePlus)`
- `private void writeString(String) throws java.io.IOException`
- `private void writeLong(long) throws java.io.IOException`
- `private void writeInt(int) throws java.io.IOException`
- `private void writeShort(int) throws java.io.IOException`
- `private void writeByte(int) throws java.io.IOException`
- `package static static {}`

### `AVI_Writer$RaOutputStream`
- **Declaration**: `class ij.plugin.filter.AVI_Writer$RaOutputStream` extends `java.io.OutputStream`
- **Meta**: Java classfile v52.0 | Source: `AVI_Writer.java` | Fields: 2 | Methods: 4

**Fields:**
- `package java.io.RandomAccessFile raFile`
- `package final synthetic ij.plugin.filter.AVI_Writer this$0`

**Methods:**
- `package AVI_Writer$RaOutputStream(ij.plugin.filter.AVI_Writer, java.io.RandomAccessFile)`
- `public void write(int) throws java.io.IOException`
- `public void write(byte[]) throws java.io.IOException`
- `public void write(byte[], int, int) throws java.io.IOException`


## `Analyzer`
- **Declaration**: `public class ij.plugin.filter.Analyzer` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `Analyzer.java` | Fields: 30 | Methods: 50
- **Key Strings**: `set`, `sum`, `clear`, `None`, `circularity`, `shape`, `slice`, `stack`, `Set Measurements`, `Area`

**Fields:**
- `private static boolean drawLabels`
- `private String arg`
- `private ij.ImagePlus imp`
- `private ij.measure.ResultsTable rt`
- `private int measurements`
- `private StringBuffer min`
- `private StringBuffer max`
- `private StringBuffer mean`
- `private StringBuffer sd`
- `private boolean disableReset`
- `private boolean resultsUpdated`
- `private static final int[] list`
- `private static final String MEASUREMENTS` = `"measurements"`
- `private static final String MARK_WIDTH` = `"mark.width"`
- `private static final String PRECISION` = `"precision"`
- `private static boolean unsavedMeasurements`
- `public static java.awt.Color darkBlue`
- `private static int systemMeasurements`
- `public static int markWidth`
- `public static int precision`
- `private static float[] umeans`
- `private static ij.measure.ResultsTable systemRT`
- `private static int redirectTarget`
- `private static String redirectTitle`
- `private static ij.ImagePlus redirectImage`
- `package static int firstParticle`
- `package static int lastParticle`
- `private static boolean switchingModes`
- `private static boolean showMin`
- `private static boolean showAngle`

**Methods:**
- `public Analyzer()`
- `public Analyzer(ij.ImagePlus)`
- `public Analyzer(ij.ImagePlus, ij.measure.ResultsTable)`
- `public Analyzer(ij.ImagePlus, int, ij.measure.ResultsTable)`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `private void addRoiToOverlay()`
- `package void doSetDialog()`
- `package void setOptions(ij.gui.GenericDialog)`
- `public void measure()`
- `package boolean reset()`
- `public static boolean isRedirectImage()`
- `public static void setRedirectImage(ij.ImagePlus)`
- `private ij.ImagePlus getRedirectImageOrStack(ij.ImagePlus)`
- `public static ij.ImagePlus getRedirectImage(ij.ImagePlus)`
- `package ij.process.ImageStatistics getRedirectStats(int, ij.gui.Roi)`
- `package void measurePoint(ij.gui.Roi)`
- `package void measureAngle(ij.gui.Roi)`
- `package void measureLength(ij.gui.Roi)`
- `private ij.process.ImageProcessor convertToOriginalDepth(ij.ImagePlus, ij.process.ImageProcessor)`
- `public void saveResults(ij.process.ImageStatistics, ij.gui.Roi)`
- `private void clearSummary()`
- `package final double getArea(java.awt.Polygon)`
- `package void savePoints(ij.gui.PointRoi)`
- `package String getFileName()`
- `public void displayResults()`
- `public void updateHeadings()`
- `public String n(double)`
- `package void incrementCounter()`
- `public void summarize()`
- `public static int getCounter()`
- `public static synchronized boolean resetCounter()`
- `public static void setUnsavedMeasurements(boolean)`
- `public static int getMeasurements()`
- `public static void setMeasurements(int)`
- `public static void setMeasurement(int, boolean)`
- `public static void savePreferences(java.util.Properties)`
- `public static float[] getUMeans()`
- `public static ij.measure.ResultsTable getResultsTable()`
- `public static int getPrecision()`
- `public static void setPrecision(int)`
- `public static int updateY(int, int)`
- `public static double updateY(double, int)`
- `public static void setDefaultHeadings()`
- `public static void setOption(String, boolean)`
- `public static boolean addToOverlay()`
- `public static void setResultsTable(ij.measure.ResultsTable)`
- `public static void drawLabels(boolean)`
- `public void disableReset(boolean)`
- `package static static {}`

## `BackgroundSubtracter`
- **Declaration**: `public class ij.plugin.filter.BackgroundSubtracter` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `BackgroundSubtracter.java` | Fields: 27 | Methods: 23
- **Key Strings**: `final`, `white`, `light`, `Rolling ball radius:`, `pixels`, `Light background`, `Separate colors`, `Create background (don't subtract)`, `Sliding paraboloid`, `Disable smoothing`

**Fields:**
- `private static double staticRadius`
- `private static boolean staticLightBackground`
- `private static boolean staticSeparateColors`
- `private static boolean staticCreateBackground`
- `private static boolean staticUseParaboloid`
- `private static boolean staticDoPresmooth`
- `private double radius`
- `private boolean lightBackground`
- `private boolean separateColors`
- `private boolean createBackground`
- `private boolean useParaboloid`
- `private boolean doPresmooth`
- `private boolean isRGB`
- `private boolean previewing`
- `private static final int MAXIMUM` = `0`
- `private static final int MEAN` = `1`
- `private static final int X_DIRECTION` = `0`
- `private static final int Y_DIRECTION` = `1`
- `private static final int DIAGONAL_1A` = `2`
- `private static final int DIAGONAL_1B` = `3`
- `private static final int DIAGONAL_2A` = `4`
- `private static final int DIAGONAL_2B` = `5`
- `private static final int DIRECTION_PASSES` = `9`
- `private int nPasses`
- `private int pass`
- `private int flags`
- `private boolean calledAsPlugin`

**Methods:**
- `public BackgroundSubtracter()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void run(ij.process.ImageProcessor)`
- `public void subtractRGBBackround(ij.process.ColorProcessor, int)`
- `public void subtractBackround(ij.process.ImageProcessor, int)`
- `public void rollingBallBrightnessBackground(ij.process.ColorProcessor, double, boolean, boolean, boolean, boolean, boolean)`
- `public void rollingBallBackground(ij.process.ImageProcessor, double, boolean, boolean, boolean, boolean, boolean)`
- `package void slidingParaboloidFloatBackground(ij.process.FloatProcessor, float, boolean, boolean, boolean)`
- `package void filter1D(ij.process.FloatProcessor, int, float, float[], int[])`
- `package static float[] lineSlideParabola(float[], int, int, int, float, float[], int[], float[])`
- `package void correctCorners(ij.process.FloatProcessor, float, float[], int[])`
- `package void rollingBallFloatBackground(ij.process.FloatProcessor, float, boolean, boolean, ij.plugin.filter.RollingBall)`
- `package ij.process.FloatProcessor shrinkImage(ij.process.FloatProcessor, int)`
- `package void rollBall(ij.plugin.filter.RollingBall, ij.process.FloatProcessor)`
- `package void enlargeImage(ij.process.FloatProcessor, ij.process.FloatProcessor, int)`
- `package void makeInterpolationArrays(int[], float[], int, int, int)`
- `package double filter3x3(ij.process.FloatProcessor, int)`
- `package double filter3(float[], int, int, int, int)`
- `public void setNPasses(int)`
- `private void showProgress(double)`
- `package static static {}`

## `Benchmark`
- **Declaration**: `public class ij.plugin.filter.Benchmark` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Benchmark.java` | Fields: 4 | Methods: 4

**Fields:**
- `package String arg`
- `package ij.ImagePlus imp`
- `package boolean showUpdates`
- `package int counter`

**Methods:**
- `public Benchmark()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void updateScreen(ij.ImagePlus)`

## `Binary`
- **Declaration**: `public class ij.plugin.filter.Binary` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `Binary.java` | Fields: 19 | Methods: 12
- **Key Strings**: `Nothing`, `options`, `median`, `Radius:`, `Binary Options`, `Iterations (1-100):`, `Count (1-8):`, `Black background`, `Pad edges when eroding`, `EDM output:`

**Fields:**
- `package static final int MAX_ITERATIONS` = `100`
- `package static final String NO_OPERATION` = `"Nothing"`
- `package static final String[] outputTypes`
- `package static final String[] operations`
- `package static final String COUNT_KEY` = `"binary.count"`
- `package static int iterations`
- `package static int count`
- `package String operation`
- `package String arg`
- `package ij.ImagePlus imp`
- `package ij.plugin.filter.PlugInFilterRunner pfr`
- `package boolean doOptions`
- `package boolean previewing`
- `package boolean escapePressed`
- `package int foreground`
- `package int background`
- `package int flags`
- `package int nPasses`
- `package static double medianRadius`

**Methods:**
- `public Binary()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `public void run(ij.process.ImageProcessor)`
- `package void doIterations(ij.process.ImageProcessor, String)`
- `package void outline(ij.process.ImageProcessor)`
- `package void median(ij.process.ImageProcessor)`
- `package void skeletonize(ij.process.ImageProcessor)`
- `package void fill(ij.process.ImageProcessor, int, int)`
- `package static static {}`

## `Calibrator`
- **Declaration**: `public class ij.plugin.filter.Calibrator` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`, `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `Calibrator.java` | Fields: 32 | Methods: 19
- **Key Strings**: `Calibrate`, `Gray Value`, `None`, `Pixel Inverter`, `Uncalibrated OD`, `Custom`, `Calibrate...`, `Function:`, `Unit:`, `Global calibration`

**Fields:**
- `private static final String NONE` = `"None"`
- `private static final String INVERTER` = `"Pixel Inverter"`
- `private static final String UNCALIBRATED_OD` = `"Uncalibrated OD"`
- `private static final String CUSTOM` = `"Custom"`
- `private static boolean showSettings`
- `private boolean global1`
- `private boolean global2`
- `private ij.ImagePlus imp`
- `private int choiceIndex`
- `private String[] functions`
- `private int nFits`
- `private String curveFitError`
- `private int spacerIndex`
- `private int inverterIndex`
- `private int odIndex`
- `private int customIndex`
- `private static String xText`
- `private static String yText`
- `private static boolean importedValues`
- `private String unit`
- `private double lx`
- `private double ly`
- `private int oldFunction`
- `private String sumResiduals`
- `private String fitGoodness`
- `private java.awt.Button open`
- `private java.awt.Button save`
- `private ij.gui.GenericDialog gd`
- `private static boolean showPlotFlagSaved`
- `private boolean showPlotFlag`
- `private static String unitSaved`
- `private ij.measure.CurveFitter curveFitter`

**Methods:**
- `public Calibrator()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public boolean showDialog(ij.ImagePlus)`
- `package java.awt.Panel makeButtonPanel(ij.gui.GenericDialog)`
- `public void calibrate(ij.ImagePlus)`
- `private boolean validateXValues(ij.ImagePlus, double[])`
- `package double[] doCurveFitting(double[], double[], int)`
- `package void showPlot(double[], double[], ij.measure.Calibration, String)`
- `package void drawLabel(ij.gui.Plot, String)`
- `package double sqr(double)`
- `package String[] getFunctionList(boolean)`
- `package String getMeans()`
- `package double[] getData(String)`
- `package double getNum(java.util.StringTokenizer)`
- `package void save()`
- `package void open()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package static static {}`

## `Convolver`
- **Declaration**: `public class ij.plugin.filter.Convolver` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`, `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `Convolver.java` | Fields: 25 | Methods: 22
- **Key Strings**: `final`, `Convolver...`, `Kernel:`, `Normalize Kernel`, `Convolve:`, `kernel`, `Row`, `is not the same length\nas the first row`, `Kernel must have odd width and height.\nThis one is`, `Convolver`

**Fields:**
- `private ij.ImagePlus imp`
- `private int kw`
- `private int kh`
- `private boolean canceled`
- `private float[] kernel`
- `private boolean isLineRoi`
- `private java.awt.Button open`
- `private java.awt.Button save`
- `private ij.gui.GenericDialog gd`
- `private ij.gui.MultiLineLabel messageLabel`
- `private boolean normalize`
- `private int nSlices`
- `private int flags`
- `private int nPasses`
- `private boolean kernelError`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private Thread mainThread`
- `private int pass`
- `private static String defaultKernelText`
- `private static boolean defaultNormalizeFlag`
- `private static String lastKernelText`
- `private static boolean lastNormalizeFlag`
- `private String kernelText`
- `private boolean normalizeFlag`
- `private boolean dialogItemChangedCalled`

**Methods:**
- `public Convolver()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `package boolean decodeKernel(String)`
- `package boolean hasNewLine(String)`
- `package boolean decodeSquareKernel(String)`
- `package java.awt.Panel makeButtonPanel(ij.gui.GenericDialog)`
- `public boolean convolve(ij.process.ImageProcessor, float[], int, int)`
- `public void setNormalize(boolean)`
- `public boolean convolveFloat(ij.process.ImageProcessor, float[], int, int)`
- `public void convolveFloat1D(ij.process.FloatProcessor, float[], int, int)`
- `public void convolveFloat1D(ij.process.FloatProcessor, float[], int, int, double)`
- `public static double getScale(float[])`
- `private float getPixel(int, int, float[], int, int)`
- `package void save()`
- `package void open()`
- `public void setNPasses(int)`
- `private void showProgress(double)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package static static {}`

## `Duplicater`
- **Declaration**: `public class ij.plugin.filter.Duplicater` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Duplicater.java` | Fields: 1 | Methods: 5 | **@Deprecated**

**Fields:**
- `package ij.ImagePlus imp`

**Methods:**
- `public Duplicater()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public ij.ImagePlus duplicateStack(ij.ImagePlus, String)`
- `public ij.ImagePlus duplicateSubstack(ij.ImagePlus, String, int, int)`

## `EDM`
- **Declaration**: `public class ij.plugin.filter.EDM` implements `ij.plugin.filter.ExtendedPlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `EDM.java` | Fields: 30 | Methods: 18
- **Key Strings**: `final`, `watershed`, `points`, `voronoi`, `8-bit binary image (0 and 255) required.`, `Invalid type:`, `EDM of`, `UEPs of`, `Voronoi of`

**Fields:**
- `public static final int BYTE_OVERWRITE` = `0`
- `public static final int BYTE` = `1`
- `public static final int SHORT` = `2`
- `public static final int FLOAT` = `3`
- `public static final int ONE` = `41`
- `public static final int SQRT2` = `58`
- `public static final int SQRT5` = `92`
- `private ij.ImagePlus imp`
- `private ij.ImagePlus outImp`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private String command`
- `private int outImageType`
- `private ij.ImageStack outStack`
- `private int processType`
- `private ij.plugin.filter.MaximumFinder maxFinder`
- `private double progressDone`
- `private int nPasses`
- `private boolean interrupted`
- `private boolean background255`
- `private int flags`
- `private static final int EDM` = `0`
- `private static final int WATERSHED` = `1`
- `private static final int UEP` = `2`
- `private static final int VORONOI` = `3`
- `private static final boolean[] USES_MAX_FINDER`
- `private static final boolean[] USES_WATERSHED`
- `private static final String[] TITLE_PREFIX`
- `private static final int NO_POINT` = `-1`
- `private static final double MAXFINDER_TOLERANCE` = `0.5`
- `private static int outputType`

**Methods:**
- `public EDM()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public void run(ij.process.ImageProcessor)`
- `public void setNPasses(int)`
- `public void toEDM(ij.process.ImageProcessor)`
- `public void toWatershed(ij.process.ImageProcessor)`
- `public ij.process.ShortProcessor make16bitEDM(ij.process.ImageProcessor)`
- `public ij.process.FloatProcessor makeFloatEDM(ij.process.ImageProcessor, int, boolean)`
- `private void edmLine(byte[], float[], int[][], int, int, int, int, int)`
- `private float minDist2(int[], int, int, int, int, int)`
- `private void byteFromFloat(ij.process.ImageProcessor, ij.process.FloatProcessor)`
- `private void resetMasked(ij.process.FloatProcessor, ij.process.ImageProcessor, int)`
- `private void showOutput()`
- `private void addProgress(double)`
- `public static void setOutputType(int)`
- `public static int getOutputType()`
- `package static static {}`

## `ExtendedPlugInFilter`
- **Declaration**: `public interface ij.plugin.filter.ExtendedPlugInFilter` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `ExtendedPlugInFilter.java` | Fields: 1 | Methods: 2

**Fields:**
- `public static final int KEEP_PREVIEW` = `16777216`

**Methods:**
- `public abstract int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public abstract void setNPasses(int)`

## `FFTCustomFilter`
- **Declaration**: `public class ij.plugin.filter.FFTCustomFilter` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `FFTCustomFilter.java` | Fields: 10 | Methods: 10
- **Key Strings**: `FHT`, `FFT Custom Filter`, `Spatial domain (non-FFT) image required`, `FFT.filter(imp,filter); //see Help/Examples/JavaScript/FFT Filter`, `Inverse transform`, `Setting brightness`, `Extracting brightness`, `FFT:`, `Filtering`, `FFT`

**Fields:**
- `private ij.ImagePlus imp`
- `private static int filterIndex`
- `private int slice`
- `private int stackSize`
- `private ij.process.ImageProcessor filter`
- `private static boolean processStack`
- `private boolean padded`
- `private int originalWidth`
- `private int originalHeight`
- `private java.awt.Rectangle rect`

**Methods:**
- `public FFTCustomFilter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void doInverseTransform(ij.process.FHT, ij.process.ImageProcessor)`
- `package ij.process.FHT newFHT(ij.process.ImageProcessor)`
- `package void showStatus(String)`
- `package void customFilter(ij.process.FHT)`
- `package ij.process.ImageProcessor getFilter()`
- `package ij.process.ImageProcessor resizeFilter(ij.process.ImageProcessor, int)`
- `package static static {}`

## `FFTFilter`
- **Declaration**: `public class ij.plugin.filter.FFTFilter` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `FFTFilter.java` | Fields: 16 | Methods: 9
- **Key Strings**: `FHT`, `FFT Filter`, `Spatial domain image required`, `Extracting brightness`, `Pad to`, `forward transform`, `Filter in frequency domain`, `Inverse transform`, `Crop and convert to original type`, `-filtered`

**Fields:**
- `private ij.ImagePlus imp`
- `private String arg`
- `private static int filterIndex`
- `private ij.process.FHT fht`
- `private int slice`
- `private int stackSize`
- `private static double filterLargeDia`
- `private static double filterSmallDia`
- `private static int choiceIndex`
- `private static String[] choices`
- `private static String choiceDia`
- `private static double toleranceDia`
- `private static boolean doScalingDia`
- `private static boolean saturateDia`
- `private static boolean displayFilter`
- `private static boolean processStack`

**Methods:**
- `public FFTFilter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void filter(ij.process.ImageProcessor)`
- `package void showStatus(String)`
- `public ij.process.ImageProcessor tileMirror(ij.process.ImageProcessor, int, int, int, int)`
- `package void filterLargeSmall(ij.process.ImageProcessor, double, double, int, double)`
- `package boolean showBandpassDialog(ij.ImagePlus)`
- `package static static {}`

## `Filler`
- **Declaration**: `public class ij.plugin.filter.Filler` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `Filler.java` | Fields: 6 | Methods: 14
- **Key Strings**: `draw`, `fill`, `command+b`, `ctrl+b`, `Draw rotated text by pressing`, `(Image>Overlay>Add Selection).`, `clear`, `Clear`, `Area selection required`, `label`

**Fields:**
- `package String arg`
- `package ij.gui.Roi roi`
- `package ij.ImagePlus imp`
- `package int sliceCount`
- `package ij.process.ImageProcessor mask`
- `package boolean isTextRoi`

**Methods:**
- `public Filler()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package boolean isLineSelection()`
- `package boolean isStraightLine()`
- `public void clear(ij.process.ImageProcessor)`
- `public void fill(ij.process.ImageProcessor)`
- `public void draw(ij.process.ImageProcessor)`
- `public void label(ij.process.ImageProcessor)`
- `package void drawParticleLabels(ij.process.ImageProcessor)`
- `package void drawLabel(ij.process.ImageProcessor)`
- `public void drawLabel(ij.ImagePlus, ij.process.ImageProcessor, int, java.awt.Rectangle)`
- `public synchronized void clearOutside(ij.process.ImageProcessor)`
- `public void makeMask(ij.process.ImageProcessor, java.awt.Rectangle)`

## `Filters`
- **Declaration**: `public class ij.plugin.filter.Filters` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Filters.java` | Fields: 6 | Methods: 5
- **Key Strings**: `invert`, `smooth`, `sharpen`, `edge`, `add`, `noise`, `Gaussian Noise`, `Standard Deviation:`, `noise.sd`

**Fields:**
- `private static double sd`
- `private String arg`
- `private ij.ImagePlus imp`
- `private int slice`
- `private boolean canceled`
- `private boolean noRoi`

**Methods:**
- `public Filters()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public static double getSD()`
- `package static static {}`

## `FractalBoxCounter`
- **Declaration**: `public class ij.plugin.filter.FractalBoxCounter` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `FractalBoxCounter.java` | Fields: 9 | Methods: 9
- **Key Strings**: `Fractal Box Counter`, `Box Sizes:`, `Black Background`, `8-bit binary image (0 and 255) required.`, `FindMargins`, `No non-backround pixels found.`, `D=`, `Plot`, `log (box size)`, `log (count)`

**Fields:**
- `package static String sizes`
- `package static boolean blackBackground`
- `package int[] boxSizes`
- `package float[] boxCountSums`
- `package int maxBoxSize`
- `package int[] counts`
- `package java.awt.Rectangle roi`
- `package int foreground`
- `package ij.ImagePlus imp`

**Methods:**
- `public FractalBoxCounter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public int[] s2ints(String)`
- `package boolean FindMargins(ij.process.ImageProcessor)`
- `package int count(int, ij.process.ImageProcessor)`
- `package double plot()`
- `package void doBoxCounts(ij.process.ImageProcessor)`
- `package static static {}`

## `GaussianBlur`
- **Declaration**: `public class ij.plugin.filter.GaussianBlur` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `GaussianBlur.java` | Fields: 12 | Methods: 25 | Inner classes: 1
- **Key Strings**: `radius=`, `sigma=`, `Sigma (Radius):`, `pixels`, `Scaled Units (`

**Fields:**
- `private static double sigmaS`
- `private static boolean sigmaScaledS`
- `private double sigma`
- `private boolean sigmaScaled`
- `private int flags`
- `private ij.ImagePlus imp`
- `private boolean hasScale`
- `private int nPasses`
- `private int nChannels`
- `private int pass`
- `private boolean noProgress`
- `private boolean calledAsPlugin`

**Methods:**
- `public GaussianBlur()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `public void run(ij.process.ImageProcessor)`
- `public boolean blur(ij.process.ImageProcessor, double)`
- `public void blurGaussian(ij.process.ImageProcessor, double)`
- `public void blurGaussian(ij.process.ImageProcessor, double, double, double)`
- `public void blurFloat(ij.process.FloatProcessor, double, double, double)`
- `public void blur1Direction(ij.process.FloatProcessor, double, double, boolean, int)`
- `private static final void downscaleLine(float[], float[], float[], int, int, int, int, int, int)`
- `private static final float[] makeDownscaleKernel(int)`
- `private static final void upscaleLine(float[], float[], float[], int, int, int, int, int, int)`
- `private static final float[] makeUpscaleKernel(int)`
- `private static final void convolveLine(float[], float[], float[][], int, int, int, int, int, int)`
- `public float[][] makeGaussianKernel(double, double, int)`
- `public static void resetOutOfRoi(ij.process.ImageProcessor, int)`
- `private void showProgress(double)`
- `public void showProgress(boolean)`
- `package static synthetic void access$000(ij.plugin.filter.GaussianBlur, double)`
- `package static synthetic void access$100(float[], float[], float[], int, int, int, int, int, int)`
- `package static synthetic void access$200(float[], float[], float[][], int, int, int, int, int, int)`
- `package static synthetic void access$300(float[], float[], float[], int, int, int, int, int, int)`
- `package static static {}`

### `GaussianBlur$1`
- **Declaration**: `class ij.plugin.filter.GaussianBlur$1` implements `java.util.concurrent.Callable`
- **Meta**: Java classfile v52.0 | Source: `GaussianBlur.java` | Fields: 22 | Methods: 3

**Fields:**
- `package final synthetic java.util.concurrent.atomic.AtomicInteger val$nextLine`
- `package final synthetic int val$lineTo`
- `package final synthetic int val$lineInc`
- `package final synthetic java.util.concurrent.atomic.AtomicLong val$lastShowProgressTime`
- `package final synthetic int val$lineFrom`
- `package final synthetic boolean val$doDownscaling`
- `package final synthetic float[] val$pixels`
- `package final synthetic float[] val$cache1`
- `package final synthetic float[] val$downscaleKernel`
- `package final synthetic int val$reduceBy`
- `package final synthetic int val$unscaled0`
- `package final synthetic int val$length`
- `package final synthetic int val$pointInc`
- `package final synthetic int val$newLength`
- `package final synthetic float[] val$cache2`
- `package final synthetic float[][] val$gaussKernel`
- `package final synthetic float[] val$upscaleKernel`
- `package final synthetic int val$writeFrom`
- `package final synthetic int val$writeTo`
- `package final synthetic int val$readFrom`
- `package final synthetic int val$readTo`
- `package final synthetic ij.plugin.filter.GaussianBlur this$0`

**Methods:**
- `package GaussianBlur$1(ij.plugin.filter.GaussianBlur, java.util.concurrent.atomic.AtomicInteger, int, int, java.util.concurrent.atomic.AtomicLong, int, boolean, float[], float[], float[], int, int, int, int, int, float[], float[][], float[], int, int, int, int)`
- `public final Void call()`
- `public bridge synthetic Object call() throws Exception`


## `ImageMath`
- **Declaration**: `public class ij.plugin.filter.ImageMath` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `ImageMath.java` | Fields: 31 | Methods: 17
- **Key Strings**: `add`, `sub`, `mul`, `div`, `and`, `Binary number required`, `or`, `xor`, `min`, `max`

**Fields:**
- `public static final String MACRO_KEY` = `"math.macro"`
- `private int flags`
- `private String arg`
- `private ij.ImagePlus imp`
- `private boolean canceled`
- `private double lower`
- `private double upper`
- `private String macro2`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private ij.gui.GenericDialog gd`
- `private static double defaultAddValue`
- `private static double defaultMulValue`
- `private static double defaultMinValue`
- `private static double defaultMaxValue`
- `private static String defaultAndValue`
- `private static double defaultGammaValue`
- `private static String defaultMacro`
- `private static double lastAddValue`
- `private static double lastMulValue`
- `private static double lastMinValue`
- `private static double lastMaxValue`
- `private static String lastAndValue`
- `private static double lastGammaValue`
- `private static String lastMacro`
- `private double addValue`
- `private double mulValue`
- `private double minValue`
- `private double maxValue`
- `private String andValue`
- `private double gammaValue`
- `private String macro`

**Methods:**
- `public ImageMath()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package boolean previewing()`
- `package void getValue(String, String, double, int)`
- `package void getBinaryValue(String, String, String)`
- `package void getGammaValue(double)`
- `package void setBackgroundToNaN(ij.process.ImageProcessor)`
- `private void applyMacro(ij.process.ImageProcessor)`
- `public static void applyMacro(ij.process.ImageProcessor, String, boolean)`
- `private static final double getD(int, int)`
- `private static final double getA(int, int)`
- `package void getMacro(String)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `package static static {}`

## `ImageProperties`
- **Declaration**: `public class ij.plugin.filter.ImageProperties` implements `ij.plugin.filter.PlugInFilter`, `java.awt.event.TextListener`
- **Meta**: Java classfile v52.0 | Source: `ImageProperties.java` | Fields: 26 | Methods: 9
- **Key Strings**: `depth=`, `slices=`, `interval=`, `frame=`, `unit=`, `CompositeProjection`, `Min`, `min`, `Max`, `max`

**Fields:**
- `private final String SAME` = `"-"`
- `package ij.ImagePlus imp`
- `package static final int NANOMETER` = `0`
- `package static final int MICROMETER` = `1`
- `package static final int MILLIMETER` = `2`
- `package static final int CENTIMETER` = `3`
- `package static final int METER` = `4`
- `package static final int KILOMETER` = `5`
- `package static final int INCH` = `6`
- `package static final int FOOT` = `7`
- `package static final int MILE` = `8`
- `package static final int PIXEL` = `9`
- `package static final int OTHER_UNIT` = `10`
- `package int oldUnitIndex`
- `package double oldUnitsPerCm`
- `package java.util.Vector nfields`
- `package java.util.Vector sfields`
- `package boolean duplicatePixelWidth`
- `package String calUnit`
- `package double calPixelWidth`
- `package double calPixelHeight`
- `package double calPixelDepth`
- `package java.awt.TextField pixelWidthField`
- `package java.awt.TextField pixelHeightField`
- `package java.awt.TextField pixelDepthField`
- `package int textChangedCount`

**Methods:**
- `public ImageProperties()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void showDialog(ij.ImagePlus)`
- `package String validateInterval(String)`
- `package double getNewScale(String, double)`
- `package static int getUnitIndex(String)`
- `package static double getUnitsPerCm(int)`
- `public void textValueChanged(java.awt.event.TextEvent)`

## `Info`
- **Declaration**: `public class ij.plugin.filter.Info` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Info.java` | Fields: 1 | Methods: 4 | **@Deprecated**

**Fields:**
- `private ij.ImagePlus imp`

**Methods:**
- `public Info()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public String getImageInfo(ij.ImagePlus, ij.process.ImageProcessor)`

## `LineGraphAnalyzer`
- **Declaration**: `public class ij.plugin.filter.LineGraphAnalyzer` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `LineGraphAnalyzer.java` | Fields: 3 | Methods: 6 | Inner classes: 1
- **Key Strings**: `X (`, `Y (`, `Line Graph`

**Fields:**
- `package static final int MAX_EXTRAPOLATE` = `10`
- `package static final int MAX_Y_JUMP` = `10`
- `package ij.ImagePlus imp`

**Methods:**
- `public LineGraphAnalyzer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public void analyze(ij.ImagePlus)`
- `package void addPoint(java.util.ArrayList, ij.util.FloatArray, ij.util.FloatArray, int, int, float, float)`
- `package float extrapolated(ij.util.FloatArray, int, ij.plugin.filter.LineGraphAnalyzer$Extrapolator)`

### `LineGraphAnalyzer$Extrapolator`
- **Declaration**: `class ij.plugin.filter.LineGraphAnalyzer$Extrapolator`
- **Meta**: Java classfile v52.0 | Source: `LineGraphAnalyzer.java` | Fields: 8 | Methods: 4

**Fields:**
- `package int counter`
- `package double sumX`
- `package double sumY`
- `package double sumXY`
- `package double sumX2`
- `package double firstX`
- `package double firstY`
- `package final synthetic ij.plugin.filter.LineGraphAnalyzer this$0`

**Methods:**
- `package LineGraphAnalyzer$Extrapolator(ij.plugin.filter.LineGraphAnalyzer)`
- `public void clear()`
- `public void add(double, double)`
- `public double extrapolate(double)`


## `LutApplier`
- **Declaration**: `public class ij.plugin.filter.LutApplier` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `LutApplier.java` | Fields: 4 | Methods: 6
- **Key Strings**: `ij.plugin.Thresholder`, `skip`, `Apply LUT`, `Update Entire Stack?`, `Apply brightness and contrast settings\nto all`, `slices in the stack?\n \nNOTE: There is no Undo for this operation.`

**Fields:**
- `package ij.ImagePlus imp`
- `package int min`
- `package int max`
- `package boolean canceled`

**Methods:**
- `public LutApplier()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void apply(ij.ImagePlus, ij.process.ImageProcessor)`
- `private void resetContrastAdjuster()`
- `package void applyRGBStack(ij.ImagePlus)`

## `LutViewer`
- **Declaration**: `public class ij.plugin.filter.LutViewer` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `LutViewer.java` | Fields: 2 | Methods: 3
- **Key Strings**: `RGB images do not have LUTs.`, `SansSerif`, `255`, `Look-Up Table`

**Fields:**
- `private double guiScale`
- `private ij.ImagePlus imp`

**Methods:**
- `public LutViewer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`

## `LutWindow`
- **Declaration**: `class ij.plugin.filter.LutWindow` extends `ij.gui.ImageWindow` implements `java.awt.event.ActionListener`
- **Meta**: Java classfile v52.0 | Source: `LutViewer.java` | Fields: 2 | Methods: 4
- **Key Strings**: `List...`, `Index`, `Red`, `Green`, `Blue`, `LUT`

**Fields:**
- `private java.awt.Button button`
- `private ij.process.ImageProcessor ip`

**Methods:**
- `package LutWindow(ij.ImagePlus, ij.gui.ImageCanvas, ij.process.ImageProcessor)`
- `package void addPanel()`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package void list(ij.process.ImageProcessor)`

## `MaximumFinder`
- **Declaration**: `public class ij.plugin.filter.MaximumFinder` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `MaximumFinder.java` | Fields: 43 | Methods: 33
- **Key Strings**: `noise=`, `prominence=`, `Gray Value`, `Prominence >`, `Strict`, `Exclude edge maxima`, `Above lower threshold`, `Light background`, `Output type:`, `Preview point selection`

**Fields:**
- `private static double tolerance`
- `private static boolean strict`
- `public static final int SINGLE_POINTS` = `0`
- `public static final int IN_TOLERANCE` = `1`
- `public static final int SEGMENTED` = `2`
- `public static final int POINT_SELECTION` = `3`
- `public static final int LIST` = `4`
- `public static final int COUNT` = `5`
- `private static int outputType`
- `private static int dialogOutputType`
- `package static final String[] outputTypeNames`
- `private static boolean excludeOnEdges`
- `private static boolean useMinThreshold`
- `private static boolean lightBackground`
- `private boolean oldMacro`
- `private ij.ImagePlus imp`
- `private int flags`
- `private boolean thresholded`
- `private boolean roiSaved`
- `private boolean previewing`
- `private java.util.Vector checkboxes`
- `private boolean thresholdWarningShown`
- `private java.awt.Label messageArea`
- `private double progressDone`
- `private int nPasses`
- `private int width`
- `private int height`
- `private int intEncodeXMask`
- `private int intEncodeYMask`
- `private int intEncodeShift`
- `private int[] dirOffset`
- `private java.awt.Polygon xyCoordinates`
- `package static final int[] DIR_X_OFFSET`
- `package static final int[] DIR_Y_OFFSET`
- `package static final byte MAXIMUM` = `1`
- `package static final byte LISTED` = `2`
- `package static final byte PROCESSED` = `4`
- `package static final byte MAX_AREA` = `8`
- `package static final byte EQUAL` = `16`
- `package static final byte MAX_POINT` = `32`
- `package static final byte ELIMINATED` = `64`
- `package static final byte[] outputTypeMasks`
- `package static final float SQRT2` = `1.4142135381698608`

**Methods:**
- `public MaximumFinder()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `public void run(ij.process.ImageProcessor)`
- `public java.awt.Polygon getMaxima(ij.process.ImageProcessor, double, boolean)`
- `public java.awt.Polygon getMaxima(ij.process.ImageProcessor, double, boolean, boolean)`
- `public static int[] findMaxima(double[], double, int)`
- `public static int[] findMaxima(double[], double, boolean)`
- `public static int[] findMinima(double[], double, boolean)`
- `public static int[] findMinima(double[], double, int)`
- `public ij.process.ByteProcessor findMaxima(ij.process.ImageProcessor, double, int, boolean)`
- `public ij.process.ByteProcessor findMaxima(ij.process.ImageProcessor, double, double, int, boolean, boolean)`
- `public ij.process.ByteProcessor findMaxima(ij.process.ImageProcessor, double, boolean, double, int, boolean, boolean)`
- `package long[] getSortedMaxPoints(ij.process.ImageProcessor, ij.process.ByteProcessor, boolean, boolean, float, float, double)`
- `package void analyzeAndMarkMaxima(ij.process.ImageProcessor, ij.process.ByteProcessor, long[], boolean, boolean, float, double, boolean, int, float)`
- `package ij.process.ByteProcessor make8bit(ij.process.ImageProcessor, ij.process.ByteProcessor, boolean, float, float, double)`
- `package float trueEdmHeight(int, int, ij.process.ImageProcessor)`
- `package void cleanupMaxima(ij.process.ByteProcessor, ij.process.ByteProcessor, long[])`
- `package void cleanupExtraLines(ij.process.ImageProcessor)`
- `package void removeLineFrom(byte[], int, int)`
- `package int nRadii(byte[], int, int)`
- `private void watershedPostProcess(ij.process.ImageProcessor)`
- `package void deleteEdgeParticles(ij.process.ByteProcessor, ij.process.ByteProcessor)`
- `package void deleteParticle(int, int, ij.process.ByteProcessor, ij.gui.Wand)`
- `private boolean watershedSegment(ij.process.ByteProcessor)`
- `private int processLevel(int, ij.process.ImageProcessor, int[], int, int, int[], int[])`
- `private int[] makeFateTable()`
- `package void makeDirectionOffsets(ij.process.ImageProcessor)`
- `package boolean isWithin(int, int, int)`
- `private void addProgress(double)`
- `package static static {}`

## `ParticleAnalyzer`
- **Declaration**: `public class ij.plugin.filter.ParticleAnalyzer` implements `ij.plugin.filter.PlugInFilter`, `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `ParticleAnalyzer.java` | Fields: 127 | Methods: 38
- **Key Strings**: `Particle Analyzer`, `RGB images must be thresholded using\nImage>Adjust>Color Threshold.`, `Mask`, `in_situ`, `record`, `four`, `Analyze Particles`, `^2`, `Size (`, `):`

**Fields:**
- `public static final int SHOW_RESULTS` = `1`
- `public static final int SHOW_SUMMARY` = `2`
- `public static final int SHOW_OUTLINES` = `4`
- `public static final int EXCLUDE_EDGE_PARTICLES` = `8`
- `public static final int SHOW_ROI_MASKS` = `16`
- `public static final int SHOW_PROGRESS` = `32`
- `public static final int CLEAR_WORKSHEET` = `64`
- `public static final int RECORD_STARTS` = `128`
- `public static final int DISPLAY_SUMMARY` = `256`
- `public static final int SHOW_NONE` = `512`
- `public static final int INCLUDE_HOLES` = `1024`
- `public static final int ADD_TO_MANAGER` = `2048`
- `public static final int SHOW_MASKS` = `4096`
- `public static final int FOUR_CONNECTED` = `8192`
- `public static final int IN_SITU_SHOW` = `16384`
- `public static final int SHOW_OVERLAY_OUTLINES` = `32768`
- `public static final int SHOW_OVERLAY_MASKS` = `65536`
- `public static final int COMPOSITE_ROIS` = `131072`
- `public static final int OVERLAY` = `262144`
- `package static final String OPTIONS` = `"ap.options"`
- `package static final int BYTE` = `0`
- `package static final int SHORT` = `1`
- `package static final int FLOAT` = `2`
- `package static final int RGB` = `3`
- `package static final double DEFAULT_MIN_SIZE` = `0.0`
- `package static final double DEFAULT_MAX_SIZE` = `inf`
- `private static double staticMinSize`
- `private static double staticMaxSize`
- `private static boolean pixelUnits`
- `private static int staticOptions`
- `private static String[] showStrings`
- `private static String[] showStrings2`
- `private static int[] showStringOrder`
- `private static double staticMinCircularity`
- `private static double staticMaxCircularity`
- `protected static final int NOTHING` = `0`
- `protected static final int OUTLINES` = `1`
- `protected static final int BARE_OUTLINES` = `2`
- `protected static final int ELLIPSES` = `3`
- `protected static final int MASKS` = `4`
- `protected static final int ROI_MASKS` = `5`
- `protected static final int OVERLAY_OUTLINES` = `6`
- `protected static final int OVERLAY_MASKS` = `7`
- `protected static int staticShowChoice`
- `protected ij.ImagePlus imp`
- `protected ij.measure.ResultsTable rt`
- `protected ij.plugin.filter.Analyzer analyzer`
- `protected int slice`
- `protected boolean processStack`
- `protected boolean showResults`
- `protected boolean excludeEdgeParticles`
- `protected boolean showSizeDistribution`
- `protected boolean resetCounter`
- `protected boolean showProgress`
- `protected boolean recordStarts`
- `protected boolean displaySummary`
- `protected boolean floodFill`
- `protected boolean addToManager`
- `protected boolean inSituShow`
- `protected boolean compositeRois`
- `protected boolean showOverlay`
- `private boolean showResultsTable`
- `private boolean showSummaryTable`
- `private double level1`
- `private double level2`
- `private double minSize`
- `private double maxSize`
- `private double minCircularity`
- `private double maxCircularity`
- `private int showChoice`
- `private int options`
- `private int measurements`
- `private ij.measure.Calibration calibration`
- `private String arg`
- `private double fillColor`
- `private boolean thresholdingLUT`
- `private ij.process.ImageProcessor drawIP`
- `private int width`
- `private int height`
- `private boolean canceled`
- `private ij.ImageStack outlines`
- `private java.awt.image.IndexColorModel customLut`
- `private int particleCount`
- `private int maxParticleCount`
- `private int totalCount`
- `private ij.measure.ResultsTable summaryTable`
- `private ij.gui.Wand wand`
- `private int imageType`
- `private int imageType2`
- `private boolean roiNeedsImage`
- `private int minX`
- `private int maxX`
- `private int minY`
- `private int maxY`
- `private ij.ImagePlus redirectImp`
- `private ij.process.ImageProcessor redirectIP`
- `private ij.process.PolygonFiller pf`
- `private ij.gui.Roi saveRoi`
- `private int saveSlice`
- `private int beginningCount`
- `private java.awt.Rectangle r`
- `private ij.process.ImageProcessor mask`
- `private double totalArea`
- `private ij.process.FloodFiller ff`
- `private ij.gui.Roi exclusionRoi`
- `private ij.plugin.frame.RoiManager roiManager`
- `private static ij.plugin.frame.RoiManager staticRoiManager`
- `private static ij.measure.ResultsTable staticResultsTable`
- `private static ij.measure.ResultsTable staticSummaryTable`
- `private ij.ImagePlus outputImage`
- `private boolean hideOutputImage`
- `private int roiType`
- `private int wandMode`
- `private ij.gui.Overlay overlay`
- `package boolean blackBackground`
- `private static int defaultFontSize`
- `private static int nextFontSize`
- `private static java.awt.Color defaultFontColor`
- `private static java.awt.Color nextFontColor`
- `private static int nextLineWidth`
- `private int fontSize`
- `private java.awt.Color fontColor`
- `private int lineWidth`
- `private boolean noThreshold`
- `private boolean calledByPlugin`
- `private boolean hyperstack`
- `private static ij.process.LUT glasbeyLut`

**Methods:**
- `public ParticleAnalyzer(int, int, ij.measure.ResultsTable, double, double, double, double)`
- `public ParticleAnalyzer(int, int, ij.measure.ResultsTable, double, double)`
- `public ParticleAnalyzer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public boolean showDialog()`
- `private boolean isThresholdedRGB(ij.ImagePlus)`
- `package boolean updateMacroOptions()`
- `public boolean analyze(ij.ImagePlus)`
- `public boolean analyze(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void updateSliceSummary()`
- `package void addMeans(int)`
- `private void addMean(int, int)`
- `package boolean eraseOutsideRoi(ij.process.ImageProcessor, java.awt.Rectangle, ij.process.ImageProcessor)`
- `package boolean setThresholdLevels(ij.ImagePlus, ij.process.ImageProcessor)`
- `package void analyzeParticle(int, int, ij.ImagePlus, ij.process.ImageProcessor)`
- `package ij.process.ImageStatistics getStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `protected void saveResults(ij.process.ImageStatistics, ij.gui.Roi)`
- `private void addToRoiManager(ij.gui.Roi, ij.process.ImageProcessor, int)`
- `protected void drawParticle(ij.process.ImageProcessor, ij.gui.Roi, ij.process.ImageStatistics, ij.process.ImageProcessor)`
- `package void drawFilledParticle(ij.process.ImageProcessor, ij.gui.Roi, ij.process.ImageProcessor)`
- `package void drawOutline(ij.process.ImageProcessor, ij.gui.Roi, ij.process.ImageProcessor, int)`
- `private static java.awt.Color getMaskColor(int)`
- `package void drawEllipse(ij.process.ImageProcessor, ij.process.ImageStatistics, int)`
- `package void drawRoiFilledParticle(ij.process.ImageProcessor, ij.gui.Roi, ij.process.ImageProcessor, int)`
- `package void showResults()`
- `public ij.ImagePlus getOutputImage()`
- `public void setHideOutputImage(boolean)`
- `public static void setFontSize(int)`
- `public static void setFontColor(String)`
- `public static void setLineWidth(int)`
- `public static void setRoiManager(ij.plugin.frame.RoiManager)`
- `public static void setResultsTable(ij.measure.ResultsTable)`
- `public static void setSummaryTable(ij.measure.ResultsTable)`
- `package int getColumnID(String)`
- `package void makeCustomLut()`
- `public static void savePreferences(java.util.Properties)`
- `package static static {}`

## `PlugInFilter`
- **Declaration**: `public interface ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `PlugInFilter.java` | Fields: 21 | Methods: 2

**Fields:**
- `public static final int DOES_8G` = `1`
- `public static final int DOES_8C` = `2`
- `public static final int DOES_16` = `4`
- `public static final int DOES_32` = `8`
- `public static final int DOES_RGB` = `16`
- `public static final int DOES_ALL` = `31`
- `public static final int DOES_STACKS` = `32`
- `public static final int SUPPORTS_MASKING` = `64`
- `public static final int NO_CHANGES` = `128`
- `public static final int NO_UNDO` = `256`
- `public static final int NO_IMAGE_REQUIRED` = `512`
- `public static final int ROI_REQUIRED` = `1024`
- `public static final int STACK_REQUIRED` = `2048`
- `public static final int DONE` = `4096`
- `public static final int CONVERT_TO_FLOAT` = `8192`
- `public static final int SNAPSHOT` = `16384`
- `public static final int PARALLELIZE_STACKS` = `32768`
- `public static final int FINAL_PROCESSING` = `65536`
- `public static final int KEEP_THRESHOLD` = `131072`
- `public static final int PARALLELIZE_IMAGES` = `262144`
- `public static final int NO_UNDO_RESET` = `524288`

**Methods:**
- `public abstract int setup(String, ij.ImagePlus)`
- `public abstract void run(ij.process.ImageProcessor)`

## `PlugInFilterRunner`
- **Declaration**: `public class ij.plugin.filter.PlugInFilterRunner` implements `Runnable`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `PlugInFilterRunner.java` | Fields: 21 | Methods: 18
- **Key Strings**: `Macro canceled`, `B&C`, `final`, `INTERRUPTED`, `using threads:`, `processing channel:`, `starting thread:`, `main thread`, `This command requires a selection`, `This command requires a stack`

**Fields:**
- `private String command`
- `private Object theFilter`
- `private ij.ImagePlus imp`
- `private int flags`
- `private ij.gui.Overlay originalOverlay`
- `private boolean previewCheckboxOn`
- `private boolean bgPreviewOn`
- `private boolean bgKeepPreview`
- `private Thread previewThread`
- `private ij.gui.GenericDialog gd`
- `private java.awt.Checkbox previewCheckbox`
- `private long previewTime`
- `private boolean ipChanged`
- `private int processedAsPreview`
- `private Object snapshotPixels`
- `private java.util.Hashtable slicesForThread`
- `private java.util.Hashtable roisForThread`
- `package java.util.Hashtable sliceForThread`
- `private int nPasses`
- `private int pass`
- `private boolean doStack`

**Methods:**
- `public PlugInFilterRunner(Object, String, String)`
- `private void processStack(int, int)`
- `private void prepareProcessor(ij.process.ImageProcessor, ij.ImagePlus)`
- `private void processOneImage(ij.process.ImageProcessor, ij.process.FloatProcessor, Object)`
- `private void processImageUsingThreads(ij.process.ImageProcessor, ij.process.FloatProcessor, Object)`
- `private void processChannelUsingThreads(ij.process.ImageProcessor)`
- `package ij.process.ImageProcessor duplicateProcessor(ij.process.ImageProcessor, java.awt.Rectangle)`
- `package void interruptRoiThreads(java.util.Hashtable)`
- `private boolean checkImagePlus(ij.ImagePlus, int, String)`
- `package static void wrongType(int, String)`
- `private void announceSliceNumber(int)`
- `public int getSliceNumber()`
- `public void run()`
- `private void runPreview()`
- `private void killPreview()`
- `private void waitForPreviewDone()`
- `public void setDialog(ij.gui.GenericDialog)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`

## `Printer`
- **Declaration**: `public class ij.plugin.filter.Printer` implements `ij.plugin.filter.PlugInFilter`, `java.awt.print.Printable`
- **Meta**: Java classfile v52.0 | Source: `Printer.java` | Fields: 9 | Methods: 7
- **Key Strings**: `setup`, `Page Setup`, `Scale:`, `Draw border`, `Center on page`, `Print title`, `Selection only`, `Rotate 90°`, `Print_actual size`, `OK`

**Fields:**
- `private ij.ImagePlus imp`
- `private static double scaling`
- `private static boolean drawBorder`
- `private static boolean center`
- `private static boolean label`
- `private static boolean printSelection`
- `private static boolean rotate`
- `private static boolean actualSize`
- `private static int fontSize`

**Methods:**
- `public Printer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void pageSetup()`
- `package void print(ij.ImagePlus)`
- `public int print(java.awt.Graphics, java.awt.print.PageFormat, int)`
- `package static static {}`

## `RGBStackSplitter`
- **Declaration**: `public class ij.plugin.filter.RGBStackSplitter` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `RGBStackSplitter.java` | Fields: 4 | Methods: 5

**Fields:**
- `package ij.ImagePlus imp`
- `public ij.ImageStack red`
- `public ij.ImageStack green`
- `public ij.ImageStack blue`

**Methods:**
- `public RGBStackSplitter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public void split(ij.ImagePlus)`
- `public void split(ij.ImageStack, boolean)`

## `RankFilters`
- **Declaration**: `public class ij.plugin.filter.RankFilters` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `RankFilters.java` | Fields: 36 | Methods: 36 | Inner classes: 1
- **Key Strings**: `bs.background`, `mean`, `min`, `max`, `variance`, `median`, `outliers`, `despeckle`, `tophat`, `nan`

**Fields:**
- `public static final int MEAN` = `0`
- `public static final int MIN` = `1`
- `public static final int MAX` = `2`
- `public static final int VARIANCE` = `3`
- `public static final int MEDIAN` = `4`
- `public static final int OUTLIERS` = `5`
- `public static final int DESPECKLE` = `6`
- `public static final int REMOVE_NAN` = `7`
- `public static final int OPEN` = `8`
- `public static final int CLOSE` = `9`
- `public static final int TOP_HAT` = `10`
- `public static final int BRIGHT_OUTLIERS` = `0`
- `public static final int DARK_OUTLIERS` = `1`
- `private static final String[] outlierStrings`
- `private static int HIGHEST_FILTER`
- `private int filterType`
- `private double radius`
- `private double threshold`
- `private int whichOutliers`
- `private boolean lightBackground`
- `private boolean dontSubtract`
- `private static double[] lastRadius`
- `private static double lastThreshold`
- `private static int lastWhichOutliers`
- `private static boolean lastLightBackground`
- `private static boolean lastDontSubtract`
- `package int flags`
- `private ij.ImagePlus imp`
- `private int nPasses`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private int pass`
- `private boolean previewing`
- `private int numThreads`
- `private java.util.concurrent.atomic.AtomicInteger highestYinCache`
- `private java.util.concurrent.atomic.AtomicInteger nThreadsWaiting`
- `private java.util.concurrent.atomic.AtomicBoolean copyingToCache`

**Methods:**
- `public RankFilters()`
- `private boolean isMultiStepFilter(int)`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void run(ij.process.ImageProcessor)`
- `public void rank(ij.process.ImageProcessor, double, int)`
- `public void rank(ij.process.ImageProcessor, double, int, int, float)`
- `public void rank(ij.process.ImageProcessor, double, int, int, float, boolean, boolean)`
- `private void doFiltering(ij.process.ImageProcessor, int[], int, float, float, int, java.util.concurrent.atomic.AtomicInteger)`
- `private void doFiltering(ij.process.ImageProcessor, int[], float[], int, int, int, float, float, int, java.util.concurrent.atomic.AtomicIntegerArray, int, java.util.concurrent.atomic.AtomicInteger)`
- `private int arrayMinNonNegative(java.util.concurrent.atomic.AtomicIntegerArray)`
- `private void filterLine(float[], int, float[], int[], int, int, java.awt.Rectangle, int, double[], float[], float[], float, float, boolean, int, boolean, boolean, boolean, boolean, float)`
- `private static void readLineToCacheOrPad(Object, int, int, int, int, int, float[], int, int, int, int, int, int, int)`
- `private static void readLineToCache(Object, int, int, int, float[], int, int, int, int)`
- `private static void writeLineToPixels(float[], Object, int, int, int)`
- `private static float getAreaMax(float[], int, int[], int, float, float)`
- `private static float getSideMax(float[], int, int[], boolean, float)`
- `private static void getAreaSums(float[], int, int[], double[])`
- `private static void addSideSums(float[], int, int[], double[])`
- `private static float getMedian(float[], int, int[], float[], float[], int, float)`
- `private static float getNaNAwareMedian(float[], int, int[], float[], float[], int, float)`
- `public static final float findNthLowestNumber(float[], int, int)`
- `private void resetRoiBoundary(ij.process.ImageProcessor, java.awt.Rectangle, java.awt.Rectangle)`
- `public void makeKernel(double)`
- `private void setDisplayRange(ij.process.ImageProcessor)`
- `protected int[] makeLineRadii(double)`
- `private int kHeight(int[])`
- `private int kRadius(int[])`
- `private int kNPoints(int[])`
- `private int[] makeCachePointers(int[], int)`
- `package void showMasks()`
- `public void setNPasses(int)`
- `private void showProgress(double, boolean)`
- `package static synthetic void access$000(ij.plugin.filter.RankFilters, ij.process.ImageProcessor, int[], float[], int, int, int, float, float, int, java.util.concurrent.atomic.AtomicIntegerArray, int, java.util.concurrent.atomic.AtomicInteger)`
- `package static static {}`

### `RankFilters$1`
- **Declaration**: `class ij.plugin.filter.RankFilters$1` implements `java.util.concurrent.Callable`
- **Meta**: Java classfile v52.0 | Source: `RankFilters.java` | Fields: 13 | Methods: 3

**Fields:**
- `package final synthetic ij.process.ImageProcessor val$ip`
- `package final synthetic int[] val$lineRadii`
- `package final synthetic float[] val$cache`
- `package final synthetic int val$cacheWidth`
- `package final synthetic int val$cacheHeight`
- `package final synthetic int val$filterType`
- `package final synthetic float val$minMaxOutliersSign`
- `package final synthetic float val$threshold`
- `package final synthetic int val$colorChannel`
- `package final synthetic java.util.concurrent.atomic.AtomicIntegerArray val$yForThread`
- `package final synthetic int val$threadNumber`
- `package final synthetic java.util.concurrent.atomic.AtomicInteger val$nextY`
- `package final synthetic ij.plugin.filter.RankFilters this$0`

**Methods:**
- `package RankFilters$1(ij.plugin.filter.RankFilters, ij.process.ImageProcessor, int[], float[], int, int, int, float, float, int, java.util.concurrent.atomic.AtomicIntegerArray, int, java.util.concurrent.atomic.AtomicInteger)`
- `public final Void call()`
- `public bridge synthetic Object call() throws Exception`


## `RoiWriter`
- **Declaration**: `public class ij.plugin.filter.RoiWriter` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `RoiWriter.java` | Fields: 1 | Methods: 4
- **Key Strings**: `ROI Writer`, `ROI required`, `Save Selection...`, `.roi`

**Fields:**
- `package ij.ImagePlus imp`

**Methods:**
- `public RoiWriter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public void saveRoi(ij.ImagePlus) throws java.io.IOException`

## `RollingBall`
- **Declaration**: `class ij.plugin.filter.RollingBall`
- **Meta**: Java classfile v52.0 | Source: `BackgroundSubtracter.java` | Fields: 3 | Methods: 2

**Fields:**
- `package float[] data`
- `package int width`
- `package int shrinkFactor`

**Methods:**
- `package RollingBall(double)`
- `package void buildRollingBall(double, int)`

## `Rotator`
- **Declaration**: `public class ij.plugin.filter.Rotator` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `Rotator.java` | Fields: 16 | Methods: 10
- **Key Strings**: `This image has an overlay so the\nselection will be removed.`, `Rotator`, `\|GRID\|`, `Select All`, `Rotate...`, `angle=`, `Rotate: Enlarging...`, `Canvas Size...`, `width=`, `height=`

**Fields:**
- `public static final String GRID` = `"|GRID|"`
- `private int flags`
- `private static double angle`
- `private static boolean fillWithBackground`
- `private static boolean enlarge`
- `private static int gridLines`
- `private ij.ImagePlus imp`
- `private int bitDepth`
- `private boolean canEnlarge`
- `private boolean isEnlarged`
- `private ij.gui.GenericDialog gd`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private String[] methods`
- `private static int interpolationMethod`
- `private ij.gui.Overlay overlay`
- `private boolean done`

**Methods:**
- `public Rotator()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package void enlargeCanvas()`
- `package void drawGridLines(int)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public static double getAngle()`
- `public void setNPasses(int)`
- `package static static {}`

## `SaltAndPepper`
- **Declaration**: `public class ij.plugin.filter.SaltAndPepper` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `SaltAndPepper.java` | Fields: 1 | Methods: 5

**Fields:**
- `package java.util.Random r`

**Methods:**
- `public SaltAndPepper()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public int rand(int, int)`
- `public void add(ij.process.ImageProcessor, double)`

## `ScaleDialog`
- **Declaration**: `public class ij.plugin.filter.ScaleDialog` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `ScaleDialog.java` | Fields: 1 | Methods: 4
- **Key Strings**: `pixel`, `0.00`, `<no scale>`, `pixels/`, `Set Scale`, `Distance in pixels:`, `Known distance:`, `Pixel aspect ratio:`, `Unit of length:`, `Global`

**Fields:**
- `private ij.ImagePlus imp`

**Methods:**
- `public ScaleDialog()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `package java.awt.Panel makeButtonPanel(ij.plugin.filter.SetScaleDialog)`

## `SetScaleDialog`
- **Declaration**: `class ij.plugin.filter.SetScaleDialog` extends `ij.gui.GenericDialog`
- **Meta**: Java classfile v52.0 | Source: `ScaleDialog.java` | Fields: 5 | Methods: 5
- **Key Strings**: `<no scale>`, `pixel`, `Pixel`, `unit`, `pixel/`, `pixels/`, `0.00`, `1.0`, `imp.removeScale();`, `Image.removeScale`

**Fields:**
- `package static final String NO_SCALE` = `"<no scale>"`
- `package String initialScale`
- `package java.awt.Button unscaleButton`
- `package String length`
- `package boolean scaleChanged`

**Methods:**
- `public SetScaleDialog(String, String, String)`
- `protected void setup()`
- `public void textValueChanged(java.awt.event.TextEvent)`
- `public void actionPerformed(java.awt.event.ActionEvent)`
- `package void setScale(String)`

## `Shadows`
- **Declaration**: `public class ij.plugin.filter.Shadows` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Shadows.java` | Fields: 2 | Methods: 12
- **Key Strings**: `demo`, `Shadows Demo does not work with stacks.`, `north`, `northeast`, `east`, `southeast`, `south`, `southwest`, `west`, `northwest`

**Fields:**
- `package String arg`
- `package ij.ImagePlus imp`

**Methods:**
- `public Shadows()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `private static void update(ij.ImagePlus, ij.process.ImageProcessor, int, int)`
- `public void north(ij.process.ImageProcessor)`
- `public void south(ij.process.ImageProcessor)`
- `public void east(ij.process.ImageProcessor)`
- `public void west(ij.process.ImageProcessor)`
- `public void northwest(ij.process.ImageProcessor)`
- `public void southeast(ij.process.ImageProcessor)`
- `public void northeast(ij.process.ImageProcessor)`
- `public void southwest(ij.process.ImageProcessor)`

## `StackLabeler`
- **Declaration**: `public class ij.plugin.filter.StackLabeler` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `StackLabeler.java` | Fields: 31 | Methods: 14
- **Key Strings**: `interval=0`, `format=`, `slice=`, `range=`, `Label Stacks`, `Format:`, `Starting value:`, `Interval:`, `X location:`, `Y location:`

**Fields:**
- `private static final String[] formats`
- `private static final int NUMBER` = `0`
- `private static final int ZERO_PADDED_NUMBER` = `1`
- `private static final int MIN_SEC` = `2`
- `private static final int HOUR_MIN_SEC` = `3`
- `private static final int TEXT` = `4`
- `private static final int LABEL` = `5`
- `private static int format`
- `private int flags`
- `private ij.ImagePlus imp`
- `private static int x`
- `private static int y`
- `private static int fontSize`
- `private int maxWidth`
- `private java.awt.Font font`
- `private static double start`
- `private static double interval`
- `private static String text`
- `private static int decimalPlaces`
- `private static boolean useOverlay`
- `private static boolean useTextToolFont`
- `private int fieldWidth`
- `private java.awt.Color color`
- `private int firstFrame`
- `private int lastFrame`
- `private int defaultLastFrame`
- `private ij.gui.Overlay overlay`
- `private ij.gui.Overlay baseOverlay`
- `private boolean previewing`
- `private boolean virtualStack`
- `private int yoffset`

**Methods:**
- `public StackLabeler()`
- `public int setup(String, ij.ImagePlus)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `package void addRange(ij.gui.GenericDialog, String, int, int)`
- `package double[] getRange(ij.gui.GenericDialog, int, int)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void run(ij.process.ImageProcessor)`
- `package int updateIndex(int)`
- `package void drawLabel(ij.process.ImageProcessor, int, int)`
- `package String getString(int, double, int)`
- `package String pad(int)`
- `package String zeroFill(int)`
- `public void setNPasses(int)`
- `package static static {}`

## `ThresholdToSelection`
- **Declaration**: `public class ij.plugin.filter.ThresholdToSelection` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `ThresholdToSelection.java` | Fields: 8 | Methods: 8 | Inner classes: 1
- **Key Strings**: `Converting threshold to selection`, `assertion failed`, `Converting threshold to selection...`

**Fields:**
- `package ij.ImagePlus image`
- `package ij.process.ImageProcessor ip`
- `package float min`
- `package float max`
- `package int w`
- `package int h`
- `package boolean showStatus`
- `package static final double PROGRESS_FRACTION_OUTLINING` = `0.9`

**Methods:**
- `public ThresholdToSelection()`
- `public void run(ij.process.ImageProcessor)`
- `public static ij.gui.Roi run(ij.ImagePlus)`
- `public ij.gui.Roi convert(ij.process.ImageProcessor)`
- `package final boolean selected(int, int)`
- `package ij.gui.Roi getRoi()`
- `public int setup(String, ij.ImagePlus)`
- `public void showStatus(boolean)`

### `ThresholdToSelection$Outline`
- **Declaration**: `class ij.plugin.filter.ThresholdToSelection$Outline`
- **Meta**: Java classfile v52.0 | Source: `ThresholdToSelection.java` | Fields: 6 | Methods: 9
- **Key Strings**: `[first:`, `,last:`, `,reserved:`, `ERROR!`, `...`

**Fields:**
- `package int[] x`
- `package int[] y`
- `package int first`
- `package int last`
- `package int reserved`
- `package final int GROW` = `10`

**Methods:**
- `public ThresholdToSelection$Outline()`
- `private void needs(int, int)`
- `public void append(int, int)`
- `public void prepend(int, int)`
- `public void append(ij.plugin.filter.ThresholdToSelection$Outline)`
- `public void prepend(ij.plugin.filter.ThresholdToSelection$Outline)`
- `public java.awt.Polygon getPolygon()`
- `package boolean collinear(int, int, int, int, int, int)`
- `public String toString()`


## `Transformer`
- **Declaration**: `public class ij.plugin.filter.Transformer` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Transformer.java` | Fields: 4 | Methods: 4
- **Key Strings**: `fliph`, `flipv`, `right`, `left`

**Fields:**
- `private ij.ImagePlus imp`
- `private String arg`
- `private ij.gui.Overlay overlay`
- `private boolean firstSlice`

**Methods:**
- `public Transformer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `private void rotateOverlay(int)`

## `Translator`
- **Declaration**: `public class ij.plugin.filter.Translator` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `Translator.java` | Fields: 11 | Methods: 7
- **Key Strings**: `Translate`, `X offset:`, `Y offset:`, `Interpolation:`, `Overlay only`, `Offset is invalid.`

**Fields:**
- `private int flags`
- `private static double xOffset`
- `private static double yOffset`
- `private ij.ImagePlus imp`
- `private ij.gui.GenericDialog gd`
- `private ij.plugin.filter.PlugInFilterRunner pfr`
- `private static int interpolationMethod`
- `private String[] methods`
- `private boolean previewing`
- `private ij.gui.Overlay origOverlay`
- `private boolean overlayOnly`

**Methods:**
- `public Translator()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `package static static {}`

## `UnsharpMask`
- **Declaration**: `public class ij.plugin.filter.UnsharpMask` implements `ij.plugin.filter.ExtendedPlugInFilter`, `ij.gui.DialogListener`
- **Meta**: Java classfile v52.0 | Source: `UnsharpMask.java` | Fields: 4 | Methods: 8
- **Key Strings**: `gaussian=`, `radius=`, `Radius (Sigma)`, `pixels`, `Mask Weight (0.1-0.9)`

**Fields:**
- `private static double sigma`
- `private static double weight`
- `private final int flags` = `16801887`
- `private ij.plugin.filter.GaussianBlur gb`

**Methods:**
- `public UnsharpMask()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public void sharpenFloat(ij.process.FloatProcessor, double, float)`
- `public int showDialog(ij.ImagePlus, String, ij.plugin.filter.PlugInFilterRunner)`
- `public boolean dialogItemChanged(ij.gui.GenericDialog, java.awt.AWTEvent)`
- `public void setNPasses(int)`
- `package static static {}`

## `Writer`
- **Declaration**: `public class ij.plugin.filter.Writer` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `Writer.java` | Fields: 2 | Methods: 3 | **@Deprecated**
- **Key Strings**: `tiff`, `gif`, `jpeg`, `text`, `lut`, `raw`, `zip`, `bmp`, `png`, `pgm`

**Fields:**
- `private String arg`
- `private ij.ImagePlus imp`

**Methods:**
- `public Writer()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`

## `XYWriter`
- **Declaration**: `public class ij.plugin.filter.XYWriter` implements `ij.plugin.filter.PlugInFilter`
- **Meta**: Java classfile v52.0 | Source: `XYWriter.java` | Fields: 1 | Methods: 4
- **Key Strings**: `ROI required`, `Save Coordinates as Text...`, `.txt`, `XYWriter`, `Unable to save coordinates:`, `line.separator`

**Fields:**
- `package ij.ImagePlus imp`

**Methods:**
- `public XYWriter()`
- `public int setup(String, ij.ImagePlus)`
- `public void run(ij.process.ImageProcessor)`
- `public void saveXYCoordinates(ij.ImagePlus)`
