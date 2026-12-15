//! Rust port of `source/blender/editors/physics/physics_pointcache.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/physics_pointcache.cc";
pub const ORIGINAL_LINES: u32 = 469;
pub const STATUS: &str = "written-partial: threaded bake job/point-cache file IO over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: Option<&'static str>,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "PTCACHE_OT_bake_all", name: "Bake All Physics", description: "",
        poll: "ptcache_bake_all_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "PTCACHE_OT_free_bake_all", name: "Delete All Physics Bakes", description: "",
        poll: "ptcache_bake_all_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "PTCACHE_OT_bake", name: "Bake Physics", description: "",
        poll: "ptcache_poll", invoke: Some("ptcache_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &["bake"] },
    OperatorDef { idname: "PTCACHE_OT_free_bake", name: "Delete Physics Bake", description: "",
        poll: "ptcache_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "PTCACHE_OT_bake_from_cache", name: "Bake from Cache", description: "",
        poll: "ptcache_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "PTCACHE_OT_add", name: "Add New Cache", description: "",
        poll: "ptcache_add_remove_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "PTCACHE_OT_remove", name: "Delete Current Cache", description: "",
        poll: "ptcache_add_remove_poll", invoke: None, flags: &["OPTYPE_REGISTER"], props: &[] },
];
pub const PTCACHE_DISK_CACHE: u32 = 1 << 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCache { pub flag: u32, pub baked: bool, pub start_frame: i32, pub end_frame: i32,
    pub frames_cached: Vec<i32> }
impl PointCache { pub fn disk_cache(&self) -> bool { self.flag & PTCACHE_DISK_CACHE != 0 } }
#[derive(Clone, Copy, Debug, Default)]
pub struct OwnerState { pub present: bool, pub editable: bool, pub override_library: bool }
pub fn ptcache_bake_all_poll(scene_present: bool) -> bool { scene_present }
pub fn ptcache_poll(owner: &OwnerState, cache: Option<&PointCache>) -> Result<(), &'static str> {
    let Some(cache) = cache else { return Err("no point cache") };
    if !owner.present { return Err("no owner"); }
    if owner.override_library && !cache.disk_cache() {
        return Err("Library override data-blocks only support Disk Cache storage"); }
    if !owner.editable && !cache.disk_cache() {
        return Err("Linked data-blocks do not allow editing caches"); }
    Ok(()) }
pub fn ptcache_add_remove_poll(owner: &OwnerState, cache: Option<&PointCache>) -> Result<(), &'static str> {
    if cache.is_none() || !owner.present { return Err("no point cache"); }
    if owner.override_library || !owner.editable {
        return Err("Linked or library override data-blocks do not allow adding or removing caches"); }
    Ok(()) }
#[derive(Clone, Debug, Default)]
pub struct PointCacheJob { pub stop: bool, pub do_update: bool, pub progress: f32,
    pub current_frame: i32, pub end_frame: i32 }
impl PointCacheJob {
    pub fn break_requested(&self, global_break: bool) -> bool { global_break || self.stop }
    /// Advance one frame; returns progress in 0..=1.
    pub fn step(&mut self) -> f32 {
        if self.current_frame < self.end_frame { self.current_frame += 1; }
        let span = (self.end_frame).max(1) as f32;
        self.progress = (self.current_frame as f32 / span).clamp(0.0, 1.0);
        self.do_update = true; self.progress }
    pub fn finished(&self) -> bool { self.current_frame >= self.end_frame }
}
pub fn bake_exec(cache: &mut PointCache) { cache.baked = true;
    cache.frames_cached = (cache.start_frame..=cache.end_frame).collect(); }
pub fn free_bake_exec(cache: &mut PointCache) { cache.baked = false; cache.frames_cached.clear(); }
pub fn bake_from_cache_exec(cache: &mut PointCache) { cache.baked = !cache.frames_cached.is_empty(); }
pub fn bake_all_exec(caches: &mut [PointCache]) { for c in caches { bake_exec(c); } }
pub fn free_bake_all_exec(caches: &mut [PointCache]) { for c in caches { free_bake_exec(c); } }
pub fn add_new_exec(caches: &mut Vec<PointCache>, active: &mut usize) {
    caches.push(PointCache::default()); *active = caches.len() - 1; }
pub fn remove_exec(caches: &mut Vec<PointCache>, active: &mut usize) -> bool {
    if caches.is_empty() || *active >= caches.len() { return false; }
    caches.remove(*active); if *active > 0 { *active -= 1; } true }
#[cfg(test)] mod tests { use super::*;
    #[test] fn polls_and_bake() { let linked = OwnerState { present:true, editable:false, override_library:false };
        let mut c = PointCache { start_frame:1, end_frame:3, ..Default::default() };
        assert!(ptcache_poll(&linked, Some(&c)).is_err());
        c.flag |= PTCACHE_DISK_CACHE; assert!(ptcache_poll(&linked, Some(&c)).is_ok());
        bake_exec(&mut c); assert_eq!(c.frames_cached, vec![1,2,3]); } }
