use std::path::Path;
use std::process::Command;

/// Opens a verified web/mailto URL or local file path using the OS default handler.
pub fn open_external(target: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd").args(["/C", "start", "", target]).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(target).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

/// Validates URL protocol before launching in the default browser/mail client.
pub fn open_external_url(url: &str) {
    let trimmed = url.trim();
    if trimmed.starts_with("https://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("mailto:")
    {
        open_external(trimmed);
    }
}

/// Opens a generated local file path (such as a temporary PDF or HTML preview).
pub fn open_local_file(path: &Path) {
    let target = path.display().to_string();
    open_external(&target);
}
