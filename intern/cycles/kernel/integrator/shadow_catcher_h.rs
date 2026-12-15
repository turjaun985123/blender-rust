//! Shadow-catcher split predicates.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/shadow_catcher.h`;
//! kernel logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/shadow_catcher.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written";

pub const SD_OBJECT_HOLDOUT_MASK: u32 = 1 << 0;
pub const SD_OBJECT_SHADOW_CATCHER: u32 = 1 << 7;
pub const PATH_RAY_TRANSPARENT_BACKGROUND: u32 = 1 << 9;
pub const PATH_RAY_SHADOW_CATCHER_HIT: u32 = 1 << 21;
pub const PATH_RAY_SHADOW_CATCHER_PASS: u32 = 1 << 22;
pub const PATH_RAY_SHADOW_CATCHER_BACKGROUND: u32 = 1 << 23;

/// Is this surface bounce where the path splits for the shadow catcher?
/// Only primary (transparent-background) rays split, only on catcher
/// objects that are not holdouts, and only once per path.
pub fn kernel_shadow_catcher_is_path_split_bounce(
    feature_enabled: bool,
    has_shadow_catcher: bool,
    object_flag: u32,
    path_flag: u32,
) -> bool {
    if !feature_enabled || !has_shadow_catcher {
        return false;
    }
    // Object flag first, avoiding global-memory fetches in the kernel.
    if object_flag & SD_OBJECT_SHADOW_CATCHER == 0 {
        return false;
    }
    if object_flag & SD_OBJECT_HOLDOUT_MASK != 0 {
        return false;
    }
    if path_flag & PATH_RAY_TRANSPARENT_BACKGROUND == 0 {
        return false;
    }
    if path_flag & PATH_RAY_SHADOW_CATCHER_HIT != 0 {
        return false;
    }
    true
}

/// Can the current path still split? Terminated paths and paths that
/// already hit a catcher cannot; the ray must still be a primary ray.
pub fn kernel_shadow_catcher_path_can_split(path_terminated: bool, path_flag: u32) -> bool {
    if path_terminated {
        return false;
    }
    if path_flag & PATH_RAY_SHADOW_CATCHER_HIT != 0 {
        return false;
    }
    path_flag & PATH_RAY_TRANSPARENT_BACKGROUND != 0
}

/// Matte path: has not (yet) hit a shadow catcher.
pub fn kernel_shadow_catcher_is_matte_path(path_flag: u32) -> bool {
    path_flag & PATH_RAY_SHADOW_CATCHER_HIT == 0
}

/// Object pass: the split-off path tracking only catcher objects.
pub fn kernel_shadow_catcher_is_object_pass(path_flag: u32) -> bool {
    path_flag & PATH_RAY_SHADOW_CATCHER_PASS != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_bounce_matrix() {
        let obj = SD_OBJECT_SHADOW_CATCHER;
        let path = PATH_RAY_TRANSPARENT_BACKGROUND;
        assert!(kernel_shadow_catcher_is_path_split_bounce(true, true, obj, path));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(false, true, obj, path));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(true, false, obj, path));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(true, true, 0, path));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(
            true,
            true,
            obj | SD_OBJECT_HOLDOUT_MASK,
            path
        ));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(true, true, obj, 0));
        assert!(!kernel_shadow_catcher_is_path_split_bounce(
            true,
            true,
            obj,
            path | PATH_RAY_SHADOW_CATCHER_HIT
        ));
    }
    #[test]
    fn can_split_and_passes() {
        assert!(kernel_shadow_catcher_path_can_split(
            false,
            PATH_RAY_TRANSPARENT_BACKGROUND
        ));
        assert!(!kernel_shadow_catcher_path_can_split(
            true,
            PATH_RAY_TRANSPARENT_BACKGROUND
        ));
        assert!(kernel_shadow_catcher_is_matte_path(0));
        assert!(!kernel_shadow_catcher_is_matte_path(PATH_RAY_SHADOW_CATCHER_HIT));
        assert!(kernel_shadow_catcher_is_object_pass(PATH_RAY_SHADOW_CATCHER_PASS));
        assert!(!kernel_shadow_catcher_is_object_pass(0));
    }
}
