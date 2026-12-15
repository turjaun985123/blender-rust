//! Rust mirror of upstream `intern/cycles/scene/bake.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/bake.cpp";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakeManager {
    need_update: bool, use_baking: bool, use_camera: bool, use_seed: bool,
}
impl Default for BakeManager {
    fn default() -> Self { Self { need_update: true, use_baking: false,
                                  use_camera: false, use_seed: false } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelBake { pub use_: bool, pub use_camera: bool,
                        pub object_index: i32, pub tri_offset: usize }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BakeObjectInfo { pub is_bake_target: bool, pub is_mesh: bool, pub prim_offset: usize }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BakeTagEffects { pub film_tagged: bool, pub integrator_update_all: bool }

impl BakeManager {
    pub fn new() -> Self { Self::default() }
    pub fn get_baking(&self) -> bool { self.use_baking }
    pub fn set_baking(&mut self, use_: bool) -> BakeTagEffects {
        if self.use_baking == use_ { return BakeTagEffects::default(); }
        self.use_baking = use_;
        self.need_update = true;
        BakeTagEffects { film_tagged: true, integrator_update_all: true }
    }
    pub fn set_use_camera(&mut self, use_camera: bool) {
        if self.use_camera != use_camera { self.use_camera = use_camera; self.need_update = true; }
    }
    pub fn set_use_seed(&mut self, use_seed: bool) { self.use_seed = use_seed; }
    pub fn get_use_seed(&self) -> bool { self.use_seed }
    pub fn tag_update(&mut self) { self.need_update = true; }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn device_free(&mut self) {}
    pub fn device_update(&mut self, objects: &[BakeObjectInfo]) -> Option<KernelBake> {
        if !self.need_update { return None; }
        let mut kbake = KernelBake { use_camera: self.use_camera, ..Default::default() };
        if self.use_baking {
            kbake.use_ = true;
            for (i, o) in objects.iter().enumerate() {
                if o.is_bake_target && o.is_mesh {
                    kbake.object_index = i as i32;
                    kbake.tri_offset = o.prim_offset;
                    break;
                }
            }
        }
        self.need_update = false;
        Some(kbake)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bake_flow() {
        let mut b = BakeManager::new();
        let fx = b.set_baking(true);
        assert!(fx.film_tagged && fx.integrator_update_all);
        assert_eq!(b.set_baking(true), BakeTagEffects::default());
        b.set_use_camera(true); b.set_use_seed(true);
        assert!(b.get_use_seed());
        let objs = [BakeObjectInfo::default(),
                    BakeObjectInfo { is_bake_target: true, is_mesh: true, prim_offset: 42 }];
        let k = b.device_update(&objs).unwrap();
        assert!(k.use_ && k.use_camera && k.object_index == 1 && k.tri_offset == 42);
        assert!(b.device_update(&objs).is_none());
    }
}
