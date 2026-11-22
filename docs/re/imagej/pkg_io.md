# Package `ij.io` — Complete Class & Method Catalog

- **Source**: `/usr/share/java/ij.jar` (ImageJ 1.54g)
- **Top-level classes**: 21 | **Inner classes**: 4 | **Total fields**: 431 | **Total methods**: 393

## Class Index

- `ij.io.BitBuffer` — 7 fields, 2 methods
- `ij.io.ByteVector` — 2 fields, 9 methods
- `ij.io.DirectoryChooser` (+1 inner) — 2 fields, 8 methods
- `ij.io.DragAndDropHandler` — 1 fields, 4 methods
- `ij.io.FileInfo` — 89 fields, 9 methods
- `ij.io.FileOpener` — 7 fields, 24 methods
- `ij.io.FileSaver` — 9 fields, 44 methods
- `ij.io.ImageReader` — 16 fields, 31 methods
- `ij.io.ImageWriter` — 3 fields, 17 methods
- `ij.io.ImportDialog` — 34 fields, 11 methods
- `ij.io.LogStream` — 10 fields, 18 methods
- `ij.io.OpenDialog` (+1 inner) — 9 fields, 20 methods
- `ij.io.Opener` (+1 inner) — 32 fields, 58 methods
- `ij.io.PluginClassLoader` — 1 fields, 6 methods
- `ij.io.RandomAccessStream` — 9 fields, 17 methods
- `ij.io.RoiDecoder` — 79 fields, 18 methods
- `ij.io.RoiEncoder` — 23 fields, 19 methods
- `ij.io.SaveDialog` (+1 inner) — 4 fields, 18 methods
- `ij.io.TextEncoder` — 3 fields, 2 methods
- `ij.io.TiffDecoder` — 56 fields, 32 methods
- `ij.io.TiffEncoder` — 23 fields, 18 methods

---

## `BitBuffer`
- **Declaration**: `public class ij.io.BitBuffer`
- **Meta**: Java classfile v52.0 | Source: `BitBuffer.java` | Fields: 7 | Methods: 2

**Fields:**
- `private int currentByte`
- `private int currentBit`
- `private byte[] byteBuffer`
- `private int eofByte`
- `private int[] backMask`
- `private int[] frontMask`
- `private boolean eofFlag`

**Methods:**
- `public BitBuffer(byte[])`
- `public int getBits(int)`

## `ByteVector`
- **Declaration**: `class ij.io.ByteVector`
- **Meta**: Java classfile v52.0 | Source: `ImageReader.java` | Fields: 2 | Methods: 9

**Fields:**
- `private byte[] data`
- `private int size`

**Methods:**
- `public ByteVector()`
- `public ByteVector(int)`
- `public ByteVector(byte[])`
- `public void add(byte)`
- `public int size()`
- `public void add(byte[])`
- `package void doubleCapacity()`
- `public void clear()`
- `public byte[] toByteArray()`

## `DirectoryChooser`
- **Declaration**: `public class ij.io.DirectoryChooser`
- **Meta**: Java classfile v52.0 | Source: `DirectoryChooser.java` | Fields: 2 | Methods: 8 | Inner classes: 1
- **Key Strings**: `DirectoryChooser-setCurrentDir:`, `Select`, `apple.awt.fileDialogForDirectories`, `true`, `DirectoryChooser: dir="`, `",  file="`, `false`, `DirectoryChooser.getDirectory:`

**Fields:**
- `private String directory`
- `private String title`

**Methods:**
- `public DirectoryChooser(String)`
- `package void getDirectoryUsingJFileChooser(String)`
- `package void getDirectoryUsingJFileChooserOnThisThread(String)`
- `package void getDirectoryUsingFileDialog(String)`
- `public String getDirectory()`
- `public static void setDefaultDirectory(String)`
- `package static synthetic String access$002(ij.io.DirectoryChooser, String)`
- `package static synthetic String access$000(ij.io.DirectoryChooser)`

