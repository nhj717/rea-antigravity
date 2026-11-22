# Package `ij.process` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 35 | **Inner classes**: 2 | **Total fields**: 463 | **Total methods**: 1016

## Class Index

- `ij.process.AutoThresholder` (+1 inner) — 2 fields, 30 methods
- `ij.process.BinaryInterpolator` (+1 inner) — 3 fields, 6 methods
- `ij.process.BinaryProcessor` — 5 fields, 11 methods
- `ij.process.Blitter` — 15 fields, 2 methods
- `ij.process.ByteBlitter` — 5 fields, 3 methods
- `ij.process.ByteProcessor` — 12 fields, 87 methods
- `ij.process.ByteStatistics` — 0 fields, 6 methods
- `ij.process.ColorBlitter` — 5 fields, 3 methods
- `ij.process.ColorProcessor` — 24 fields, 107 methods
- `ij.process.ColorSpaceConverter` — 12 fields, 24 methods
- `ij.process.ColorStatistics` — 0 fields, 4 methods
- `ij.process.Cube` — 10 fields, 2 methods
- `ij.process.DownsizeTable` — 11 fields, 5 methods
- `ij.process.EllipseFitter` — 29 fields, 8 methods
- `ij.process.FHT` — 18 fields, 43 methods
- `ij.process.FloatBlitter` — 5 fields, 4 methods
- `ij.process.FloatPolygon` — 8 fields, 17 methods
- `ij.process.FloatProcessor` — 10 fields, 100 methods
- `ij.process.FloatStatistics` — 0 fields, 8 methods
- `ij.process.FloodFiller` — 8 fields, 9 methods
- `ij.process.ImageConverter` — 3 fields, 20 methods
- `ij.process.ImageProcessor` — 128 fields, 258 methods
- `ij.process.ImageStatistics` — 49 fields, 16 methods
- `ij.process.IntProcessor` — 1 fields, 13 methods
- `ij.process.LUT` — 4 fields, 12 methods
- `ij.process.MedianCut` — 9 fields, 16 methods
- `ij.process.PolygonFiller` — 19 fields, 17 methods
- `ij.process.ShortBlitter` — 4 fields, 3 methods
- `ij.process.ShortProcessor` — 10 fields, 99 methods
- `ij.process.ShortStatistics` — 0 fields, 8 methods
- `ij.process.SignedShortProcessor` — 0 fields, 8 methods
- `ij.process.StackConverter` — 5 fields, 11 methods
- `ij.process.StackProcessor` — 20 fields, 22 methods
- `ij.process.StackStatistics` — 0 fields, 12 methods
- `ij.process.TypeConverter` — 9 fields, 13 methods

---

## `AutoThresholder`
- **Declaration**: `public class ij.process.AutoThresholder`
- **Meta**: Java classfile v52.0 | Source: `AutoThresholder.java` | Fields: 2 | Methods: 30 | Inner classes: 1
- **Key Strings**: `Histogram is null`, `getThreshold:`, `bilevel:`, `Intermodes Threshold not found after 10000 iterations.`, `IsoData Threshold not found.`, `MinError(I): not converging`, `MinError(I): NaN, not converging`, `Minimum Threshold not found after 10000 iterations.`

**Fields:**
- `private static String[] mStrings`
- `private boolean bilevelSubractOne`

**Methods:**
- `public AutoThresholder()`
- `public static String[] getMethods()`
- `public int getThreshold(ij.process.AutoThresholder$Method, int[])`
- `public int getThreshold(String, int[])`
- `package int defaultIsoData(int[])`
- `package int IJIsoData(int[])`
- `public int bilevel(int[])`
- `public static int IJDefault(int[])`
- `public static int Huang(int[])`
- `public static int Huang2(int[])`
- `public static boolean bimodalTest(double[])`
- `public static int Intermodes(int[])`
- `public static int IsoData(int[])`
- `public static int Li(int[])`
- `public static int MaxEntropy(int[])`
- `public static int Mean(int[])`
- `public static int MinErrorI(int[])`
- `protected static double A(int[], int)`
- `protected static double B(int[], int)`
- `protected static double C(int[], int)`
- `public static int Minimum(int[])`
- `public static int Moments(int[])`
- `public static int Otsu(int[])`
- `public static int Percentile(int[])`
- `protected static double partialSum(int[], int)`
- `public static int RenyiEntropy(int[])`
- `public static int Shanbhag(int[])`
- `public static int Triangle(int[])`
- `public static int Yen(int[])`
- `public void setBilevelSubractOne(boolean)`

### `AutoThresholder$Method`
- **Declaration**: `public final enum ij.process.AutoThresholder$Method` extends `Enum`
- **Meta**: Java classfile v52.0 | Source: `AutoThresholder.java` | Fields: 18 | Methods: 5
- **Key Strings**: `Default`, `Huang`, `Intermodes`, `IsoData`, `IJ_IsoData`, `Li`, `MaxEntropy`, `Mean`, `MinError`, `Minimum`

**Fields:**
- `public static final enum ij.process.AutoThresholder$Method Default`
- `public static final enum ij.process.AutoThresholder$Method Huang`
- `public static final enum ij.process.AutoThresholder$Method Intermodes`
- `public static final enum ij.process.AutoThresholder$Method IsoData`
- `public static final enum ij.process.AutoThresholder$Method IJ_IsoData`
- `public static final enum ij.process.AutoThresholder$Method Li`
- `public static final enum ij.process.AutoThresholder$Method MaxEntropy`
- `public static final enum ij.process.AutoThresholder$Method Mean`
- `public static final enum ij.process.AutoThresholder$Method MinError`
- `public static final enum ij.process.AutoThresholder$Method Minimum`
- `public static final enum ij.process.AutoThresholder$Method Moments`
- `public static final enum ij.process.AutoThresholder$Method Otsu`
- `public static final enum ij.process.AutoThresholder$Method Percentile`
- `public static final enum ij.process.AutoThresholder$Method RenyiEntropy`
- `public static final enum ij.process.AutoThresholder$Method Shanbhag`
- `public static final enum ij.process.AutoThresholder$Method Triangle`
- `public static final enum ij.process.AutoThresholder$Method Yen`
- `private static final synthetic ij.process.AutoThresholder$Method[] $VALUES`

**Methods:**
- `public static ij.process.AutoThresholder$Method[] values()`
- `public static ij.process.AutoThresholder$Method valueOf(String)`
- `private AutoThresholder$Method(String, int)`
- `private static synthetic ij.process.AutoThresholder$Method[] $values()`
- `package static static {}`


## `BinaryInterpolator`
- **Declaration**: `public class ij.process.BinaryInterpolator`
- **Meta**: Java classfile v52.0 | Source: `BinaryInterpolator.java` | Fields: 3 | Methods: 6 | Inner classes: 1
- **Key Strings**: `There must be at least one selection in order to interpolate.`, `bla`, `Too few slices to interpolate!`, `getting signed integer distance transform`, `Not enough to interpolate`, `calculating weights`

**Fields:**
- `package int[][] idt`
- `package int w`
- `package int h`

**Methods:**
- `public BinaryInterpolator()`
- `public void run(ij.ImagePlus, ij.gui.Roi[])`
- `public void run(ij.ImageStack)`
- `package int[] getIDT(Object)`
- `package final boolean isBoundary(byte[], int, int)`
- `package final boolean isJustOutside(byte[], int, int)`

### `BinaryInterpolator$IDT`
- **Declaration**: `class ij.process.BinaryInterpolator$IDT`
- **Meta**: Java classfile v52.0 | Source: `BinaryInterpolator.java` | Fields: 2 | Methods: 4

**Fields:**
- `package int[] result`
- `package final synthetic ij.process.BinaryInterpolator this$0`

**Methods:**
- `package BinaryInterpolator$IDT(ij.process.BinaryInterpolator)`
- `package int init(byte[])`
- `package final void idt(int, int, int, int)`
- `package void propagate()`


## `BinaryProcessor`
- **Declaration**: `public class ij.process.BinaryProcessor` extends `ij.process.ByteProcessor`
- **Meta**: Java classfile v52.0 | Source: `BinaryProcessor.java` | Fields: 5 | Methods: 11
- **Key Strings**: `Skeletonize: foreground must be 255 or 0`, `2-`, `Skel Movie`

**Fields:**
- `private ij.process.ByteProcessor parent`
- `private int foreground`
- `package static final int OUTLINE` = `0`
- `private static int[] table`
- `private static int[] table2`

**Methods:**
- `public BinaryProcessor(ij.process.ByteProcessor)`
- `package void process(int, int)`
- `public void skeletonize(int)`
- `public void skeletonize()`
- `private void skeletonize2(int)`
- `private boolean hasEdgePixels()`
- `private ij.process.BinaryProcessor expand(boolean)`
- `private void shrink(ij.process.ImageProcessor, boolean)`
- `package int thin(int, int[])`
- `public void outline()`
- `package static static {}`

## `Blitter`
- **Declaration**: `public interface ij.process.Blitter`
- **Meta**: Java classfile v52.0 | Source: `Blitter.java` | Fields: 15 | Methods: 2

**Fields:**
- `public static final int COPY` = `0`
- `public static final int COPY_INVERTED` = `1`
- `public static final int COPY_TRANSPARENT` = `2`
- `public static final int ADD` = `3`
- `public static final int SUBTRACT` = `4`
- `public static final int MULTIPLY` = `5`
- `public static final int DIVIDE` = `6`
- `public static final int AVERAGE` = `7`
- `public static final int DIFFERENCE` = `8`
- `public static final int AND` = `9`
- `public static final int OR` = `10`
- `public static final int XOR` = `11`
- `public static final int MIN` = `12`
- `public static final int MAX` = `13`
- `public static final int COPY_ZERO_TRANSPARENT` = `14`

