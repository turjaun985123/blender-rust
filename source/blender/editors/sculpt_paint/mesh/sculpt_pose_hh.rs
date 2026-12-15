//! Pose brush IK chain types and entry points (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_pose.hh";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written";

/// Symmetry areas: one transform set per XYZ symmetry combination.
pub const PAINT_SYMM_AREAS: usize = 8;
pub type Float3 = [f32; 3];
pub type Float4x4 = [[f32; 4]; 4];
pub const IDENTITY_4X4: Float4x4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                                    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

/// Pose Brush IK Chain segment.
#[derive(Clone, Debug, PartialEq)]
pub struct IKChainSegment {
    pub orig: Float3,
    pub head: Float3,
    pub initial_orig: Float3,
    pub initial_head: Float3,
    pub len: f32,
    pub scale: Float3,
    /// Quaternion (w, x, y, z).
    pub rot: [f32; 4],
    pub weights: Vec<f32>,
    pub trans_mat: [Float4x4; PAINT_SYMM_AREAS],
    pub pivot_mat: [Float4x4; PAINT_SYMM_AREAS],
    pub pivot_mat_inv: [Float4x4; PAINT_SYMM_AREAS],
}
impl Default for IKChainSegment {
    fn default() -> Self {
        Self { orig: [0.0; 3], head: [0.0; 3], initial_orig: [0.0; 3],
               initial_head: [0.0; 3], len: 0.0, scale: [1.0; 3], rot: [1.0, 0.0, 0.0, 0.0],
               weights: Vec::new(), trans_mat: [IDENTITY_4X4; PAINT_SYMM_AREAS],
               pivot_mat: [IDENTITY_4X4; PAINT_SYMM_AREAS],
               pivot_mat_inv: [IDENTITY_4X4; PAINT_SYMM_AREAS] }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IKChain {
    pub segments: Vec<IKChainSegment>,
    pub grab_delta_offset: Float3,
}
/// Preview coordinates captured when the pose brush chain is initialized.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SculptPoseIKChainPreview {
    pub initial_head_coords: Vec<Float3>,
    pub initial_orig_coords: Vec<Float3>,
}
impl SculptPoseIKChainPreview {
    pub fn from_chain(chain: &IKChain) -> Self {
        Self { initial_head_coords: chain.segments.iter().map(|s| s.initial_head).collect(),
               initial_orig_coords: chain.segments.iter().map(|s| s.initial_orig).collect() }
    }
}
/// Stand-in brush fields the pose entry points read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseOriginType { Topology, FaceSets, FaceSetsFk }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseDeformType { RotateTwist, ScaleTranslate, SquashStretch }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseBrushSettings { pub origin: PoseOriginType, pub deform: PoseDeformType,
    pub ik_segments: i32, pub offset: f32, pub smooth_iterations: i32 }
impl Default for PoseBrushSettings {
    fn default() -> Self { Self { origin: PoseOriginType::Topology,
        deform: PoseDeformType::RotateTwist, ik_segments: 1, offset: 0.0,
        smooth_iterations: 0 } }
}
/// Main brush function signature shape: deform positions through the chain.
/// The full implementation lives in `sculpt_pose_cc`.
pub fn do_pose_brush(chain: Option<&IKChain>, positions: &mut [Float3],
                     factors: &[f32]) -> bool {
    let Some(chain) = chain else { return false };
    if chain.segments.is_empty() { return false; }
    for (i, p) in positions.iter_mut().enumerate() {
        let f = factors.get(i).copied().unwrap_or(0.0);
        if f == 0.0 { continue; }
        let mut delta = [0.0f32; 3];
        for seg in &chain.segments {
            let w = seg.weights.get(i).copied().unwrap_or(0.0);
            for a in 0..3 { delta[a] += (seg.head[a] - seg.initial_head[a]) * w; }
        }
        for a in 0..3 { p[a] += delta[a] * f; }
    }
    true
}
pub fn preview_ik_chain_init(chain: Option<&IKChain>) -> Option<SculptPoseIKChainPreview> {
    chain.map(SculptPoseIKChainPreview::from_chain)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_and_preview() {
        assert_eq!(PAINT_SYMM_AREAS, 8);
        let seg = IKChainSegment::default();
        assert_eq!(seg.scale, [1.0; 3]); assert_eq!(seg.rot, [1.0, 0.0, 0.0, 0.0]);
        let chain = IKChain { segments: vec![seg], grab_delta_offset: [0.0; 3] };
        assert_eq!(preview_ik_chain_init(Some(&chain)).unwrap().initial_head_coords.len(), 1);
        assert!(preview_ik_chain_init(None).is_none());
    }
}
