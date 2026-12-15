//! Rust port of `intern/cycles/hydra/field.h`: a Hydra volume-field bprim
//! holding the Cycles image handle for one OpenVDB grid.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/field.h";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written-partial: HdField base and ImageHandle are stand-ins";

pub const PRIM_TYPE: &str = "openvdbAsset";

/// Opaque stand-in for a Cycles image-manager handle; 0 means none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageHandle(pub u64);
impl ImageHandle { pub fn is_valid(&self) -> bool { self.0 != 0 } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesField {
    pub id: String,
    pub type_id: String,
    handle: ImageHandle,
    pub dirty_params: bool,
}
impl HdCyclesField {
    pub fn new(id: impl Into<String>, type_id: impl Into<String>) -> Self {
        Self { id: id.into(), type_id: type_id.into(),
               handle: ImageHandle::default(), dirty_params: true }
    }
    /// The field only ever asks for parameter updates.
    pub fn initial_dirty_bits_mask(&self) -> &'static str { "DirtyParams" }
    pub fn image_handle(&self) -> ImageHandle { self.handle }
    pub fn set_image_handle(&mut self, handle: ImageHandle) { self.handle = handle; }
    pub fn mark_clean(&mut self) { self.dirty_params = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handle_starts_invalid() {
        let mut f = HdCyclesField::new("/density", PRIM_TYPE);
        assert!(!f.image_handle().is_valid());
        f.set_image_handle(ImageHandle(7));
        assert!(f.image_handle().is_valid());
        assert_eq!(f.initial_dirty_bits_mask(), "DirtyParams");
    }
}