### `DirectoryChooser$1`
- **Declaration**: `class ij.io.DirectoryChooser$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `DirectoryChooser.java` | Fields: 2 | Methods: 2
- **Key Strings**: `DirectoryChooser-setCurrentDir:`, `Select`

**Fields:**
- `package final synthetic String val$title`
- `package final synthetic ij.io.DirectoryChooser this$0`

**Methods:**
- `package DirectoryChooser$1(ij.io.DirectoryChooser, String)`
- `public void run()`


## `DragAndDropHandler`
- **Declaration**: `public class ij.io.DragAndDropHandler` extends `javax.swing.TransferHandler`
- **Meta**: Java classfile v52.0 | Source: `DragAndDropHandler.java` | Fields: 1 | Methods: 4
- **Key Strings**: `dragAndDrop FileList size=`, `first:`, `dragAndDrop str=`, `[\n\r]+`, `text/uri-list`, `text/plain`

**Fields:**
- `private javax.swing.JFileChooser jFileChooser`

**Methods:**
- `public DragAndDropHandler(javax.swing.JFileChooser)`
- `public boolean canImport(javax.swing.JComponent, java.awt.datatransfer.DataFlavor[])`
- `public boolean importData(javax.swing.JComponent, java.awt.datatransfer.Transferable)`
- `public boolean isSupportedTransferFlavor(java.awt.datatransfer.DataFlavor)`

## `FileInfo`
- **Declaration**: `public class ij.io.FileInfo` implements `Cloneable`
- **Meta**: Java classfile v52.0 | Source: `FileInfo.java` | Fields: 89 | Methods: 9
- **Key Strings**: `Untitled`, `name=`, `, dir=`, `, width=`, `, height=`, `, nImages=`, `, offset=`, `, gap=`, `, type=`, `, byteOrder=`

**Fields:**
- `public static final int GRAY8` = `0`
- `public static final int GRAY16_SIGNED` = `1`
- `public static final int GRAY16_UNSIGNED` = `2`
- `public static final int GRAY32_INT` = `3`
- `public static final int GRAY32_FLOAT` = `4`
- `public static final int COLOR8` = `5`
- `public static final int RGB` = `6`
- `public static final int RGB_PLANAR` = `7`
- `public static final int BITMAP` = `8`
- `public static final int ARGB` = `9`
- `public static final int BGR` = `10`
- `public static final int GRAY32_UNSIGNED` = `11`
- `public static final int RGB48` = `12`
- `public static final int GRAY12_UNSIGNED` = `13`
- `public static final int GRAY24_UNSIGNED` = `14`
- `public static final int BARG` = `15`
- `public static final int GRAY64_FLOAT` = `16`
- `public static final int RGB48_PLANAR` = `17`
- `public static final int ABGR` = `18`
- `public static final int CMYK` = `19`
- `public static final int GRAY10_UNSIGNED` = `20`
- `public static final int UNKNOWN` = `0`
- `public static final int RAW` = `1`
- `public static final int TIFF` = `2`
- `public static final int GIF_OR_JPG` = `3`
- `public static final int FITS` = `4`
- `public static final int BMP` = `5`
- `public static final int DICOM` = `6`
- `public static final int ZIP_ARCHIVE` = `7`
- `public static final int PGM` = `8`
- `public static final int IMAGEIO` = `9`
- `public static final int COMPRESSION_UNKNOWN` = `0`
- `public static final int COMPRESSION_NONE` = `1`
- `public static final int LZW` = `2`
- `public static final int LZW_WITH_DIFFERENCING` = `3`
- `public static final int JPEG` = `4`
- `public static final int PACK_BITS` = `5`
- `public static final int ZIP` = `6`
- `public static final int ZIP_WITH_DIFFERENCING` = `7`
- `public int fileFormat`
- `public int fileType`
- `public String fileName`
- `public String directory`
- `public String url`
- `public int width`
- `public int height`
- `public int offset`
- `public int nImages`
- `public int gapBetweenImages`
- `public boolean whiteIsZero`
- `public boolean intelByteOrder`
- `public int compression`
- `public int[] stripOffsets`
- `public int[] stripLengths`
- `public int rowsPerStrip`
- `public int lutSize`
- `public byte[] reds`
- `public byte[] greens`
- `public byte[] blues`
- `public Object pixels`
- `public String debugInfo`
- `public String[] sliceLabels`
- `public String info`
- `public java.io.InputStream inputStream`
- `public ij.VirtualStack virtualStack`
- `public int sliceNumber`
- `public double pixelWidth`
- `public double pixelHeight`
- `public double pixelDepth`
- `public String unit`
- `public int calibrationFunction`
- `public double[] coefficients`
- `public String valueUnit`
- `public double frameInterval`
- `public String description`
- `public long longOffset`
- `public long longGap`
- `public int[] metaDataTypes`
- `public byte[][] metaData`
- `public double[] displayRanges`
- `public byte[][] channelLuts`
- `public byte[] plot`
- `public byte[] roi`
- `public byte[][] overlay`
- `public int samplesPerPixel`
- `public String openNextDir`
- `public String openNextName`
- `public String[] properties`
- `public boolean imageSaved`

**Methods:**
- `public FileInfo()`
- `public String getFilePath()`
- `public final long getOffset()`
- `public final long getGap()`
- `public int getBytesPerPixel()`
- `public String toString()`
- `public String getCode()`
- `private String getType()`
- `public synchronized Object clone()`

## `FileOpener`
- **Declaration**: `public class ij.io.FileOpener`
- **Meta**: Java classfile v52.0 | Source: `FileOpener.java` | Fields: 7 | Methods: 24
- **Key Strings**: `FileInfo:`, `Red`, `Green`, `Blue`, `Gray`, `mode=color`, `mode=gray`, `Invert`, `Info`, `Slice_Label`

**Fields:**
- `private ij.io.FileInfo fi`
- `private int width`
- `private int height`
- `private static boolean showConflictMessage`
- `private double minValue`
- `private double maxValue`
- `private static boolean silentMode`

**Methods:**
- `public FileOpener(ij.io.FileInfo)`
- `public ij.ImagePlus openImage()`
- `public void open()`
- `public ij.ImagePlus open(boolean)`
- `public ij.process.ImageProcessor openProcessor()`
- `package void setOverlay(ij.ImagePlus, byte[][])`
- `package ij.ImagePlus openStack(java.awt.image.ColorModel, boolean)`
- `private void decodeAndSetRoi(ij.ImagePlus, ij.io.FileInfo)`
- `package void setStackDisplayRange(ij.ImagePlus)`
- `public void revertToSaved(ij.ImagePlus)`
- `package void setCalibration(ij.ImagePlus)`
- `package void checkForCalibrationConflict(ij.ImagePlus, ij.measure.Calibration)`
- `public java.awt.image.ColorModel createColorModel(ij.io.FileInfo)`
- `public java.io.InputStream createInputStream(ij.io.FileInfo) throws java.io.IOException, java.net.MalformedURLException`
- `package static boolean validateFileInfo(java.io.File, ij.io.FileInfo)`
- `package static void error(String, ij.io.FileInfo, long, long)`
- `package Object readPixels(ij.io.FileInfo)`
- `public java.util.Properties decodeDescriptionString(ij.io.FileInfo)`
- `private Double getNumber(java.util.Properties, String)`
- `private double getDouble(java.util.Properties, String)`
- `private boolean getBoolean(java.util.Properties, String)`
- `public static void setShowConflictMessage(boolean)`
- `package static void setSilentMode(boolean)`
- `package static static {}`

## `FileSaver`
- **Declaration**: `public class ij.io.FileSaver`
- **Meta**: Java classfile v52.0 | Source: `FileSaver.java` | Fields: 9 | Methods: 44
- **Key Strings**: `Save as TIFF`, `" already exists.\nDo you want to replace it?`, `Replace`, `Saving`, `tif`, `Save as`, `TIFF`, `.tif`, `FHT`, `FFT of`

**Fields:**
- `public static final int DEFAULT_JPEG_QUALITY` = `85`
- `private static int jpegQuality`
- `private static int bsize`
- `private static String defaultDirectory`
- `private ij.ImagePlus imp`
- `private ij.io.FileInfo fi`
- `private String name`
- `private String directory`
- `private boolean saveName`

