//! Rust mirror of upstream `intern/cycles/scene/image_loader.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_loader.cpp";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

//! Image loader base implementation: defaults and static equality.
/// Default tile number for non-UDIM loaders.
pub fn get_tile_number() -> i32 { 0 }
/// Default VDB test.
pub fn is_vdb_loader() -> bool { false }
/// Static equality: both absent, or same dynamic type and equal.
/// `kind` mirrors the upstream `typeid` comparison; `eq` is the
/// virtual `equals` result, only consulted for matching kinds.
pub fn equals(a: Option<(&str, bool)>, b: Option<(&str, bool)>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some((ka, eq)), Some((kb, _))) => ka == kb && eq,
        _ => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn static_equals() {
        assert!(equals(None, None));
        assert!(!equals(Some(("oiio", true)), None));
        assert!(!equals(None, Some(("oiio", true))));
        assert!(equals(Some(("oiio", true)), Some(("oiio", false))));
        assert!(!equals(Some(("oiio", true)), Some(("sky", true))));
        assert!(!equals(Some(("oiio", false)), Some(("oiio", true))));
        assert_eq!(get_tile_number(), 0);
        assert!(!is_vdb_loader());
    }
}
