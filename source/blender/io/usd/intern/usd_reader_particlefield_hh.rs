//! Rust counterpart of upstream `usd_reader_particlefield.hh`: 3D
//! Gaussian-splat particle-field reader declaration.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_particlefield.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

/// `OB_POINTCLOUD` from `DNA_object_types.h`.
pub const OB_POINTCLOUD: i32 = 28;
/// Highest spherical-harmonics degree the reader accepts.
pub const MAX_SH_DEGREE: i32 = 4;

/// Attribute stored as float or half precision, already widened to f32.
/// `uses_float` records which USD attribute backed the data.
#[derive(Debug, Clone, PartialEq)]
pub struct WrappedArray<T> {
    pub values: Vec<T>,
    pub uses_float: bool,
    pub might_be_time_varying: bool,
}

impl<T> Default for WrappedArray<T> {
    fn default() -> Self {
        Self { values: Vec::new(), uses_float: true, might_be_time_varying: false }
    }
}

impl<T> WrappedArray<T> {
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Stand-in `UsdVolParticleField3DGaussianSplat` prim.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleFieldPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub positions: WrappedArray<[f32; 3]>,
    pub scales: WrappedArray<[f32; 3]>,
    pub opacities: WrappedArray<f32>,
    /// Quaternions as (w, x, y, z).
    pub orientations: WrappedArray<[f32; 4]>,
    /// Radiance (SH) coefficients, `(degree+1)^2` vec3 per point.
    pub radiance_coefficients: WrappedArray<[f32; 3]>,
    pub sh_degree: i32,
}

/// Stand-in GSplat point cloud.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GsplatPointCloud {
    pub positions: Vec<[f32; 3]>,
    /// Base radiance RGB plus opacity in w.
    pub radiance_base: Vec<[f32; 4]>,
    pub scales: Vec<[f32; 3]>,
    /// Normalized rotations (w, x, y, z).
    pub rotations: Vec<[f32; 4]>,
    /// Higher SH bands: `(degree+1)^2 - 1` attribute arrays.
    pub sh_attributes: Vec<Vec<[f32; 3]>>,
    pub sh_degree: i32,
}

impl GsplatPointCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }
}

/// Reader declared by the header; behavior in the `_cc` counterpart.
#[derive(Debug, Clone, PartialEq)]
pub struct UsdParticleFieldReader {
    pub prim: ParticleFieldPrim,
    pub object_name: Option<String>,
    pub point_cloud: Option<GsplatPointCloud>,
    pub has_cache_modifier: bool,
    pub warnings: Vec<String>,
}

impl UsdParticleFieldReader {
    pub fn new(prim: ParticleFieldPrim) -> Self {
        Self {
            prim,
            object_name: None,
            point_cloud: None,
            has_cache_modifier: false,
            warnings: Vec::new(),
        }
    }
    pub fn valid(&self) -> bool {
        self.prim.valid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrapped_array_len() {
        let arr = WrappedArray { values: vec![1.0f32, 2.0], ..Default::default() };
        assert_eq!(arr.len(), 2);
        assert!(!arr.is_empty());
    }
}