**Methods:**
- `public FileSaver(ij.ImagePlus)`
- `public boolean save()`
- `package String getPath(String, String)`
- `public boolean saveAsTiff()`
- `public boolean saveAsTiff(String)`
- `private void setupFFTSave()`
- `public static byte[][] getOverlay(ij.ImagePlus)`
- `public boolean saveAsTiffStack(String)`
- `public byte[] serialize()`
- `public void saveDisplayRangesAndLuts(ij.ImagePlus, ij.io.FileInfo)`
- `public boolean saveAsZip()`
- `public boolean saveAsZip(String)`
- `public static boolean okForGif(ij.ImagePlus)`
- `public boolean saveAsGif()`
- `public boolean saveAsGif(String)`
- `public static boolean okForJpeg(ij.ImagePlus)`
- `public boolean saveAsJpeg()`
- `public boolean saveAsJpeg(String)`
- `public boolean saveAsBmp()`
- `public boolean saveAsBmp(String)`
- `public boolean saveAsPgm()`
- `public boolean saveAsPgm(String)`
- `public boolean saveAsPng()`
- `public boolean saveAsPng(String)`
- `public boolean saveAsFits()`
- `public boolean saveAsFits(String)`
- `public static boolean okForFits(ij.ImagePlus)`
- `public boolean saveAsRaw()`
- `public boolean saveAsRaw(String)`
- `public boolean saveAsRawStack(String)`
- `public boolean saveAsText()`
- `public boolean saveAsText(String)`
- `public boolean saveAsLut()`
- `public boolean saveAsLut(String)`
- `public void updateImagePlus(String, int)`
- `private void updateImp(ij.io.FileInfo, int)`
- `private void showErrorMessage(String, String, java.io.IOException)`
- `private void error(String)`
- `public String getDescriptionString()`
- `package void appendEscapedLine(StringBuffer, String)`
- `public static void setJpegQuality(int)`
- `public static int getJpegQuality()`
- `public static void setBufferSize(int)`
- `package static static {}`

## `ImageReader`
- **Declaration**: `public class ij.io.ImageReader`
- **Meta**: Java classfile v52.0 | Source: `ImageReader.java` | Fields: 16 | Methods: 31
- **Key Strings**: `ImageReader.read16bit, offset=`, `ImageJ cannot open 48-bit compressed TIFFs with predictors`, `ImageJ cannot open 1-bit LZW compressed TIFFs`

**Fields:**
- `private static final int CLEAR_CODE` = `256`
- `private static final int EOI_CODE` = `257`
- `private ij.io.FileInfo fi`
- `private int width`
- `private int height`
- `private long skipCount`
- `private int bytesPerPixel`
- `private int bufferSize`
- `private int nPixels`
- `private long byteCount`
- `private boolean showProgressBar`
- `private int eofErrorCount`
- `private int imageCount`
- `private long startTime`
- `public double min`
- `public double max`

**Methods:**
- `public ImageReader(ij.io.FileInfo)`
- `package void eofError()`
- `package byte[] read8bitImage(java.io.InputStream) throws java.io.IOException`
- `package byte[] readCompressed8bitImage(java.io.InputStream) throws java.io.IOException`
- `package short[] read16bitImage(java.io.InputStream) throws java.io.IOException`
- `package short[] readCompressed16bitImage(java.io.InputStream) throws java.io.IOException`
- `package float[] read32bitImage(java.io.InputStream) throws java.io.IOException`
- `package float[] readCompressed32bitImage(java.io.InputStream) throws java.io.IOException`
- `package float[] read64bitImage(java.io.InputStream) throws java.io.IOException`
- `package int[] readChunkyRGB(java.io.InputStream) throws java.io.IOException`
- `package int[] readCompressedChunkyRGB(java.io.InputStream) throws java.io.IOException`
- `package int[] readJPEG(java.io.InputStream) throws java.io.IOException`
- `package int[] readPlanarRGB(java.io.InputStream) throws java.io.IOException`
- `package int[] readCompressedPlanarRGBImage(java.io.InputStream) throws java.io.IOException`
- `private void showProgress(int, int)`
- `private void showProgress(long, long)`
- `package Object readRGB48(java.io.InputStream) throws java.io.IOException`
- `package Object readCompressedRGB48(java.io.InputStream) throws java.io.IOException`
- `package Object readRGB48Planar(java.io.InputStream) throws java.io.IOException`
- `package short[] read10bitImage(java.io.InputStream) throws java.io.IOException`
- `package short[] read12bitImage(java.io.InputStream) throws java.io.IOException`
- `package float[] read24bitImage(java.io.InputStream) throws java.io.IOException`
- `package byte[] read1bitImage(java.io.InputStream) throws java.io.IOException`
- `package void skip(java.io.InputStream) throws java.io.IOException`
- `public Object readPixels(java.io.InputStream)`
- `public Object readPixels(java.io.InputStream, long)`
- `public Object readPixels(String)`
- `private byte[] uncompress(byte[])`
- `public byte[] zipUncompress(byte[])`
- `public byte[] lzwUncompress(byte[])`
- `public byte[] packBitsUncompress(byte[], int)`

## `ImageWriter`
- **Declaration**: `public class ij.io.ImageWriter`
- **Meta**: Java classfile v52.0 | Source: `ImageWriter.java` | Fields: 3 | Methods: 17
- **Key Strings**: `Writing:`, `FlipTheseImages`, `ImageWriter:`, `ImageWriter: fi.pixels==null`, `ImageWriter: fi.pixels not a stack`

**Fields:**
- `private ij.io.FileInfo fi`
- `private boolean showProgressBar`
- `private boolean savingStack`

**Methods:**
- `public ImageWriter(ij.io.FileInfo)`
- `private void showProgress(double)`
- `package void write8BitImage(java.io.OutputStream, byte[]) throws java.io.IOException`
- `package void write8BitStack(java.io.OutputStream, Object[]) throws java.io.IOException`
- `package void write8BitVirtualStack(java.io.OutputStream, ij.VirtualStack) throws java.io.IOException`
- `package void write16BitImage(java.io.OutputStream, short[]) throws java.io.IOException`
- `package void write16BitStack(java.io.OutputStream, Object[]) throws java.io.IOException`
- `package void write16BitVirtualStack(java.io.OutputStream, ij.VirtualStack) throws java.io.IOException`
- `package void writeRGB48Image(java.io.OutputStream, Object[]) throws java.io.IOException`
- `package void writeFloatImage(java.io.OutputStream, float[]) throws java.io.IOException`
- `private int getCount(long)`
- `package void writeFloatStack(java.io.OutputStream, Object[]) throws java.io.IOException`
- `package void writeFloatVirtualStack(java.io.OutputStream, ij.VirtualStack) throws java.io.IOException`
- `package void writeRGBImage(java.io.OutputStream, int[]) throws java.io.IOException`
- `package void writeRGBStack(java.io.OutputStream, Object[]) throws java.io.IOException`
- `package void writeRGBVirtualStack(java.io.OutputStream, ij.VirtualStack) throws java.io.IOException`
- `public void write(java.io.OutputStream) throws java.io.IOException`