**Methods:**
- `public abstract void setTransparentColor(java.awt.Color)`
- `public abstract void copyBits(ij.process.ImageProcessor, int, int, int)`

## `ByteBlitter`
- **Declaration**: `public class ij.process.ByteBlitter` implements `ij.process.Blitter`
- **Meta**: Java classfile v52.0 | Source: `ByteBlitter.java` | Fields: 5 | Methods: 3

**Fields:**
- `private ij.process.ByteProcessor ip`
- `private int width`
- `private int height`
- `private byte[] pixels`
- `private int transparent`

**Methods:**
- `public ByteBlitter(ij.process.ByteProcessor)`
- `public void setTransparentColor(java.awt.Color)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`

## `ByteProcessor`
- **Declaration**: `public class ij.process.ByteProcessor` extends `ij.process.ImageProcessor`
- **Meta**: Java classfile v52.0 | Source: `ByteProcessor.java` | Fields: 12 | Methods: 87
- **Key Strings**: `width*height!=pixels.length`, `Type!=TYPE_BYTE_GRAYY`

**Fields:**
- `package static final int ERODE` = `10`
- `package static final int DILATE` = `11`
- `protected byte[] pixels`
- `protected byte[] snapshotPixels`
- `private int bgColor`
- `private boolean bgColorSet`
- `private int min`
- `private int max`
- `private int binaryCount`
- `private int binaryBackground`
- `package static double oldx`
- `package static double oldy`

**Methods:**
- `public ByteProcessor(java.awt.Image)`
- `public ByteProcessor(int, int)`
- `public ByteProcessor(int, int, byte[])`
- `public ByteProcessor(int, int, byte[], java.awt.image.ColorModel)`
- `public ByteProcessor(java.awt.image.BufferedImage)`
- `public ByteProcessor(ij.process.ImageProcessor, boolean)`
- `public java.awt.Image createImage()`
- `package java.awt.Image createBufferedImage()`
- `public java.awt.image.BufferedImage getBufferedImage()`
- `public ij.process.ImageProcessor createProcessor(int, int)`
- `public ij.process.ImageProcessor crop()`
- `public ij.process.ImageProcessor duplicate()`
- `public void snapshot()`
- `public void reset()`
- `public void swapPixelArrays()`
- `public void reset(ij.process.ImageProcessor)`
- `public void setSnapshotPixels(Object)`
- `public Object getSnapshotPixels()`
- `public void fill(ij.process.ImageProcessor)`
- `public int getPixel(int, int)`
- `public final int get(int, int)`
- `public final void set(int, int, int)`
- `public final int get(int)`
- `public final void set(int, int)`
- `public final float getf(int, int)`
- `public final void setf(int, int, float)`
- `public final float getf(int)`
- `public final void setf(int, float)`
- `public double getInterpolatedPixel(double, double)`
- `public final int getPixelInterpolated(double, double)`
- `public float getPixelValue(int, int)`
- `public void setColor(java.awt.Color)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setValue(double)`
- `public double getForegroundValue()`
- `public void setBackgroundValue(double)`
- `public double getBackgroundValue()`
- `public void putPixelValue(int, int, double)`
- `public final void putPixel(int, int, int)`
- `public void drawPixel(int, int)`
- `public Object getPixels()`
- `public Object getPixelsCopy()`
- `public void setPixels(Object)`
- `public double getMin()`
- `public double getMax()`
- `public void setMinAndMax(double, double)`
- `public void resetMinAndMax()`
- `public void setThreshold(double, double, int)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public void applyTable(int[])`
- `public void convolve3x3(int[])`
- `public void filter(int)`
- `package void filterEdge(int, byte[], int, int, int, int, int)`
- `package final int getEdgePixel(byte[], int, int)`
- `package final int getEdgePixel1(byte[], int, int, int)`
- `package final int getEdgePixel0(byte[], int, int, int)`
- `public void erode()`
- `public void dilate()`
- `public void erode(int, int)`
- `public void dilate(int, int)`
- `public void outline()`
- `public void skeletonize()`
- `public void skeletonize(int)`
- `private final int findMedian(int[])`
- `public void medianFilter()`
- `public void noise(double)`
- `public void scale(double, double)`
- `private final double getInterpolatedPixel(double, double, byte[])`
- `public ij.process.ImageProcessor resize(int, int)`
- `public void rotate(double)`
- `public void flipVertical()`
- `public int[] getHistogram()`
- `public int[] getHistogram(ij.process.ImageProcessor)`
- `public void threshold(int, int)`
- `public void threshold(int)`
- `public void applyLut()`
- `public void convolve(float[], int, int)`
- `public ij.process.FloatProcessor[] toFloatProcessors()`
- `public void setFromFloatProcessors(ij.process.FloatProcessor[])`
- `public float[][] toFloatArrays()`
- `public void setFromFloatArrays(float[][])`
- `public ij.process.FloatProcessor toFloat(int, ij.process.FloatProcessor)`
- `public void setPixels(int, ij.process.FloatProcessor)`
- `public boolean isBinary()`
- `public int getBitDepth()`
- `public ij.process.ByteProcessor createMask()`
- `package byte[] create8BitImage()`

## `ByteStatistics`
- **Declaration**: `public class ij.process.ByteStatistics` extends `ij.process.ImageStatistics`
- **Meta**: Java classfile v52.0 | Source: `ByteStatistics.java` | Fields: 0 | Methods: 6

