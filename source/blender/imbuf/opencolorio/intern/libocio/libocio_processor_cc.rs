//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_processor.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_processor.cc";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str = "written-partial: OCIO processor creation replaced by validation callback";

/// Create a processor, reporting errors through `report` unless silent.
/// Returns None when creation fails (mirrors the OCIO exception path).
pub fn create_processor<T>(
    create: impl FnOnce() -> Result<T, String>,
    silent: bool,
    report: &mut dyn FnMut(&str),
) -> Option<T> {
    match create() {
        Ok(processor) => Some(processor),
        Err(message) => {
            if !silent { report(&message); }
            None
        }
    }
}
pub fn create_ocio_processor<T>(create: impl FnOnce() -> Result<T, String>,
                                report: &mut dyn FnMut(&str)) -> Option<T> {
    create_processor(create, false, report)
}
pub fn create_ocio_processor_silent<T>(create: impl FnOnce() -> Result<T, String>)
    -> Option<T>
{
    create_processor(create, true, &mut |_| {})
}
pub fn create_ocio_processor_between_configs<T>(
    create: impl FnOnce() -> Result<T, String>) -> Option<T>
{
    create_processor(create, true, &mut |_| {})
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn error_paths() {
        let mut messages = Vec::new();
        let result: Option<i32> = create_ocio_processor(
            || Err("unknown colorspace".to_string()),
            &mut |m| messages.push(m.to_string()));
        assert_eq!(result, None);
        assert_eq!(messages.len(), 1);
        let result: Option<i32> = create_ocio_processor_silent(
            || Err("unknown".to_string()));
        assert_eq!(result, None);
        assert_eq!(create_ocio_processor_between_configs(|| Ok(3)), Some(3));
    }
}