## `ImportDialog`
- **Declaration**: `public class ij.io.ImportDialog`
- **Meta**: Java classfile v52.0 | Source: `ImportDialog.java` | Fields: 34 | Methods: 11
- **Key Strings**: `Importing:`, `Import>Raw...`, `Image type:`, `Width:`, `pixels`, `Height:`, `Offset to first image:`, `bytes`, `Number of images:`, `Gap between images:`

**Fields:**
- `private String fileName`
- `private String directory`
- `package static final String TYPE` = `"raw.type"`
- `package static final String WIDTH` = `"raw.width"`
- `package static final String HEIGHT` = `"raw.height"`
- `package static final String OFFSET` = `"raw.offset"`
- `package static final String N` = `"raw.n"`
- `package static final String GAP` = `"raw.gap"`
- `package static final String OPTIONS` = `"raw.options"`
- `package static final int WHITE_IS_ZERO` = `1`
- `package static final int INTEL_BYTE_ORDER` = `2`
- `package static final int OPEN_ALL` = `4`
- `private static int sChoiceSelection`
- `private static int sWidth`
- `private static int sHeight`
- `private static long sOffset`
- `private static int sNImages`
- `private static long sGapBetweenImages`
- `private static boolean sWhiteIsZero`
- `private static boolean sIntelByteOrder`
- `private static boolean sVirtual`
- `private int choiceSelection`
- `private int width`
- `private int height`
- `private long offset`
- `private int nImages`
- `private long gapBetweenImages`
- `private boolean whiteIsZero`
- `private boolean intelByteOrder`
- `private boolean virtual`
- `private static int options`
- `private static ij.io.FileInfo lastFileInfo`
- `private boolean openAll`
- `private static String[] types`

**Methods:**
- `public ImportDialog(String, String)`
- `public ImportDialog()`
- `package boolean showDialog()`
- `package void openAll(String, String[], ij.io.FileInfo)`
- `public void openImage()`
- `public ij.io.FileInfo getFileInfo()`
- `public static void savePreferences(java.util.Properties)`
- `public static ij.io.FileInfo getLastFileInfo()`
- `private void getDimensionsFromName(String)`
- `private void guessFormat(String, String)`
- `package static static {}`

## `LogStream`
- **Declaration**: `public class ij.io.LogStream` extends `java.io.PrintStream`
- **Meta**: Java classfile v52.0 | Source: `LogStream.java` | Fields: 10 | Methods: 18
- **Key Strings**: `line.separator`, `out>`, `err >`

**Fields:**
- `private static String outPrefix`
- `private static String errPrefix`
- `private static java.io.PrintStream originalSystemOut`
- `private static java.io.PrintStream originalSystemErr`
- `private static java.io.PrintStream temporarySystemOut`
- `private static java.io.PrintStream temporarySystemErr`
- `private final String endOfLineSystem`
- `private final String endOfLineShort`
- `private final java.io.ByteArrayOutputStream byteStream`
- `private final String prefix`

**Methods:**
- `public static void redirectSystem(boolean)`
- `public static void redirectSystem()`
- `public static void redirectSystemOut(String)`
- `public static void redirectSystemErr(String)`
- `public static java.io.PrintStream getCurrentOutStream()`
- `public static java.io.PrintStream getCurrentErrStream()`
- `public static void revertSystem()`
- `public static void revertSystemOut()`
- `public static void revertSystemErr()`
- `public LogStream()`
- `private LogStream(String)`
- `public void write(byte[])`
- `public void write(byte[], int, int)`
- `public void write(int)`
- `public void flush()`
- `public void close()`
- `private void ejectBuffer()`
- `package static static {}`

## `OpenDialog`
- **Declaration**: `public class ij.io.OpenDialog`
- **Meta**: Java classfile v52.0 | Source: `OpenDialog.java` | Fields: 9 | Methods: 20 | Inner classes: 1
- **Key Strings**: `path`, `Open As String`, `OpenAsString`, `Macro$`, `\\`, `apple.awt.fileDialogForDirectories`, `false`, `cwd`

**Fields:**
- `private String dir`
- `private String name`
- `private boolean recordPath`
- `private static String defaultDirectory`
- `private static java.awt.Frame sharedFrame`
- `private String title`
- `private static String lastDir`
- `private static String lastName`
- `private static boolean defaultDirectorySet`

**Methods:**
- `public OpenDialog(String)`
- `public OpenDialog(String, String)`
- `public OpenDialog(String, String, String)`
- `public static String lookupPathVariable(String)`
- `package void jOpen(String, String, String)`
- `package void jOpenDispatchThread(String, String, String)`
- `package void jOpenInvokeAndWait(String, String, String)`
- `package void open(String, String, String)`
- `package void decodePath(String)`
- `public String getDirectory()`
- `public String getFileName()`
- `public String getPath()`
- `public static String getDefaultDirectory()`
- `public static void setDefaultDirectory(String)`
- `public static String getLastDirectory()`
- `public static void setLastDirectory(String)`
- `public static String getLastName()`
- `public static void setLastName(String)`
- `package static synthetic String access$002(ij.io.OpenDialog, String)`
- `package static synthetic String access$102(ij.io.OpenDialog, String)`

### `OpenDialog$1`
- **Declaration**: `class ij.io.OpenDialog$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `OpenDialog.java` | Fields: 5 | Methods: 2

**Fields:**
- `package final synthetic String val$title`
- `package final synthetic String val$path`
- `package final synthetic String val$fileName`
- `package final synthetic boolean val$isMacro`
- `package final synthetic ij.io.OpenDialog this$0`

**Methods:**
- `package OpenDialog$1(ij.io.OpenDialog, String, String, String, boolean)`
- `public void run()`


## `Opener`
- **Declaration**: `public class ij.io.Opener`
- **Meta**: Java classfile v52.0 | Source: `Opener.java` | Fields: 32 | Methods: 58 | Inner classes: 1
- **Key Strings**: `Open`, `://`, `file:/`, `.jar`, `.class`, `Opening:`, `.txt`, `ij.plugin.LutLoader`, `ij.plugin.RoiReader`, `os.name`