**Methods:**
- `public ByteStatistics(ij.process.ImageProcessor)`
- `public ByteStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `package void getCalibratedStatistics(int, int, float[])`
- `package void getCentroid(ij.process.ImageProcessor, int, int)`
- `package void calculateMoments(ij.process.ImageProcessor, int, int, float[])`
- `package void getCalibratedMinAndMax(int, int, float[])`

## `ColorBlitter`
- **Declaration**: `public class ij.process.ColorBlitter` implements `ij.process.Blitter`
- **Meta**: Java classfile v52.0 | Source: `ColorBlitter.java` | Fields: 5 | Methods: 3

**Fields:**
- `private ij.process.ColorProcessor ip`
- `private int width`
- `private int height`
- `private int[] pixels`
- `private int transparent`

**Methods:**
- `public ColorBlitter(ij.process.ColorProcessor)`
- `public void setTransparentColor(java.awt.Color)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`

## `ColorProcessor`
- **Declaration**: `public class ij.process.ColorProcessor` extends `ij.process.ImageProcessor`
- **Meta**: Java classfile v52.0 | Source: `ColorProcessor.java` | Fields: 24 | Methods: 107
- **Key Strings**: `width*height!=pixels.length`, `RGB images do not support IndexColorModels`, `Hue`, `Saturation`, `Brightness`, `fp is wrong size`, `Rotating red`, `Rotating green`, `Rotating blue`, `Scaling red`

**Fields:**
- `protected int[] pixels`
- `protected int[] snapshotPixels`
- `private int bgColor`
- `protected int min`
- `protected int max`
- `private java.awt.image.WritableRaster rgbRaster`
- `private java.awt.image.SampleModel rgbSampleModel`
- `private boolean caSnapshot`
- `private static double rWeight`
- `private static double gWeight`
- `private static double bWeight`
- `private double[] weights`
- `public static final int RGB_NOISE` = `0`
- `public static final int RGB_MEDIAN` = `1`
- `public static final int RGB_FIND_EDGES` = `2`
- `public static final int RGB_ERODE` = `3`
- `public static final int RGB_DILATE` = `4`
- `public static final int RGB_THRESHOLD` = `5`
- `public static final int RGB_ROTATE` = `6`
- `public static final int RGB_SCALE` = `7`
- `public static final int RGB_RESIZE` = `8`
- `public static final int RGB_TRANSLATE` = `9`
- `public static final int RGB_MIN` = `10`
- `public static final int RGB_MAX` = `11`

**Methods:**
- `public ColorProcessor(java.awt.Image)`
- `public ColorProcessor(int, int)`
- `public ColorProcessor(int, int, int[])`
- `package void createColorModel()`
- `public java.awt.Image createImage()`
- `package java.awt.Image createBufferedImage()`
- `package java.awt.image.SampleModel getRGBSampleModel()`
- `public void setColorModel(java.awt.image.ColorModel)`
- `public ij.process.ImageProcessor createProcessor(int, int)`
- `public java.awt.Color getColor(int, int)`
- `public void setColor(java.awt.Color)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setColor(int)`
- `public void setValue(double)`
- `public double getForegroundValue()`
- `public void setBackgroundValue(double)`
- `public double getBackgroundValue()`
- `public double getMin()`
- `public double getMax()`
- `public void setMinAndMax(double, double)`
- `public void setMinAndMax(double, double, int)`
- `public void snapshot()`
- `public void reset()`
- `public void reset(ij.process.ImageProcessor)`
- `public void caSnapshot(boolean)`
- `public boolean caSnapshot()`
- `public void swapPixelArrays()`
- `public void setSnapshotPixels(Object)`
- `public Object getSnapshotPixels()`
- `public void fill(ij.process.ImageProcessor)`
- `public Object getPixelsCopy()`
- `public int getPixel(int, int)`
- `public final int get(int, int)`
- `public final void set(int, int, int)`
- `public final int get(int)`
- `public final void set(int, int)`
- `public final float getf(int, int)`
- `public final void setf(int, int, float)`
- `public final float getf(int)`
- `public final void setf(int, float)`
- `public int[] getPixel(int, int, int[])`
- `public final void putPixel(int, int, int[])`
- `public double getInterpolatedPixel(double, double)`
- `public final int getPixelInterpolated(double, double)`
- `public final void putPixel(int, int, int)`
- `public void putPixelValue(int, int, double)`
- `public float getPixelValue(int, int)`
- `public void drawPixel(int, int)`
- `public Object getPixels()`
- `public void setPixels(Object)`
- `public void getHSB(byte[], byte[], byte[])`
- `public void getHSB(float[], float[], float[])`
- `public ij.ImageStack getHSBStack()`
- `public ij.ImageStack getHSB32Stack()`
- `public ij.process.FloatProcessor getBrightness()`
- `public void getRGB(byte[], byte[], byte[])`
- `public byte[] getChannel(int)`
- `public ij.process.ByteProcessor getChannel(int, ij.process.ByteProcessor)`
- `public void setChannel(int, ij.process.ByteProcessor)`
- `public void setRGB(byte[], byte[], byte[])`
- `public void setHSB(byte[], byte[], byte[])`
- `public void setHSB(float[], float[], float[])`
- `public void setBrightness(ij.process.FloatProcessor)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public void applyTable(int[])`
- `public void applyTable(int[], int)`
- `public void fill()`
- `public void filterRGB(int, double)`
- `package final ij.process.ImageProcessor filterRGB(int, double, double)`
- `public void noise(double)`
- `public void medianFilter()`
- `public void findEdges()`
- `public void erode()`
- `public void dilate()`
- `public void autoThreshold()`
- `public void scale(double, double)`
- `public ij.process.ImageProcessor crop()`
- `public ij.process.ImageProcessor duplicate()`
- `public int getInterpolatedRGBPixel(double, double)`
- `private final int getInterpolatedPixel(double, double, int[])`
- `public ij.process.ImageProcessor resize(int, int)`
- `public ij.process.ImageProcessor makeThumbnail(int, int, double)`
- `public void rotate(double)`
- `public void flipVertical()`
- `public void convolve3x3(int[])`
- `public void filter(int)`
- `private void blurMore()`
- `public int[] getHistogram()`
- `public int[] getHistogram(ij.process.ImageProcessor)`
- `public synchronized boolean weightedHistogram()`
- `public void convolve(float[], int, int)`
- `public static void setWeightingFactors(double, double, double)`
- `public static double[] getWeightingFactors()`
- `public void setRGBWeights(double, double, double)`
- `public void setRGBWeights(double[])`
- `public double[] getRGBWeights()`
- `public boolean isInvertedLut()`
- `public final boolean isGrayscale()`
- `public int getBestIndex(java.awt.Color)`
- `public void invertLut()`
- `public void updateComposite(int[], int)`
- `public void threshold(int)`
- `public int getNChannels()`
- `public ij.process.FloatProcessor toFloat(int, ij.process.FloatProcessor)`
- `public void setPixels(int, ij.process.FloatProcessor)`
- `public int getBitDepth()`
- `package static static {}`

## `ColorSpaceConverter`
- **Declaration**: `public class ij.process.ColorSpaceConverter`
- **Meta**: Java classfile v52.0 | Source: `ColorSpaceConverter.java` | Fields: 12 | Methods: 24
- **Key Strings**: `d50`, `d55`, `d65`, `d75`, `Invalid white point`, `L*`, `a*`, `b*`, `Lab_`

**Fields:**
- `public double[] D50`
- `public double[] D55`
- `public double[] D65`
- `public double[] D75`
- `public double[] whitePoint`
- `public double[] chromaD50`
- `public double[] chromaD55`
- `public double[] chromaD65`
- `public double[] chromaD75`
- `public double[] chromaWhitePoint`
- `public double[][] M`
- `public double[][] Mi`

**Methods:**
- `public ColorSpaceConverter()`
- `public ColorSpaceConverter(String)`
- `public int[] HSBtoRGB(double, double, double)`
- `public int[] HSBtoRGB(double[])`
- `public int[] LABtoRGB(double, double, double)`
- `public int[] LABtoRGB(double[])`
- `public double[] LABtoXYZ(double, double, double)`
- `public double[] LABtoXYZ(double[])`
- `public double[] RGBtoHSB(int, int, int)`
- `public double[] RGBtoHSB(int[])`
- `public double[] RGBtoLAB(int)`
- `public double[] RGBtoLAB(int[])`
- `public double[] RGBtoXYZ(int, int, int)`
- `public double[] RGBtoXYZ(int[])`
- `public double[] xyYtoXYZ(double, double, double)`
- `public double[] xyYtoXYZ(double[])`
- `public double[] XYZtoLAB(double, double, double)`
- `public double[] XYZtoLAB(double[])`
- `public int[] XYZtoRGB(double, double, double)`
- `public int[] XYZtoRGB(double[])`
- `public double[] XYZtoxyY(double, double, double)`
- `public double[] XYZtoxyY(double[])`
- `public ij.ImagePlus RGBToLab(ij.ImagePlus)`
- `public ij.ImagePlus LabToRGB(ij.ImagePlus)`

## `ColorStatistics`
- **Declaration**: `public class ij.process.ColorStatistics` extends `ij.process.ImageStatistics`
- **Meta**: Java classfile v52.0 | Source: `ColorStatistics.java` | Fields: 0 | Methods: 4

**Methods:**
- `public ColorStatistics(ij.process.ImageProcessor)`
- `public ColorStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `package void calculateMoments(ij.process.ImageProcessor)`
- `package void getIntStatistics(ij.process.ImageProcessor)`

## `Cube`
- **Declaration**: `class ij.process.Cube`
- **Meta**: Java classfile v52.0 | Source: `MedianCut.java` | Fields: 10 | Methods: 2
- **Key Strings**: `lower=`, `upper=`, `count=`, `level=`, `rmin=`, `rmax=`, `gmin=`, `gmax=`, `bmin=`, `bmax=`

**Fields:**
- `package int lower`
- `package int upper`
- `package int count`
- `package int level`
- `package int rmin`
- `package int rmax`
- `package int gmin`
- `package int gmax`
- `package int bmin`
- `package int bmax`

**Methods:**
- `package Cube()`
- `public String toString()`

## `DownsizeTable`
- **Declaration**: `public class ij.process.DownsizeTable`
- **Meta**: Java classfile v52.0 | Source: `DownsizeTable.java` | Fields: 11 | Methods: 5

**Fields:**
- `public final int kernelSize`
- `public final int srcStart`
- `public final int srcEnd`
- `public final int[] indices`
- `public final float[] weights`
- `private static final int[] kernelSizes`
- `private final int srcOrigin`
- `private final int srcLength`
- `private final double scale`
- `private final int interpolationMethod`
- `private static final int UNUSED` = `-1`

**Methods:**
- `package DownsizeTable(int, int, int, int, int)`
- `private double srcIndex(double)`
- `private double dstIndex(int)`
- `protected float kernel(double)`
- `package static static {}`

## `EllipseFitter`
- **Declaration**: `public class ij.process.EllipseFitter`
- **Meta**: Java classfile v52.0 | Source: `EllipseFitter.java` | Fields: 29 | Methods: 8

**Fields:**
- `package static final double HALFPI` = `1.5707963267949`
- `public double xCenter`
- `public double yCenter`
- `public double major`
- `public double minor`
- `public double angle`
- `public double theta`
- `public int[] xCoordinates`
- `public int[] yCoordinates`
- `public int nCoordinates`
- `private int bitCount`
- `private double xsum`
- `private double ysum`
- `private double x2sum`
- `private double y2sum`
- `private double xysum`
- `private byte[] mask`
- `private int left`
- `private int top`
- `private int width`
- `private int height`
- `private double n`
- `private double xm`
- `private double ym`
- `private double u20`
- `private double u02`
- `private double u11`
- `private ij.process.ImageProcessor ip`
- `private boolean record`

**Methods:**
- `public EllipseFitter()`
- `public void fit(ij.process.ImageProcessor, ij.process.ImageStatistics)`
- `package void getEllipseParam()`
- `package void computeSums()`
- `package void getMoments()`
- `public void drawEllipse(ij.process.ImageProcessor)`
- `public void makeRoi(ij.process.ImageProcessor)`
- `private double sqr(double)`

## `FHT`
- **Declaration**: `public class ij.process.FHT` extends `ij.process.FloatProcessor`
- **Meta**: Java classfile v52.0 | Source: `FHT.java` | Fields: 18 | Methods: 43
- **Key Strings**: `Invalid Fourier Window Type`, `Not power of 2 length:`, `Image not power of 2 size or not square:`, `Too large for FHT:`, `>2^30`, `Frequency domain image required`, `Real`, `Imaginary`, `FHT,`, `, fd=`

**Fields:**
- `private boolean isFrequencyDomain`
- `private int maxN`
- `private float[] C`
- `private float[] S`
- `private int[] bitrev`
- `private float[] tempArr`
- `private boolean showProgress`
- `public boolean quadrantSwapNeeded`
- `public ij.process.ColorProcessor rgb`
- `public int originalWidth`
- `public int originalHeight`
- `public int originalBitDepth`
- `public java.awt.image.ColorModel originalColorModel`
- `public double powerSpectrumMean`
- `public static int NO_WINDOW`
- `public static int HAMMING`
- `public static int HANN`
- `public static int FLATTOP`

