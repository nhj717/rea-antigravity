use hwpx_core::Run;

#[derive(Default)]
pub struct RichClipboard {
    last_runs: Option<(String, Vec<Run>)>,
    fallback_text: Option<String>,
    #[cfg(windows)]
    os_write_ok: bool,
}

impl RichClipboard {
    pub fn new() -> Self { Self::default() }

    pub fn copy_runs(&mut self, runs: &[Run]) {
        let plain = normalize_lf(&runs.iter().map(|r| r.text.as_str()).collect::<String>());
        self.write_text(&plain);
        self.last_runs = Some((plain, runs.to_vec()));
    }

    pub fn copy_plain(&mut self, text: &str) {
        let plain = normalize_lf(text);
        self.write_text(&plain);
        self.last_runs = None;
    }

    pub fn paste_runs(&self) -> Option<(String, Option<Vec<Run>>)> {
        let text = self.read_text()?;
        let runs = self.last_runs.as_ref().and_then(|(c, r)| (c == &text).then(|| r.clone()));
        Some((text, runs))
    }

    pub fn has_content(&self) -> bool {
        #[cfg(windows)]
        { win32::has_unicode_text() || self.fallback_text.is_some() || self.last_runs.is_some() }
        #[cfg(not(windows))]
        { self.fallback_text.is_some() || self.last_runs.is_some() }
    }

    fn write_text(&mut self, text: &str) {
        self.fallback_text = Some(text.to_string());
        #[cfg(windows)]
        { self.os_write_ok = win32::write_unicode_text(&to_crlf(text)); }
    }

    fn read_text(&self) -> Option<String> {
        #[cfg(windows)]
        {
            if !self.os_write_ok && self.fallback_text.is_some() {
                return self.fallback_text.clone();
            }
            win32::read_unicode_text()
                .map(|s| normalize_lf(&s))
                .or_else(|| self.fallback_text.clone())
        }
        #[cfg(not(windows))]
        { self.fallback_text.clone() }
    }
}

fn normalize_lf(s: &str) -> String { s.replace("\r\n", "\n").replace('\r', "\n") }

#[cfg(windows)]
fn to_crlf(s: &str) -> String { normalize_lf(s).replace('\n', "\r\n") }

#[cfg(windows)]
mod win32 {
    use std::{ffi::c_void, ptr, sync::Mutex};

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const MAX_UTF16_UNITS: usize = 4 * 1024 * 1024;
    const HWND_MESSAGE: isize = -3;
    static CLIP_LOCK: Mutex<()> = Mutex::new(());
    static STATIC_CLASS: [u16; 7] = [b'S' as u16, b'T' as u16, b'A' as u16, b'T' as u16, b'I' as u16, b'C' as u16, 0];

    #[link(name = "user32")]
    extern "system" {
        fn CreateWindowExW(
            ex_style: u32, class_name: *const u16, window_name: *const u16, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: *mut c_void, menu: *mut c_void,
            instance: *mut c_void, param: *mut c_void,
        ) -> *mut c_void;
        fn DestroyWindow(hwnd: *mut c_void) -> i32;
        fn OpenClipboard(hwnd: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
        fn SetClipboardData(format: u32, hmem: *mut c_void) -> *mut c_void;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
        fn GlobalLock(hmem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(hmem: *mut c_void) -> i32;
        fn GlobalFree(hmem: *mut c_void) -> *mut c_void;
    }

    struct ClipboardGuard {
        _guard: std::sync::MutexGuard<'static, ()>,
        hwnd: *mut c_void,
    }
    impl ClipboardGuard {
        fn open(create_owner: bool) -> Option<Self> {
            let guard = CLIP_LOCK.lock().ok()?;
            let hwnd = if create_owner {
                unsafe {
                    CreateWindowExW(
                        0, STATIC_CLASS.as_ptr(), ptr::null(), 0, 0, 0, 0, 0,
                        HWND_MESSAGE as *mut c_void, ptr::null_mut(), ptr::null_mut(), ptr::null_mut(),
                    )
                }
            } else {
                ptr::null_mut()
            };
            for _ in 0..5 {
                if unsafe { OpenClipboard(hwnd) } != 0 {
                    return Some(Self { _guard: guard, hwnd });
                }
                std::thread::yield_now();
            }
            if !hwnd.is_null() {
                unsafe { let _ = DestroyWindow(hwnd); }
            }
            None
        }
    }
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
                if !self.hwnd.is_null() {
                    let _ = DestroyWindow(self.hwnd);
                }
            }
        }
    }

    struct GlobalLockGuard { hmem: *mut c_void, ptr: *mut c_void }
    impl GlobalLockGuard {
        fn lock(hmem: *mut c_void) -> Option<Self> {
            let ptr = unsafe { GlobalLock(hmem) };
            (!ptr.is_null()).then_some(Self { hmem, ptr })
        }
    }
    impl Drop for GlobalLockGuard {
        fn drop(&mut self) { unsafe { let _ = GlobalUnlock(self.hmem); } }
    }

    pub fn has_unicode_text() -> bool { unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) != 0 } }

    pub fn write_unicode_text(text: &str) -> bool {
        let mut utf16: Vec<u16> = text.encode_utf16().collect();
        utf16.push(0);
        let Some(_clip) = ClipboardGuard::open(true) else { return false; };
        if unsafe { EmptyClipboard() } == 0 { return false; }
        let hmem = unsafe { GlobalAlloc(GMEM_MOVEABLE, utf16.len() * 2) };
        if hmem.is_null() { return false; }
        let Some(lock) = GlobalLockGuard::lock(hmem) else {
            unsafe { let _ = GlobalFree(hmem); }
            return false;
        };
        unsafe { ptr::copy_nonoverlapping(utf16.as_ptr(), lock.ptr as *mut u16, utf16.len()); }
        drop(lock);
        if unsafe { SetClipboardData(CF_UNICODETEXT, hmem) }.is_null() {
            unsafe { let _ = GlobalFree(hmem); }
            return false;
        }
        true
    }

    pub fn read_unicode_text() -> Option<String> {
        if !has_unicode_text() { return None; }
        let _clip = ClipboardGuard::open(false)?;
        let hmem = unsafe { GetClipboardData(CF_UNICODETEXT) };
        if hmem.is_null() { return None; }
        let lock = GlobalLockGuard::lock(hmem)?;
        let base = lock.ptr as *const u16;
        let mut len = 0usize;
        while len < MAX_UTF16_UNITS && unsafe { *base.add(len) } != 0 { len += 1; }
        Some(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(base, len) }))
    }
}