**Fields:**
- `public static final int UNKNOWN` = `0`
- `public static final int TIFF` = `1`
- `public static final int DICOM` = `2`
- `public static final int FITS` = `3`
- `public static final int PGM` = `4`
- `public static final int JPEG` = `5`
- `public static final int GIF` = `6`
- `public static final int LUT` = `7`
- `public static final int BMP` = `8`
- `public static final int ZIP` = `9`
- `public static final int JAVA_OR_TEXT` = `10`
- `public static final int ROI` = `11`
- `public static final int TEXT` = `12`
- `public static final int PNG` = `13`
- `public static final int TIFF_AND_DICOM` = `14`
- `public static final int CUSTOM` = `15`
- `public static final int AVI` = `16`
- `public static final int OJJ` = `17`
- `public static final int TABLE` = `18`
- `public static final int RAW` = `19`
- `public static final String[] types`
- `private static String defaultDirectory`
- `private int fileType`
- `private boolean error`
- `private boolean isRGB48`
- `private boolean silentMode`
- `private String omDirectory`
- `private java.io.File[] omFiles`
- `private static boolean openUsingPlugins`
- `private static boolean bioformats`
- `private String url`
- `private boolean useHandleExtraFileTypes`

**Methods:**
- `public Opener()`
- `public void open()`
- `public void open(String)`
- `public void openMultiple()`
- `public ij.ImagePlus openImage(String)`
- `public ij.ImagePlus openImage(String, int)`
- `public static String getLoadRate(double, ij.ImagePlus)`
- `public static String makeFullPath(String)`
- `public static boolean isFullPath(String)`
- `private boolean isText(String)`
- `public boolean openAndAddToRecent(String)`
- `public ij.ImagePlus openImage(String, String)`
- `public ij.ImagePlus openTempImage(String, String)`
- `private ij.ImagePlus openUsingHandleExtraFileTypes(String)`
- `package String getPath()`
- `public ij.ImagePlus openTextImage(String, String)`
- `public ij.ImagePlus openURL(String)`
- `public static String updateUrl(String)`
- `private ij.ImagePlus openCachedImage(String)`
- `package void openTextURL(String)`
- `public ij.ImagePlus openWithHandleExtraFileTypes(String, int[])`
- `package ij.ImagePlus openZipUsingUrl(java.net.URL) throws java.io.IOException`
- `package ij.ImagePlus openDicomStack(java.util.zip.ZipInputStream, java.util.zip.ZipEntry) throws java.io.IOException`
- `package ij.ImagePlus openJpegOrGifUsingURL(String, java.net.URL)`
- `package ij.ImagePlus openPngUsingURL(String, java.net.URL)`
- `package ij.ImagePlus openJpegOrGif(String, String)`
- `public static ij.ImagePlus openUsingImageIO(String)`
- `public static void convertGrayJpegTo8Bits(ij.ImagePlus)`
- `package boolean allSameSizeAndType(ij.io.FileInfo[])`
- `public ij.ImagePlus openTiffStack(ij.io.FileInfo[])`
- `public ij.ImagePlus openTiff(String, String)`
- `public ij.ImagePlus openTiff(String, int)`
- `public static ij.io.FileInfo[] getTiffFileInfo(String)`
- `public ij.ImagePlus openTiff(java.io.InputStream, String)`
- `public ij.ImagePlus openZip(String)`
- `public ij.ImagePlus deserialize(byte[])`
- `private ij.ImagePlus makeComposite(ij.ImagePlus, ij.io.FileInfo)`
- `public String getName(String)`
- `public String getDir(String)`
- `package ij.ImagePlus openTiff2(ij.io.FileInfo[])`
- `private ij.ImagePlus openFFT(ij.ImagePlus)`
- `public ij.gui.Roi openRoi(String)`
- `public static ij.ImagePlus openUsingBioFormats(String)`
- `public static ij.process.LUT openLut(String)`
- `public static void openResultsTable(String)`
- `public static void openTable(String)`
- `public static String getFileFormat(String)`
- `public int getFileType(String)`
- `package java.awt.image.ColorModel createColorModel(ij.io.FileInfo)`
- `package java.io.InputStream createInputStream(ij.io.FileInfo) throws java.io.IOException, java.net.MalformedURLException`
- `package void openRGB48(ij.ImagePlus)`
- `public void setSilentMode(boolean)`
- `public static void setOpenUsingPlugins(boolean)`
- `public static boolean getOpenUsingPlugins()`
- `package static synthetic java.io.File[] access$002(ij.io.Opener, java.io.File[])`
- `package static synthetic java.io.File[] access$000(ij.io.Opener)`
- `package static synthetic String access$102(ij.io.Opener, String)`
- `package static static {}`

