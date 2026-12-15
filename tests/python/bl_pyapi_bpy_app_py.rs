//! Rust port of upstream Blender test `tests/python/bl_pyapi_bpy_app.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bpy_app.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: live bpy.app.cachedir omitted; platform cache-dir rule modelled";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Darwin, Win32, Posix }
impl Platform {
    pub fn from_sys_platform(s: &str) -> Self { match s { "darwin" => Self::Darwin, "win32" => Self::Win32, _ => Self::Posix } }
    pub fn cachedir_template(self) -> &'static str {
        match self {
            Self::Darwin => "$HOME/Library/Caches/Blender/",
            Self::Win32 => r"%USERPROFILE%\AppData\Local\Blender Foundation\Blender\Cache\",
            Self::Posix => "$HOME/.cache/blender/",
        }
    }
}
pub fn expandvars(template: &str, home: &str, userprofile: &str) -> String {
    template.replace("$HOME", home).replace("%USERPROFILE%", userprofile)
}
#[derive(Clone, Debug)]
pub struct BpyApp { pub cachedir: String }
impl BpyApp {
    pub fn for_platform(p: Platform, home: &str, userprofile: &str) -> Self {
        Self { cachedir: expandvars(p.cachedir_template(), home, userprofile) }
    }
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_app_cachedir_darwin() {
        assert_eq!(BpyApp::for_platform(Platform::from_sys_platform("darwin"), "/Users/u", "").cachedir,
                   "/Users/u/Library/Caches/Blender/");
    }
    #[test] fn test_app_cachedir_win32() {
        assert_eq!(BpyApp::for_platform(Platform::from_sys_platform("win32"), "", r"C:\Users\u").cachedir,
                   r"C:\Users\u\AppData\Local\Blender Foundation\Blender\Cache\");
    }
    #[test] fn test_app_cachedir_posix() {
        for sys in ["linux", "freebsd"] {
            assert_eq!(BpyApp::for_platform(Platform::from_sys_platform(sys), "/home/u", "").cachedir,
                       "/home/u/.cache/blender/");
        }
    }
}
