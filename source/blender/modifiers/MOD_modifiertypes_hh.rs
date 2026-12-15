//! Rust equivalent of upstream `source/blender/modifiers/MOD_modifiertypes.hh`:
//! extern declarations of every ModifierTypeInfo plus modifier_type_init.
//! Self-contained; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/MOD_modifiertypes.hh";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written";

/// Stand-in for a ModifierTypeInfo definition owned by its MOD_*.cc file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModifierTypeInfo {
    /// Suffix of the upstream extern, e.g. "Array" for modifierType_Array.
    pub extern_suffix: &'static str,
}

/// Every extern ModifierTypeInfo declared in the header, in order.
pub const EXTERN_MODIFIER_TYPES: &[&str] = &[
    "None",
    "Subsurf",
    "Lattice",
    "Curve",
    "Build",
    "Mirror",
    "Decimate",
    "Wave",
    "Armature",
    "Hook",
    "Softbody",
    "Boolean",
    "Array",
    "EdgeSplit",
    "Displace",
    "UVProject",
    "Smooth",
    "Cast",
    "MeshDeform",
    "ParticleSystem",
    "ParticleInstance",
    "Explode",
    "Cloth",
    "Collision",
    "Bevel",
    "Shrinkwrap",
    "Fluidsim",
    "Mask",
    "SimpleDeform",
    "Multires",
    "Surface",
    "Fluid",
    "ShapeKey",
    "Solidify",
    "Screw",
    "Ocean",
    "Warp",
    "NavMesh",
    "WeightVGEdit",
    "WeightVGMix",
    "WeightVGProximity",
    "DynamicPaint",
    "Remesh",
    "Skin",
    "LaplacianSmooth",
    "Triangulate",
    "UVWarp",
    "MeshCache",
    "LaplacianDeform",
    "Wireframe",
    "Weld",
    "DataTransfer",
    "NormalEdit",
    "CorrectiveSmooth",
    "MeshSequenceCache",
    "SurfaceDeform",
    "WeightedNormal",
    "Nodes",
    "MeshToVolume",
    "VolumeDisplace",
    "VolumeToMesh",
    "GreasePencilOpacity",
    "GreasePencilSubdiv",
    "GreasePencilColor",
    "GreasePencilTint",
    "GreasePencilSmooth",
    "GreasePencilOffset",
    "GreasePencilNoise",
    "GreasePencilMirror",
    "GreasePencilThickness",
    "GreasePencilLattice",
    "GreasePencilDash",
    "GreasePencilMultiply",
    "GreasePencilLength",
    "GreasePencilWeightAngle",
    "GreasePencilArray",
    "GreasePencilWeightProximity",
    "GreasePencilHook",
    "GreasePencilLineart",
    "GreasePencilArmature",
    "GreasePencilTime",
    "GreasePencilSimplify",
    "GreasePencilEnvelope",
    "GreasePencilOutline",
    "GreasePencilShrinkwrap",
    "GreasePencilBuild",
    "GreasePencilTexture",
];

/// Registry filled by modifier_type_init (upstream: ModifierTypeInfo *types[]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModifierTypeRegistry {
    pub types: Vec<Option<ModifierTypeInfo>>,
}

/// Fill `types` slots with the declared modifier types. Upstream indexes by
/// eModifierType; here slots follow header declaration order and the vector
/// is grown as needed, leaving unknown slots empty.
pub fn modifier_type_init(types: &mut Vec<Option<ModifierTypeInfo>>) {
    if types.len() < EXTERN_MODIFIER_TYPES.len() {
        types.resize(EXTERN_MODIFIER_TYPES.len(), None);
    }
    for (slot, suffix) in types.iter_mut().zip(EXTERN_MODIFIER_TYPES.iter()) {
        *slot = Some(ModifierTypeInfo { extern_suffix: suffix });
    }
}

impl ModifierTypeRegistry {
    pub fn new() -> Self {
        let mut types = Vec::new();
        modifier_type_init(&mut types);
        Self { types }
    }
    pub fn get(&self, extern_suffix: &str) -> Option<ModifierTypeInfo> {
        self.types.iter().flatten().find(|t| t.extern_suffix == extern_suffix).copied()
    }
    pub fn len(&self) -> usize {
        self.types.iter().flatten().count()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_declared() {
        assert_eq!(EXTERN_MODIFIER_TYPES.len(), 87);
        assert_eq!(EXTERN_MODIFIER_TYPES[0], "None");
        assert!(EXTERN_MODIFIER_TYPES.contains(&"GreasePencilTexture"));
    }
    #[test]
    fn init_fills_registry() {
        let reg = ModifierTypeRegistry::new();
        assert_eq!(reg.len(), EXTERN_MODIFIER_TYPES.len());
        assert_eq!(reg.get("Array").map(|t| t.extern_suffix), Some("Array"));
        assert!(reg.get("NoSuchModifier").is_none());
    }
}