### `Opener$1`
- **Declaration**: `class ij.io.Opener$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `Opener.java` | Fields: 1 | Methods: 2
- **Key Strings**: `Opener.openMultiple:`

**Fields:**
- `package final synthetic ij.io.Opener this$0`

**Methods:**
- `package Opener$1(ij.io.Opener)`
- `public void run()`


## `PluginClassLoader`
- **Declaration**: `public class ij.io.PluginClassLoader` extends `java.net.URLClassLoader`
- **Meta**: Java classfile v52.0 | Source: `PluginClassLoader.java` | Fields: 1 | Methods: 6
- **Key Strings**: `PluginClassLoader:`, `.rsrc`, `jars`, `.jar`, `.zip`

**Fields:**
- `protected String path`

**Methods:**
- `public PluginClassLoader(String)`
- `public PluginClassLoader(String, boolean)`
- `package void init(String)`
- `private void addDirectory(java.io.File)`
- `private void addJar(java.io.File)`
- `private void addDirectory(java.io.File, String)`

## `RandomAccessStream`
- **Declaration**: `public final class ij.io.RandomAccessStream` extends `java.io.InputStream`
- **Meta**: Java classfile v52.0 | Source: `RandomAccessStream.java` | Fields: 9 | Methods: 17

**Fields:**
- `private static final int BLOCK_SIZE` = `1024`
- `private static final int BLOCK_MASK` = `1023`
- `private static final int BLOCK_SHIFT` = `10`
- `private java.io.InputStream src`
- `private java.io.RandomAccessFile ras`
- `private long pointer`
- `private java.util.Vector data`
- `private long length`
- `private boolean foundEOS`

**Methods:**
- `public RandomAccessStream(java.io.InputStream)`
- `public RandomAccessStream(java.io.RandomAccessFile)`
- `public int getFilePointer() throws java.io.IOException`
- `public long getLongFilePointer() throws java.io.IOException`
- `public int read() throws java.io.IOException`
- `public int read(byte[], int, int) throws java.io.IOException`
- `public final void readFully(byte[]) throws java.io.IOException`
- `public final void readFully(byte[], int) throws java.io.IOException`
- `private long readUntil(long) throws java.io.IOException`
- `public void seek(long) throws java.io.IOException`
- `public void seek(int) throws java.io.IOException`
- `public final int readInt() throws java.io.IOException`
- `public final long readLong() throws java.io.IOException`
- `public final double readDouble() throws java.io.IOException`
- `public final short readShort() throws java.io.IOException`
- `public final float readFloat() throws java.io.IOException`
- `public void close() throws java.io.IOException`

## `RoiDecoder`
- **Declaration**: `public class ij.io.RoiDecoder`
- **Meta**: Java classfile v52.0 | Source: `RoiDecoder.java` | Fields: 79 | Methods: 18
- **Key Strings**: `.roi`, `This is not an ROI or file size>5MB)`, `This is not an ImageJ ROI`, `Unrecognized ROI type:`, `SansSerif`, `Invalid composite ROI type`

**Fields:**
- `public static final int VERSION_OFFSET` = `4`
- `public static final int TYPE` = `6`
- `public static final int TOP` = `8`
- `public static final int LEFT` = `10`
- `public static final int BOTTOM` = `12`
- `public static final int RIGHT` = `14`
- `public static final int N_COORDINATES` = `16`
- `public static final int X1` = `18`
- `public static final int Y1` = `22`
- `public static final int X2` = `26`
- `public static final int Y2` = `30`
- `public static final int XD` = `18`
- `public static final int YD` = `22`
- `public static final int WIDTHD` = `26`
- `public static final int HEIGHTD` = `30`
- `public static final int SIZE` = `18`
- `public static final int STROKE_WIDTH` = `34`
- `public static final int SHAPE_ROI_SIZE` = `36`
- `public static final int STROKE_COLOR` = `40`
- `public static final int FILL_COLOR` = `44`
- `public static final int SUBTYPE` = `48`
- `public static final int OPTIONS` = `50`
- `public static final int ARROW_STYLE` = `52`
- `public static final int FLOAT_PARAM` = `52`
- `public static final int POINT_TYPE` = `52`
- `public static final int ARROW_HEAD_SIZE` = `53`
- `public static final int ROUNDED_RECT_ARC_SIZE` = `54`
- `public static final int POSITION` = `56`
- `public static final int HEADER2_OFFSET` = `60`
- `public static final int COORDINATES` = `64`
- `public static final int C_POSITION` = `4`
- `public static final int Z_POSITION` = `8`
- `public static final int T_POSITION` = `12`
- `public static final int NAME_OFFSET` = `16`
- `public static final int NAME_LENGTH` = `20`
- `public static final int OVERLAY_LABEL_COLOR` = `24`
- `public static final int OVERLAY_FONT_SIZE` = `28`
- `public static final int GROUP` = `30`
- `public static final int IMAGE_OPACITY` = `31`
- `public static final int IMAGE_SIZE` = `32`
- `public static final int FLOAT_STROKE_WIDTH` = `36`
- `public static final int ROI_PROPS_OFFSET` = `40`
- `public static final int ROI_PROPS_LENGTH` = `44`
- `public static final int COUNTERS_OFFSET` = `48`
- `public static final int TEXT` = `1`
- `public static final int ARROW` = `2`
- `public static final int ELLIPSE` = `3`
- `public static final int IMAGE` = `4`
- `public static final int ROTATED_RECT` = `5`
- `public static final int SPLINE_FIT` = `1`
- `public static final int DOUBLE_HEADED` = `2`
- `public static final int OUTLINE` = `4`
- `public static final int OVERLAY_LABELS` = `8`
- `public static final int OVERLAY_NAMES` = `16`
- `public static final int OVERLAY_BACKGROUNDS` = `32`
- `public static final int OVERLAY_BOLD` = `64`
- `public static final int SUB_PIXEL_RESOLUTION` = `128`
- `public static final int DRAW_OFFSET` = `256`
- `public static final int ZERO_TRANSPARENT` = `512`
- `public static final int SHOW_LABELS` = `1024`
- `public static final int SCALE_LABELS` = `2048`
- `public static final int PROMPT_BEFORE_DELETING` = `4096`
- `public static final int SCALE_STROKE_WIDTH` = `8192`
- `private final int polygon` = `0`
- `private final int rect` = `1`
- `private final int oval` = `2`
- `private final int line` = `3`
- `private final int freeline` = `4`
- `private final int polyline` = `5`
- `private final int noRoi` = `6`
- `private final int freehand` = `7`
- `private final int traced` = `8`
- `private final int angle` = `9`
- `private final int point` = `10`
- `private byte[] data`
- `private String path`
- `private java.io.InputStream is`
- `private String name`
- `private int size`

**Methods:**
- `public RoiDecoder(String)`
- `public RoiDecoder(byte[], String)`
- `public static ij.gui.Roi open(String)`
- `public ij.gui.Roi getRoi() throws java.io.IOException`
- `package void decodeOverlayOptions(ij.gui.Roi, int, int, int, int)`
- `package void getStrokeWidthAndColor(ij.gui.Roi, int, boolean)`
- `public ij.gui.Roi getShapeRoi() throws java.io.IOException`
- `package ij.gui.Roi getTextRoi(ij.gui.Roi, int)`
- `package ij.gui.Roi getImageRoi(ij.gui.Roi, int, int, int)`
- `package String getRoiName()`
- `package String getRoiProps()`
- `package int[] getPointCounters(int)`
- `package int getByte(int)`
- `package int getShort(int)`
- `package int getUnsignedShort(int)`
- `package int getInt(int)`
- `package float getFloat(int)`
- `public static ij.gui.Roi openFromByteArray(byte[])`

## `RoiEncoder`
- **Declaration**: `public class ij.io.RoiEncoder`
- **Meta**: Java classfile v52.0 | Source: `RoiEncoder.java` | Fields: 23 | Methods: 19
- **Key Strings**: `Non-polygonal selections with more than 65k points cannot be saved.`

**Fields:**
- `package static final int HEADER_SIZE` = `64`
- `package static final int HEADER2_SIZE` = `64`
- `package static final int VERSION` = `228`
- `private String path`
- `private java.io.OutputStream f`
- `private final int polygon` = `0`
- `private final int rect` = `1`
- `private final int oval` = `2`
- `private final int line` = `3`
- `private final int freeline` = `4`
- `private final int polyline` = `5`
- `private final int noRoi` = `6`
- `private final int freehand` = `7`
- `private final int traced` = `8`
- `private final int angle` = `9`
- `private final int point` = `10`
- `private byte[] data`
- `private String roiName`
- `private int roiNameSize`
- `private String roiProps`
- `private int roiPropsSize`
- `private int countersSize`
- `private int[] counters`

**Methods:**
- `public RoiEncoder(String)`
- `public RoiEncoder(java.io.OutputStream)`
- `public static boolean save(ij.gui.Roi, String)`
- `public void write(ij.gui.Roi) throws java.io.IOException`
- `public static byte[] saveAsByteArray(ij.gui.Roi)`
- `package void write(ij.gui.Roi, java.io.OutputStream) throws java.io.IOException`
- `package void saveStrokeWidthAndColor(ij.gui.Roi)`
- `package void saveShapeRoi(ij.gui.Roi, int, java.io.OutputStream, int) throws java.io.IOException`
- `package void saveOverlayOptions(ij.gui.Roi, int)`
- `package void saveTextRoi(ij.gui.TextRoi)`
- `private int saveImageRoi(ij.gui.ImageRoi, int)`
- `package void putHeader2(ij.gui.Roi, int)`
- `package void putName(ij.gui.Roi, int)`
- `package void putProps(ij.gui.Roi, int)`
- `package void putPointCounters(ij.gui.Roi, int)`
- `package void putByte(int, int)`
- `package void putShort(int, int)`
- `package void putFloat(int, float)`
- `package void putInt(int, int)`

## `SaveDialog`
- **Declaration**: `public class ij.io.SaveDialog`
- **Meta**: Java classfile v52.0 | Source: `SaveDialog.java` | Fields: 4 | Methods: 18 | Inner classes: 1
- **Key Strings**: `path`, `The file`, `already exists. \nWould you like to replace it?`, `Replace?`, `.raw`, `SansSerif`, `Replace File?`, `" already exists.\nDo you want to replace it?`, `Replace`, `->`

