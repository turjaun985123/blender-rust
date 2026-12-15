//! Rust port of `intern/cycles/hydra/light.h`: declaration of the Hydra
//! light sprim wrapping one Cycles light geometry + object pair.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/light.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: HdLight base and Cycles Light/Object nodes are stand-ins";

/// Light prim types the delegate creates this class for.
pub const SUPPORTED_TYPES: &[&str] =
    &["diskLight", "distantLight", "domeLight", "rectLight", "sphereLight"];
pub fn is_supported(light_type: &str) -> bool { SUPPORTED_TYPES.contains(&light_type) }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightDirty { pub transform: bool, pub params: bool }
impl LightDirty {
    pub const INITIAL: Self = Self { transform: true, params: true };
    pub const CLEAN: Self = Self { transform: false, params: false };
    pub fn any(&self) -> bool { self.transform || self.params }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesLight {
    pub id: String,
    pub light_type: String,
    pub initialized: bool,
    pub finalized: bool,
    pub dirty: LightDirty,
}
impl HdCyclesLight {
    pub fn new(id: impl Into<String>, light_type: impl Into<String>) -> Self {
        Self { id: id.into(), light_type: light_type.into(),
               initialized: false, finalized: false, dirty: LightDirty::INITIAL }
    }
    pub fn initial_dirty_bits_mask(&self) -> LightDirty { LightDirty::INITIAL }
    pub fn interface() -> &'static [&'static str] {
        &["GetInitialDirtyBitsMask", "Sync", "Finalize", "Initialize", "PopulateShaderGraph"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supported_types() {
        assert!(is_supported("domeLight"));
        assert!(!is_supported("cylinderLight"));
        assert!(LightDirty::INITIAL.any());
    }
}
