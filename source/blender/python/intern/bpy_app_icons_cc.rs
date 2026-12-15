//! Conversion of upstream Blender file `source/blender/python/intern/bpy_app_icons.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_icons.cc";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE icon geometry registry/file loader";

pub const MODULE_NAME: &str = "bpy.app.icons";
pub const MODULE_SIZE: i32 = 0;
pub const METHODS: &[&str] = &["new_triangles", "new_triangles_from_file", "release"];
pub const NEW_TRIANGLES_KEYWORDS: &[&str] = &["range", "coords", "colors"];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconGeom {
    pub coords_range: [u8; 2],
    /// Triangle count (`coords_len / 6`); 3 vertices of (x, y) bytes each.
    pub tris_len: usize,
    pub coords: Vec<u8>,
    /// RGBA per vertex: twice the coords byte size.
    pub colors: Vec<u8>,
    pub icon_id: i32,
}
/// `bpy_app_icons_new_triangles` validation and geometry packing.
pub fn new_triangles(range: [u8; 2], coords: &[u8], colors: &[u8]) -> Result<IconGeom, String> {
    let tris_len = coords.len() / 6;
    if tris_len * 6 != coords.len() {
        return Err("coords must be multiple of 6".to_string());
    }
    if colors.len() != 2 * coords.len() {
        return Err("colors must be twice size of coords".to_string());
    }
    Ok(IconGeom { coords_range: range, tris_len, coords: coords.to_vec(),
                  colors: colors.to_vec(), icon_id: 0 })
}
/// `new_triangles_from_file`: loader injected; failure is a ValueError.
pub fn new_triangles_from_file(
    filepath: &[u8],
    load: impl FnOnce(&[u8]) -> Option<IconGeom>,
) -> Result<IconGeom, String> {
    load(filepath).ok_or_else(|| "Unable to load from file".to_string())
}
/// `release`: unknown ids are a ValueError, success returns None upstream.
pub fn release(icon_id: i32, delete: impl FnOnce(i32) -> bool) -> Result<(), String> {
    if delete(icon_id) { Ok(()) } else { Err("invalid icon_id".to_string()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn triangles() {
        let g = new_triangles([0, 255], &[0; 6], &[0; 12]).unwrap();
        assert_eq!(g.tris_len, 1);
        assert!(new_triangles([0, 1], &[0; 5], &[0; 10]).is_err());
        assert!(new_triangles([0, 1], &[0; 6], &[0; 6]).is_err());
        assert!(release(3, |_| false).is_err());
    }
}
