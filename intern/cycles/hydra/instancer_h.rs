//! Rust port of `intern/cycles/hydra/instancer.h`: declaration of the
//! Hydra instancer holding per-instance TRS primvars.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/instancer.h";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial: HdInstancer base and Vt array types are stand-ins";

pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HdCyclesInstancer {
    pub id: String,
    pub delegate_id: String,
    pub translate: Vec<[f32; 3]>,
    pub rotate: Vec<[f32; 4]>, // quaternion stored as (w, x, y, z)
    pub scale: Vec<[f32; 3]>,
    pub instance_transform: Vec<Mat4>,
    pub primvars_dirty: bool,
}
impl HdCyclesInstancer {
    pub fn new(delegate_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self { id: id.into(), delegate_id: delegate_id.into(), ..Default::default() }
    }
    /// Largest instance count implied by any primvar array.
    pub fn instance_capacity(&self) -> usize {
        [self.translate.len(), self.rotate.len(), self.scale.len(),
         self.instance_transform.len()].into_iter().max().unwrap_or(0)
    }
    pub fn interface() -> &'static [&'static str] {
        &["Sync", "ComputeInstanceTransforms", "SyncPrimvars"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capacity_from_longest_array() {
        let mut i = HdCyclesInstancer::new("delegate", "/inst");
        i.translate = vec![[0.0; 3]; 2];
        i.scale = vec![[1.0; 3]; 5];
        assert_eq!(i.instance_capacity(), 5);
    }
}