**Fields:**
- `private String dir`
- `private String name`
- `private String title`
- `private String ext`

**Methods:**
- `public SaveDialog(String, String, String)`
- `public SaveDialog(String, String, String, String)`
- `package boolean isMacro()`
- `public static String setExtension(String, String)`
- `package void jSave(String, String, String)`
- `package void jSaveDispatchThread(String, String, String)`
- `package void jSaveInvokeAndWait(String, String, String)`
- `package void save(String, String, String)`
- `private boolean noExtension(String)`
- `public String getDirectory()`
- `public String getFileName()`
- `public static String getPath(ij.ImagePlus, String)`
- `package static synthetic String access$002(ij.io.SaveDialog, String)`
- `package static synthetic String access$102(ij.io.SaveDialog, String)`
- `package static synthetic String access$100(ij.io.SaveDialog)`
- `package static synthetic boolean access$200(ij.io.SaveDialog, String)`
- `package static synthetic String access$300(ij.io.SaveDialog)`
- `package static synthetic String access$302(ij.io.SaveDialog, String)`

### `SaveDialog$1`
- **Declaration**: `class ij.io.SaveDialog$1` implements `Runnable`
- **Meta**: Java classfile v52.0 | Source: `SaveDialog.java` | Fields: 4 | Methods: 2
- **Key Strings**: `The file`, `already exists. \nWould you like to replace it?`, `Replace?`, `.raw`

**Fields:**
- `package final synthetic String val$title`
- `package final synthetic String val$defaultDir`
- `package final synthetic String val$defaultName`
- `package final synthetic ij.io.SaveDialog this$0`

**Methods:**
- `package SaveDialog$1(ij.io.SaveDialog, String, String, String)`
- `public void run()`


## `TextEncoder`
- **Declaration**: `public class ij.io.TextEncoder`
- **Meta**: Java classfile v52.0 | Source: `TextEncoder.java` | Fields: 3 | Methods: 2

**Fields:**
- `private ij.process.ImageProcessor ip`
- `private ij.measure.Calibration cal`
- `private int precision`

**Methods:**
- `public TextEncoder(ij.process.ImageProcessor, ij.measure.Calibration, int)`
- `public void write(java.io.DataOutputStream) throws java.io.IOException`

## `TiffDecoder`
- **Declaration**: `public class ij.io.TiffDecoder`
- **Meta**: Java classfile v52.0 | Source: `TiffDecoder.java` | Fields: 56 | Methods: 32
- **Key Strings**: `ImageJ`, `images=`, `nanometer`, `micrometer`, `mm`, `cm`, `meter`, `km`, `inch`, `ft`

