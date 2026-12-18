//! A crash leaves a short report on this PC (version, process, where it stopped). The tray then
//! shows a notice; clicking it opens a GitHub issue page filled in with the report, which the user
//! reads before sending. Nothing is sent by itself (see PRIVACY.md).
//!
//! Writing the report allocates nothing (stack buffer, path prepared at start, plain Win32 calls):
//! a crash can come from a corrupt heap, and the report must not hang the process instead.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::OnceLock;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The click target of the crash notice.
pub const MARK: &str = "wispshot:crash";
const ISSUE: &str = "https://github.com/WispShot/wispshot/issues/new";
/// Longest encoded report in the link (GitHub refuses very long addresses).
const MAX_LINK_REPORT: usize = 1500;

static KIND: OnceLock<String> = OnceLock::new();
/// crash.txt as a NUL-terminated wide string, ready before anything can go wrong.
static PATH_W: OnceLock<Vec<u16>> = OnceLock::new();

fn dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("WispShot")
}

/// Written by the crashing process.
fn path() -> PathBuf {
    dir().join("crash.txt")
}

/// The report the tray has shown a notice for (crash.txt is moved here, so it is offered once).
fn shown() -> PathBuf {
    dir().join("crash-last.txt")
}

/// Catch panics and crashes in native code for this process ("tray", "capture", "settings"...).
pub fn install(kind: &str) {
    let _ = KIND.set(kind.to_string());
    let _ = std::fs::create_dir_all(dir());
    let _ = PATH_W.set(path().as_os_str().encode_wide_nul());
    std::panic::set_hook(Box::new(|info| {
        let mut b = Buf::new();
        match info.location() {
            Some(l) => {
                let _ = writeln!(b, "panicked at {}:{}:{}:", short(l.file()), l.line(), l.column());
            }
            None => b.push("panicked:\n"),
        }
        match info.payload_as_str() {
            Some(m) => b.push(m),
            None => b.push("(no message)"),
        }
        emit(&b);
    }));
    unsafe {
        SetUnhandledExceptionFilter(Some(seh));
    }
}

trait EncodeWideNul {
    fn encode_wide_nul(&self) -> Vec<u16>;
}

impl EncodeWideNul for std::ffi::OsStr {
    fn encode_wide_nul(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().chain(Some(0)).collect()
    }
}

unsafe extern "system" fn seh(p: *const EXCEPTION_POINTERS) -> i32 {
    if let Some(rec) = p.as_ref().and_then(|p| p.ExceptionRecord.as_ref()) {
        let mut b = Buf::new();
        let _ = write!(b, "exception {:#010X} at ", rec.ExceptionCode.0 as u32);
        module_offset(&mut b, rec.ExceptionAddress as usize);
        emit(&b);
    }
    EXCEPTION_CONTINUE_SEARCH
}

/// A fixed-size text buffer on the stack; what does not fit is cut off.
struct Buf {
    b: [u8; 2048],
    n: usize,
}

impl Buf {
    fn new() -> Self {
        Buf { b: [0; 2048], n: 0 }
    }

    fn push(&mut self, s: &str) {
        let _ = self.write_str(s);
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.b[..self.n]).unwrap_or("")
    }
}

impl std::fmt::Write for Buf {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for c in s.chars() {
            let mut t = [0u8; 4];
            let e = c.encode_utf8(&mut t).as_bytes();
            if self.n + e.len() > self.b.len() {
                return Err(std::fmt::Error);
            }
            self.b[self.n..self.n + e.len()].copy_from_slice(e);
            self.n += e.len();
        }
        Ok(())
    }
}

/// "d2d1.dll+0x1A2B": the module the address is in, so the report means something without symbols.
fn module_offset(b: &mut Buf, addr: usize) {
    unsafe {
        let mut m = HMODULE::default();
        let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        if GetModuleHandleExW(flags, PCWSTR(addr as *const u16), &mut m).is_err() {
            let _ = write!(b, "{addr:#X}");
            return;
        }
        let mut name = [0u16; 260];
        let n = GetModuleFileNameW(Some(m), &mut name) as usize;
        let start = name[..n].iter().rposition(|&c| c == b'\\' as u16).map_or(0, |i| i + 1);
        for c in char::decode_utf16(name[start..n].iter().copied()) {
            let _ = b.write_char(c.unwrap_or('?'));
        }
        let _ = write!(b, "+{:#X}", addr.wrapping_sub(m.0 as usize));
    }
}

/// A dependency's source path names the build machine's home folder: keep the crate and file only.
fn short(file: &str) -> &str {
    match file.find("registry") {
        // registry\src\<index>\<crate>\src\lib.rs -> <crate>\src\lib.rs
        Some(i) => file[i..].splitn(4, ['\\', '/']).nth(3).unwrap_or(file),
        None => file,
    }
}

fn header(b: &mut Buf, kind: &str) {
    let _ = write!(b, "WispShot {} ({})\nprocess: {}\n", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH, kind);
}

