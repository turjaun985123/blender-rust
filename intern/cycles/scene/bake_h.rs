//! Rust mirror of upstream `intern/cycles/scene/bake.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/bake.h";
pub const ORIGINAL_LINES: u32 = 41;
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
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn get_baking(&self) -> bool { self.use_baking }
    pub fn get_use_seed(&self) -> bool { self.use_seed }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let b = BakeManager::new();
        assert!(b.need_update() && !b.get_baking() && !b.get_use_seed());
    }
}
