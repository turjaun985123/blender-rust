//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/gsplat.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/gsplat.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: point-cloud attribute creation replaced by owned stand-in buffers named as upstream";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion { pub w: f32, pub x: f32, pub y: f32, pub z: f32 }
impl Default for Quaternion {
    fn default() -> Self { Self { w: 1.0, x: 0.0, y: 0.0, z: 0.0 } }
}

/// Stand-in point cloud: just the point count the accessor sizes to.
#[derive(Clone, Copy, Debug, Default)]
pub struct PointCloud { pub points_num: usize }

/// Attribute names created on the point domain, in creation order.
pub fn attribute_names(sh_degrees: i32) -> Vec<String> {
    let mut names = vec!["radiance:base".to_string(), "scale".to_string(), "rotation".to_string()];
    let mut index = 0;
    for degree in 1..=sh_degrees {
        for _ in 0..(2 * degree + 1) {
            names.push(format!("radiance:sh_{index}"));
            index += 1;
        }
    }
    names
}

#[derive(Clone, Debug)]
pub struct GsplatMutableAttributeAccessor {
    pub positions: Vec<Float3>,
    pub radiance_base: Vec<Float4>,
    pub scales: Vec<Float3>,
    pub rotations: Vec<Quaternion>,
    pub sh: Vec<Vec<Float3>>,
    pub finished: bool,
}
impl GsplatMutableAttributeAccessor {
    /// Ensures `radiance:base`, `scale`, `rotation`, then for each
    /// degree 1..=sh_degrees its `2*degree+1` `radiance:sh_<i>` attrs.
    pub fn new(point_cloud: &PointCloud, sh_degrees: i32) -> Self {
        let n = point_cloud.points_num;
        let mut sh = Vec::new();
        for degree in 1..=sh_degrees {
            for _ in 0..(2 * degree + 1) { sh.push(vec![Float3::default(); n]); }
        }
        Self {
            positions: vec![Float3::default(); n],
            radiance_base: vec![Float4::default(); n],
            scales: vec![Float3::default(); n],
            rotations: vec![Quaternion::default(); n],
            sh,
            finished: false,
        }
    }
    pub fn positions_for_write(&mut self) -> &mut [Float3] { &mut self.positions }
    pub fn radiance_base_for_write(&mut self) -> &mut [Float4] { &mut self.radiance_base }
    pub fn scales_for_write(&mut self) -> &mut [Float3] { &mut self.scales }
    pub fn rotations_for_write(&mut self) -> &mut [Quaternion] { &mut self.rotations }
    pub fn sh_for_write(&mut self) -> &mut [Vec<Float3>] { &mut self.sh }
    /// Marks every attribute writer finished.
    pub fn finish(&mut self) { self.finished = true; }
}