**Fields:**
- `public static final int NEW_SUBFILE_TYPE` = `254`
- `public static final int IMAGE_WIDTH` = `256`
- `public static final int IMAGE_LENGTH` = `257`
- `public static final int BITS_PER_SAMPLE` = `258`
- `public static final int COMPRESSION` = `259`
- `public static final int PHOTO_INTERP` = `262`
- `public static final int IMAGE_DESCRIPTION` = `270`
- `public static final int STRIP_OFFSETS` = `273`
- `public static final int ORIENTATION` = `274`
- `public static final int SAMPLES_PER_PIXEL` = `277`
- `public static final int ROWS_PER_STRIP` = `278`
- `public static final int STRIP_BYTE_COUNT` = `279`
- `public static final int X_RESOLUTION` = `282`
- `public static final int Y_RESOLUTION` = `283`
- `public static final int PLANAR_CONFIGURATION` = `284`
- `public static final int RESOLUTION_UNIT` = `296`
- `public static final int SOFTWARE` = `305`
- `public static final int DATE_TIME` = `306`
- `public static final int ARTIST` = `315`
- `public static final int HOST_COMPUTER` = `316`
- `public static final int PREDICTOR` = `317`
- `public static final int COLOR_MAP` = `320`
- `public static final int TILE_WIDTH` = `322`
- `public static final int SAMPLE_FORMAT` = `339`
- `public static final int JPEG_TABLES` = `347`
- `public static final int METAMORPH1` = `33628`
- `public static final int METAMORPH2` = `33629`
- `public static final int IPLAB` = `34122`
- `public static final int NIH_IMAGE_HDR` = `43314`
- `public static final int META_DATA_BYTE_COUNTS` = `50838`
- `public static final int META_DATA` = `50839`
- `package static final int UNSIGNED` = `1`
- `package static final int SIGNED` = `2`
- `package static final int FLOATING_POINT` = `3`
- `package static final int SHORT` = `3`
- `package static final int LONG` = `4`
- `package static final int MAGIC_NUMBER` = `1229605194`
- `package static final int INFO` = `1768842863`
- `package static final int LABELS` = `1818321516`
- `package static final int RANGES` = `1918987879`
- `package static final int LUTS` = `1819636851`
- `package static final int PLOT` = `1886154612`
- `package static final int ROI` = `1919904032`
- `package static final int OVERLAY` = `1870030194`
- `package static final int PROPERTIES` = `1886547824`
- `private String directory`
- `private String name`
- `private String url`
- `protected ij.io.RandomAccessStream in`
- `protected boolean debugMode`
- `private boolean littleEndian`
- `private String dInfo`
- `private int ifdCount`
- `private int[] metaDataCounts`
- `private String tiffMetadata`
- `private int photoInterp`

**Methods:**
- `public TiffDecoder(String, String)`
- `public TiffDecoder(java.io.InputStream, String)`
- `package final int getInt() throws java.io.IOException`
- `package final long getUnsignedInt() throws java.io.IOException`
- `package final int getShort() throws java.io.IOException`
- `package final long readLong() throws java.io.IOException`
- `package final double readDouble() throws java.io.IOException`
- `package long OpenImageFileHeader() throws java.io.IOException`
- `package int getValue(int, int) throws java.io.IOException`
- `package void getColorMap(long, ij.io.FileInfo) throws java.io.IOException`
- `package byte[] getString(int, long) throws java.io.IOException`
- `public void saveImageDescription(byte[], ij.io.FileInfo)`
- `public void saveMetadata(String, String)`
- `package void decodeNIHImageHeader(int, ij.io.FileInfo) throws java.io.IOException`
- `package void dumpTag(int, int, int, ij.io.FileInfo)`
- `package String getName(int)`
- `package double getRational(long) throws java.io.IOException`
- `package ij.io.FileInfo OpenIFD() throws java.io.IOException`
- `package void getMetaData(int, ij.io.FileInfo) throws java.io.IOException`
- `package void getInfoProperty(int, ij.io.FileInfo) throws java.io.IOException`
- `package void getSliceLabels(int, int, ij.io.FileInfo) throws java.io.IOException`
- `package void getDisplayRanges(int, ij.io.FileInfo) throws java.io.IOException`
- `package void getLuts(int, int, ij.io.FileInfo) throws java.io.IOException`
- `package void getRoi(int, ij.io.FileInfo) throws java.io.IOException`
- `package void getPlot(int, ij.io.FileInfo) throws java.io.IOException`
- `package void getOverlay(int, int, ij.io.FileInfo) throws java.io.IOException`
- `package void getProperties(int, int, ij.io.FileInfo) throws java.io.IOException`
- `package void error(String) throws java.io.IOException`
- `package void skipUnknownType(int, int) throws java.io.IOException`
- `public void enableDebugging()`
- `public ij.io.FileInfo[] getTiffInfo() throws java.io.IOException`
- `package String getGapInfo(ij.io.FileInfo[])`

## `TiffEncoder`
- **Declaration**: `public class ij.io.TiffEncoder`
- **Meta**: Java classfile v52.0 | Source: `TiffEncoder.java` | Fields: 23 | Methods: 18
- **Key Strings**: `inch`, `cm`

**Fields:**
- `package static final int HDR_SIZE` = `8`
- `package static final int MAP_SIZE` = `768`
- `package static final int BPS_DATA_SIZE` = `6`
- `package static final int SCALE_DATA_SIZE` = `16`
- `private ij.io.FileInfo fi`
- `private int bitsPerSample`
- `private int photoInterp`
- `private int samplesPerPixel`
- `private int nEntries`
- `private int ifdSize`
- `private long imageOffset`
- `private int imageSize`
- `private long stackSize`
- `private byte[] description`
- `private int metaDataSize`
- `private int nMetaDataTypes`
- `private int nMetaDataEntries`
- `private int nSliceLabels`
- `private int extraMetaDataEntries`
- `private int scaleSize`
- `private boolean littleEndian`
- `private byte[] buffer`
- `private int colorMapSize`

**Methods:**
- `public TiffEncoder(ij.io.FileInfo)`
- `public void write(java.io.OutputStream) throws java.io.IOException`
- `public void write(java.io.DataOutputStream) throws java.io.IOException`
- `package int getMetaDataSize()`
- `package void writeHeader(java.io.OutputStream) throws java.io.IOException`
- `package void writeEntry(java.io.OutputStream, int, int, int, int) throws java.io.IOException`
- `package void writeIFD(java.io.OutputStream, int, int) throws java.io.IOException`
- `package void writeBitsPerPixel(java.io.OutputStream) throws java.io.IOException`
- `package void writeScale(java.io.OutputStream) throws java.io.IOException`
- `package void writeDescription(java.io.OutputStream) throws java.io.IOException`
- `package void writeColorMap(java.io.OutputStream) throws java.io.IOException`
- `package void writeMetaData(java.io.OutputStream) throws java.io.IOException`
- `package void makeDescriptionString()`
- `package final void writeShort(java.io.OutputStream, int) throws java.io.IOException`
- `package final void writeInt(java.io.OutputStream, int) throws java.io.IOException`
- `package final void writeLong(java.io.OutputStream, long) throws java.io.IOException`
- `package final void writeDouble(java.io.OutputStream, double) throws java.io.IOException`
- `package final void writeChars(java.io.OutputStream, String) throws java.io.IOException`
