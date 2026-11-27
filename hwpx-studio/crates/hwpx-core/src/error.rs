use thiserror::Error;

#[derive(Debug, Error)]
pub enum HwpxError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP archive error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("XML parsing error: {0}")]
    Xml(#[from] quick_xml::Error),

    #[error("Invalid HWPX package: {0}")]
    InvalidPackage(String),

    #[error("Legacy binary .hwp (HWP 5.0 OLE2) file detected: {0}")]
    LegacyHwp5Detected(String),
}

pub type Result<T> = std::result::Result<T, HwpxError>;
