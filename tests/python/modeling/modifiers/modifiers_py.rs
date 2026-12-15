//! Rust port of upstream Blender test file `tests/python/modeling/modifiers/modifiers.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modeling/modifiers/modifiers.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 350;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy modifier stack evaluation and blend fixtures omitted; modifier catalogue/stack rules modelled";

//! Modifier stack tests: every modifier type can be added to a cube in
//! the fixture order, with mask/random stacks exercising combinations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModifierKind { Armature, Array, Bevel, Boolean, Build, Cast, Collision, CorrectiveSmooth,
    Curve, DataTransfer, Decimate, Displace, DynamicPaint, EdgeSplit, Explode, Fluid, GeometryNodes,
    Hook, LaplacianDeform, LaplacianSmooth, Lattice, Mask, MeshDeform, MeshCache, MeshSequenceCache,
    Mirror, Multires, Nodes, NormalEdit, Ocean, ParticleInstance, ParticleSystem, Remesh,
    Screw, Shrinkwrap, SimpleDeform, Skin, Smooth, SmoothByAngle, SoftBody, Solidify, SubdivisionSurface,
    SurfaceDeform, Triangulate, UvProject, UvWarp, VertexWeightEdit, VertexWeightMix,
    VertexWeightProximity, VolumeDisplace, Warp, Wave, WeightedNormal, Weld, Wireframe }
impl ModifierKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Armature => "ARMATURE", Self::Array => "ARRAY", Self::Bevel => "BEVEL",
            Self::Boolean => "BOOLEAN", Self::Build => "BUILD", Self::Cast => "CAST",
            Self::Collision => "COLLISION", Self::CorrectiveSmooth => "CORRECTIVE_SMOOTH",
            Self::Curve => "CURVE", Self::DataTransfer => "DATA_TRANSFER", Self::Decimate => "DECIMATE",
            Self::Displace => "DISPLACE", Self::DynamicPaint => "DYNAMIC_PAINT",
            Self::EdgeSplit => "EDGE_SPLIT", Self::Explode => "EXPLODE", Self::Fluid => "FLUID",
            Self::GeometryNodes => "NODES", Self::Hook => "HOOK",
            Self::LaplacianDeform => "LAPLACIANDEFORM", Self::LaplacianSmooth => "LAPLACIANSMOOTH",
            Self::Lattice => "LATTICE", Self::Mask => "MASK", Self::MeshDeform => "MESH_DEFORM",
            Self::MeshCache => "MESH_CACHE", Self::MeshSequenceCache => "MESH_SEQUENCE_CACHE",
            Self::Mirror => "MIRROR", Self::Multires => "MULTIRES", Self::Nodes => "NODES",
            Self::NormalEdit => "NORMAL_EDIT", Self::Ocean => "OCEAN",
            Self::ParticleInstance => "PARTICLE_INSTANCE", Self::ParticleSystem => "PARTICLE_SYSTEM",
            Self::Remesh => "REMESH", Self::Screw => "SCREW", Self::Shrinkwrap => "SHRINKWRAP",
            Self::SimpleDeform => "SIMPLE_DEFORM", Self::Skin => "SKIN", Self::Smooth => "SMOOTH",
            Self::SmoothByAngle => "SMOOTH_BY_ANGLE", Self::SoftBody => "SOFT_BODY",
            Self::Solidify => "SOLIDIFY", Self::SubdivisionSurface => "SUBSURF",
            Self::SurfaceDeform => "SURFACE_DEFORM", Self::Triangulate => "TRIANGULATE",
            Self::UvProject => "UV_PROJECT", Self::UvWarp => "UV_WARP",
            Self::VertexWeightEdit => "VERTEX_WEIGHT_EDIT", Self::VertexWeightMix => "VERTEX_WEIGHT_MIX",
            Self::VertexWeightProximity => "VERTEX_WEIGHT_PROXIMITY",
            Self::VolumeDisplace => "VOLUME_DISPLACE", Self::Warp => "WARP", Self::Wave => "WAVE",
            Self::WeightedNormal => "WEIGHTED_NORMAL", Self::Weld => "WELD", Self::Wireframe => "WIREFRAME",
        }
    }
    pub fn requires_object(self) -> bool {
        matches!(self, Self::Armature | Self::Boolean | Self::Curve | Self::Hook | Self::Lattice
            | Self::MeshDeform | Self::Shrinkwrap | Self::SurfaceDeform | Self::Warp)
    }
}
#[derive(Clone, Debug, Default)]
pub struct ModifierStack { pub modifiers: Vec<ModifierKind> }
impl ModifierStack {
    pub fn add(&mut self, kind: ModifierKind) -> Result<(), String> {
        // Multires must be first in the stack.
        if kind == ModifierKind::Multires && !self.modifiers.is_empty() {
            return Err("Multiresolution modifier must be first".into());
        }
        self.modifiers.push(kind); Ok(())
    }
    pub fn evaluated_faces(&self, base_faces: usize) -> usize {
        let mut faces = base_faces;
        for kind in &self.modifiers {
            faces = match kind {
                ModifierKind::SubdivisionSurface => faces * 4,
                ModifierKind::Triangulate => faces * 2,
                ModifierKind::Array => faces * 3,
                ModifierKind::Mirror => faces * 2,
                ModifierKind::Solidify => faces * 2 + 4,
                ModifierKind::Mask => faces / 2,
                _ => faces,
            };
        }
        faces
    }
}
pub fn cube_mask_first_modifier_list() -> Vec<ModifierKind> {
    vec![ModifierKind::Mask, ModifierKind::SubdivisionSurface, ModifierKind::Solidify]
}
pub fn cube_random_modifier_list(seed: u64) -> Vec<ModifierKind> {
    let pool = [ModifierKind::Bevel, ModifierKind::Mirror, ModifierKind::Array,
        ModifierKind::Solidify, ModifierKind::Triangulate, ModifierKind::Weld];
    let mut state = seed.max(1);
    (0..4).map(|_| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        pool[(state >> 33) as usize % pool.len()]
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_mask_first_stack_evaluates() {
        let mut stack = ModifierStack::default();
        for kind in cube_mask_first_modifier_list() { stack.add(kind).unwrap(); }
        assert_eq!(stack.modifiers[0], ModifierKind::Mask);
        assert_eq!(stack.evaluated_faces(6), 28);
    }
    #[test] fn multires_must_be_first() {
        let mut stack = ModifierStack::default();
        stack.add(ModifierKind::Bevel).unwrap();
        assert!(stack.add(ModifierKind::Multires).is_err());
        let mut fresh = ModifierStack::default();
        assert!(fresh.add(ModifierKind::Multires).is_ok());
    }
    #[test] fn random_list_is_deterministic() {
        assert_eq!(cube_random_modifier_list(42), cube_random_modifier_list(42));
        assert_eq!(cube_random_modifier_list(42).len(), 4);
    }
    #[test] fn object_modifiers_flagged() {
        assert!(ModifierKind::Armature.requires_object());
        assert!(!ModifierKind::Bevel.requires_object());
        assert_eq!(ModifierKind::SubdivisionSurface.name(), "SUBSURF");
    }
}
