//! Geom.h: Geometry vector/matrix type aliases (descriptor table + stand-ins).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Geom.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";
/// (alias, element type, dimension) for every typedef upstream; `real` is f64.
pub const TYPE_ALIASES: &[(&str, &str, usize)] = &[
    ("Vec2u","uint",2),("Vec2i","int",2),("Vec2f","float",2),("Vec2d","double",2),("Vec2r","real",2),
    ("Vec3u","uint",3),("Vec3i","int",3),("Vec3f","float",3),("Vec3d","double",3),("Vec3r","real",3),
    ("HVec3u","uint",4),("HVec3i","int",4),("HVec3f","float",4),("HVec3d","double",4),("HVec3r","real",4),
    ("Matrix22u","uint",2),("Matrix22i","int",2),("Matrix22f","float",2),("Matrix22d","double",2),("Matrix22r","real",2),
    ("Matrix33u","uint",3),("Matrix33i","int",3),("Matrix33f","float",3),("Matrix33d","double",3),("Matrix33r","real",3),
    ("Matrix44u","uint",4),("Matrix44i","int",4),("Matrix44f","float",4),("Matrix44d","double",4),("Matrix44r","real",4)];
pub type Vec2u = [u32; 2]; pub type Vec2i = [i32; 2]; pub type Vec2f = [f32; 2];
pub type Vec2d = [f64; 2]; pub type Vec2r = [f64; 2];
pub type Vec3u = [u32; 3]; pub type Vec3i = [i32; 3]; pub type Vec3f = [f32; 3];
pub type Vec3d = [f64; 3]; pub type Vec3r = [f64; 3];
pub type HVec3u = [u32; 4]; pub type HVec3i = [i32; 4]; pub type HVec3f = [f32; 4];
pub type HVec3d = [f64; 4]; pub type HVec3r = [f64; 4];
pub type Matrix22r = [[f64; 2]; 2]; pub type Matrix33r = [[f64; 3]; 3];
pub type Matrix44r = [[f64; 4]; 4];
pub fn alias_dim(name: &str) -> Option<usize> {
    TYPE_ALIASES.iter().find(|(n, _, _)| *n == name).map(|(_, _, d)| *d) }
pub fn is_matrix_alias(name: &str) -> bool { name.starts_with("Matrix") }
pub fn is_homogeneous_alias(name: &str) -> bool { name.starts_with("HVec3") }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { assert_eq!(TYPE_ALIASES.len(), 30);
        assert_eq!(alias_dim("Vec3r"), Some(3)); assert_eq!(alias_dim("HVec3r"), Some(4));
        assert_eq!(alias_dim("Matrix44r"), Some(4)); assert_eq!(alias_dim("Nope"), None);
        assert!(is_matrix_alias("Matrix33f")); assert!(is_homogeneous_alias("HVec3d")); } }
