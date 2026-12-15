//! ID preview database: icon buffers, dirty tagging, job queue, visibility and support checks.
//!
//! Original: `source/blender/editors/render/render_preview.cc` (2542 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_preview.cc";
pub const ORIGINAL_LINES: u32 = 2542;
pub const STATUS: &str = "written-partial: render-engine preview rendering, preview scene construction and threaded job execution omitted; database/cache/job/visibility logic over stand-ins";

use std::collections::{BTreeMap, BTreeSet};
pub const PREVIEW_SIZES: &[u32] = &[32, 64, 128, 256];
pub fn preview_size_for(requested: u32) -> u32 {
    PREVIEW_SIZES.iter().copied().find(|s| *s >= requested).unwrap_or(256)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IdKind { Material, Texture, World, Object, Scene, Action, Image, Light, Other }
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PreviewKey { pub kind: IdKind, pub name: String, pub size: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewMethod { Render, Icon, None }
pub fn preview_method_is_render(m: PreviewMethod) -> bool { m == PreviewMethod::Render }
pub fn engine_supports_preview(engine: &str, kind: IdKind) -> bool {
    match kind { IdKind::Material|IdKind::World|IdKind::Texture => !engine.is_empty(),
                 IdKind::Object|IdKind::Scene|IdKind::Action => true, _ => false }
}
pub fn object_preview_type_supported(t: &str) -> bool {
    matches!(t, "MESH"|"CURVE"|"SURFACE"|"META"|"FONT"|"VOLUME"|"GREASE_PENCIL")
}
pub fn scene_preview_supported(has_camera: bool) -> bool { has_camera }
/// RGBA icon buffer with rect-copy / alpha helpers.
#[derive(Clone, Debug, PartialEq)]
pub struct IconImage { pub width: u32, pub height: u32, pub pixels: Vec<u8> }
impl IconImage {
    pub fn new(width: u32, height: u32) -> Self {
        Self{width,height,pixels:vec![0;(width*height*4) as usize]}
    }
    pub fn copy_rect_from(&mut self, src: &IconImage, dx: i32, dy: i32) {
        for y in 0..src.height as i32 { for x in 0..src.width as i32 {
            let (tx, ty) = (x + dx, y + dy);
            if tx < 0 || ty < 0 || tx >= self.width as i32 || ty >= self.height as i32 { continue; }
            let si = ((y as u32 * src.width + x as u32) * 4) as usize;
            let di = ((ty as u32 * self.width + tx as u32) * 4) as usize;
            self.pixels[di..di+4].copy_from_slice(&src.pixels[si..si+4]);
        } }
    }
    pub fn set_alpha(&mut self, alpha: u8) {
        for px in self.pixels.chunks_exact_mut(4) { px[3] = alpha; }
    }
    pub fn is_blank(&self) -> bool { self.pixels.iter().all(|b| *b == 0) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobKind { Shader, Icon, Object, Scene, Action }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewJob { pub key: PreviewKey, pub kind: JobKind, pub cancelled: bool }
/// Preview database + job state (ensure/free dbase, kill/restart work).
#[derive(Clone, Debug, Default)]
pub struct PreviewDatabase { pub ensured: bool,
    pub cache: BTreeMap<PreviewKey, IconImage>, pub dirty: BTreeSet<PreviewKey>,
    pub jobs: Vec<PreviewJob>, pub online_downloads: BTreeSet<String> }
impl PreviewDatabase {
    pub fn ensure_dbase(&mut self) { self.ensured = true; }
    pub fn free_dbase(&mut self) { *self = Self::default(); }
    pub fn request(&mut self, key: PreviewKey, kind: JobKind) -> bool {
        self.ensure_dbase();
        if self.cache.contains_key(&key) && !self.dirty.contains(&key) { return false; }
        if self.jobs.iter().any(|j| j.key == key && !j.cancelled) { return false; }
        self.jobs.push(PreviewJob{key,kind,cancelled:false}); true
    }
    pub fn request_all_sizes(&mut self, kind_id: IdKind, name: &str, kind: JobKind) -> usize {
        PREVIEW_SIZES.iter().filter(|s| self.request(
            PreviewKey{kind:kind_id,name:name.to_string(),size:**s}, kind)).count()
    }
    pub fn finish_job(&mut self, key: &PreviewKey, image: IconImage) {
        self.jobs.retain(|j| &j.key != key); self.dirty.remove(key);
        self.cache.insert(key.clone(), image);
    }
    pub fn tag_dirty_by_id(&mut self, kind: IdKind, name: &str) -> usize {
        let keys: Vec<_> = self.cache.keys()
            .filter(|k| k.kind == kind && k.name == name).cloned().collect();
        let n = keys.len(); for k in keys { self.dirty.insert(k); } n
    }
    pub fn kill_jobs(&mut self) { self.jobs.clear(); }
    pub fn kill_jobs_for_id(&mut self, kind: IdKind, name: &str) {
        self.jobs.retain(|j| !(j.key.kind == kind && j.key.name == name));
    }
    pub fn kill_jobs_for_undo(&mut self) { self.kill_jobs(); self.dirty.clear(); }
    pub fn restart_work(&mut self) -> usize {
        let dirty: Vec<_> = self.dirty.iter().cloned().collect();
        dirty.iter().filter(|k| self.request((*k).clone(), JobKind::Icon)).count()
    }
    pub fn online_download_requested(&mut self, uri: &str) { self.online_downloads.insert(uri.into()); }
    pub fn online_download_finished(&mut self, uri: &str) -> bool { self.online_downloads.remove(uri) }
    pub fn get(&self, kind: IdKind, name: &str, requested: u32) -> Option<&IconImage> {
        self.cache.get(&PreviewKey{kind,name:name.to_string(),size:preview_size_for(requested)})
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewVisibility { pub collection: bool, pub floor: bool, pub floor_material: bool }
pub fn set_visibility(kind: IdKind, use_floor: bool) -> PreviewVisibility {
    match kind {
        IdKind::Material|IdKind::Texture =>
            PreviewVisibility{collection:true,floor:use_floor,floor_material:use_floor},
        IdKind::World => PreviewVisibility{collection:false,floor:false,floor_material:false},
        _ => PreviewVisibility{collection:true,floor:false,floor_material:false},
    }
}
pub fn world_simple_rgb(strength: f32) -> [f32; 3] { let v = strength.clamp(0.0, 1.0); [v, v, v] }
pub fn sync_exposure(scene: f32, preview: f32) -> f32 {
    if scene.is_finite() { scene } else { preview }
}
pub fn use_image_size(width: u32, height: u32, requested: u32) -> bool {
    width > 0 && height > 0 && width.max(height) <= preview_size_for(requested)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn icon_and_db() {
        let mut dst = IconImage::new(2, 2); let mut src = IconImage::new(2, 2);
        src.pixels = vec![255; 16]; dst.copy_rect_from(&src, 1, 1);
        assert_eq!(&dst.pixels[12..16], &[255, 255, 255, 255]);
        dst.set_alpha(128); assert_eq!(dst.pixels[3], 128);
        let mut db = PreviewDatabase::default();
        assert_eq!(db.request_all_sizes(IdKind::Material, "Mat", JobKind::Shader), 4);
        assert_eq!(db.request_all_sizes(IdKind::Material, "Mat", JobKind::Shader), 0);
        let key = PreviewKey{kind:IdKind::Material,name:"Mat".into(),size:128};
        db.finish_job(&key, IconImage::new(128, 128));
        assert_eq!(db.tag_dirty_by_id(IdKind::Material, "Mat"), 1);
        db.kill_jobs_for_id(IdKind::Material, "Mat"); assert!(db.jobs.is_empty());
        assert!(db.get(IdKind::Material, "Mat", 100).is_some());
        db.free_dbase(); assert!(!db.ensured);
    }
    #[test] fn support() {
        assert!(engine_supports_preview("CYCLES", IdKind::Material));
        assert!(!engine_supports_preview("", IdKind::Material));
        assert!(object_preview_type_supported("MESH"));
        assert_eq!(preview_size_for(100), 128);
    }
}
