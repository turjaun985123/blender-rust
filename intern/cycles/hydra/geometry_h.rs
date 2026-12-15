//! Rust port of `intern/cycles/hydra/geometry.h`: the shared rprim base
//! pairing a Hydra prim with a Cycles geometry plus its object instances.
//! The template body lives in geometry.inl upstream; its logic is modelled
//! here as plain state transitions (see also geometry_cpp).
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/geometry.h";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written-partial: HdRprim base, scene nodes and instancer are stand-ins";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyBits(pub u32);
impl DirtyBits {
    pub const CLEAN: Self = Self(0);
    pub const PRIM_ID: Self = Self(1 << 0);
    pub const TRANSFORM: Self = Self(1 << 1);
    pub const MATERIAL_ID: Self = Self(1 << 2);
    pub const VISIBILITY: Self = Self(1 << 3);
    pub const INSTANCER: Self = Self(1 << 4);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn union(self, o: Self) -> Self { Self(self.0 | o.0) }
    pub fn is_clean(self) -> bool { self.0 == 0 }
}
/// Mask every geometry rprim starts with.
pub fn initial_dirty_bits_mask() -> DirtyBits {
    DirtyBits::PRIM_ID.union(DirtyBits::TRANSFORM).union(DirtyBits::MATERIAL_ID)
        .union(DirtyBits::VISIBILITY).union(DirtyBits::INSTANCER)
}

