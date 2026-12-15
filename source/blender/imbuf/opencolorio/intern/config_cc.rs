//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/config.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/config.cc";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written-partial: environment/fallback creation delegated to caller-supplied factory";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigSource { Environment, Fallback }
/// Factory dispatch mirroring Config::create_from_environment/create_fallback.
pub fn create_config<T>(
    source: ConfigSource,
    from_environment: impl FnOnce() -> Option<T>,
    fallback: impl FnOnce() -> T,
) -> T {
    match source {
        ConfigSource::Environment => from_environment().unwrap_or_else(fallback),
        ConfigSource::Fallback => fallback(),
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn dispatch() {
        assert_eq!(create_config(ConfigSource::Environment, || Some(1), || 2), 1);
        assert_eq!(create_config(ConfigSource::Environment, || None::<i32>, || 2), 2);
        assert_eq!(create_config(ConfigSource::Fallback, || Some(1), || 2), 2);
    }
}