**Methods:**
- `public FHT(ij.process.ImageProcessor)`
- `public FHT(ij.process.ImageProcessor, boolean)`
- `public FHT()`
- `public boolean powerOf2Size()`
- `public void transform()`
- `public void inverseTransform()`
- `public float[] fourier1D(float[], int)`
- `public void transform1D(float[])`
- `public void inverseTransform1D(float[])`
- `package void transform(boolean)`
- `package void initializeTables(int)`
- `package void makeSinCosTables(int)`
- `package void makeBitReverseTable(int)`
- `public void rc2DFHT(float[], boolean, int)`
- `package void progress(double)`
- `public void dfht3(float[], int, boolean, int)`
- `package void transposeR(float[], int)`
- `package int log2(int)`
- `private boolean btst(int, int)`
- `package void BitRevRArr(float[], int, int, int)`
- `private int bitRevX(int, int)`
- `private int bset(int, int)`
- `public ij.process.ImageProcessor getPowerSpectrum()`
- `public ij.process.FloatProcessor getRawPowerSpectrum()`
- `private void fht2ps(int, int, float[], float[])`
- `public ij.ImageStack getComplexTransform()`
- `package void FHTreal(int, int, float[], float[])`
- `package void FHTimag(int, int, float[], float[])`
- `package ij.process.ImageProcessor calculateAmplitude(float[], int)`
- `package void amplitude(int, int, float[], float[])`
- `private float sqr(float)`
- `public void swapQuadrants(ij.process.ImageProcessor)`
- `public void swapQuadrants()`
- `package void changeValues(ij.process.ImageProcessor, int, int, int)`
- `public ij.process.FHT multiply(ij.process.FHT)`
- `public ij.process.FHT conjugateMultiply(ij.process.FHT)`
- `package ij.process.FHT multiply(ij.process.FHT, boolean)`
- `public ij.process.FHT divide(ij.process.FHT)`
- `public void setShowProgress(boolean)`
- `public ij.process.FHT getCopy()`
- `public static boolean isPowerOf2(int)`
- `public String toString()`
- `package static static {}`

## `FloatBlitter`
- **Declaration**: `public class ij.process.FloatBlitter` implements `ij.process.Blitter`
- **Meta**: Java classfile v52.0 | Source: `FloatBlitter.java` | Fields: 5 | Methods: 4
- **Key Strings**: `div-by-zero`

**Fields:**
- `public static float divideByZeroValue`
- `private ij.process.FloatProcessor ip`
- `private int width`
- `private int height`
- `private float[] pixels`