/// Write the report and, from a session, tell the tray (no allocation on this path).
fn emit(what: &Buf) {
    let kind = KIND.get().map(|s| s.as_str()).unwrap_or("?");
    let mut b = Buf::new();
    header(&mut b, kind);
    b.push(what.as_str().trim());
    b.push("\n");
    let Some(p) = PATH_W.get() else { return };
    unsafe {
        let Ok(h) = CreateFileW(
            PCWSTR(p.as_ptr()),
            FILE_GENERIC_WRITE.0,
            FILE_SHARE_NONE,
            None,
            CREATE_ALWAYS,
            FILE_ATTRIBUTE_NORMAL,
            None,
        ) else {
            return;
        };
        let ok = WriteFile(h, Some(&b.b[..b.n]), None, None).is_ok();
        let _ = CloseHandle(h);
        if ok && kind != "tray" {
            // the tray is still running: let it show the notice now
            if let Ok(tray) = FindWindowW(w!("WispApp"), None) {
                let cds = COPYDATASTRUCT { dwData: crate::IPC_CRASH, cbData: 0, lpData: std::ptr::null_mut() };
                let _ = SendMessageTimeoutW(
                    tray,
                    WM_COPYDATA,
                    WPARAM(0),
                    LPARAM(&cds as *const _ as isize),
                    SMTO_ABORTIFHUNG,
                    1000,
                    None,
                );
            }
        }
    }
}

/// Tray: a new report is waiting (it is then kept as the one the notice opens).
pub fn take() -> bool {
    let p = path();
    p.exists() && std::fs::rename(&p, shown()).is_ok()
}

/// The issue page with the report filled in (the user reads it on GitHub before sending).
pub fn issue_url() -> Option<String> {
    let text = std::fs::read_to_string(shown()).ok()?;
    Some(url_for(&text))
}

fn url_for(text: &str) -> String {
    let first = text.lines().nth(2).unwrap_or("").chars().take(80).collect::<String>();
    format!(
        "{ISSUE}?template=bug.yml&title={}&crash={}",
        encode(&format!("Crash: {first}"), usize::MAX),
        encode(text, MAX_LINK_REPORT)
    )
}

/// Percent-encoding for a query value, stopping (on a whole character) before `max` bytes.
fn encode(s: &str, max: usize) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let mut t = [0u8; 4];
        let mut piece = String::new();
        for &b in c.encode_utf8(&mut t).as_bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                piece.push(b as char);
            } else {
                let _ = write!(piece, "%{b:02X}");
            }
        }
        if out.len() + piece.len() > max {
            break;
        }
        out += &piece;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_and_issue_link() {
        let mut b = Buf::new();
        header(&mut b, "capture");
        b.push("panicked at src/overlay.rs:12:5:\nindex out of bounds\n");
        let r = b.as_str();
        assert!(r.starts_with(&format!("WispShot {} (", env!("CARGO_PKG_VERSION"))));
        assert!(r.contains("\nprocess: capture\npanicked at src/overlay.rs:12:5:\nindex out of bounds\n"));
        let u = url_for(r);
        assert!(u.starts_with("https://github.com/WispShot/wispshot/issues/new?template=bug.yml&title=Crash%3A%20panicked%20at%20src%2Foverlay.rs%3A12%3A5%3A&crash=WispShot%20"));
        assert!(!u.contains(' ') && !u.contains('\n') && !u.contains('"'));
        assert_eq!(encode("a b&c=ç", 100), "a%20b%26c%3D%C3%A7");
        // cut on a whole character, never inside %XX
        assert_eq!(encode("abç", 7), "ab");
        assert_eq!(encode("abç", 8), "ab%C3%A7");
    }

    #[test]
    fn long_reports_keep_the_link_short() {
        let long = format!("WispShot\nprocess: x\n{}", "ğ: /".repeat(2000));
        let u = url_for(&long);
        let crash = u.split("&crash=").nth(1).unwrap();
        assert!(crash.len() <= MAX_LINK_REPORT && crash.len() > MAX_LINK_REPORT - 12, "{}", crash.len());
    }

    #[test]
    fn buffer_cuts_instead_of_growing() {
        let mut b = Buf::new();
        b.push(&"x".repeat(3000));
        assert_eq!(b.as_str().len(), 2048);
    }

    #[test]
    fn dependency_paths_lose_the_home_folder() {
        let f = r"C:\Users\someone\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\windows-0.62.2\src\lib.rs";
        assert_eq!(short(f), r"windows-0.62.2\src\lib.rs");
        assert_eq!(short(r"src\session.rs"), r"src\session.rs");
    }

    #[test]
    fn module_offset_names_this_exe() {
        let mut b = Buf::new();
        module_offset(&mut b, header as *const () as usize);
        assert!(b.as_str().contains(".exe+0x"), "{}", b.as_str());
    }
}
