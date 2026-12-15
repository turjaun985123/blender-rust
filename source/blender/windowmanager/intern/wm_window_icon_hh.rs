//! Window-icon generator declaration (stand-in port).
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_icon.hh";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";
/// Callback that fills an RGBA square buffer of `icon_size` pixels per side.
/// The window argument of the original is modelled as an opaque id.
pub type GhostIconGenerateFn = fn(window_id: u64, pixels: &mut [u8], icon_size: i32);
/// Generator record: callback plus optional user-data tag.
#[derive(Clone, Copy)]
pub struct GhostIconGenerator { pub generate_fn: Option<GhostIconGenerateFn>, pub user_data: Option<u64> }
impl GhostIconGenerator {
    pub const fn new(f: GhostIconGenerateFn) -> Self { Self { generate_fn: Some(f), user_data: None } }
    pub fn generate(&self, window_id: u64, pixels: &mut [u8], icon_size: i32) {
        if let Some(f) = self.generate_fn { f(window_id, pixels, icon_size); }
    }
}
#[cfg(test)]
mod tests { use super::*; fn fill(_: u64, p: &mut [u8], _: i32) { p.fill(7); }
 #[test] fn gen() { let g = GhostIconGenerator::new(fill); let mut b=[0u8;4]; g.generate(1,&mut b,1); assert_eq!(b,[7;4]); } }