**Methods:**
- `public FloatBlitter(ij.process.FloatProcessor)`
- `public void setTransparentColor(java.awt.Color)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `package static static {}`

## `FloatPolygon`
- **Declaration**: `public class ij.process.FloatPolygon`
- **Meta**: Java classfile v52.0 | Source: `FloatPolygon.java` | Fields: 8 | Methods: 17
- **Key Strings**: `xpoints.length!=ypoints.length`, `FloatPolygon[npoints=`

**Fields:**
- `private java.awt.Rectangle bounds`
- `private float minX`
- `private float minY`
- `private float maxX`
- `private float maxY`
- `public int npoints`
- `public float[] xpoints`
- `public float[] ypoints`

**Methods:**
- `public FloatPolygon()`
- `public FloatPolygon(float[], float[])`
- `public FloatPolygon(float[], float[], int)`
- `public boolean contains(double, double)`
- `public boolean contains(float, float)`
- `public java.awt.Rectangle getBounds()`
- `public java.awt.geom.Rectangle2D$Double getFloatBounds()`
- `package void calculateBounds(float[], float[], int)`
- `public void addPoint(float, float)`
- `public void addPoint(double, double)`
- `public ij.process.FloatPolygon duplicate()`
- `public double getLength(boolean)`
- `public ij.process.FloatPolygon getConvexHull()`
- `public synchronized void translate(double, double)`
- `private double sqr(double)`
- `private double crossProduct(double, double, double, double)`
- `public String toString()`

## `FloatProcessor`
- **Declaration**: `public class ij.process.FloatProcessor` extends `ij.process.ImageProcessor`
- **Meta**: Java classfile v52.0 | Source: `FloatProcessor.java` | Fields: 10 | Methods: 100
- **Key Strings**: `width*height!=pixels.length`, `downsizing in x`, `downsizing in y`

**Fields:**
- `private float min`
- `private float max`
- `private float snapshotMin`
- `private float snapshotMax`
- `private float[] pixels`
- `protected byte[] pixels8`
- `private float[] snapshotPixels`
- `private float fillColor`
- `private boolean fixedScale`
- `private float bgValue`

**Methods:**
- `public FloatProcessor(int, int, float[])`
- `public FloatProcessor(int, int, float[], java.awt.image.ColorModel)`
- `public FloatProcessor(int, int)`
- `public FloatProcessor(int, int, int[])`
- `public FloatProcessor(int, int, double[])`
- `public FloatProcessor(float[][])`
- `public FloatProcessor(int[][])`
- `public void findMinAndMax()`
- `public void setMinAndMax(double, double)`
- `public void resetMinAndMax()`
- `public double getMin()`
- `public double getMax()`
- `public java.awt.Image createImage()`
- `private byte[] create8BitImage(boolean)`
- `package byte[] create8BitImage()`
- `package java.awt.Image createBufferedImage()`
- `public java.awt.image.BufferedImage getBufferedImage()`
- `public ij.process.ImageProcessor createProcessor(int, int)`
- `public void snapshot()`
- `public void reset()`
- `public void reset(ij.process.ImageProcessor)`
- `public void swapPixelArrays()`
- `public void setSnapshotPixels(Object)`
- `public Object getSnapshotPixels()`
- `public int getPixel(int, int)`
- `public final int get(int, int)`
- `public final void set(int, int, int)`
- `public final int get(int)`
- `public final void set(int, int)`
- `public final float getf(int, int)`
- `public final void setf(int, int, float)`
- `public final float getf(int)`
- `public final void setf(int, float)`
- `public int[] getPixel(int, int, int[])`
- `public final void putPixel(int, int, int[])`
- `public double getInterpolatedPixel(double, double)`
- `public final int getPixelInterpolated(double, double)`
- `public final void putPixel(int, int, int)`
- `public void putPixelValue(int, int, double)`
- `public float getPixelValue(int, int)`
- `public void drawPixel(int, int)`
- `public Object getPixels()`
- `public Object getPixelsCopy()`
- `public void setPixels(Object)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public void applyTable(int[])`
- `private void process(int, double)`
- `public void invert()`
- `public void add(int)`
- `public void add(double)`
- `public void set(double)`
- `public void multiply(double)`
- `public void and(int)`
- `public void or(int)`
- `public void xor(int)`
- `public void gamma(double)`
- `public void log()`
- `public void exp()`
- `public void sqr()`
- `public void sqrt()`
- `public void abs()`
- `public void min(double)`
- `public void max(double)`
- `public void fill()`
- `public void fill(ij.process.ImageProcessor)`
- `public void convolve3x3(int[])`
- `public void filter(int)`
- `package void filter3x3(int, int[])`
- `public void rotate(double)`
- `public void flipVertical()`
- `public void noise(double)`
- `public ij.process.ImageProcessor crop()`
- `public ij.process.ImageProcessor duplicate()`
- `public void scale(double, double)`
- `private final double getInterpolatedPixel(double, double, float[])`
- `public ij.process.ImageProcessor resize(int, int)`
- `package ij.process.FloatProcessor downsize(int, int, String)`
- `private ij.process.FloatProcessor downsize1D(int, int, boolean)`
- `public double getBicubicInterpolatedPixel(double, double, ij.process.ImageProcessor)`
- `public void setColor(java.awt.Color)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setValue(double)`
- `public double getForegroundValue()`
- `public void setBackgroundValue(double)`
- `public double getBackgroundValue()`
- `public void setLutAnimation(boolean)`
- `public void setThreshold(double, double, int)`
- `public void convolve(float[], int, int)`
- `public int[] getHistogram()`
- `public void threshold(int)`
- `public void autoThreshold()`
- `public void medianFilter()`
- `public void erode()`
- `public void dilate()`
- `public ij.process.FloatProcessor toFloat(int, ij.process.FloatProcessor)`
- `public void setPixels(int, ij.process.FloatProcessor)`
- `public double minValue()`
- `public double maxValue()`
- `public int getBitDepth()`
- `public ij.process.ByteProcessor createMask()`

## `FloatStatistics`
- **Declaration**: `public class ij.process.FloatStatistics` extends `ij.process.ImageStatistics`
- **Meta**: Java classfile v52.0 | Source: `FloatStatistics.java` | Fields: 0 | Methods: 8

**Methods:**
- `public FloatStatistics(ij.process.ImageProcessor)`
- `public FloatStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `package void getStatistics(ij.process.ImageProcessor, double, double)`
- `package void getMode()`
- `package void calculateMoments(ij.process.ImageProcessor, double, double)`
- `package void getCentroid(ij.process.ImageProcessor, double, double)`
- `package void calculateAreaFraction(ij.process.ImageProcessor)`
- `package void getMedian(ij.process.ImageProcessor, double, double)`

## `FloodFiller`
- **Declaration**: `public class ij.process.FloodFiller`
- **Meta**: Java classfile v52.0 | Source: `FloodFiller.java` | Fields: 8 | Methods: 9

**Fields:**
- `package int maxStackSize`
- `package int[] xstack`
- `package int[] ystack`
- `package int stackSize`
- `package ij.process.ImageProcessor ip`
- `package int max`
- `package boolean isFloat`
- `package int count`

**Methods:**
- `public FloodFiller(ij.process.ImageProcessor)`
- `public boolean fill(int, int)`
- `public boolean fill8(int, int)`
- `public void particleAnalyzerFill(int, int, double, double, ij.process.ImageProcessor, java.awt.Rectangle)`
- `package final boolean inParticle(int, int, double, double)`
- `package final void push(int, int)`
- `package final int popx()`
- `package final int popy()`
- `package final void fillLine(ij.process.ImageProcessor, int, int, int)`

## `ImageConverter`
- **Declaration**: `public class ij.process.ImageConverter`
- **Meta**: Java classfile v52.0 | Source: `ImageConverter.java` | Fields: 3 | Methods: 20
- **Key Strings**: `8-bit`, `Unsupported conversion`, `16-bit`, `converted`, `convertAndCalibrate:`, `Converting to 16-bits:`, `Prefs.calibrateConversions = true;`, `setOption("CalibrateConversions",`, `);`, `ImageConverter.setDoScaling(`

**Fields:**
- `private ij.ImagePlus imp`
- `private int type`
- `private static boolean doScaling`

**Methods:**
- `public ImageConverter(ij.ImagePlus)`
- `public synchronized void convertToGray8()`
- `public void convertToGray16()`
- `public static void convertAndCalibrate(ij.ImagePlus, String)`
- `private static void convertStack(ij.ImagePlus, boolean, double, double)`
- `public static void record()`
- `public void convertToGray32()`
- `public void convertToRGB()`
- `public void convertToRGBStack()`
- `public void convertToHSB()`
- `public void convertToHSB32()`
- `public void convertToLab()`
- `public void convertRGBStackToRGB()`
- `public void convertHSBToRGB()`
- `public void convertHSB32ToRGB()`
- `public void convertLabToRGB()`
- `public void convertRGBtoIndexedColor(int)`
- `public static void setDoScaling(boolean)`
- `public static boolean getDoScaling()`
- `package static static {}`

## `ImageProcessor`
- **Declaration**: `public abstract class ij.process.ImageProcessor` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `ImageProcessor.java` | Fields: 128 | Methods: 258
- **Key Strings**: `IndexColorModel required`, `Null method`, `dark`, `no-reset`, `16`, `b&w`, `over`, `no-lut`, `Invalid method ("`, `")`

**Fields:**
- `public static final int BLACK` = `-16777216`
- `public static final double NO_THRESHOLD` = `-808080.0`
- `public static final int LEFT_JUSTIFY` = `0`
- `public static final int CENTER_JUSTIFY` = `1`
- `public static final int RIGHT_JUSTIFY` = `2`
- `public static final int ISODATA` = `0`
- `public static final int ISODATA2` = `1`
- `public static final int UPDATE_RED` = `1`
- `public static final int UPDATE_GREEN` = `2`
- `public static final int UPDATE_BLUE` = `3`
- `public static final int SET_FIRST_CHANNEL` = `4`
- `public static final int SUM_PROJECTION` = `5`
- `public static final int MAX_PROJECTION` = `6`
- `public static final int MIN_PROJECTION` = `7`
- `public static final int INVERT_PROJECTION` = `8`
- `public static final int NEAREST_NEIGHBOR` = `0`
- `public static final int NONE` = `0`
- `public static final int BILINEAR` = `1`
- `public static final int BICUBIC` = `2`
- `public static final int BLUR_MORE` = `0`
- `public static final int FIND_EDGES` = `1`
- `public static final int MEDIAN_FILTER` = `2`
- `public static final int MIN` = `3`
- `public static final int MAX` = `4`
- `public static final int CONVOLVE` = `5`
- `public static final int RED_LUT` = `0`
- `public static final int BLACK_AND_WHITE_LUT` = `1`
- `public static final int NO_LUT_UPDATE` = `2`
- `public static final int OVER_UNDER_LUT` = `3`
- `package static final int INVERT` = `0`
- `package static final int FILL` = `1`
- `package static final int ADD` = `2`
- `package static final int MULT` = `3`
- `package static final int AND` = `4`
- `package static final int OR` = `5`
- `package static final int XOR` = `6`
- `package static final int GAMMA` = `7`
- `package static final int LOG` = `8`
- `package static final int MINIMUM` = `9`
- `package static final int MAXIMUM` = `10`
- `package static final int SQR` = `11`
- `package static final int SQRT` = `12`
- `package static final int EXP` = `13`
- `package static final int ABS` = `14`
- `package static final int SET` = `15`
- `package static final String WRONG_LENGTH` = `"width*height!=pixels.length"`
- `package int fgColor`
- `protected int lineWidth`
- `protected int cx`
- `protected int cy`
- `protected java.awt.Font font`
- `protected java.awt.FontMetrics fontMetrics`
- `protected boolean antialiasedText`
- `protected boolean boldFont`
- `private static String[] interpolationMethods`
- `private static int overRed`
- `private static int overGreen`
- `private static int overBlue`
- `private static int underRed`
- `private static int underGreen`
- `private static int underBlue`
- `private static boolean useBicubic`
- `private int sliceNumber`
- `private ij.gui.Overlay overlay`
- `private boolean noReset`
- `private boolean histogram16`
- `private boolean addOne`
- `package ij.gui.ProgressBar progressBar`
- `protected int width`
- `protected int snapshotWidth`
- `protected int height`
- `protected int snapshotHeight`
- `protected int roiX`
- `protected int roiY`
- `protected int roiWidth`
- `protected int roiHeight`
- `protected int xMin`
- `protected int xMax`
- `protected int yMin`
- `protected int yMax`
- `package boolean snapshotCopyMode`
- `package ij.process.ImageProcessor mask`
- `protected java.awt.image.ColorModel baseCM`
- `protected java.awt.image.ColorModel cm`
- `protected byte[] rLUT1`
- `protected byte[] gLUT1`
- `protected byte[] bLUT1`
- `protected byte[] rLUT2`
- `protected byte[] gLUT2`
- `protected byte[] bLUT2`
- `protected boolean interpolate`
- `protected int interpolationMethod`
- `protected double minThreshold`
- `protected double maxThreshold`
- `protected int histogramSize`
- `protected double histogramMin`
- `protected double histogramMax`
- `protected float[] cTable`
- `protected boolean lutAnimation`
- `protected java.awt.image.MemoryImageSource source`
- `protected java.awt.Image img`
- `protected boolean newPixels`
- `protected java.awt.Color drawingColor`
- `protected int clipXMin`
- `protected int clipXMax`
- `protected int clipYMin`
- `protected int clipYMax`
- `protected int justification`
- `protected int lutUpdateMode`
- `protected java.awt.image.WritableRaster raster`
- `protected java.awt.image.BufferedImage image`
- `protected java.awt.image.BufferedImage fmImage`
- `protected java.awt.Graphics2D fmGraphics`
- `protected java.awt.image.ColorModel cm2`
- `protected java.awt.image.SampleModel sampleModel`
- `protected static java.awt.image.IndexColorModel defaultColorModel`
- `protected boolean minMaxSet`
- `protected static double seed`
- `protected static java.util.Random rnd`
- `protected boolean fillValueSet`
- `protected boolean inversionTested`
- `protected boolean invertedLut`
- `private ij.process.ImageProcessor dotMask`
- `package static final double a` = `0.5`
- `private byte[] bytes`
- `private int[] reds`
- `private int[] greens`
- `private int[] blues`

**Methods:**
- `public ImageProcessor()`
- `protected void showProgress(double)`
- `protected void hideProgress()`
- `public int getWidth()`
- `public int getHeight()`
- `public int getBitDepth()`
- `public java.awt.image.ColorModel getColorModel()`
- `private java.awt.image.IndexColorModel getIndexColorModel()`
- `public java.awt.image.ColorModel getCurrentColorModel()`
- `public void setColorModel(java.awt.image.ColorModel)`
- `public ij.process.LUT getLut()`
- `public void setLut(ij.process.LUT)`
- `protected void makeDefaultColorModel()`
- `public void invertLut()`
- `public int getBestIndex(java.awt.Color)`
- `public boolean isInvertedLut()`
- `public boolean isGrayscale()`
- `public boolean isColorLut()`
- `public boolean isPseudoColorLut()`
- `public boolean isDefaultLut()`
- `public abstract void setColor(java.awt.Color)`
- `public void setColor(String)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setColor(int)`
- `public void setColor(double)`
- `public abstract void setValue(double)`
- `public abstract double getForegroundValue()`
- `public boolean fillValueSet()`
- `public abstract void setBackgroundValue(double)`
- `public abstract double getBackgroundValue()`
- `public void setGlobalForegroundColor()`
- `public void setGlobalBackgroundColor()`
- `public abstract double getMin()`
- `public abstract double getMax()`
- `public abstract void setMinAndMax(double, double)`
- `public void resetMinAndMax()`
- `public void setThreshold(double, double)`
- `public void setThreshold(double, double, int)`
- `public void setAutoThreshold(String)`
- `public void setAutoThreshold(String, boolean, int)`
- `public void setAutoThreshold(ij.process.AutoThresholder$Method, boolean)`
- `public void setAutoThreshold(ij.process.AutoThresholder$Method, boolean, int)`
- `public void setAutoThreshold(int, int)`
- `public void scaleAndSetThreshold(double, double, int)`
- `public void resetThreshold()`
- `public double getMinThreshold()`
- `public double getMaxThreshold()`
- `public boolean isThreshold()`
- `public int getLutUpdateMode()`
- `public void setBinaryThreshold()`
- `public void resetBinaryThreshold()`
- `public void setRoi(java.awt.Rectangle)`
- `public void setRoi(int, int, int, int)`
- `public void setRoi(ij.gui.Roi)`
- `public void setRoi(java.awt.Polygon)`
- `public void resetRoi()`
- `public java.awt.Rectangle getRoi()`
- `public void setMask(ij.process.ImageProcessor)`
- `public ij.process.ImageProcessor getMask()`
- `public byte[] getMaskArray()`
- `public void setProgressBar(ij.gui.ProgressBar)`
- `public void setInterpolate(boolean)`
- `public void setInterpolationMethod(int)`
- `public int getInterpolationMethod()`
- `public static String[] getInterpolationMethods()`
- `public boolean getInterpolate()`
- `public boolean isKillable()`
- `private void process(int, double)`
- `public double[] getLine(double, double, double, double)`
- `public void getRow(int, int, int[], int)`
- `public float[] getRow(int, int, float[], int)`
- `public void getColumn(int, int, int[], int)`
- `public float[] getColumn(int, int, float[], int)`
- `public void putRow(int, int, int[], int)`
- `public void putRow(int, int, float[], int)`
- `public void putColumn(int, int, int[], int)`
- `public void putColumn(int, int, float[], int)`
- `public void moveTo(int, int)`
- `public void setLineWidth(int)`
- `public int getLineWidth()`
- `public void lineTo(int, int)`
- `public void drawLine(int, int, int, int)`
- `public void drawLine4(int, int, int, int)`
- `public void drawRect(int, int, int, int)`
- `public void fillRect(int, int, int, int)`
- `public void drawOval(int, int, int, int)`
- `public void fillOval(int, int, int, int)`
- `public void drawPolygon(java.awt.Polygon)`
- `public void fillPolygon(java.awt.Polygon)`
- `public void drawDot2(int, int)`
- `public void drawDot(int, int)`
- `private void setupFontMetrics()`
- `public void drawString(String)`
- `private void drawString2(String)`
- `public void drawString(String, int, int)`
- `public void drawString(String, int, int, java.awt.Color)`
- `public void setJustification(int)`
- `public void setFont(java.awt.Font)`
- `public void setFontSize(int)`
- `public void setAntialiasedText(boolean)`
- `public int getStringWidth(String)`
- `public java.awt.Rectangle getStringBounds(String)`
- `public java.awt.Font getFont()`
- `public java.awt.FontMetrics getFontMetrics()`
- `public void smooth()`
- `public void sharpen()`
- `public void findEdges()`
- `public abstract void flipVertical()`
- `public void flipHorizontal()`
- `public ij.process.ImageProcessor rotateRight()`
- `public ij.process.ImageProcessor rotateLeft()`
- `public void insert(ij.process.ImageProcessor, int, int)`
- `public String toString()`
- `public void fill()`
- `public abstract void fill(ij.process.ImageProcessor)`
- `public void fill(ij.gui.Roi)`
- `public void fillOutside(ij.gui.Roi)`
- `public void draw(ij.gui.Roi)`
- `public void drawRoi(ij.gui.Roi)`
- `public void drawOverlay(ij.gui.Overlay)`
- `public void setCalibrationTable(float[])`
- `public float[] getCalibrationTable()`
- `public void setHistogramSize(int)`
- `public int getHistogramSize()`
- `public void setHistogramRange(double, double)`
- `public double getHistogramMin()`
- `public double getHistogramMax()`
- `public abstract Object getPixels()`
- `public abstract Object getPixelsCopy()`
- `public abstract int getPixel(int, int)`
- `public abstract int get(int, int)`
- `public abstract int get(int)`
- `public abstract void set(int, int, int)`
- `public abstract void set(int, int)`
- `public abstract float getf(int, int)`
- `public abstract float getf(int)`
- `public abstract void setf(int, int, float)`
- `public abstract void setf(int, float)`
- `public int getPixelCount()`
- `public int[][] getIntArray()`
- `public void setIntArray(int[][])`
- `public float[][] getFloatArray()`
- `public void setFloatArray(float[][])`
- `public void getNeighborhood(int, int, double[][])`
- `public int[] getPixel(int, int, int[])`
- `public void putPixel(int, int, int[])`
- `public abstract double getInterpolatedPixel(double, double)`
- `public abstract int getPixelInterpolated(double, double)`
- `public final double getInterpolatedValue(double, double)`
- `public double getBicubicInterpolatedPixel(double, double, ij.process.ImageProcessor)`
- `package final double getBilinearInterpolatedPixel(double, double)`
- `public static final double cubic(double)`
- `private final double getInterpolatedEdgeValue(double, double)`
- `private float getEdgeValue(int, int)`
- `public abstract void putPixel(int, int, int)`
- `public double getValue(int, int)`
- `public abstract float getPixelValue(int, int)`
- `public abstract void putPixelValue(int, int, double)`
- `public abstract void drawPixel(int, int)`
- `public abstract void setPixels(Object)`
- `public abstract void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public abstract void applyTable(int[])`
- `public void invert()`
- `public void add(int)`
- `public void add(double)`
- `public void subtract(double)`
- `public void multiply(double)`
- `public void set(double)`
- `public void and(int)`
- `public void or(int)`
- `public void xor(int)`
- `public void gamma(double)`
- `public void log()`
- `public void ln()`
- `public void exp()`
- `public void sqr()`
- `public void sqrt()`
- `public void abs()`
- `public void min(double)`
- `public void max(double)`
- `public abstract java.awt.Image createImage()`
- `public java.awt.image.BufferedImage getBufferedImage()`
- `public abstract ij.process.ImageProcessor createProcessor(int, int)`
- `public abstract void snapshot()`
- `public abstract void reset()`
- `public abstract void swapPixelArrays()`
- `public abstract void reset(ij.process.ImageProcessor)`
- `public abstract void setSnapshotPixels(Object)`
- `public abstract Object getSnapshotPixels()`
- `public abstract void convolve3x3(int[])`
- `public abstract void filter(int)`
- `public abstract void medianFilter()`
- `public abstract void noise(double)`
- `public abstract ij.process.ImageProcessor crop()`
- `public void threshold(int, int)`
- `public abstract void threshold(int)`
- `public abstract ij.process.ImageProcessor duplicate()`
- `public abstract void scale(double, double)`
- `public abstract ij.process.ImageProcessor resize(int, int)`
- `public ij.process.ImageProcessor resize(int)`
- `public ij.process.ImageProcessor resize(int, int, boolean)`
- `protected ij.process.ImageProcessor resizeLinearly(int, int)`
- `public ij.process.ImageProcessor bin(int)`
- `public abstract void rotate(double)`
- `public void translate(double, double)`
- `public void translate(int, int, boolean)`
- `public abstract int[] getHistogram()`
- `public int[] getHistogram(int)`
- `public abstract void erode()`
- `public abstract void dilate()`
- `public void setLutAnimation(boolean)`
- `package void resetPixels(Object)`
- `public ij.process.ImageProcessor convertToByte(boolean)`
- `public ij.process.ImageProcessor convertToShort(boolean)`
- `public ij.process.ImageProcessor convertToFloat()`
- `public ij.process.ImageProcessor convertToRGB()`
- `public ij.process.ByteProcessor convertToByteProcessor()`
- `public ij.process.ByteProcessor convertToByteProcessor(boolean)`
- `public ij.process.ShortProcessor convertToShortProcessor()`
- `public ij.process.ShortProcessor convertToShortProcessor(boolean)`
- `public ij.process.FloatProcessor convertToFloatProcessor()`
- `public ij.process.ColorProcessor convertToColorProcessor()`
- `public abstract void convolve(float[], int, int)`
- `public void autoThreshold()`
- `public int getAutoThreshold()`
- `public int getAutoThreshold(int[])`
- `public void setClipRect(java.awt.Rectangle)`
- `protected String maskSizeError(ij.process.ImageProcessor)`
- `protected java.awt.image.SampleModel getIndexSampleModel()`
- `public java.awt.image.IndexColorModel getDefaultColorModel()`
- `public void setSnapshotCopyMode(boolean)`
- `public int getNChannels()`
- `public abstract ij.process.FloatProcessor toFloat(int, ij.process.FloatProcessor)`
- `public abstract void setPixels(int, ij.process.FloatProcessor)`
- `public double minValue()`
- `public double maxValue()`
- `public void updateComposite(int[], int)`
- `package byte[] create8BitImage()`
- `package void updateLutBytes()`
- `public static void setOverColor(int, int, int)`
- `public static void setUnderColor(int, int, int)`
- `public boolean isBinary()`
- `public boolean isSigned16Bit()`
- `public static void setUseBicubic(boolean)`
- `public ij.process.ImageStatistics getStats()`
- `public ij.process.ImageStatistics getStatistics()`
- `public void blurGaussian(double)`
- `public void applyMacro(String)`
- `public int getSliceNumber()`
- `public void setSliceNumber(int)`
- `public Object clone()`
- `public void setOverlay(ij.gui.Overlay)`
- `public ij.gui.Overlay getOverlay()`
- `protected int getProgressIncrement(int, int)`
- `public static void setRandomSeed(double)`
- `public ij.process.ByteProcessor createMask()`
- `protected static java.awt.image.IndexColorModel getThresholdColorModel(byte[], byte[], byte[])`
- `package static static {}`

## `ImageStatistics`
- **Declaration**: `public class ij.process.ImageStatistics` implements `ij.measure.Measurements`
- **Meta**: Java classfile v52.0 | Source: `ImageStatistics.java` | Fields: 49 | Methods: 16
- **Key Strings**: `Pixels are not byte, short, int or float`, `stats[count=`, `, mean=`, `, min=`, `, max=`

**Fields:**
- `public int[] histogram`
- `public int pixelCount`
- `public long longPixelCount`
- `public double dmode`
- `public int mode`
- `public double area`
- `public double min`
- `public double max`
- `public double mean`
- `public double median`
- `public double stdDev`
- `public double skewness`
- `public double kurtosis`
- `public double xCentroid`
- `public double yCentroid`
- `public double xCenterOfMass`
- `public double yCenterOfMass`
- `public double roiX`
- `public double roiY`
- `public double roiWidth`
- `public double roiHeight`
- `public double umean`
- `public double major`
- `public double minor`
- `public double angle`
- `public int[] histogram16`
- `protected long[] longHistogram`
- `public double areaFraction`
- `public int xstart`
- `public int ystart`
- `public boolean stackStatistics`
- `public double lowerThreshold`
- `public double upperThreshold`
- `public double histMin`
- `public double histMax`
- `public int histYMax`
- `public int maxCount`
- `public int nBins`
- `public double binSize`
- `protected int width`
- `protected int height`
- `protected int rx`
- `protected int ry`
- `protected int rw`
- `protected int rh`
- `protected double pw`
- `protected double ph`
- `protected ij.measure.Calibration cal`
- `package ij.process.EllipseFitter ef`

**Methods:**
- `public ImageStatistics()`
- `public static ij.process.ImageStatistics getStatistics(ij.process.ImageProcessor)`
- `public static ij.process.ImageStatistics getStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `package void getRawMinAndMax(int, int)`
- `package void getRawStatistics(int, int)`
- `package void calculateStdDev(double, double, double)`
- `package void setup(ij.process.ImageProcessor, ij.measure.Calibration)`
- `package void getCentroid(ij.process.ImageProcessor)`
- `package void fitEllipse(ij.process.ImageProcessor, int)`
- `public void drawEllipse(ij.process.ImageProcessor)`
- `package void calculateMedian(int[], int, int, ij.measure.Calibration)`
- `package void calculateAreaFraction(ij.process.ImageProcessor, int[])`
- `public double[] histogram()`
- `public long[] getHistogram()`
- `public String toString()`
- `protected void saveThreshold(double, double, ij.measure.Calibration)`

## `IntProcessor`
- **Declaration**: `public class ij.process.IntProcessor` extends `ij.process.ColorProcessor`
- **Meta**: Java classfile v52.0 | Source: `IntProcessor.java` | Fields: 1 | Methods: 13
- **Key Strings**: `IndexColorModel required`

**Fields:**
- `private byte[] pixels8`

**Methods:**
- `public IntProcessor(int, int)`
- `public IntProcessor(int, int, int[])`
- `public java.awt.Image createImage()`
- `private byte[] create8BitImage(boolean)`
- `package byte[] create8BitImage()`
- `package java.awt.Image createBufferedImage()`
- `public java.awt.image.BufferedImage getBufferedImage()`
- `public void setColorModel(java.awt.image.ColorModel)`
- `public float getPixelValue(int, int)`
- `public int getNChannels()`
- `public void findMinAndMax()`
- `public void resetMinAndMax()`
- `public void setMinAndMax(double, double, int)`

## `LUT`
- **Declaration**: `public class ij.process.LUT` extends `java.awt.image.IndexColorModel` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `LUT.java` | Fields: 4 | Methods: 12
- **Key Strings**: `rgb[0]=`, `, rgb[255]=`, `, min=`, `, max=`, `CurrentLUT`

**Fields:**
- `public static final String nameKey` = `"CurrentLUT"`
- `public double min`
- `public double max`
- `private java.awt.image.IndexColorModel cm`

**Methods:**
- `public LUT(byte[], byte[], byte[])`
- `public LUT(int, int, byte[], byte[], byte[])`
- `public LUT(java.awt.image.IndexColorModel, double, double)`
- `package static byte[] getReds(java.awt.image.IndexColorModel)`
- `package static byte[] getGreens(java.awt.image.IndexColorModel)`
- `package static byte[] getBlues(java.awt.image.IndexColorModel)`
- `public java.awt.image.IndexColorModel getColorModel()`
- `public byte[] getBytes()`
- `public ij.process.LUT createInvertedLut()`
- `public static ij.process.LUT createLutFromColor(java.awt.Color)`
- `public synchronized Object clone()`
- `public String toString()`

## `MedianCut`
- **Declaration**: `public class ij.process.MedianCut`
- **Meta**: Java classfile v52.0 | Source: `MedianCut.java` | Fields: 9 | Methods: 16
- **Key Strings**: `Building 32x32x32 RGB histogram`, `Median cut`, `Making inverse map`, `Creating 8-bit image`

**Fields:**
- `package static final int MAXCOLORS` = `256`
- `package static final int HSIZE` = `32768`
- `private int[] hist`
- `private int[] histPtr`
- `private ij.process.Cube[] list`
- `private int[] pixels32`
- `private int width`
- `private int height`
- `private java.awt.image.IndexColorModel cm`

**Methods:**
- `public MedianCut(int[], int, int)`
- `public MedianCut(ij.process.ColorProcessor)`
- `package int getColorCount()`
- `package java.awt.Color getModalColor()`
- `private final int rgb(int)`
- `private final int red(int)`
- `private final int green(int)`
- `private final int blue(int)`
- `public java.awt.Image convert(int)`
- `public ij.process.ImageProcessor convertToByte(int)`
- `package void Shrink(ij.process.Cube)`
- `package void makeInverseMap(int[], int)`
- `package void reorderColors(int[], int, int, int)`
- `package void restoreColorOrder(int[], int, int, int)`
- `package void quickSort(int[], int, int)`
- `package ij.process.ImageProcessor makeImage()`

## `PolygonFiller`
- **Declaration**: `public class ij.process.PolygonFiller`
- **Meta**: Java classfile v52.0 | Source: `PolygonFiller.java` | Fields: 19 | Methods: 17
- **Key Strings**: `: x=`, `y=`, `to`, `sl=`

**Fields:**
- `package int BLACK`
- `package int WHITE`
- `package int edges`
- `package int activeEdges`
- `package int[] x`
- `package int[] y`
- `package float[] xf`
- `package float[] yf`
- `package double xOffset`
- `package double yOffset`
- `package int n`
- `package double[] ex`
- `package int[] ey1`
- `package int[] ey2`
- `package double[] eslope`
- `package int yMin`
- `package int yMax`
- `package int[] sedge`
- `package int[] aedge`

**Methods:**
- `public PolygonFiller()`
- `public PolygonFiller(int[], int[], int)`
- `public PolygonFiller(float[], float[], int, double, double)`
- `public void setPolygon(int[], int[], int)`
- `public void setPolygon(float[], float[], int, double, double)`
- `package void allocateArrays(int)`
- `package void buildEdgeTable()`
- `public void fill(ij.process.ImageProcessor, java.awt.Rectangle)`
- `public ij.process.ImageProcessor getMask(int, int)`
- `public void fillByteProcessorMask(ij.process.ByteProcessor)`
- `package void shiftXValuesAndActivate(int)`
- `package void updateXCoordinates()`
- `package void sortActiveEdges()`
- `package void removeInactiveEdges(int)`
- `package void activateEdges(int)`
- `package void printEdges()`
- `package void printActiveEdges()`

## `ShortBlitter`
- **Declaration**: `public class ij.process.ShortBlitter` implements `ij.process.Blitter`
- **Meta**: Java classfile v52.0 | Source: `ShortBlitter.java` | Fields: 4 | Methods: 3

**Fields:**
- `private ij.process.ShortProcessor ip`
- `private int width`
- `private int height`
- `private short[] pixels`

**Methods:**
- `public void setTransparentColor(java.awt.Color)`
- `public ShortBlitter(ij.process.ShortProcessor)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`

## `ShortProcessor`
- **Declaration**: `public class ij.process.ShortProcessor` extends `ij.process.ImageProcessor`
- **Meta**: Java classfile v52.0 | Source: `ShortProcessor.java` | Fields: 10 | Methods: 99
- **Key Strings**: `width*height!=pixels.length`, `Type!=TYPE_USHORT_GRAY`, `lut.length!=65536`

**Fields:**
- `protected int min`
- `protected int max`
- `protected int snapshotMin`
- `protected int snapshotMax`
- `protected short[] pixels`
- `protected byte[] pixels8`
- `private short[] snapshotPixels`
- `private byte[] LUT`
- `protected boolean fixedScale`
- `private int bgValue`

**Methods:**
- `public ShortProcessor(int, int, short[], java.awt.image.ColorModel)`
- `public ShortProcessor(int, int)`
- `public ShortProcessor(java.awt.image.BufferedImage)`
- `package void init(int, int, short[], java.awt.image.ColorModel)`
- `public ShortProcessor(int, int, short[], java.awt.image.ColorModel, boolean)`
- `public ShortProcessor(int, int, boolean)`
- `public void findMinAndMax()`
- `public java.awt.Image createImage()`
- `private byte[] create8BitImage(boolean)`
- `package byte[] create8BitImage()`
- `package java.awt.Image createBufferedImage()`
- `public java.awt.image.BufferedImage getBufferedImage()`
- `public java.awt.image.BufferedImage get16BitBufferedImage()`
- `public ij.process.ImageProcessor createProcessor(int, int)`
- `public void snapshot()`
- `public void reset()`
- `public void reset(ij.process.ImageProcessor)`
- `public void swapPixelArrays()`
- `public void setSnapshotPixels(Object)`
- `public Object getSnapshotPixels()`
- `public double getMin()`
- `public double getMax()`
- `public void setMinAndMax(double, double)`
- `public void resetMinAndMax()`
- `public int getPixel(int, int)`
- `public int get(int, int)`
- `public final void set(int, int, int)`
- `public final int get(int)`
- `public final void set(int, int)`
- `public final float getf(int, int)`
- `public final void setf(int, int, float)`
- `public final float getf(int)`
- `public final void setf(int, float)`
- `public double getInterpolatedPixel(double, double)`
- `public final int getPixelInterpolated(double, double)`
- `public final void putPixel(int, int, int)`
- `public void putPixelValue(int, int, double)`
- `public void drawPixel(int, int)`
- `public float getPixelValue(int, int)`
- `public Object getPixels()`
- `public Object getPixelsCopy()`
- `public void setPixels(Object)`
- `package void getRow2(int, int, int[], int)`
- `package void putColumn2(int, int, int[], int)`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public void applyTable(int[])`
- `protected void process(int, double)`
- `public void invert()`
- `public void add(int)`
- `public void add(double)`
- `public void set(double)`
- `public void multiply(double)`
- `public void and(int)`
- `public void or(int)`
- `public void xor(int)`
- `public void gamma(double)`
- `public void log()`
- `public void exp()`
- `public void sqr()`
- `public void sqrt()`
- `public void abs()`
- `public void min(double)`
- `public void max(double)`
- `public void fill()`
- `public void fill(ij.process.ImageProcessor)`
- `public void convolve3x3(int[])`
- `public void filter(int)`
- `package void filter3x3(int, int[])`
- `public void rotate(double)`
- `public void flipVertical()`
- `public void scale(double, double)`
- `private final double getInterpolatedPixel(double, double, short[])`
- `public ij.process.ImageProcessor resize(int, int)`
- `public ij.process.ImageProcessor crop()`
- `public ij.process.ImageProcessor duplicate()`
- `public void setColor(java.awt.Color)`
- `public void setBackgroundColor(java.awt.Color)`
- `public void setValue(double)`
- `public double getForegroundValue()`
- `public void setBackgroundValue(double)`
- `public double getBackgroundValue()`
- `public int[] getHistogram()`
- `package int[] getHistogram(ij.process.ImageProcessor)`
- `package int[] getHistogram2()`
- `private int[] getHistogram2(ij.process.ImageProcessor)`
- `public void setLutAnimation(boolean)`
- `public void setThreshold(double, double, int)`
- `public void convolve(float[], int, int)`
- `public void noise(double)`
- `public void threshold(int)`
- `public ij.process.FloatProcessor toFloat(int, ij.process.FloatProcessor)`
- `public void setPixels(int, ij.process.FloatProcessor)`
- `public double maxValue()`
- `public int getBitDepth()`
- `public boolean isSigned16Bit()`
- `public ij.process.ByteProcessor createMask()`
- `public void medianFilter()`
- `public void erode()`
- `public void dilate()`

## `ShortStatistics`
- **Declaration**: `public class ij.process.ShortStatistics` extends `ij.process.ImageStatistics`
- **Meta**: Java classfile v52.0 | Source: `ShortStatistics.java` | Fields: 0 | Methods: 8

**Methods:**
- `public ShortStatistics(ij.process.ImageProcessor)`
- `public ShortStatistics(ij.process.ImageProcessor, int, ij.measure.Calibration)`
- `package void getRawMinAndMax(int[], int, int)`
- `package void getStatistics(ij.process.ImageProcessor, int[], int, int, float[])`
- `package void getMode()`
- `package void getCentroid(ij.process.ImageProcessor, int, int)`
- `package void calculateMoments(ij.process.ImageProcessor, int, int, float[])`
- `package void getCalibratedMinAndMax(int[], int, int, float[])`

## `SignedShortProcessor`
- **Declaration**: `public class ij.process.SignedShortProcessor` extends `ij.process.ShortProcessor`
- **Meta**: Java classfile v52.0 | Source: `SignedShortProcessor.java` | Fields: 0 | Methods: 8

**Methods:**
- `public SignedShortProcessor(int, int)`
- `public SignedShortProcessor(ij.process.ShortProcessor)`
- `public void findMinAndMax()`
- `public java.awt.Image createImage()`
- `private byte[] create8BitImage(boolean)`
- `public int getPixel(int, int)`
- `public final int get(int, int)`
- `protected void process(int, double)`

## `StackConverter`
- **Declaration**: `public class ij.process.StackConverter`
- **Meta**: Java classfile v52.0 | Source: `StackConverter.java` | Fields: 5 | Methods: 11
- **Key Strings**: `Stack required`, `8-bit`, `Converting to 8-bits:`, `Unsupported conversion`, `16-bit`, `Converting to 16-bits:`, `Converting to 32-bits:`, `Converting to RGB:`, `RGB stack required`, `composite`

**Fields:**
- `package ij.ImagePlus imp`
- `package int type`
- `package int nSlices`
- `package int width`
- `package int height`

**Methods:**
- `public StackConverter(ij.ImagePlus)`
- `public void convertToGray8()`
- `package void convertRGBToGray8()`
- `public void convertToGray16()`
- `public void convertToGray32()`
- `public void convertToRGB()`
- `public void convertToRGBHyperstack()`
- `public void convertToHSBHyperstack()`
- `public void convertToHSB32Hyperstack()`
- `public void convertToLabHyperstack()`
- `public void convertToIndexedColor(int)`

## `StackProcessor`
- **Declaration**: `public class ij.process.StackProcessor`
- **Meta**: Java classfile v52.0 | Source: `StackProcessor.java` | Fields: 20 | Methods: 22
- **Key Strings**: `Flip:`, `Scale:`, `Invert:`, `Apply:`, `Resize:`, `StackProcessor.resize`, `Rotate:`

**Fields:**
- `public static final int FILTER_MEAN` = `10`
- `public static final int FILTER_MEDIAN` = `11`
- `public static final int FILTER_MIN` = `12`
- `public static final int FILTER_MAX` = `13`
- `public static final int FILTER_VAR` = `14`
- `public static final int FILTER_MAXLOCAL` = `15`
- `private ij.ImageStack stack`
- `private ij.process.ImageProcessor ip`
- `package int nSlices`
- `package double xScale`
- `package double yScale`
- `package int[] table`
- `package double fillValue`
- `package float[] voxels`
- `package static final int FLIPH` = `0`
- `package static final int FLIPV` = `1`
- `package static final int SCALE` = `2`
- `package static final int INVERT` = `3`
- `package static final int APPLY_TABLE` = `4`
- `package static final int SCALE_WITH_FILL` = `5`

**Methods:**
- `public StackProcessor(ij.ImageStack)`
- `public StackProcessor(ij.ImageStack, ij.process.ImageProcessor)`
- `package void process(int)`
- `public void invert()`
- `public void flipHorizontal()`
- `public void flipVertical()`
- `public void applyTable(int[])`
- `public void scale(double, double)`
- `public void scale(double, double, double)`
- `public ij.ImageStack resize(int, int)`
- `public ij.ImageStack resize(int, int, boolean)`
- `public ij.ImageStack crop(int, int, int, int)`
- `package ij.ImageStack rotate90Degrees(boolean)`
- `public ij.ImageStack rotateRight()`
- `public ij.ImageStack rotateLeft()`
- `public void copyBits(ij.process.ImageProcessor, int, int, int)`
- `public void copyBits(ij.ImageStack, int, int, int)`
- `private void copyBits(ij.process.ImageProcessor, ij.ImageStack, int, int, int)`
- `package void showStatus(String, int, int)`
- `private int[] createKernelEllipsoid(float, float, float)`
- `public void filter3D(ij.ImageStack, float, float, float, int, int, int)`
- `private ij.util.ArrayUtil getNeighborhood(int[], int, int, int, int, float, float, float)`

## `StackStatistics`
- **Declaration**: `public class ij.process.StackStatistics` extends `ij.process.ImageStatistics`
- **Meta**: Java classfile v52.0 | Source: `StackStatistics.java` | Fields: 0 | Methods: 12
- **Key Strings**: `Calculating stack histogram...`

**Methods:**
- `public StackStatistics(ij.ImagePlus)`
- `public StackStatistics(ij.ImagePlus, int, double, double)`
- `package void doCalculations(ij.ImagePlus, int, double, double)`
- `package void sum8BitHistograms(ij.ImagePlus)`
- `private void copyHistogram(int)`
- `package void getRawStatistics(long[], int, int)`
- `package void getRawMinAndMax(long[], int, int)`
- `package void sum16BitHistograms(ij.ImagePlus)`
- `package void getRaw16BitMinAndMax(long[], int, int)`
- `package void get16BitStatistics(long[], int, int)`
- `package double getMode(ij.measure.Calibration)`
- `package double getMedian(long[], int, int, ij.measure.Calibration)`

## `TypeConverter`
- **Declaration**: `public class ij.process.TypeConverter`
- **Meta**: Java classfile v52.0 | Source: `TypeConverter.java` | Fields: 9 | Methods: 13

**Fields:**
- `private static final int BYTE` = `0`
- `private static final int SHORT` = `1`
- `private static final int FLOAT` = `2`
- `private static final int RGB` = `3`
- `private ij.process.ImageProcessor ip`
- `private int type`
- `package boolean doScaling`
- `package int width`
- `package int height`

**Methods:**
- `public TypeConverter(ij.process.ImageProcessor, boolean)`
- `public ij.process.ImageProcessor convertToByte()`
- `package ij.process.ByteProcessor convertShortToByte()`
- `package ij.process.ByteProcessor convertFloatToByte()`
- `package ij.process.ByteProcessor convertRGBToByte()`
- `package ij.process.FloatProcessor convertRGBToFloat()`
- `public ij.process.ImageProcessor convertToShort()`
- `package ij.process.ShortProcessor convertByteToShort()`
- `package ij.process.ShortProcessor convertFloatToShort()`
- `public ij.process.ImageProcessor convertToFloat(float[])`
- `package ij.process.FloatProcessor convertByteToFloat(float[])`
- `package ij.process.FloatProcessor convertShortToFloat(float[])`
- `public ij.process.ImageProcessor convertToRGB()`
