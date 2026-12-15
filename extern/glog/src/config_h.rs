//! glog config dispatcher: platform header selection.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/src/config.h";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigPlatform { Mac, FreeBsd, NetBsd, OpenBsd, Windows, Linux, Hurd, Haiku, Unknown }
impl ConfigPlatform {
    pub fn header(self) -> Option<&'static str> {
        Some(match self {
            Self::Mac => "config_mac.h",
            Self::FreeBsd => "config_freebsd.h",
            Self::NetBsd => "config_netbsd.h",
            Self::OpenBsd => "config_openbsd.h",
            Self::Windows => "windows/config.h",
            Self::Linux => "config_linux.h",
            Self::Hurd => "config_hurd.h",
            Self::Haiku => "config_haiku.h",
            Self::Unknown => return None,
        })
    }
}
/// Selection order mirrors the #if chain (__APPLE__, __FreeBSD__,
/// __NetBSD__, __OpenBSD__, __MINGW32__, __linux__, _MSC_VER,
/// __GNU__, __HAIKU__).
pub fn select_config(mac: bool, freebsd: bool, netbsd: bool, openbsd: bool,
                     mingw: bool, linux: bool, msvc: bool, gnu: bool,
                     haiku: bool) -> ConfigPlatform {
    if mac { ConfigPlatform::Mac }
    else if freebsd { ConfigPlatform::FreeBsd }
    else if netbsd { ConfigPlatform::NetBsd }
    else if openbsd { ConfigPlatform::OpenBsd }
    else if mingw { ConfigPlatform::Windows }
    else if linux { ConfigPlatform::Linux }
    else if msvc { ConfigPlatform::Windows }
    else if gnu { ConfigPlatform::Hurd }
    else if haiku { ConfigPlatform::Haiku }
    else { ConfigPlatform::Unknown }
}
pub fn current_platform() -> ConfigPlatform {
    select_config(cfg!(target_os = "macos"), cfg!(target_os = "freebsd"),
                  cfg!(target_os = "netbsd"), cfg!(target_os = "openbsd"),
                  cfg!(all(windows, target_env = "gnu")), cfg!(target_os = "linux"),
                  cfg!(all(windows, target_env = "msvc")), cfg!(target_os = "hurd"),
                  cfg!(target_os = "haiku"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_and_headers() {
        assert_eq!(select_config(true, true, false, false, false, true, false, false, false),
                   ConfigPlatform::Mac);
        assert_eq!(select_config(false, false, false, false, false, true, false, false, false).header(),
                   Some("config_linux.h"));
        assert_eq!(select_config(false, false, false, false, false, false, false, false, false).header(), None);
    }
}
