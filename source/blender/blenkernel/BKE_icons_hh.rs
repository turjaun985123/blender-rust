//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_icons.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Icon registry: dynamic icon ids for IDs, previews, image buffers, geometry and studio lights.
//! Omissions: ImBuf/PreviewImage/StudioLight payloads and GPU rasterisation; buffers are byte vectors, geometry rasterisation is a bounds-checked copy.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_icons.hh";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const ICON_DATA_ID: i8 = 0;
pub const ICON_DATA_IMBUF: i8 = 1;
pub const ICON_DATA_PREVIEW: i8 = 2;
pub const ICON_DATA_GEOM: i8 = 3;
pub const ICON_DATA_STUDIOLIGHT: i8 = 4;
pub const ICON_DATA_GPLAYER: i8 = 5;
pub const ICON_RENDER_DEFAULT_HEIGHT: u32 = 32;

#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub obj_name: String,
    pub obj_type: i8,
    pub flag: i8,
    pub id_type: i16,
    pub changed: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IconGeom {
    pub icon_id: i32,
    pub coords: Vec<[u8; 2]>,
    pub colors: Vec<[u8; 4]>,
    pub coords_range: [i32; 2],
}
impl IconGeom {
    pub fn coords_len(&self) -> usize { self.coords.len() }
    pub fn from_memory(data: &[u8]) -> Option<IconGeom> {
        // Layout in this port: pairs of coord bytes followed by RGBA quads.
        if data.is_empty() || data.len() % 6 != 0 { return None; }
        let n = data.len() / 6;
        let mut geom = IconGeom::default();
        for i in 0..n {
            geom.coords.push([data[i * 2], data[i * 2 + 1]]);
        }
        for i in 0..n {
            let o = n * 2 + i * 4;
            geom.colors.push([data[o], data[o + 1], data[o + 2], data[o + 3]]);
        }
        Some(geom)
    }
    pub fn invert_lightness(&mut self) {
        for c in &mut self.colors {
            let avg = (c[0] as u16 + c[1] as u16 + c[2] as u16) / 3;
            let inv = 255u16.saturating_sub(avg) as u8;
            c[0] = inv; c[1] = inv; c[2] = inv;
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct IconBufferRef {
    pub width: i32, pub height: i32, pub channels: i32, pub buffer: Vec<u8>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconSizes { Small, Large }

#[derive(Default)]
struct IconRegistry {
    next_id: i32,
    icons: HashMap<i32, Icon>,
    buffers: HashMap<i32, IconBufferRef>,
    by_object: HashMap<String, i32>,
}
fn registry() -> &'static Mutex<IconRegistry> {
    static REG: OnceLock<Mutex<IconRegistry>> = OnceLock::new();
    REG.get_or_init(|| Mutex::new(IconRegistry::default()))
}
pub fn bke_icons_init(first_dyn_id: i32) {
    let mut reg = registry().lock().unwrap();
    reg.next_id = first_dyn_id;
}
fn alloc_icon(reg: &mut IconRegistry, icon: Icon) -> i32 {
    let id = reg.next_id;
    reg.next_id += 1;
    reg.by_object.insert(icon.obj_name.clone(), id);
    reg.icons.insert(id, icon);
    id
}
pub fn bke_icon_id_ensure(id_name: &str, id_type: i16) -> i32 {
    let mut reg = registry().lock().unwrap();
    if let Some(&existing) = reg.by_object.get(id_name) { return existing; }
    alloc_icon(&mut reg, Icon { obj_name: id_name.into(), obj_type: ICON_DATA_ID,
        flag: 0, id_type, changed: false })
}
pub fn bke_icon_gplayer_color_ensure(layer_name: &str) -> i32 {
    let mut reg = registry().lock().unwrap();
    let key = format!("gplayer:{layer_name}");
    if let Some(&existing) = reg.by_object.get(&key) { return existing; }
    alloc_icon(&mut reg, Icon { obj_name: key, obj_type: ICON_DATA_GPLAYER,
        flag: 0, id_type: 0, changed: false })
}
pub fn bke_icon_preview_ensure(id_name: &str, preview: IconBufferRef) -> i32 {
    let mut reg = registry().lock().unwrap();
    let id = alloc_icon(&mut reg, Icon { obj_name: id_name.into(),
        obj_type: ICON_DATA_PREVIEW, flag: 0, id_type: 0, changed: false });
    reg.buffers.insert(id, preview);
    id
}
pub fn bke_icon_imbuf_create(buffer: IconBufferRef) -> i32 {
    let mut reg = registry().lock().unwrap();
    let id = alloc_icon(&mut reg, Icon { obj_name: String::new(),
        obj_type: ICON_DATA_IMBUF, flag: 0, id_type: 0, changed: false });
    reg.buffers.insert(id, buffer);
    id
}
pub fn bke_icon_imbuf_get_buffer(icon_id: i32) -> Option<IconBufferRef> {
    registry().lock().unwrap().buffers.get(&icon_id).cloned()
}
pub fn bke_icon_is_imbuf(icon_id: i32) -> bool {
    registry().lock().unwrap().icons.get(&icon_id)
        .map(|i| i.obj_type == ICON_DATA_IMBUF).unwrap_or(false)
}
pub fn bke_icon_get_buffer(icon_id: i32, _size: IconSizes) -> Option<IconBufferRef> {
    bke_icon_imbuf_get_buffer(icon_id)
}
pub fn bke_icon_get(icon_id: i32) -> Option<Icon> {
    registry().lock().unwrap().icons.get(&icon_id).cloned()
}
pub fn bke_icon_set(icon_id: i32, icon: Icon) {
    registry().lock().unwrap().icons.insert(icon_id, icon);
}
pub fn bke_icon_id_delete(id_name: &str) {
    let mut reg = registry().lock().unwrap();
    if let Some(id) = reg.by_object.remove(id_name) {
        reg.icons.remove(&id); reg.buffers.remove(&id);
    }
}
pub fn bke_icon_delete(icon_id: i32) -> bool {
    let mut reg = registry().lock().unwrap();
    reg.buffers.remove(&icon_id);
    reg.icons.remove(&icon_id).is_some()
}
pub fn bke_icon_delete_unmanaged(icon_id: i32) -> bool { bke_icon_delete(icon_id) }
pub fn bke_icon_changed(icon_id: i32) {
    if let Some(icon) = registry().lock().unwrap().icons.get_mut(&icon_id) {
        icon.changed = true;
    }
}
pub fn bke_icons_free() {
    let mut reg = registry().lock().unwrap();
    reg.icons.clear(); reg.buffers.clear(); reg.by_object.clear();
}
pub fn bke_icons_deferred_free() { bke_icons_free(); }
pub fn bke_icon_geom_ensure(geom: &mut IconGeom) -> i32 {
    if geom.icon_id != 0 { return geom.icon_id; }
    let mut reg = registry().lock().unwrap();
    let id = alloc_icon(&mut reg, Icon { obj_name: String::new(),
        obj_type: ICON_DATA_GEOM, flag: 0, id_type: 0, changed: false });
    geom.icon_id = id;
    id
}
pub fn bke_icon_geom_rasterize(geom: &IconGeom, size_x: u32, size_y: u32) -> IconBufferRef {
    let mut buffer = vec![0u8; (size_x * size_y * 4) as usize];
    for (coord, color) in geom.coords.iter().zip(geom.colors.iter()) {
        let x = (coord[0] as u32 * size_x / 256).min(size_x.saturating_sub(1));
        let y = (coord[1] as u32 * size_y / 256).min(size_y.saturating_sub(1));
        let o = ((y * size_x + x) * 4) as usize;
        if o + 4 <= buffer.len() { buffer[o..o + 4].copy_from_slice(color); }
    }
    IconBufferRef { width: size_x as i32, height: size_y as i32, channels: 4, buffer }
}
pub fn bke_icon_ensure_studio_light(name: &str, id_type: i16) -> i32 {
    let mut reg = registry().lock().unwrap();
    let key = format!("studiolight:{name}");
    if let Some(&existing) = reg.by_object.get(&key) { return existing; }
    alloc_icon(&mut reg, Icon { obj_name: key, obj_type: ICON_DATA_STUDIOLIGHT,
        flag: 0, id_type, changed: false })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_lifecycle() {
        bke_icons_init(1000);
        let a = bke_icon_id_ensure("Cube", 1);
        assert_eq!(a, bke_icon_id_ensure("Cube", 1));
        let buf = bke_icon_imbuf_create(IconBufferRef {
            width: 1, height: 1, channels: 4, buffer: vec![9, 9, 9, 255] });
        assert!(bke_icon_is_imbuf(buf));
        assert_eq!(bke_icon_get_buffer(buf, IconSizes::Small).unwrap().buffer[0], 9);
        assert!(bke_icon_delete(buf));
        let mut geom = IconGeom::from_memory(&[0, 0, 255, 0, 0, 255]).unwrap();
        geom.invert_lightness();
        assert_eq!(bke_icon_geom_rasterize(&geom, 4, 4).buffer.len(), 64);
        bke_icons_free();
    }
}