/// 4x4 row-major transform stand-in (identity by default).
pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 {
        out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    out
}
/// Convert a Hydra (row-vector) matrix to Cycles layout: transpose of the
/// upper 3x4, translation taken from the last row.
pub fn convert_transform(m: &Mat4) -> [[f64; 4]; 3] {
    [[m[0][0], m[1][0], m[2][0], m[3][0]],
     [m[0][1], m[1][1], m[2][1], m[3][1]],
     [m[0][2], m[1][2], m[2][2], m[3][2]]]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instance {
    pub instance_id_attr: f32, // -1 for a lone instance, else the index
    pub color: [f32; 3],
    pub random_id: u32,
    pub pass_id: i32,
    pub visible: bool,
    pub transform: [[f64; 4]; 3],
}
impl Instance {
    fn new(index: usize, total: usize, geom_name: &str) -> Self {
        Self {
            instance_id_attr: if total == 1 { -1.0 } else { index as f32 },
            color: [0.8, 0.8, 0.8],
            random_id: hash_uint2(hash_string(geom_name), index as u32),
            pass_id: 0, visible: true,
            transform: convert_transform(&IDENTITY),
        }
    }
}
pub fn hash_string(s: &str) -> u32 {
    // FNV-1a stand-in for the Cycles string hash.
    s.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}
pub fn hash_uint2(a: u32, b: u32) -> u32 {
    let mut h = a ^ b.wrapping_mul(0x9e37_79b9);
    h ^= h >> 16; h = h.wrapping_mul(0x85eb_ca6b); h ^= h >> 13; h
}

#[derive(Clone, Debug)]
pub struct HdCyclesGeometry {
    pub id: String,
    pub geom_name: Option<String>,
    pub instances: Vec<Instance>,
    pub geom_transform: Mat4,
    pub material_id: String,
    pub used_shader: Option<String>, // None => scene default surface
    pub visible: bool,
    pub prim_id: i32,
    pub deleted_instances: usize,
    pub geom_deleted: bool,
}
impl HdCyclesGeometry {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), geom_name: None, instances: Vec::new(),
               geom_transform: IDENTITY, material_id: String::new(),
               used_shader: None, visible: true, prim_id: 0,
               deleted_instances: 0, geom_deleted: false }
    }
    pub fn initial_dirty_bits_mask(&self) -> DirtyBits { initial_dirty_bits_mask() }
    pub fn propagate_dirty_bits(&self, bits: DirtyBits) -> DirtyBits { bits }
    pub fn init_repr(&mut self) {} // repr token ignored upstream

    fn initialize(&mut self) {
        if self.geom_name.is_some() { return; }
        self.geom_name = Some(self.id.clone());
        self.instances.push(Instance::new(0, 1, &self.id.clone()));
    }

    /// Sync sequence: material, prim id, instancing/transform, visibility,
    /// then the subclass populate hook (modelled by `populate` returning
    /// whether a rebuild happened). Returns false when already clean.
    pub fn sync(&mut self, bits: DirtyBits, input: &SyncInput,
                populate: impl FnOnce(&mut Self) -> bool) -> bool {
        if bits.is_clean() { return false; }
        self.initialize();
        if bits.contains(DirtyBits::MATERIAL_ID) {
            self.material_id = input.material_id.clone();
            self.used_shader = input.material_shader.clone();
        }
        if bits.contains(DirtyBits::PRIM_ID) {
            // AOV ids are 1-based; zero means background.
            self.instances[0].pass_id = self.prim_id + 1;
        }
        if bits.contains(DirtyBits::TRANSFORM) {
            self.geom_transform = input.transform.unwrap_or(IDENTITY);
        }
        if bits.contains(DirtyBits::TRANSFORM) || bits.contains(DirtyBits::INSTANCER) {
            let transforms: Vec<Mat4> = match &input.instance_transforms {
                Some(list) => {
                    self.instances[0].instance_id_attr = 0.0;
                    list.clone()
                }
                None => {
                    self.instances[0].instance_id_attr = -1.0;
                    vec![IDENTITY]
                }
            };
            let old = self.instances.len();
            if transforms.len() < old {
                self.deleted_instances += old - transforms.len();
                self.instances.truncate(transforms.len());
            }
            while self.instances.len() < transforms.len() {
                let idx = self.instances.len();
                let name = self.id.clone();
                self.instances.push(Instance::new(idx, transforms.len(), &name));
            }
            for (inst, tfm) in self.instances.iter_mut().zip(&transforms) {
                let scaled = scale_mat(input.meters_per_unit);
                inst.transform = convert_transform(&mat_mul(&scaled,
                    &mat_mul(&self.geom_transform, tfm)));
            }
        }
        if bits.contains(DirtyBits::VISIBILITY) {
            for inst in &mut self.instances { inst.visible = self.visible; }
        }
        let _rebuild = populate(self);
        true
    }

    /// Instances are deleted before the geometry they reference, unless the
    /// session keeps nodes (file-reader mode).
    pub fn finalize(&mut self, keep_nodes: bool) {
        if self.geom_name.is_none() && self.instances.is_empty() { return; }
        if !keep_nodes {
            self.deleted_instances += self.instances.len();
            self.geom_deleted = true;
        }
        self.instances.clear();
        self.geom_name = None;
    }
}
pub fn scale_mat(s: f64) -> Mat4 {
    [[s,0.0,0.0,0.0],[0.0,s,0.0,0.0],[0.0,0.0,s,0.0],[0.0,0.0,0.0,1.0]]
}
#[derive(Clone, Debug)]
pub struct SyncInput {
    pub material_id: String,
    pub material_shader: Option<String>,
    pub transform: Option<Mat4>,
    pub instance_transforms: Option<Vec<Mat4>>,
    pub meters_per_unit: f64,
}
impl Default for SyncInput {
    fn default() -> Self {
        Self { material_id: String::new(), material_shader: None, transform: None,
               instance_transforms: None, meters_per_unit: 0.01 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clean_sync_is_noop_and_instances_resize() {
        let mut g = HdCyclesGeometry::new("/mesh");
        assert!(!g.sync(DirtyBits::CLEAN, &SyncInput::default(), |_| false));
        let input = SyncInput { instance_transforms: Some(vec![IDENTITY, IDENTITY, IDENTITY]),
                                ..Default::default() };
        assert!(g.sync(DirtyBits::INSTANCER, &input, |_| false));
        assert_eq!(g.instances.len(), 3);
        let input = SyncInput::default();
        g.sync(DirtyBits::TRANSFORM, &input, |_| false);
        assert_eq!(g.instances.len(), 1);
        assert_eq!(g.instances[0].instance_id_attr, -1.0);
        assert_eq!(g.deleted_instances, 2);
    }
    #[test]
    fn convert_transposes() {
        let mut m = IDENTITY; m[3][0] = 5.0; m[0][1] = 2.0;
        let t = convert_transform(&m);
        assert_eq!(t[0][3], 5.0);
        assert_eq!(t[1][0], 2.0);
    }
}
