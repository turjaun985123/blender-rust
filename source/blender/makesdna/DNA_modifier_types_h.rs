// Rust port of upstream Blender DNA header `DNA_modifier_types.h` (makesdna).
//
// DNA structs are the on-disk `.blend` data definitions: field order and the
// explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
// intent (alignment/padding) matches the C++ definition. C++ pointers become
// `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
// stored as remapped addresses, not inline data. Enums are transparent
// newtypes over their C++ underlying type so flag combinations and values
// without a named variant stay representable, exactly as in C++.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_modifier_types.h";
pub const ORIGINAL_LINES: usize = 3519;
pub const STATUS: &str = "written-partial: C++ method declarations (definitions live outside this header) not ported — NodesModifierBakeFile: data; NodesModifierData: find_bake; GreasePencilDashModifierData: segments; GreasePencilTimeModifierData: segments; function-pointer field(s) typed as Option<extern \"C\" fn()> without the original signature: MeshDeformModifierData.bindfunc";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BVHTree { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct CacheFile { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct CacheReader { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Cloth { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ClothCollSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ClothHairData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ClothSimSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ClothSolverResult { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Collection { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ColorBand { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct CurveMapping { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct CurveProfile { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Depsgraph { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct DynamicPaintBrushSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct DynamicPaintCanvasSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FluidDomainSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FluidEffectorSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FluidFlowSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct FluidsimSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ID { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct IDProperty { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ImplicitSharingInfoHandle { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct LineartCache { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct LineartData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct LineartModifierRuntime { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Material { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Mesh { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct NodesModifierRuntime { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Object { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ocean { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OceanCache { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PackedFile { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ParticleSystem { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct PointCache { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ShrinkwrapTreeData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Tex { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Tree { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bNodeTree { pub _placeholder: [u8; 0] }

// Constants from `#define`s in the original header.
pub const MOD_UVPROJECT_MAXPROJECTORS: i32 = 10;
pub const MOD_MESHSEQ_READ_ALL: i32 = ((MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_VERT.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_POLY.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_UV.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_COLOR.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_ATTRIBUTES.0)) as i32;
pub const MOD_WEIGHTEDNORMALS_FACEWEIGHT_CDLAYER_ID: &str = "__mod_weightednormals_faceweight";

/// DNA enum `ModifierType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ModifierType(pub i32);
impl ModifierType {
    pub const eModifierType_None: Self = Self((0) as i32);
    pub const eModifierType_Subsurf: Self = Self((1) as i32);
    pub const eModifierType_Lattice: Self = Self((2) as i32);
    pub const eModifierType_Curve: Self = Self((3) as i32);
    pub const eModifierType_Build: Self = Self((4) as i32);
    pub const eModifierType_Mirror: Self = Self((5) as i32);
    pub const eModifierType_Decimate: Self = Self((6) as i32);
    pub const eModifierType_Wave: Self = Self((7) as i32);
    pub const eModifierType_Armature: Self = Self((8) as i32);
    pub const eModifierType_Hook: Self = Self((9) as i32);
    pub const eModifierType_Softbody: Self = Self((10) as i32);
    pub const eModifierType_Boolean: Self = Self((11) as i32);
    pub const eModifierType_Array: Self = Self((12) as i32);
    pub const eModifierType_EdgeSplit: Self = Self((13) as i32);
    pub const eModifierType_Displace: Self = Self((14) as i32);
    pub const eModifierType_UVProject: Self = Self((15) as i32);
    pub const eModifierType_Smooth: Self = Self((16) as i32);
    pub const eModifierType_Cast: Self = Self((17) as i32);
    pub const eModifierType_MeshDeform: Self = Self((18) as i32);
    pub const eModifierType_ParticleSystem: Self = Self((19) as i32);
    pub const eModifierType_ParticleInstance: Self = Self((20) as i32);
    pub const eModifierType_Explode: Self = Self((21) as i32);
    pub const eModifierType_Cloth: Self = Self((22) as i32);
    pub const eModifierType_Collision: Self = Self((23) as i32);
    pub const eModifierType_Bevel: Self = Self((24) as i32);
    pub const eModifierType_Shrinkwrap: Self = Self((25) as i32);
    pub const eModifierType_Fluidsim: Self = Self((26) as i32);
    pub const eModifierType_Mask: Self = Self((27) as i32);
    pub const eModifierType_SimpleDeform: Self = Self((28) as i32);
    pub const eModifierType_Multires: Self = Self((29) as i32);
    pub const eModifierType_Surface: Self = Self((30) as i32);
    pub const eModifierType_Smoke: Self = Self((31) as i32);
    pub const eModifierType_ShapeKey: Self = Self((32) as i32);
    pub const eModifierType_Solidify: Self = Self((33) as i32);
    pub const eModifierType_Screw: Self = Self((34) as i32);
    pub const eModifierType_Warp: Self = Self((35) as i32);
    pub const eModifierType_WeightVGEdit: Self = Self((36) as i32);
    pub const eModifierType_WeightVGMix: Self = Self((37) as i32);
    pub const eModifierType_WeightVGProximity: Self = Self((38) as i32);
    pub const eModifierType_Ocean: Self = Self((39) as i32);
    pub const eModifierType_DynamicPaint: Self = Self((40) as i32);
    pub const eModifierType_Remesh: Self = Self((41) as i32);
    pub const eModifierType_Skin: Self = Self((42) as i32);
    pub const eModifierType_LaplacianSmooth: Self = Self((43) as i32);
    pub const eModifierType_Triangulate: Self = Self((44) as i32);
    pub const eModifierType_UVWarp: Self = Self((45) as i32);
    pub const eModifierType_MeshCache: Self = Self((46) as i32);
    pub const eModifierType_LaplacianDeform: Self = Self((47) as i32);
    pub const eModifierType_Wireframe: Self = Self((48) as i32);
    pub const eModifierType_DataTransfer: Self = Self((49) as i32);
    pub const eModifierType_NormalEdit: Self = Self((50) as i32);
    pub const eModifierType_CorrectiveSmooth: Self = Self((51) as i32);
    pub const eModifierType_MeshSequenceCache: Self = Self((52) as i32);
    pub const eModifierType_SurfaceDeform: Self = Self((53) as i32);
    pub const eModifierType_WeightedNormal: Self = Self((54) as i32);
    pub const eModifierType_Weld: Self = Self((55) as i32);
    pub const eModifierType_Fluid: Self = Self((56) as i32);
    pub const eModifierType_Nodes: Self = Self((57) as i32);
    pub const eModifierType_MeshToVolume: Self = Self((58) as i32);
    pub const eModifierType_VolumeDisplace: Self = Self((59) as i32);
    pub const eModifierType_VolumeToMesh: Self = Self((60) as i32);
    pub const eModifierType_GreasePencilOpacity: Self = Self((61) as i32);
    pub const eModifierType_GreasePencilSubdiv: Self = Self((62) as i32);
    pub const eModifierType_GreasePencilColor: Self = Self((63) as i32);
    pub const eModifierType_GreasePencilTint: Self = Self((64) as i32);
    pub const eModifierType_GreasePencilSmooth: Self = Self((65) as i32);
    pub const eModifierType_GreasePencilOffset: Self = Self((66) as i32);
    pub const eModifierType_GreasePencilNoise: Self = Self((67) as i32);
    pub const eModifierType_GreasePencilMirror: Self = Self((68) as i32);
    pub const eModifierType_GreasePencilThickness: Self = Self((69) as i32);
    pub const eModifierType_GreasePencilLattice: Self = Self((70) as i32);
    pub const eModifierType_GreasePencilDash: Self = Self((71) as i32);
    pub const eModifierType_GreasePencilMultiply: Self = Self((72) as i32);
    pub const eModifierType_GreasePencilLength: Self = Self((73) as i32);
    pub const eModifierType_GreasePencilWeightAngle: Self = Self((74) as i32);
    pub const eModifierType_GreasePencilArray: Self = Self((75) as i32);
    pub const eModifierType_GreasePencilWeightProximity: Self = Self((76) as i32);
    pub const eModifierType_GreasePencilHook: Self = Self((77) as i32);
    pub const eModifierType_GreasePencilLineart: Self = Self((78) as i32);
    pub const eModifierType_GreasePencilArmature: Self = Self((79) as i32);
    pub const eModifierType_GreasePencilTime: Self = Self((80) as i32);
    pub const eModifierType_GreasePencilEnvelope: Self = Self((81) as i32);
    pub const eModifierType_GreasePencilOutline: Self = Self((82) as i32);
    pub const eModifierType_GreasePencilShrinkwrap: Self = Self((83) as i32);
    pub const eModifierType_GreasePencilBuild: Self = Self((84) as i32);
    pub const eModifierType_GreasePencilSimplify: Self = Self((85) as i32);
    pub const eModifierType_GreasePencilTexture: Self = Self((86) as i32);
    pub const NUM_MODIFIER_TYPES: Self = Self(87);
}
impl core::ops::BitOr for ModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ModifierMode` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ModifierMode(pub u32);
impl ModifierMode {
    pub const eModifierMode_Realtime: Self = Self(((1 << 0)) as u32);
    pub const eModifierMode_Render: Self = Self(((1 << 1)) as u32);
    pub const eModifierMode_Editmode: Self = Self(((1 << 2)) as u32);
    pub const eModifierMode_OnCage: Self = Self(((1 << 3)) as u32);
    pub const eModifierMode_Expanded_DEPRECATED: Self = Self(((1 << 4)) as u32);
    pub const eModifierMode_Virtual: Self = Self(((1 << 5)) as u32);
    pub const eModifierMode_ApplyOnSpline: Self = Self(((1 << 6)) as u32);
    pub const eModifierMode_DisableTemporary: Self = Self(((1u32 << 31)) as u32);
}
impl core::ops::BitOr for ModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ModifierFlag(pub i16);
impl ModifierFlag {
    pub const eModifierFlag_OverrideLibrary_Local: Self = Self(((1 << 0)) as i16);
    pub const eModifierFlag_SharedCaches: Self = Self(((1 << 1)) as i16);
    pub const eModifierFlag_Active: Self = Self(((1 << 2)) as i16);
    pub const eModifierFlag_UserModified: Self = Self(((1 << 3)) as i16);
    pub const eModifierFlag_PinLast: Self = Self(((1 << 4)) as i16);
}
impl core::ops::BitOr for ModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `ModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct ModifierData {
    pub next: Option<Box<ModifierData>>,
    pub prev: Option<Box<ModifierData>>,
    pub r#type: ModifierType,
    pub mode: ModifierMode,
    pub execution_time: f32,
    pub flag: ModifierFlag,
    pub ui_expand_flag: i16,
    pub layout_panel_open_flag: u16,
    pub _pad: [u8; 2],
    pub persistent_uid: i32,
    pub name: [u8; 64],
    pub error: Option<Box<[u8]>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub runtime: Option<Box<core::ffi::c_void>>,
}
impl Default for ModifierData {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            r#type: ModifierType((ModifierType::eModifierType_None.0) as i32),
            mode: ModifierMode(0),
            execution_time: 0.0,
            flag: ModifierFlag(0),
            ui_expand_flag: (0) as i16,
            layout_panel_open_flag: (0) as u16,
            _pad: [0; 2],
            persistent_uid: (0) as i32,
            name: dna_char_array::<64>(b""),
            error: None,
            system_properties: None,
            runtime: None,
        }
    }
}

/// DNA struct `MappingInfoModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MappingInfoModifierData {
    pub modifier: ModifierData,
    pub texture: Option<Box<Tex>>,
    pub map_object: Option<Box<Object>>,
    pub map_bone: [u8; 64],
    pub uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub uvlayer_tmp: i32,
    pub texmapping: i32,
}
impl Default for MappingInfoModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            texture: None,
            map_object: None,
            map_bone: dna_char_array::<64>(b""),
            uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            uvlayer_tmp: (0) as i32,
            texmapping: (0) as i32,
        }
    }
}

/// DNA enum `SubsurfModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SubsurfModifierFlag(pub i16);
impl SubsurfModifierFlag {
    pub const eSubsurfModifierFlag_Incremental: Self = Self(((1 << 0)) as i16);
    pub const eSubsurfModifierFlag_DebugIncr: Self = Self(((1 << 1)) as i16);
    pub const eSubsurfModifierFlag_ControlEdges: Self = Self(((1 << 2)) as i16);
    pub const eSubsurfModifierFlag_SubsurfUv_DEPRECATED: Self = Self(((1 << 3)) as i16);
    pub const eSubsurfModifierFlag_UseCrease: Self = Self(((1 << 4)) as i16);
    pub const eSubsurfModifierFlag_UseCustomNormals: Self = Self(((1 << 5)) as i16);
    pub const eSubsurfModifierFlag_UseRecursiveSubdivision: Self = Self(((1 << 6)) as i16);
    pub const eSubsurfModifierFlag_UseAdaptiveSubdivision: Self = Self(((1 << 7)) as i16);
}
impl core::ops::BitOr for SubsurfModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SubsurfModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SubsurfModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SubsurfModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SubsurfModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SubsurfModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSubsurfAdaptiveSpace` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSubsurfAdaptiveSpace(pub i16);
impl eSubsurfAdaptiveSpace {
    pub const SUBSURF_ADAPTIVE_SPACE_PIXEL: Self = Self((0) as i16);
    pub const SUBSURF_ADAPTIVE_SPACE_OBJECT: Self = Self((1) as i16);
}
impl core::ops::BitOr for eSubsurfAdaptiveSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubsurfAdaptiveSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubsurfAdaptiveSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubsurfAdaptiveSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSubsurfAdaptiveSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSubsurfAdaptiveSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSubsurfModifierType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSubsurfModifierType(pub i16);
impl eSubsurfModifierType {
    pub const SUBSURF_TYPE_CATMULL_CLARK: Self = Self((0) as i16);
    pub const SUBSURF_TYPE_SIMPLE: Self = Self((1) as i16);
}
impl core::ops::BitOr for eSubsurfModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubsurfModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubsurfModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubsurfModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSubsurfModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSubsurfModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSubsurfUVSmooth` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSubsurfUVSmooth(pub i16);
impl eSubsurfUVSmooth {
    pub const SUBSURF_UV_SMOOTH_NONE: Self = Self((0) as i16);
    pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: Self = Self((1) as i16);
    pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: Self = Self((2) as i16);
    pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: Self = Self((3) as i16);
    pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: Self = Self((4) as i16);
    pub const SUBSURF_UV_SMOOTH_ALL: Self = Self((5) as i16);
}
impl core::ops::BitOr for eSubsurfUVSmooth { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubsurfUVSmooth { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubsurfUVSmooth { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubsurfUVSmooth { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSubsurfUVSmooth { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSubsurfUVSmooth { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eSubsurfBoundarySmooth` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eSubsurfBoundarySmooth(pub i16);
impl eSubsurfBoundarySmooth {
    pub const SUBSURF_BOUNDARY_SMOOTH_ALL: Self = Self((0) as i16);
    pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: Self = Self((1) as i16);
}
impl core::ops::BitOr for eSubsurfBoundarySmooth { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSubsurfBoundarySmooth { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSubsurfBoundarySmooth { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSubsurfBoundarySmooth { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eSubsurfBoundarySmooth { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eSubsurfBoundarySmooth { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SubsurfModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SubsurfModifierData {
    pub modifier: ModifierData,
    pub subdivType: i16,
    pub levels: i16,
    pub renderLevels: i16,
    pub flags: SubsurfModifierFlag,
    pub uv_smooth: eSubsurfUVSmooth,
    pub quality: i16,
    pub boundary_smooth: eSubsurfBoundarySmooth,
    pub adaptive_space: eSubsurfAdaptiveSpace,
    pub adaptive_pixel_size: f32,
    pub adaptive_object_edge_length: f32,
}
impl Default for SubsurfModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            subdivType: (0) as i16,
            levels: (1) as i16,
            renderLevels: (2) as i16,
            flags: SubsurfModifierFlag((SubsurfModifierFlag::eSubsurfModifierFlag_UseCrease.0 | SubsurfModifierFlag::eSubsurfModifierFlag_ControlEdges.0) as i16),
            uv_smooth: eSubsurfUVSmooth((eSubsurfUVSmooth::SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES.0) as i16),
            quality: (3) as i16,
            boundary_smooth: eSubsurfBoundarySmooth((eSubsurfBoundarySmooth::SUBSURF_BOUNDARY_SMOOTH_ALL.0) as i16),
            adaptive_space: eSubsurfAdaptiveSpace((eSubsurfAdaptiveSpace::SUBSURF_ADAPTIVE_SPACE_PIXEL.0) as i16),
            adaptive_pixel_size: 1.0,
            adaptive_object_edge_length: 0.01,
        }
    }
}

/// DNA enum `LatticeModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct LatticeModifierFlag(pub i16);
impl LatticeModifierFlag {
    pub const MOD_LATTICE_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
}
impl core::ops::BitOr for LatticeModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for LatticeModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for LatticeModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for LatticeModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for LatticeModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for LatticeModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `LatticeModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct LatticeModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub name: [u8; 64],
    pub strength: f32,
    pub flag: LatticeModifierFlag,
    pub _pad: [u8; 2],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for LatticeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            name: dna_char_array::<64>(b""),
            strength: 1.0,
            flag: LatticeModifierFlag(0),
            _pad: [0; 2],
            _pad1: None,
        }
    }
}

/// DNA enum `CurveModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CurveModifierFlag(pub i16);
impl CurveModifierFlag {
    pub const MOD_CURVE_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
}
impl core::ops::BitOr for CurveModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CurveModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CurveModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CurveModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CurveModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CurveModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CurveModifierDefaultAxis` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CurveModifierDefaultAxis(pub i16);
impl CurveModifierDefaultAxis {
    pub const MOD_CURVE_POSX: Self = Self((1) as i16);
    pub const MOD_CURVE_POSY: Self = Self((2) as i16);
    pub const MOD_CURVE_POSZ: Self = Self((3) as i16);
    pub const MOD_CURVE_NEGX: Self = Self((4) as i16);
    pub const MOD_CURVE_NEGY: Self = Self((5) as i16);
    pub const MOD_CURVE_NEGZ: Self = Self((6) as i16);
}
impl core::ops::BitOr for CurveModifierDefaultAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CurveModifierDefaultAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CurveModifierDefaultAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CurveModifierDefaultAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CurveModifierDefaultAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CurveModifierDefaultAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `CurveModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct CurveModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub name: [u8; 64],
    pub defaxis: CurveModifierDefaultAxis,
    pub flag: CurveModifierFlag,
    pub _pad: [u8; 4],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for CurveModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            name: dna_char_array::<64>(b""),
            defaxis: CurveModifierDefaultAxis((CurveModifierDefaultAxis::MOD_CURVE_POSX.0) as i16),
            flag: CurveModifierFlag(0),
            _pad: [0; 4],
            _pad1: None,
        }
    }
}

/// DNA enum `BuildModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BuildModifierFlag(pub i16);
impl BuildModifierFlag {
    pub const MOD_BUILD_FLAG_RANDOMIZE: Self = Self(((1 << 0)) as i16);
    pub const MOD_BUILD_FLAG_REVERSE: Self = Self(((1 << 1)) as i16);
}
impl core::ops::BitOr for BuildModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BuildModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BuildModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BuildModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BuildModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BuildModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `BuildModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct BuildModifierData {
    pub modifier: ModifierData,
    pub start: f32,
    pub length: f32,
    pub flag: BuildModifierFlag,
    pub randomize: i16,
    pub seed: i32,
}
impl Default for BuildModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            start: 1.0,
            length: 100.0,
            flag: BuildModifierFlag(0),
            randomize: (0) as i16,
            seed: (0) as i32,
        }
    }
}

/// DNA enum `MaskModifierMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MaskModifierMode(pub i16);
impl MaskModifierMode {
    pub const MOD_MASK_MODE_VGROUP: Self = Self((0) as i16);
    pub const MOD_MASK_MODE_ARM: Self = Self((1) as i16);
}
impl core::ops::BitOr for MaskModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MaskModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MaskModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MaskModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MaskModifierFlag(pub i16);
impl MaskModifierFlag {
    pub const MOD_MASK_INV: Self = Self(((1 << 0)) as i16);
    pub const MOD_MASK_SMOOTH: Self = Self(((1 << 1)) as i16);
}
impl core::ops::BitOr for MaskModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MaskModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MaskModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MaskModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MaskModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MaskModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MaskModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct MaskModifierData {
    pub modifier: ModifierData,
    pub ob_arm: Option<Box<Object>>,
    pub vgroup: [u8; 64],
    pub mode: MaskModifierMode,
    pub flag: MaskModifierFlag,
    pub threshold: f32,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for MaskModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            ob_arm: None,
            vgroup: dna_char_array::<64>(b""),
            mode: MaskModifierMode((MaskModifierMode::MOD_MASK_MODE_VGROUP.0) as i16),
            flag: MaskModifierFlag(0),
            threshold: 0.0,
            _pad1: None,
        }
    }
}

/// DNA enum `ArrayModifierFitType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ArrayModifierFitType(pub i32);
impl ArrayModifierFitType {
    pub const MOD_ARR_FIXEDCOUNT: Self = Self((0) as i32);
    pub const MOD_ARR_FITLENGTH: Self = Self((1) as i32);
    pub const MOD_ARR_FITCURVE: Self = Self((2) as i32);
}
impl core::ops::BitOr for ArrayModifierFitType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ArrayModifierFitType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ArrayModifierFitType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ArrayModifierFitType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ArrayModifierFitType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ArrayModifierFitType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ArrayModifierOffsetType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ArrayModifierOffsetType(pub i32);
impl ArrayModifierOffsetType {
    pub const MOD_ARR_OFF_CONST: Self = Self(((1 << 0)) as i32);
    pub const MOD_ARR_OFF_RELATIVE: Self = Self(((1 << 1)) as i32);
    pub const MOD_ARR_OFF_OBJ: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for ArrayModifierOffsetType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ArrayModifierOffsetType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ArrayModifierOffsetType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ArrayModifierOffsetType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ArrayModifierOffsetType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ArrayModifierOffsetType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ArrayModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ArrayModifierFlag(pub i32);
impl ArrayModifierFlag {
    pub const MOD_ARR_MERGE: Self = Self(((1 << 0)) as i32);
    pub const MOD_ARR_MERGEFINAL: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for ArrayModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ArrayModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ArrayModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ArrayModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ArrayModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ArrayModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `ArrayModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ArrayModifierData {
    pub modifier: ModifierData,
    pub start_cap: Option<Box<Object>>,
    pub end_cap: Option<Box<Object>>,
    pub curve_ob: Option<Box<Object>>,
    pub offset_ob: Option<Box<Object>>,
    pub offset: [f32; 3],
    pub scale: [f32; 3],
    pub length: f32,
    pub merge_dist: f32,
    pub fit_type: ArrayModifierFitType,
    pub offset_type: ArrayModifierOffsetType,
    pub flags: ArrayModifierFlag,
    pub count: i32,
    pub uv_offset: [f32; 2],
}
impl Default for ArrayModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            start_cap: None,
            end_cap: None,
            curve_ob: None,
            offset_ob: None,
            offset: [1.0, 0.0, 0.0],
            scale: [1.0, 0.0, 0.0],
            length: 0.0,
            merge_dist: 0.01,
            fit_type: ArrayModifierFitType((ArrayModifierFitType::MOD_ARR_FIXEDCOUNT.0) as i32),
            offset_type: ArrayModifierOffsetType((ArrayModifierOffsetType::MOD_ARR_OFF_RELATIVE.0) as i32),
            flags: ArrayModifierFlag(0),
            count: (2) as i32,
            uv_offset: [0.0, 0.0],
        }
    }
}

/// DNA enum `MirrorModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MirrorModifierFlag(pub i16);
impl MirrorModifierFlag {
    pub const MOD_MIR_CLIPPING: Self = Self(((1 << 0)) as i16);
    pub const MOD_MIR_MIRROR_U: Self = Self(((1 << 1)) as i16);
    pub const MOD_MIR_MIRROR_V: Self = Self(((1 << 2)) as i16);
    pub const MOD_MIR_AXIS_X: Self = Self(((1 << 3)) as i16);
    pub const MOD_MIR_AXIS_Y: Self = Self(((1 << 4)) as i16);
    pub const MOD_MIR_AXIS_Z: Self = Self(((1 << 5)) as i16);
    pub const MOD_MIR_VGROUP: Self = Self(((1 << 6)) as i16);
    pub const MOD_MIR_NO_MERGE: Self = Self(((1 << 7)) as i16);
    pub const MOD_MIR_BISECT_AXIS_X: Self = Self(((1 << 8)) as i16);
    pub const MOD_MIR_BISECT_AXIS_Y: Self = Self(((1 << 9)) as i16);
    pub const MOD_MIR_BISECT_AXIS_Z: Self = Self(((1 << 10)) as i16);
    pub const MOD_MIR_BISECT_FLIP_AXIS_X: Self = Self(((1 << 11)) as i16);
    pub const MOD_MIR_BISECT_FLIP_AXIS_Y: Self = Self(((1 << 12)) as i16);
    pub const MOD_MIR_BISECT_FLIP_AXIS_Z: Self = Self(((1 << 13)) as i16);
    pub const MOD_MIR_MIRROR_UDIM: Self = Self(((1 << 14)) as i16);
}
impl core::ops::BitOr for MirrorModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MirrorModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MirrorModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MirrorModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MirrorModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MirrorModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MirrorModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct MirrorModifierData {
    pub axis: i16, // deprecated in the original, kept for file compatibility
    pub flag: MirrorModifierFlag,
    pub tolerance: f32,
    pub bisect_threshold: f32,
    pub use_correct_order_on_merge: u8,
    pub _pad: [u8; 3],
    pub uv_offset: [f32; 2],
    pub uv_offset_copy: [f32; 2],
    pub mirror_ob: Option<Box<Object>>,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for MirrorModifierData {
    fn default() -> Self {
        Self {
            axis: (0) as i16,
            flag: MirrorModifierFlag((MirrorModifierFlag::MOD_MIR_AXIS_X.0 | MirrorModifierFlag::MOD_MIR_VGROUP.0) as i16),
            tolerance: 0.001,
            bisect_threshold: 0.001,
            use_correct_order_on_merge: 1,
            _pad: [0; 3],
            uv_offset: [0.0, 0.0],
            uv_offset_copy: [0.0, 0.0],
            mirror_ob: None,
            _pad1: None,
        }
    }
}

/// DNA enum `EdgeSplitModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct EdgeSplitModifierFlag(pub i32);
impl EdgeSplitModifierFlag {
    pub const MOD_EDGESPLIT_FROMANGLE: Self = Self(((1 << 1)) as i32);
    pub const MOD_EDGESPLIT_FROMFLAG: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for EdgeSplitModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for EdgeSplitModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for EdgeSplitModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for EdgeSplitModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for EdgeSplitModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for EdgeSplitModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `EdgeSplitModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct EdgeSplitModifierData {
    pub modifier: ModifierData,
    pub split_angle: f32,
    pub flags: EdgeSplitModifierFlag,
}
impl Default for EdgeSplitModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            split_angle: (30.0 as f32).to_radians(),
            flags: EdgeSplitModifierFlag((EdgeSplitModifierFlag::MOD_EDGESPLIT_FROMANGLE.0 | EdgeSplitModifierFlag::MOD_EDGESPLIT_FROMFLAG.0) as i32),
        }
    }
}

/// DNA enum `BevelModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierFlag(pub i16);
impl BevelModifierFlag {
    pub const MOD_BEVEL_VERT_DEPRECATED: Self = Self(((1 << 1)) as i16);
    pub const MOD_BEVEL_INVERT_VGROUP: Self = Self(((1 << 2)) as i16);
    pub const MOD_BEVEL_ANGLE: Self = Self(((1 << 3)) as i16);
    pub const MOD_BEVEL_WEIGHT: Self = Self(((1 << 4)) as i16);
    pub const MOD_BEVEL_VGROUP: Self = Self(((1 << 5)) as i16);
    pub const MOD_BEVEL_CUSTOM_PROFILE_DEPRECATED: Self = Self(((1 << 7)) as i16);
    pub const MOD_BEVEL_OVERLAP_OK: Self = Self(((1 << 13)) as i16);
    pub const MOD_BEVEL_EVEN_WIDTHS: Self = Self(((1 << 14)) as i16);
    pub const MOD_BEVEL_HARDEN_NORMALS: Self = Self((((1 << 15))) as i16);
}
impl core::ops::BitOr for BevelModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierValFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierValFlag(pub i16);
impl BevelModifierValFlag {
    pub const MOD_BEVEL_AMT_OFFSET: Self = Self((0) as i16);
    pub const MOD_BEVEL_AMT_WIDTH: Self = Self((1) as i16);
    pub const MOD_BEVEL_AMT_DEPTH: Self = Self((2) as i16);
    pub const MOD_BEVEL_AMT_PERCENT: Self = Self((3) as i16);
    pub const MOD_BEVEL_AMT_ABSOLUTE: Self = Self((4) as i16);
}
impl core::ops::BitOr for BevelModifierValFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierValFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierValFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierValFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierValFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierValFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierProfileType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierProfileType(pub i16);
impl BevelModifierProfileType {
    pub const MOD_BEVEL_PROFILE_SUPERELLIPSE: Self = Self((0) as i16);
    pub const MOD_BEVEL_PROFILE_CUSTOM: Self = Self((1) as i16);
}
impl core::ops::BitOr for BevelModifierProfileType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierProfileType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierProfileType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierProfileType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierProfileType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierProfileType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierEdgeFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierEdgeFlag(pub i16);
impl BevelModifierEdgeFlag {
    pub const MOD_BEVEL_MARK_SEAM: Self = Self(((1 << 0)) as i16);
    pub const MOD_BEVEL_MARK_SHARP: Self = Self(((1 << 1)) as i16);
}
impl core::ops::BitOr for BevelModifierEdgeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierEdgeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierEdgeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierEdgeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierEdgeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierEdgeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierFaceStrengthMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierFaceStrengthMode(pub i16);
impl BevelModifierFaceStrengthMode {
    pub const MOD_BEVEL_FACE_STRENGTH_NONE: Self = Self((0) as i16);
    pub const MOD_BEVEL_FACE_STRENGTH_NEW: Self = Self((1) as i16);
    pub const MOD_BEVEL_FACE_STRENGTH_AFFECTED: Self = Self((2) as i16);
    pub const MOD_BEVEL_FACE_STRENGTH_ALL: Self = Self((3) as i16);
}
impl core::ops::BitOr for BevelModifierFaceStrengthMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierFaceStrengthMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierFaceStrengthMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierFaceStrengthMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierFaceStrengthMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierFaceStrengthMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierMiter` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierMiter(pub i16);
impl BevelModifierMiter {
    pub const MOD_BEVEL_MITER_SHARP: Self = Self((0) as i16);
    pub const MOD_BEVEL_MITER_PATCH: Self = Self((1) as i16);
    pub const MOD_BEVEL_MITER_ARC: Self = Self((2) as i16);
}
impl core::ops::BitOr for BevelModifierMiter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierMiter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierMiter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierMiter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierMiter { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierMiter { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierVMeshMethod` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierVMeshMethod(pub i16);
impl BevelModifierVMeshMethod {
    pub const MOD_BEVEL_VMESH_ADJ: Self = Self((0) as i16);
    pub const MOD_BEVEL_VMESH_CUTOFF: Self = Self((1) as i16);
}
impl core::ops::BitOr for BevelModifierVMeshMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierVMeshMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierVMeshMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierVMeshMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierVMeshMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierVMeshMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BevelModifierAffectType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BevelModifierAffectType(pub i8);
impl BevelModifierAffectType {
    pub const MOD_BEVEL_AFFECT_VERTICES: Self = Self((0) as i8);
    pub const MOD_BEVEL_AFFECT_EDGES: Self = Self((1) as i8);
}
impl core::ops::BitOr for BevelModifierAffectType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BevelModifierAffectType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BevelModifierAffectType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BevelModifierAffectType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BevelModifierAffectType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BevelModifierAffectType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `BevelModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct BevelModifierData {
    pub modifier: ModifierData,
    pub value: f32,
    pub res: i32,
    pub flags: BevelModifierFlag,
    pub val_flags: BevelModifierValFlag,
    pub profile_type: BevelModifierProfileType,
    pub lim_flags: BevelModifierFlag,
    pub e_flags: i16,
    pub mat: i16,
    pub edge_flags: BevelModifierEdgeFlag,
    pub face_str_mode: BevelModifierFaceStrengthMode,
    pub miter_inner: BevelModifierMiter,
    pub miter_outer: BevelModifierMiter,
    pub vmesh_method: BevelModifierVMeshMethod,
    pub affect_type: BevelModifierAffectType,
    pub _pad: i8,
    pub profile: f32,
    pub bevel_angle: f32,
    pub spread: f32,
    pub defgrp_name: [u8; 64],
    pub _pad1: [u8; 4],
    pub custom_profile: Option<Box<CurveProfile>>,
    pub edge_weight_name: [u8; 64],
    pub vertex_weight_name: [u8; 64],
}
impl Default for BevelModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            value: 0.1,
            res: (1) as i32,
            flags: BevelModifierFlag(0),
            val_flags: BevelModifierValFlag((BevelModifierValFlag::MOD_BEVEL_AMT_OFFSET.0) as i16),
            profile_type: BevelModifierProfileType((BevelModifierProfileType::MOD_BEVEL_PROFILE_SUPERELLIPSE.0) as i16),
            lim_flags: BevelModifierFlag((BevelModifierFlag::MOD_BEVEL_ANGLE.0) as i16),
            e_flags: (0) as i16,
            mat: (- 1) as i16,
            edge_flags: BevelModifierEdgeFlag(0),
            face_str_mode: BevelModifierFaceStrengthMode((BevelModifierFaceStrengthMode::MOD_BEVEL_FACE_STRENGTH_NONE.0) as i16),
            miter_inner: BevelModifierMiter((BevelModifierMiter::MOD_BEVEL_MITER_SHARP.0) as i16),
            miter_outer: BevelModifierMiter((BevelModifierMiter::MOD_BEVEL_MITER_SHARP.0) as i16),
            vmesh_method: BevelModifierVMeshMethod(0),
            affect_type: BevelModifierAffectType((BevelModifierAffectType::MOD_BEVEL_AFFECT_EDGES.0) as i8),
            _pad: 0,
            profile: 0.5,
            bevel_angle: (30.0 as f32).to_radians(),
            spread: 0.1,
            defgrp_name: dna_char_array::<64>(b""),
            _pad1: [0; 4],
            custom_profile: None,
            edge_weight_name: dna_char_array::<64>(b"bevel_weight_edge"),
            vertex_weight_name: dna_char_array::<64>(b"bevel_weight_vert"),
        }
    }
}

/// DNA enum `FluidModifierType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct FluidModifierType(pub i32);
impl FluidModifierType {
    pub const MOD_FLUID_TYPE_DOMAIN: Self = Self(((1 << 0)) as i32);
    pub const MOD_FLUID_TYPE_FLOW: Self = Self(((1 << 1)) as i32);
    pub const MOD_FLUID_TYPE_EFFEC: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for FluidModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for FluidModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for FluidModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for FluidModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for FluidModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for FluidModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `FluidModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct FluidModifierData {
    pub modifier: ModifierData,
    pub domain: Option<Box<FluidDomainSettings>>,
    pub flow: Option<Box<FluidFlowSettings>>,
    pub effector: Option<Box<FluidEffectorSettings>>,
    pub time: f32,
    pub r#type: FluidModifierType,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for FluidModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            domain: None,
            flow: None,
            effector: None,
            time: 0.0,
            r#type: FluidModifierType(0),
            _pad1: None,
        }
    }
}

/// DNA enum `DisplaceModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DisplaceModifierFlag(pub i16);
impl DisplaceModifierFlag {
    pub const MOD_DISP_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
}
impl core::ops::BitOr for DisplaceModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DisplaceModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DisplaceModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DisplaceModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DisplaceModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DisplaceModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `DisplaceModifierDirection` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DisplaceModifierDirection(pub i32);
impl DisplaceModifierDirection {
    pub const MOD_DISP_DIR_X: Self = Self((0) as i32);
    pub const MOD_DISP_DIR_Y: Self = Self((1) as i32);
    pub const MOD_DISP_DIR_Z: Self = Self((2) as i32);
    pub const MOD_DISP_DIR_NOR: Self = Self((3) as i32);
    pub const MOD_DISP_DIR_RGB_XYZ: Self = Self((4) as i32);
    pub const MOD_DISP_DIR_CLNOR: Self = Self((5) as i32);
}
impl core::ops::BitOr for DisplaceModifierDirection { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DisplaceModifierDirection { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DisplaceModifierDirection { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DisplaceModifierDirection { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DisplaceModifierDirection { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DisplaceModifierDirection { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `DisplaceModifierTexMapping` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DisplaceModifierTexMapping(pub i32);
impl DisplaceModifierTexMapping {
    pub const MOD_DISP_MAP_LOCAL: Self = Self((0) as i32);
    pub const MOD_DISP_MAP_GLOBAL: Self = Self((1) as i32);
    pub const MOD_DISP_MAP_OBJECT: Self = Self((2) as i32);
    pub const MOD_DISP_MAP_UV: Self = Self((3) as i32);
}
impl core::ops::BitOr for DisplaceModifierTexMapping { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DisplaceModifierTexMapping { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DisplaceModifierTexMapping { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DisplaceModifierTexMapping { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DisplaceModifierTexMapping { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DisplaceModifierTexMapping { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `DisplaceModifierSpace` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DisplaceModifierSpace(pub i32);
impl DisplaceModifierSpace {
    pub const MOD_DISP_SPACE_LOCAL: Self = Self((0) as i32);
    pub const MOD_DISP_SPACE_GLOBAL: Self = Self((1) as i32);
}
impl core::ops::BitOr for DisplaceModifierSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DisplaceModifierSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DisplaceModifierSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DisplaceModifierSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DisplaceModifierSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DisplaceModifierSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `DisplaceModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct DisplaceModifierData {
    pub modifier: ModifierData,
    pub texture: Option<Box<Tex>>,
    pub map_object: Option<Box<Object>>,
    pub map_bone: [u8; 64],
    pub uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub uvlayer_tmp: i32,
    pub texmapping: DisplaceModifierTexMapping,
    pub strength: f32,
    pub direction: DisplaceModifierDirection,
    pub defgrp_name: [u8; 64],
    pub midlevel: f32,
    pub space: DisplaceModifierSpace,
    pub flag: DisplaceModifierFlag,
    pub _pad2: [u8; 6],
}
impl Default for DisplaceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            texture: None,
            map_object: None,
            map_bone: dna_char_array::<64>(b""),
            uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            uvlayer_tmp: (0) as i32,
            texmapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            strength: 1.0,
            direction: DisplaceModifierDirection((DisplaceModifierDirection::MOD_DISP_DIR_NOR.0) as i32),
            defgrp_name: dna_char_array::<64>(b""),
            midlevel: 0.5,
            space: DisplaceModifierSpace((DisplaceModifierSpace::MOD_DISP_SPACE_LOCAL.0) as i32),
            flag: DisplaceModifierFlag(0),
            _pad2: [0; 6],
        }
    }
}

/// DNA struct `UVProjectModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct UVProjectModifierData {
    pub modifier: ModifierData,
    pub projectors: [Option<Box<Object>>; 10],
    pub _pad2: [u8; 4],
    pub projectors_num: i32,
    pub aspectx: f32,
    pub aspecty: f32,
    pub scalex: f32,
    pub scaley: f32,
    pub uvlayer_name: [u8; 68],
    pub uvlayer_tmp: i32,
}
impl Default for UVProjectModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            projectors: core::array::from_fn(|_| None),
            _pad2: [0; 4],
            projectors_num: (1) as i32,
            aspectx: 1.0,
            aspecty: 1.0,
            scalex: 1.0,
            scaley: 1.0,
            uvlayer_name: dna_char_array::<68>(b""),
            uvlayer_tmp: (0) as i32,
        }
    }
}

/// DNA enum `DecimateModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DecimateModifierFlag(pub i16);
impl DecimateModifierFlag {
    pub const MOD_DECIM_FLAG_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_DECIM_FLAG_TRIANGULATE: Self = Self(((1 << 1)) as i16);
    pub const MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS: Self = Self(((1 << 2)) as i16);
    pub const MOD_DECIM_FLAG_SYMMETRY: Self = Self(((1 << 3)) as i16);
}
impl core::ops::BitOr for DecimateModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DecimateModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DecimateModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DecimateModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DecimateModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DecimateModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `DecimateModifierMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DecimateModifierMode(pub i16);
impl DecimateModifierMode {
    pub const MOD_DECIM_MODE_COLLAPSE: Self = Self((0) as i16);
    pub const MOD_DECIM_MODE_UNSUBDIV: Self = Self((1) as i16);
    pub const MOD_DECIM_MODE_DISSOLVE: Self = Self((2) as i16);
}
impl core::ops::BitOr for DecimateModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DecimateModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DecimateModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DecimateModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DecimateModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DecimateModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `DecimateModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct DecimateModifierData {
    pub modifier: ModifierData,
    pub percent: f32,
    pub iter: i16,
    pub delimit: i8,
    pub symmetry_axis: i8,
    pub angle: f32,
    pub defgrp_name: [u8; 64],
    pub defgrp_factor: f32,
    pub flag: DecimateModifierFlag,
    pub mode: DecimateModifierMode,
    pub face_count: i32,
}
impl Default for DecimateModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            percent: 1.0,
            iter: (0) as i16,
            delimit: (0) as i8,
            symmetry_axis: (0) as i8,
            angle: (5.0 as f32).to_radians(),
            defgrp_name: dna_char_array::<64>(b""),
            defgrp_factor: 1.0,
            flag: DecimateModifierFlag(0),
            mode: DecimateModifierMode((DecimateModifierMode::MOD_DECIM_MODE_COLLAPSE.0) as i16),
            face_count: (0) as i32,
        }
    }
}

/// DNA enum `SmoothModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SmoothModifierFlag(pub i16);
impl SmoothModifierFlag {
    pub const MOD_SMOOTH_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_SMOOTH_X: Self = Self(((1 << 1)) as i16);
    pub const MOD_SMOOTH_Y: Self = Self(((1 << 2)) as i16);
    pub const MOD_SMOOTH_Z: Self = Self(((1 << 3)) as i16);
}
impl core::ops::BitOr for SmoothModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SmoothModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SmoothModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SmoothModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SmoothModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SmoothModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SmoothModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SmoothModifierData {
    pub modifier: ModifierData,
    pub fac: f32,
    pub defgrp_name: [u8; 64],
    pub flag: SmoothModifierFlag,
    pub repeat: i16,
}
impl Default for SmoothModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            fac: 0.5,
            defgrp_name: dna_char_array::<64>(b""),
            flag: SmoothModifierFlag((SmoothModifierFlag::MOD_SMOOTH_X.0 | SmoothModifierFlag::MOD_SMOOTH_Y.0 | SmoothModifierFlag::MOD_SMOOTH_Z.0) as i16),
            repeat: (1) as i16,
        }
    }
}

/// DNA enum `CastModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CastModifierFlag(pub i16);
impl CastModifierFlag {
    pub const MOD_CAST_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_CAST_X: Self = Self(((1 << 1)) as i16);
    pub const MOD_CAST_Y: Self = Self(((1 << 2)) as i16);
    pub const MOD_CAST_Z: Self = Self(((1 << 3)) as i16);
    pub const MOD_CAST_USE_OB_TRANSFORM: Self = Self(((1 << 4)) as i16);
    pub const MOD_CAST_SIZE_FROM_RADIUS: Self = Self(((1 << 5)) as i16);
}
impl core::ops::BitOr for CastModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CastModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CastModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CastModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CastModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CastModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CastModifierType` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CastModifierType(pub i16);
impl CastModifierType {
    pub const MOD_CAST_TYPE_SPHERE: Self = Self((0) as i16);
    pub const MOD_CAST_TYPE_CYLINDER: Self = Self((1) as i16);
    pub const MOD_CAST_TYPE_CUBOID: Self = Self((2) as i16);
}
impl core::ops::BitOr for CastModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CastModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CastModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CastModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CastModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CastModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `CastModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct CastModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub fac: f32,
    pub radius: f32,
    pub size: f32,
    pub defgrp_name: [u8; 64],
    pub flag: CastModifierFlag,
    pub r#type: CastModifierType,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for CastModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            fac: 0.5,
            radius: 0.0,
            size: 0.0,
            defgrp_name: dna_char_array::<64>(b""),
            flag: CastModifierFlag((CastModifierFlag::MOD_CAST_X.0 | CastModifierFlag::MOD_CAST_Y.0 | CastModifierFlag::MOD_CAST_Z.0 | CastModifierFlag::MOD_CAST_SIZE_FROM_RADIUS.0) as i16),
            r#type: CastModifierType((CastModifierType::MOD_CAST_TYPE_SPHERE.0) as i16),
            _pad1: None,
        }
    }
}

/// DNA enum `WaveModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WaveModifierFlag(pub i16);
impl WaveModifierFlag {
    pub const MOD_WAVE_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_WAVE_X: Self = Self(((1 << 1)) as i16);
    pub const MOD_WAVE_Y: Self = Self(((1 << 2)) as i16);
    pub const MOD_WAVE_CYCL: Self = Self(((1 << 3)) as i16);
    pub const MOD_WAVE_NORM: Self = Self(((1 << 4)) as i16);
    pub const MOD_WAVE_NORM_X: Self = Self(((1 << 5)) as i16);
    pub const MOD_WAVE_NORM_Y: Self = Self(((1 << 6)) as i16);
    pub const MOD_WAVE_NORM_Z: Self = Self(((1 << 7)) as i16);
}
impl core::ops::BitOr for WaveModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WaveModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WaveModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WaveModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WaveModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WaveModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WaveModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct WaveModifierData {
    pub modifier: ModifierData,
    pub texture: Option<Box<Tex>>,
    pub map_object: Option<Box<Object>>,
    pub map_bone: [u8; 64],
    pub uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub uvlayer_tmp: i32,
    pub texmapping: DisplaceModifierTexMapping,
    pub objectcenter: Option<Box<Object>>,
    pub defgrp_name: [u8; 64],
    pub flag: WaveModifierFlag,
    pub _pad2: [u8; 2],
    pub startx: f32,
    pub starty: f32,
    pub height: f32,
    pub width: f32,
    pub narrow: f32,
    pub speed: f32,
    pub damp: f32,
    pub falloff: f32,
    pub timeoffs: f32,
    pub lifetime: f32,
    pub _pad3: [u8; 4],
    pub _pad4: Option<Box<core::ffi::c_void>>,
}
impl Default for WaveModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            texture: None,
            map_object: None,
            map_bone: dna_char_array::<64>(b""),
            uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            uvlayer_tmp: (0) as i32,
            texmapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            objectcenter: None,
            defgrp_name: dna_char_array::<64>(b""),
            flag: WaveModifierFlag((WaveModifierFlag::MOD_WAVE_X.0 | WaveModifierFlag::MOD_WAVE_Y.0 | WaveModifierFlag::MOD_WAVE_CYCL.0 | WaveModifierFlag::MOD_WAVE_NORM_X.0 | WaveModifierFlag::MOD_WAVE_NORM_Y.0 | WaveModifierFlag::MOD_WAVE_NORM_Z.0) as i16),
            _pad2: [0; 2],
            startx: 0.0,
            starty: 0.0,
            height: 0.5,
            width: 1.5,
            narrow: 1.5,
            speed: 0.25,
            damp: 10.0,
            falloff: 0.0,
            timeoffs: 0.0,
            lifetime: 0.0,
            _pad3: [0; 4],
            _pad4: None,
        }
    }
}

/// DNA struct `ArmatureModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ArmatureModifierData {
    pub modifier: ModifierData,
    pub deformflag: i16,
    pub multi: i16,
    pub _pad2: [u8; 4],
    pub object: Option<Box<Object>>,
    pub vert_coords_prev: Option<Box<[f32; 3]>>,
    pub defgrp_name: [u8; 64],
}
impl Default for ArmatureModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            deformflag: (ARM_DEF_VGROUP) as i16,
            multi: 0,
            _pad2: [0; 4],
            object: None,
            vert_coords_prev: None,
            defgrp_name: dna_char_array::<64>(b""),
        }
    }
}

/// DNA enum `HookModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct HookModifierFlag(pub i8);
impl HookModifierFlag {
    pub const MOD_HOOK_UNIFORM_SPACE: Self = Self(((1 << 0)) as i8);
    pub const MOD_HOOK_INVERT_VGROUP: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for HookModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for HookModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for HookModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for HookModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for HookModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for HookModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `HookModifierFalloff` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct HookModifierFalloff(pub i8);
impl HookModifierFalloff {
    pub const eHook_Falloff_None: Self = Self((0) as i8);
    pub const eHook_Falloff_Curve: Self = Self((1) as i8);
    pub const eHook_Falloff_Sharp: Self = Self((2) as i8);
    pub const eHook_Falloff_Smooth: Self = Self((3) as i8);
    pub const eHook_Falloff_Root: Self = Self((4) as i8);
    pub const eHook_Falloff_Linear: Self = Self((5) as i8);
    pub const eHook_Falloff_Const: Self = Self((6) as i8);
    pub const eHook_Falloff_Sphere: Self = Self((7) as i8);
    pub const eHook_Falloff_InvSquare: Self = Self((8) as i8);
}
impl core::ops::BitOr for HookModifierFalloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for HookModifierFalloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for HookModifierFalloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for HookModifierFalloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for HookModifierFalloff { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for HookModifierFalloff { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `HookModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct HookModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub flag: HookModifierFlag,
    pub falloff_type: HookModifierFalloff,
    pub _pad: [u8; 6],
    pub parentinv: [[f32; 4]; 4],
    pub cent: [f32; 3],
    pub falloff: f32,
    pub curfalloff: Option<Box<CurveMapping>>,
    pub indexar: Option<Box<i32>>,
    pub indexar_num: i32,
    pub force: f32,
    pub name: [u8; 64],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for HookModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            subtarget: dna_char_array::<64>(b""),
            flag: HookModifierFlag(0),
            falloff_type: HookModifierFalloff((HookModifierFalloff::eHook_Falloff_Smooth.0) as i8),
            _pad: [0; 6],
            parentinv: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
            cent: [0.0, 0.0, 0.0],
            falloff: 0.0,
            curfalloff: None,
            indexar: None,
            indexar_num: (0) as i32,
            force: 1.0,
            name: dna_char_array::<64>(b""),
            _pad1: None,
        }
    }
}

/// DNA struct `SoftbodyModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SoftbodyModifierData {
    pub modifier: ModifierData,
}
impl Default for SoftbodyModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
        }
    }
}

/// DNA struct `ClothModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ClothModifierData {
    pub modifier: ModifierData,
    pub clothObject: Option<Box<Cloth>>,
    pub sim_parms: Option<Box<ClothSimSettings>>,
    pub coll_parms: Option<Box<ClothCollSettings>>,
    pub point_cache: Option<Box<PointCache>>,
    pub ptcaches: ListBaseT<PointCache>,
    pub hairdata: Option<Box<ClothHairData>>,
    pub hair_grid_min: [f32; 3],
    pub hair_grid_max: [f32; 3],
    pub hair_grid_res: [i32; 3],
    pub hair_grid_cellsize: f32,
    pub solver_result: Option<Box<ClothSolverResult>>,
}
impl Default for ClothModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            clothObject: None,
            sim_parms: None,
            coll_parms: None,
            point_cache: None,
            ptcaches: Default::default(),
            hairdata: None,
            hair_grid_min: [0.0, 0.0, 0.0],
            hair_grid_max: [0.0, 0.0, 0.0],
            hair_grid_res: [(0) as i32, (0) as i32, (0) as i32],
            hair_grid_cellsize: 0.0,
            solver_result: None,
        }
    }
}

/// DNA struct `CollisionModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CollisionModifierData {
    pub modifier: ModifierData,
    pub x: Option<Box<[f32; 3]>>,
    pub xnew: Option<Box<[f32; 3]>>,
    pub xold: Option<Box<[f32; 3]>>,
    pub current_xnew: Option<Box<[f32; 3]>>,
    pub current_x: Option<Box<[f32; 3]>>,
    pub current_v: Option<Box<[f32; 3]>>,
    pub vert_tris: Option<Box<[i32; 3]>>,
    pub mvert_num: u32,
    pub tri_num: u32,
    pub time_x: f32,
    pub time_xnew: f32,
    pub is_static: i8,
    pub _pad: [u8; 7],
    pub bvhtree: Option<Box<BVHTree>>,
}
impl Default for CollisionModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            x: None,
            xnew: None,
            xold: None,
            current_xnew: None,
            current_x: None,
            current_v: None,
            vert_tris: None,
            mvert_num: (0) as u32,
            tri_num: (0) as u32,
            time_x: -1000.0,
            time_xnew: -1000.0,
            is_static: 0,
            _pad: [0; 7],
            bvhtree: None,
        }
    }
}

/// DNA struct `SurfaceModifierData_Runtime`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SurfaceModifierData_Runtime {
    pub vert_positions_prev: Option<Box<[f32; 3]>>,
    pub vert_velocities: Option<Box<[f32; 3]>>,
    pub mesh: Option<Box<Mesh>>,
    pub bvhtree: Option<Box<Tree>>,
    pub cfra_prev: i32,
    pub verts_num: i32,
}
impl Default for SurfaceModifierData_Runtime {
    fn default() -> Self {
        Self {
            vert_positions_prev: None,
            vert_velocities: None,
            mesh: None,
            bvhtree: None,
            cfra_prev: (0) as i32,
            verts_num: (0) as i32,
        }
    }
}

/// DNA struct `SurfaceModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SurfaceModifierData {
    pub modifier: ModifierData,
    pub runtime: SurfaceModifierData_Runtime,
}
impl Default for SurfaceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            runtime: Default::default(),
        }
    }
}

/// DNA enum `BooleanModifierMaterialMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BooleanModifierMaterialMode(pub i8);
impl BooleanModifierMaterialMode {
    pub const eBooleanModifierMaterialMode_Index: Self = Self((0) as i8);
    pub const eBooleanModifierMaterialMode_Transfer: Self = Self((1) as i8);
}
impl core::ops::BitOr for BooleanModifierMaterialMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BooleanModifierMaterialMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BooleanModifierMaterialMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BooleanModifierMaterialMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BooleanModifierMaterialMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BooleanModifierMaterialMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BooleanModifierOp` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BooleanModifierOp(pub i8);
impl BooleanModifierOp {
    pub const eBooleanModifierOp_Intersect: Self = Self((0) as i8);
    pub const eBooleanModifierOp_Union: Self = Self((1) as i8);
    pub const eBooleanModifierOp_Difference: Self = Self((2) as i8);
}
impl core::ops::BitOr for BooleanModifierOp { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BooleanModifierOp { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BooleanModifierOp { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BooleanModifierOp { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BooleanModifierOp { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BooleanModifierOp { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BooleanModifierSolver` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BooleanModifierSolver(pub i8);
impl BooleanModifierSolver {
    pub const eBooleanModifierSolver_Float: Self = Self((0) as i8);
    pub const eBooleanModifierSolver_Mesh_Arr: Self = Self((1) as i8);
    pub const eBooleanModifierSolver_Manifold: Self = Self((2) as i8);
}
impl core::ops::BitOr for BooleanModifierSolver { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BooleanModifierSolver { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BooleanModifierSolver { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BooleanModifierSolver { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BooleanModifierSolver { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BooleanModifierSolver { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BooleanModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BooleanModifierFlag(pub i8);
impl BooleanModifierFlag {
    pub const eBooleanModifierFlag_Self: Self = Self(((1 << 0)) as i8);
    pub const eBooleanModifierFlag_Object: Self = Self(((1 << 1)) as i8);
    pub const eBooleanModifierFlag_Collection: Self = Self(((1 << 2)) as i8);
    pub const eBooleanModifierFlag_HoleTolerant: Self = Self(((1 << 3)) as i8);
}
impl core::ops::BitOr for BooleanModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BooleanModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BooleanModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BooleanModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BooleanModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BooleanModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `BooleanModifierBMeshFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BooleanModifierBMeshFlag(pub i8);
impl BooleanModifierBMeshFlag {
    pub const eBooleanModifierBMeshFlag_BMesh_Separate: Self = Self(((1 << 0)) as i8);
    pub const eBooleanModifierBMeshFlag_BMesh_NoDissolve: Self = Self(((1 << 1)) as i8);
    pub const eBooleanModifierBMeshFlag_BMesh_NoConnectRegions: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for BooleanModifierBMeshFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for BooleanModifierBMeshFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for BooleanModifierBMeshFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for BooleanModifierBMeshFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for BooleanModifierBMeshFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for BooleanModifierBMeshFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `BooleanModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct BooleanModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub collection: Option<Box<Collection>>,
    pub double_threshold: f32,
    pub operation: BooleanModifierOp,
    pub solver: BooleanModifierSolver,
    pub material_mode: BooleanModifierMaterialMode,
    pub flag: BooleanModifierFlag,
    pub bm_flag: BooleanModifierBMeshFlag,
    pub _pad: [u8; 7],
}
impl Default for BooleanModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            collection: None,
            double_threshold: 1e-6,
            operation: BooleanModifierOp((BooleanModifierOp::eBooleanModifierOp_Difference.0) as i8),
            solver: BooleanModifierSolver((BooleanModifierSolver::eBooleanModifierSolver_Mesh_Arr.0) as i8),
            material_mode: BooleanModifierMaterialMode((BooleanModifierMaterialMode::eBooleanModifierMaterialMode_Index.0) as i8),
            flag: BooleanModifierFlag((BooleanModifierFlag::eBooleanModifierFlag_Object.0) as i8),
            bm_flag: BooleanModifierBMeshFlag(0),
            _pad: [0; 7],
        }
    }
}

/// DNA struct `MDefInfluence`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MDefInfluence {
    pub vertex: i32,
    pub weight: f32,
}
impl Default for MDefInfluence {
    fn default() -> Self {
        Self {
            vertex: (0) as i32,
            weight: 0.0,
        }
    }
}

/// DNA struct `MDefCell`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MDefCell {
    pub offset: i32,
    pub influences_num: i32,
}
impl Default for MDefCell {
    fn default() -> Self {
        Self {
            offset: (0) as i32,
            influences_num: (0) as i32,
        }
    }
}

/// DNA enum `MeshDeformModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshDeformModifierFlag(pub i16);
impl MeshDeformModifierFlag {
    pub const MOD_MDEF_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_MDEF_DYNAMIC_BIND: Self = Self(((1 << 1)) as i16);
}
impl core::ops::BitOr for MeshDeformModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshDeformModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshDeformModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshDeformModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshDeformModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshDeformModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MeshDeformModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MeshDeformModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub defgrp_name: [u8; 64],
    pub gridsize: i16,
    pub flag: MeshDeformModifierFlag,
    pub _pad: [u8; 4],
    pub bindinfluences: Option<Box<MDefInfluence>>,
    pub bindinfluences_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub bindoffsets: Option<Box<i32>>,
    pub bindoffsets_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub bindcagecos: Option<Box<f32>>,
    pub bindcagecos_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub verts_num: i32,
    pub cage_verts_num: i32,
    pub dyngrid: Option<Box<MDefCell>>,
    pub dyngrid_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub dyninfluences: Option<Box<MDefInfluence>>,
    pub dyninfluences_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub dynverts: Option<Box<i32>>,
    pub dynverts_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub dyngridsize: i32,
    pub influences_num: i32,
    pub dyncellmin: [f32; 3],
    pub dyncellwidth: f32,
    pub bindmat: [[f32; 4]; 4],
    pub bindweights: Option<Box<f32>>,
    pub bindcos: Option<Box<f32>>,
    pub bindfunc: Option<extern "C" fn()>,
}
impl Default for MeshDeformModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            defgrp_name: dna_char_array::<64>(b""),
            gridsize: (5) as i16,
            flag: MeshDeformModifierFlag(0),
            _pad: [0; 4],
            bindinfluences: None,
            bindinfluences_sharing_info: None,
            bindoffsets: None,
            bindoffsets_sharing_info: None,
            bindcagecos: None,
            bindcagecos_sharing_info: None,
            verts_num: (0) as i32,
            cage_verts_num: (0) as i32,
            dyngrid: None,
            dyngrid_sharing_info: None,
            dyninfluences: None,
            dyninfluences_sharing_info: None,
            dynverts: None,
            dynverts_sharing_info: None,
            dyngridsize: (0) as i32,
            influences_num: (0) as i32,
            dyncellmin: [0.0, 0.0, 0.0],
            dyncellwidth: 0.0,
            bindmat: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
            bindweights: None,
            bindcos: None,
            bindfunc: None,
        }
    }
}

/// DNA enum `ParticleSystemModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ParticleSystemModifierFlag(pub i16);
impl ParticleSystemModifierFlag {
    pub const eParticleSystemFlag_Pars: Self = Self(((1 << 0)) as i16);
    pub const eParticleSystemFlag_psys_updated: Self = Self(((1 << 1)) as i16);
    pub const eParticleSystemFlag_file_loaded: Self = Self(((1 << 2)) as i16);
}
impl core::ops::BitOr for ParticleSystemModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ParticleSystemModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ParticleSystemModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ParticleSystemModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ParticleSystemModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ParticleSystemModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ParticleInstanceModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ParticleInstanceModifierFlag(pub i16);
impl ParticleInstanceModifierFlag {
    pub const eParticleInstanceFlag_Parents: Self = Self(((1 << 0)) as i16);
    pub const eParticleInstanceFlag_Children: Self = Self(((1 << 1)) as i16);
    pub const eParticleInstanceFlag_Path: Self = Self(((1 << 2)) as i16);
    pub const eParticleInstanceFlag_Unborn: Self = Self(((1 << 3)) as i16);
    pub const eParticleInstanceFlag_Alive: Self = Self(((1 << 4)) as i16);
    pub const eParticleInstanceFlag_Dead: Self = Self(((1 << 5)) as i16);
    pub const eParticleInstanceFlag_KeepShape: Self = Self(((1 << 6)) as i16);
    pub const eParticleInstanceFlag_UseSize: Self = Self(((1 << 7)) as i16);
}
impl core::ops::BitOr for ParticleInstanceModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ParticleInstanceModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ParticleInstanceModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ParticleInstanceModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ParticleInstanceModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ParticleInstanceModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `ParticleInstanceModifierSpace` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ParticleInstanceModifierSpace(pub i16);
impl ParticleInstanceModifierSpace {
    pub const eParticleInstanceSpace_World: Self = Self((0) as i16);
    pub const eParticleInstanceSpace_Local: Self = Self((1) as i16);
}
impl core::ops::BitOr for ParticleInstanceModifierSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ParticleInstanceModifierSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ParticleInstanceModifierSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ParticleInstanceModifierSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ParticleInstanceModifierSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ParticleInstanceModifierSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `ParticleSystemModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct ParticleSystemModifierData {
    pub modifier: ModifierData,
    pub psys: Option<Box<ParticleSystem>>,
    pub mesh_final: Option<Box<Mesh>>,
    pub mesh_original: Option<Box<Mesh>>,
    pub totdmvert: i32,
    pub totdmedge: i32,
    pub totdmface: i32,
    pub flag: ParticleSystemModifierFlag,
    pub _pad: [u8; 2],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for ParticleSystemModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            psys: None,
            mesh_final: None,
            mesh_original: None,
            totdmvert: (0) as i32,
            totdmedge: (0) as i32,
            totdmface: (0) as i32,
            flag: ParticleSystemModifierFlag(0),
            _pad: [0; 2],
            _pad1: None,
        }
    }
}

/// DNA struct `ParticleInstanceModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct ParticleInstanceModifierData {
    pub modifier: ModifierData,
    pub ob: Option<Box<Object>>,
    pub psys: i16,
    pub flag: ParticleInstanceModifierFlag,
    pub axis: i16,
    pub space: ParticleInstanceModifierSpace,
    pub position: f32,
    pub random_position: f32,
    pub rotation: f32,
    pub random_rotation: f32,
    pub particle_amount: f32,
    pub particle_offset: f32,
    pub index_layer_name: [u8; 68],
    pub value_layer_name: [u8; 68],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for ParticleInstanceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            ob: None,
            psys: (1) as i16,
            flag: ParticleInstanceModifierFlag((ParticleInstanceModifierFlag::eParticleInstanceFlag_Parents.0 | ParticleInstanceModifierFlag::eParticleInstanceFlag_Unborn.0 | ParticleInstanceModifierFlag::eParticleInstanceFlag_Alive.0 | ParticleInstanceModifierFlag::eParticleInstanceFlag_Dead.0) as i16),
            axis: (2) as i16,
            space: ParticleInstanceModifierSpace((ParticleInstanceModifierSpace::eParticleInstanceSpace_World.0) as i16),
            position: 1.0,
            random_position: 0.0,
            rotation: 0.0,
            random_rotation: 0.0,
            particle_amount: 1.0,
            particle_offset: 0.0,
            index_layer_name: dna_char_array::<68>(b""),
            value_layer_name: dna_char_array::<68>(b""),
            _pad1: None,
        }
    }
}

/// DNA enum `ExplodeModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ExplodeModifierFlag(pub i16);
impl ExplodeModifierFlag {
    pub const eExplodeFlag_CalcFaces: Self = Self(((1 << 0)) as i16);
    pub const eExplodeFlag_PaSize: Self = Self(((1 << 1)) as i16);
    pub const eExplodeFlag_EdgeCut: Self = Self(((1 << 2)) as i16);
    pub const eExplodeFlag_Unborn: Self = Self(((1 << 3)) as i16);
    pub const eExplodeFlag_Alive: Self = Self(((1 << 4)) as i16);
    pub const eExplodeFlag_Dead: Self = Self(((1 << 5)) as i16);
    pub const eExplodeFlag_INVERT_VGROUP: Self = Self(((1 << 6)) as i16);
}
impl core::ops::BitOr for ExplodeModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ExplodeModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ExplodeModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ExplodeModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ExplodeModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ExplodeModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `ExplodeModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct ExplodeModifierData {
    pub modifier: ModifierData,
    pub facepa: Option<Box<core::ffi::c_void>>,
    pub flag: ExplodeModifierFlag,
    pub vgroup: i16,
    pub protect: f32,
    pub uvname: [u8; 68],
    pub _pad1: [u8; 4],
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for ExplodeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            facepa: None,
            flag: ExplodeModifierFlag((ExplodeModifierFlag::eExplodeFlag_Unborn.0 | ExplodeModifierFlag::eExplodeFlag_Alive.0 | ExplodeModifierFlag::eExplodeFlag_Dead.0) as i16),
            vgroup: (0) as i16,
            protect: 0.0,
            uvname: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            _pad2: None,
        }
    }
}

/// DNA enum `MultiresModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MultiresModifierFlag(pub i8);
impl MultiresModifierFlag {
    pub const eMultiresModifierFlag_ControlEdges: Self = Self(((1 << 0)) as i8);
    pub const eMultiresModifierFlag_PlainUv_DEPRECATED: Self = Self(((1 << 1)) as i8);
    pub const eMultiresModifierFlag_UseCrease: Self = Self(((1 << 2)) as i8);
    pub const eMultiresModifierFlag_UseCustomNormals: Self = Self(((1 << 3)) as i8);
    pub const eMultiresModifierFlag_UseSculptBaseMesh: Self = Self(((1 << 4)) as i8);
}
impl core::ops::BitOr for MultiresModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MultiresModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MultiresModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MultiresModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MultiresModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MultiresModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MultiresModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MultiresModifierData {
    pub lvl: i8,
    pub sculptlvl: i8,
    pub renderlvl: i8,
    pub totlvl: i8,
    pub simple: i8, // deprecated in the original, kept for file compatibility
    pub flags: MultiresModifierFlag,
    pub _pad: [u8; 2],
    pub quality: i16,
    pub uv_smooth: i16,
    pub boundary_smooth: i16,
    pub _pad2: [u8; 2],
}
impl Default for MultiresModifierData {
    fn default() -> Self {
        Self {
            lvl: (0) as i8,
            sculptlvl: (0) as i8,
            renderlvl: (0) as i8,
            totlvl: (0) as i8,
            simple: (0) as i8,
            flags: MultiresModifierFlag((MultiresModifierFlag::eMultiresModifierFlag_UseCrease.0 | MultiresModifierFlag::eMultiresModifierFlag_ControlEdges.0) as i8),
            _pad: [0; 2],
            quality: (4) as i16,
            uv_smooth: (eSubsurfUVSmooth::SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES.0) as i16,
            boundary_smooth: (eSubsurfBoundarySmooth::SUBSURF_BOUNDARY_SMOOTH_ALL.0) as i16,
            _pad2: [0; 2],
        }
    }
}

/// DNA struct `FluidsimModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct FluidsimModifierData {
    pub modifier: ModifierData,
    pub fss: Option<Box<FluidsimSettings>>,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for FluidsimModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            fss: None,
            _pad1: None,
        }
    }
}

/// DNA struct `SmokeModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SmokeModifierData {
    pub modifier: ModifierData,
    pub r#type: i32,
    pub _pad: i32,
}
impl Default for SmokeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            r#type: (0) as i32,
            _pad: 0,
        }
    }
}

/// DNA struct `ShrinkwrapModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ShrinkwrapModifierData {
    pub modifier: ModifierData,
    pub target: Option<Box<Object>>,
    pub auxTarget: Option<Box<Object>>,
    pub vgroup_name: [u8; 64],
    pub keepDist: f32,
    pub shrinkType: i16,
    pub shrinkOpts: i8,
    pub shrinkMode: i8,
    pub projLimit: f32,
    pub projAxis: i8,
    pub subsurfLevels: i8,
    pub _pad: [u8; 2],
}
impl Default for ShrinkwrapModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            target: None,
            auxTarget: None,
            vgroup_name: dna_char_array::<64>(b""),
            keepDist: 0.0,
            shrinkType: (MOD_SHRINKWRAP_NEAREST_SURFACE) as i16,
            shrinkOpts: (MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR) as i8,
            shrinkMode: (0) as i8,
            projLimit: 0.0,
            projAxis: (0) as i8,
            subsurfLevels: (0) as i8,
            _pad: [0; 2],
        }
    }
}

/// DNA enum `SimpleDeformModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SimpleDeformModifierFlag(pub i8);
impl SimpleDeformModifierFlag {
    pub const MOD_SIMPLEDEFORM_FLAG_INVERT_VGROUP: Self = Self(((1 << 0)) as i8);
}
impl core::ops::BitOr for SimpleDeformModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SimpleDeformModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SimpleDeformModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SimpleDeformModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SimpleDeformModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SimpleDeformModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SimpleDeformModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SimpleDeformModifierMode(pub i8);
impl SimpleDeformModifierMode {
    pub const MOD_SIMPLEDEFORM_MODE_TWIST: Self = Self((1) as i8);
    pub const MOD_SIMPLEDEFORM_MODE_BEND: Self = Self((2) as i8);
    pub const MOD_SIMPLEDEFORM_MODE_TAPER: Self = Self((3) as i8);
    pub const MOD_SIMPLEDEFORM_MODE_STRETCH: Self = Self((4) as i8);
}
impl core::ops::BitOr for SimpleDeformModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SimpleDeformModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SimpleDeformModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SimpleDeformModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SimpleDeformModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SimpleDeformModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SimpleDeformModifierLockAxis` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SimpleDeformModifierLockAxis(pub i8);
impl SimpleDeformModifierLockAxis {
    pub const MOD_SIMPLEDEFORM_LOCK_AXIS_X: Self = Self(((1 << 0)) as i8);
    pub const MOD_SIMPLEDEFORM_LOCK_AXIS_Y: Self = Self(((1 << 1)) as i8);
    pub const MOD_SIMPLEDEFORM_LOCK_AXIS_Z: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for SimpleDeformModifierLockAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SimpleDeformModifierLockAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SimpleDeformModifierLockAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SimpleDeformModifierLockAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SimpleDeformModifierLockAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SimpleDeformModifierLockAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SimpleDeformModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct SimpleDeformModifierData {
    pub modifier: ModifierData,
    pub origin: Option<Box<Object>>,
    pub vgroup_name: [u8; 64],
    pub factor: f32,
    pub limit: [f32; 2],
    pub mode: SimpleDeformModifierMode,
    pub axis: i8,
    pub deform_axis: SimpleDeformModifierLockAxis,
    pub flag: SimpleDeformModifierFlag,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for SimpleDeformModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            origin: None,
            vgroup_name: dna_char_array::<64>(b""),
            factor: (45.0 as f32).to_radians(),
            limit: [0.0, 1.0],
            mode: SimpleDeformModifierMode((SimpleDeformModifierMode::MOD_SIMPLEDEFORM_MODE_TWIST.0) as i8),
            axis: (0) as i8,
            deform_axis: SimpleDeformModifierLockAxis(0),
            flag: SimpleDeformModifierFlag(0),
            _pad1: None,
        }
    }
}

/// DNA struct `ShapeKeyModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct ShapeKeyModifierData {
    pub modifier: ModifierData,
}
impl Default for ShapeKeyModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
        }
    }
}

/// DNA enum `SolidifyModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SolidifyModifierFlag(pub i32);
impl SolidifyModifierFlag {
    pub const MOD_SOLIDIFY_RIM: Self = Self(((1 << 0)) as i32);
    pub const MOD_SOLIDIFY_EVEN: Self = Self(((1 << 1)) as i32);
    pub const MOD_SOLIDIFY_NORMAL_CALC: Self = Self(((1 << 2)) as i32);
    pub const MOD_SOLIDIFY_VGROUP_INV: Self = Self(((1 << 3)) as i32);
    pub const MOD_SOLIDIFY_RIM_MATERIAL: Self = Self(((1 << 4)) as i32);
    pub const MOD_SOLIDIFY_FLIP: Self = Self(((1 << 5)) as i32);
    pub const MOD_SOLIDIFY_NOSHELL: Self = Self(((1 << 6)) as i32);
    pub const MOD_SOLIDIFY_OFFSET_ANGLE_CLAMP: Self = Self(((1 << 7)) as i32);
    pub const MOD_SOLIDIFY_NONMANIFOLD_FLAT_FACES: Self = Self(((1 << 8)) as i32);
}
impl core::ops::BitOr for SolidifyModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SolidifyModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SolidifyModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SolidifyModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SolidifyModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SolidifyModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SolidifyModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SolidifyModifierMode(pub i8);
impl SolidifyModifierMode {
    pub const MOD_SOLIDIFY_MODE_EXTRUDE: Self = Self((0) as i8);
    pub const MOD_SOLIDIFY_MODE_NONMANIFOLD: Self = Self((1) as i8);
}
impl core::ops::BitOr for SolidifyModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SolidifyModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SolidifyModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SolidifyModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SolidifyModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SolidifyModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SolidifyModifierNonManifoldOffsetMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SolidifyModifierNonManifoldOffsetMode(pub i8);
impl SolidifyModifierNonManifoldOffsetMode {
    pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_FIXED: Self = Self((0) as i8);
    pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_EVEN: Self = Self((1) as i8);
    pub const MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_CONSTRAINTS: Self = Self((2) as i8);
}
impl core::ops::BitOr for SolidifyModifierNonManifoldOffsetMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SolidifyModifierNonManifoldOffsetMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SolidifyModifierNonManifoldOffsetMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SolidifyModifierNonManifoldOffsetMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SolidifyModifierNonManifoldOffsetMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SolidifyModifierNonManifoldOffsetMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SolidifyModifierNonManifoldBoundaryMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SolidifyModifierNonManifoldBoundaryMode(pub i8);
impl SolidifyModifierNonManifoldBoundaryMode {
    pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_NONE: Self = Self((0) as i8);
    pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_ROUND: Self = Self((1) as i8);
    pub const MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_FLAT: Self = Self((2) as i8);
}
impl core::ops::BitOr for SolidifyModifierNonManifoldBoundaryMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SolidifyModifierNonManifoldBoundaryMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SolidifyModifierNonManifoldBoundaryMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SolidifyModifierNonManifoldBoundaryMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SolidifyModifierNonManifoldBoundaryMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SolidifyModifierNonManifoldBoundaryMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SolidifyModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SolidifyModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub shell_defgrp_name: [u8; 64],
    pub rim_defgrp_name: [u8; 64],
    pub offset: f32,
    pub offset_fac: f32,
    pub offset_fac_vg: f32,
    pub offset_clamp: f32,
    pub mode: SolidifyModifierMode,
    pub nonmanifold_offset_mode: SolidifyModifierNonManifoldOffsetMode,
    pub nonmanifold_boundary_mode: SolidifyModifierNonManifoldBoundaryMode,
    pub _pad: i8,
    pub crease_inner: f32,
    pub crease_outer: f32,
    pub crease_rim: f32,
    pub flag: SolidifyModifierFlag,
    pub mat_ofs: i16,
    pub mat_ofs_rim: i16,
    pub merge_tolerance: f32,
    pub bevel_convex: f32,
}
impl Default for SolidifyModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            shell_defgrp_name: dna_char_array::<64>(b""),
            rim_defgrp_name: dna_char_array::<64>(b""),
            offset: 0.01,
            offset_fac: -1.0,
            offset_fac_vg: 0.0,
            offset_clamp: 0.0,
            mode: SolidifyModifierMode((SolidifyModifierMode::MOD_SOLIDIFY_MODE_EXTRUDE.0) as i8),
            nonmanifold_offset_mode: SolidifyModifierNonManifoldOffsetMode((SolidifyModifierNonManifoldOffsetMode::MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_CONSTRAINTS.0) as i8),
            nonmanifold_boundary_mode: SolidifyModifierNonManifoldBoundaryMode((SolidifyModifierNonManifoldBoundaryMode::MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_NONE.0) as i8),
            _pad: 0,
            crease_inner: 0.0,
            crease_outer: 0.0,
            crease_rim: 0.0,
            flag: SolidifyModifierFlag((SolidifyModifierFlag::MOD_SOLIDIFY_RIM.0) as i32),
            mat_ofs: (0) as i16,
            mat_ofs_rim: (0) as i16,
            merge_tolerance: 0.0001,
            bevel_convex: 0.0,
        }
    }
}

/// DNA enum `ScrewModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ScrewModifierFlag(pub i16);
impl ScrewModifierFlag {
    pub const MOD_SCREW_NORMAL_FLIP: Self = Self(((1 << 0)) as i16);
    pub const MOD_SCREW_NORMAL_CALC: Self = Self(((1 << 1)) as i16);
    pub const MOD_SCREW_OBJECT_OFFSET: Self = Self(((1 << 2)) as i16);
    pub const MOD_SCREW_SMOOTH_SHADING: Self = Self(((1 << 5)) as i16);
    pub const MOD_SCREW_UV_STRETCH_U: Self = Self(((1 << 6)) as i16);
    pub const MOD_SCREW_UV_STRETCH_V: Self = Self(((1 << 7)) as i16);
    pub const MOD_SCREW_MERGE: Self = Self(((1 << 8)) as i16);
}
impl core::ops::BitOr for ScrewModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ScrewModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ScrewModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ScrewModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for ScrewModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ScrewModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `ScrewModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct ScrewModifierData {
    pub modifier: ModifierData,
    pub ob_axis: Option<Box<Object>>,
    pub steps: u32,
    pub render_steps: u32,
    pub iter: u32,
    pub screw_ofs: f32,
    pub angle: f32,
    pub merge_dist: f32,
    pub flag: ScrewModifierFlag,
    pub axis: i8,
    pub _pad: [u8; 5],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for ScrewModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            ob_axis: None,
            steps: (16) as u32,
            render_steps: (16) as u32,
            iter: (1) as u32,
            screw_ofs: 0.0,
            angle: 2.0 * core::f32::consts::PI,
            merge_dist: 0.01,
            flag: ScrewModifierFlag((ScrewModifierFlag::MOD_SCREW_SMOOTH_SHADING.0) as i16),
            axis: (2) as i8,
            _pad: [0; 5],
            _pad1: None,
        }
    }
}

/// DNA enum `OceanModifierGeometryMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct OceanModifierGeometryMode(pub i8);
impl OceanModifierGeometryMode {
    pub const MOD_OCEAN_GEOM_GENERATE: Self = Self((0) as i8);
    pub const MOD_OCEAN_GEOM_DISPLACE: Self = Self((1) as i8);
    pub const MOD_OCEAN_GEOM_SIM_ONLY: Self = Self((2) as i8);
}
impl core::ops::BitOr for OceanModifierGeometryMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for OceanModifierGeometryMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for OceanModifierGeometryMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for OceanModifierGeometryMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for OceanModifierGeometryMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for OceanModifierGeometryMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `OceanModifierSpectrum` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct OceanModifierSpectrum(pub i32);
impl OceanModifierSpectrum {
    pub const MOD_OCEAN_SPECTRUM_PHILLIPS: Self = Self((0) as i32);
    pub const MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ: Self = Self((1) as i32);
    pub const MOD_OCEAN_SPECTRUM_JONSWAP: Self = Self((2) as i32);
    pub const MOD_OCEAN_SPECTRUM_TEXEL_MARSEN_ARSLOE: Self = Self((3) as i32);
}
impl core::ops::BitOr for OceanModifierSpectrum { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for OceanModifierSpectrum { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for OceanModifierSpectrum { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for OceanModifierSpectrum { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for OceanModifierSpectrum { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for OceanModifierSpectrum { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `OceanModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct OceanModifierFlag(pub i8);
impl OceanModifierFlag {
    pub const MOD_OCEAN_GENERATE_FOAM: Self = Self(((1 << 0)) as i8);
    pub const MOD_OCEAN_GENERATE_NORMALS: Self = Self(((1 << 1)) as i8);
    pub const MOD_OCEAN_GENERATE_SPRAY: Self = Self(((1 << 2)) as i8);
    pub const MOD_OCEAN_INVERT_SPRAY: Self = Self(((1 << 3)) as i8);
}
impl core::ops::BitOr for OceanModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for OceanModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for OceanModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for OceanModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for OceanModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for OceanModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `OceanModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct OceanModifierData {
    pub modifier: ModifierData,
    pub ocean: Option<Box<Ocean>>,
    pub oceancache: Option<Box<OceanCache>>,
    pub resolution: i32,
    pub viewport_resolution: i32,
    pub spatial_size: i32,
    pub wind_velocity: f32,
    pub damp: f32,
    pub smallest_wave: f32,
    pub depth: f32,
    pub wave_alignment: f32,
    pub wave_direction: f32,
    pub wave_scale: f32,
    pub chop_amount: f32,
    pub foam_coverage: f32,
    pub time: f32,
    pub spectrum: OceanModifierSpectrum,
    pub fetch_jonswap: f32,
    pub sharpen_peak_jonswap: f32,
    pub bakestart: i32,
    pub bakeend: i32,
    pub cachepath: [u8; 1024],
    pub foamlayername: [u8; 68],
    pub spraylayername: [u8; 68],
    pub cached: i8,
    pub geometry_mode: OceanModifierGeometryMode,
    pub flag: OceanModifierFlag,
    pub _pad2: i8,
    pub repeat_x: i16,
    pub repeat_y: i16,
    pub seed: i32,
    pub size: f32,
    pub foam_fade: f32,
    pub _pad: [u8; 4],
}
impl Default for OceanModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            ocean: None,
            oceancache: None,
            resolution: (7) as i32,
            viewport_resolution: (7) as i32,
            spatial_size: (50) as i32,
            wind_velocity: 30.0,
            damp: 0.5,
            smallest_wave: 0.01,
            depth: 200.0,
            wave_alignment: 0.0,
            wave_direction: 0.0,
            wave_scale: 1.0,
            chop_amount: 1.0,
            foam_coverage: 0.0,
            time: 1.0,
            spectrum: OceanModifierSpectrum((OceanModifierSpectrum::MOD_OCEAN_SPECTRUM_PHILLIPS.0) as i32),
            fetch_jonswap: 120.0,
            sharpen_peak_jonswap: 0.0,
            bakestart: (1) as i32,
            bakeend: (250) as i32,
            cachepath: dna_char_array::<1024>(b""),
            foamlayername: dna_char_array::<68>(b""),
            spraylayername: dna_char_array::<68>(b""),
            cached: (0) as i8,
            geometry_mode: OceanModifierGeometryMode((OceanModifierGeometryMode::MOD_OCEAN_GEOM_GENERATE.0) as i8),
            flag: OceanModifierFlag(0),
            _pad2: 0,
            repeat_x: (1) as i16,
            repeat_y: (1) as i16,
            seed: (0) as i32,
            size: 1.0,
            foam_fade: 0.98,
            _pad: [0; 4],
        }
    }
}

/// DNA enum `WarpModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WarpModifierFlag(pub i8);
impl WarpModifierFlag {
    pub const MOD_WARP_VOLUME_PRESERVE: Self = Self(((1 << 0)) as i8);
    pub const MOD_WARP_INVERT_VGROUP: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for WarpModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WarpModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WarpModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WarpModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WarpModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WarpModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WarpModifierFalloff` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WarpModifierFalloff(pub i8);
impl WarpModifierFalloff {
    pub const eWarp_Falloff_None: Self = Self((0) as i8);
    pub const eWarp_Falloff_Curve: Self = Self((1) as i8);
    pub const eWarp_Falloff_Sharp: Self = Self((2) as i8);
    pub const eWarp_Falloff_Smooth: Self = Self((3) as i8);
    pub const eWarp_Falloff_Root: Self = Self((4) as i8);
    pub const eWarp_Falloff_Linear: Self = Self((5) as i8);
    pub const eWarp_Falloff_Const: Self = Self((6) as i8);
    pub const eWarp_Falloff_Sphere: Self = Self((7) as i8);
    pub const eWarp_Falloff_InvSquare: Self = Self((8) as i8);
}
impl core::ops::BitOr for WarpModifierFalloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WarpModifierFalloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WarpModifierFalloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WarpModifierFalloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WarpModifierFalloff { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WarpModifierFalloff { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WarpModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct WarpModifierData {
    pub modifier: ModifierData,
    pub texture: Option<Box<Tex>>,
    pub map_object: Option<Box<Object>>,
    pub map_bone: [u8; 64],
    pub uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub uvlayer_tmp: i32,
    pub texmapping: DisplaceModifierTexMapping,
    pub object_from: Option<Box<Object>>,
    pub object_to: Option<Box<Object>>,
    pub bone_from: [u8; 64],
    pub bone_to: [u8; 64],
    pub curfalloff: Option<Box<CurveMapping>>,
    pub defgrp_name: [u8; 64],
    pub strength: f32,
    pub falloff_radius: f32,
    pub flag: WarpModifierFlag,
    pub falloff_type: WarpModifierFalloff,
    pub _pad2: [u8; 6],
    pub _pad3: Option<Box<core::ffi::c_void>>,
}
impl Default for WarpModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            texture: None,
            map_object: None,
            map_bone: dna_char_array::<64>(b""),
            uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            uvlayer_tmp: (0) as i32,
            texmapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            object_from: None,
            object_to: None,
            bone_from: dna_char_array::<64>(b""),
            bone_to: dna_char_array::<64>(b""),
            curfalloff: None,
            defgrp_name: dna_char_array::<64>(b""),
            strength: 1.0,
            falloff_radius: 1.0,
            flag: WarpModifierFlag(0),
            falloff_type: WarpModifierFalloff((WarpModifierFalloff::eWarp_Falloff_Smooth.0) as i8),
            _pad2: [0; 6],
            _pad3: None,
        }
    }
}

/// DNA enum `WeightVGEditModifierEditFlags` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGEditModifierEditFlags(pub i16);
impl WeightVGEditModifierEditFlags {
    pub const MOD_WVG_EDIT_WEIGHTS_NORMALIZE: Self = Self(((1 << 0)) as i16);
    pub const MOD_WVG_INVERT_FALLOFF: Self = Self(((1 << 1)) as i16);
    pub const MOD_WVG_EDIT_INVERT_VGROUP_MASK: Self = Self(((1 << 2)) as i16);
    pub const MOD_WVG_EDIT_ADD2VG: Self = Self(((1 << 3)) as i16);
    pub const MOD_WVG_EDIT_REMFVG: Self = Self(((1 << 4)) as i16);
}
impl core::ops::BitOr for WeightVGEditModifierEditFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGEditModifierEditFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGEditModifierEditFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGEditModifierEditFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGEditModifierEditFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGEditModifierEditFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGMixModifierMixMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGMixModifierMixMode(pub i8);
impl WeightVGMixModifierMixMode {
    pub const MOD_WVG_MIX_SET: Self = Self((1) as i8);
    pub const MOD_WVG_MIX_ADD: Self = Self((2) as i8);
    pub const MOD_WVG_MIX_SUB: Self = Self((3) as i8);
    pub const MOD_WVG_MIX_MUL: Self = Self((4) as i8);
    pub const MOD_WVG_MIX_DIV: Self = Self((5) as i8);
    pub const MOD_WVG_MIX_DIF: Self = Self((6) as i8);
    pub const MOD_WVG_MIX_AVG: Self = Self((7) as i8);
    pub const MOD_WVG_MIX_MIN: Self = Self((8) as i8);
    pub const MOD_WVG_MIX_MAX: Self = Self((9) as i8);
}
impl core::ops::BitOr for WeightVGMixModifierMixMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGMixModifierMixMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGMixModifierMixMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGMixModifierMixMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGMixModifierMixMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGMixModifierMixMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGMixModifierMixSet` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGMixModifierMixSet(pub i8);
impl WeightVGMixModifierMixSet {
    pub const MOD_WVG_SET_ALL: Self = Self((1) as i8);
    pub const MOD_WVG_SET_A: Self = Self((2) as i8);
    pub const MOD_WVG_SET_B: Self = Self((3) as i8);
    pub const MOD_WVG_SET_OR: Self = Self((4) as i8);
    pub const MOD_WVG_SET_AND: Self = Self((5) as i8);
}
impl core::ops::BitOr for WeightVGMixModifierMixSet { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGMixModifierMixSet { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGMixModifierMixSet { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGMixModifierMixSet { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGMixModifierMixSet { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGMixModifierMixSet { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGMixModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGMixModifierFlag(pub i8);
impl WeightVGMixModifierFlag {
    pub const MOD_WVG_MIX_INVERT_VGROUP_MASK: Self = Self(((1 << 0)) as i8);
    pub const MOD_WVG_MIX_WEIGHTS_NORMALIZE: Self = Self(((1 << 1)) as i8);
    pub const MOD_WVG_MIX_INVERT_VGROUP_A: Self = Self(((1 << 2)) as i8);
    pub const MOD_WVG_MIX_INVERT_VGROUP_B: Self = Self(((1 << 3)) as i8);
}
impl core::ops::BitOr for WeightVGMixModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGMixModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGMixModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGMixModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGMixModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGMixModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilWeightProximityFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilWeightProximityFlag(pub i32);
impl GreasePencilWeightProximityFlag {
    pub const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for GreasePencilWeightProximityFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilWeightProximityFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilWeightProximityFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilWeightProximityFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilWeightProximityFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilWeightProximityFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGProximityModifierProximityMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGProximityModifierProximityMode(pub i32);
impl WeightVGProximityModifierProximityMode {
    pub const MOD_WVG_PROXIMITY_OBJECT: Self = Self((1) as i32);
    pub const MOD_WVG_PROXIMITY_GEOMETRY: Self = Self((2) as i32);
}
impl core::ops::BitOr for WeightVGProximityModifierProximityMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGProximityModifierProximityMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGProximityModifierProximityMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGProximityModifierProximityMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGProximityModifierProximityMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGProximityModifierProximityMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGProximityModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGProximityModifierFlag(pub i32);
impl WeightVGProximityModifierFlag {
    pub const MOD_WVG_PROXIMITY_GEOM_VERTS: Self = Self(((1 << 0)) as i32);
    pub const MOD_WVG_PROXIMITY_GEOM_EDGES: Self = Self(((1 << 1)) as i32);
    pub const MOD_WVG_PROXIMITY_GEOM_FACES: Self = Self(((1 << 2)) as i32);
    pub const MOD_WVG_PROXIMITY_INVERT_VGROUP_MASK: Self = Self(((1 << 3)) as i32);
    pub const MOD_WVG_PROXIMITY_INVERT_FALLOFF: Self = Self(((1 << 4)) as i32);
    pub const MOD_WVG_PROXIMITY_WEIGHTS_NORMALIZE: Self = Self(((1 << 5)) as i32);
}
impl core::ops::BitOr for WeightVGProximityModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGProximityModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGProximityModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGProximityModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGProximityModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGProximityModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGProximityFalloff` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGProximityFalloff(pub i16);
impl WeightVGProximityFalloff {
    pub const MOD_WVG_MAPPING_NONE: Self = Self((0) as i16);
    pub const MOD_WVG_MAPPING_CURVE: Self = Self((1) as i16);
    pub const MOD_WVG_MAPPING_SHARP: Self = Self((2) as i16);
    pub const MOD_WVG_MAPPING_SMOOTH: Self = Self((3) as i16);
    pub const MOD_WVG_MAPPING_ROOT: Self = Self((4) as i16);
    pub const MOD_WVG_MAPPING_SPHERE: Self = Self((7) as i16);
    pub const MOD_WVG_MAPPING_RANDOM: Self = Self((8) as i16);
    pub const MOD_WVG_MAPPING_STEP: Self = Self((9) as i16);
}
impl core::ops::BitOr for WeightVGProximityFalloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGProximityFalloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGProximityFalloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGProximityFalloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGProximityFalloff { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGProximityFalloff { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightVGProximityModifierMaskTexChannel` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightVGProximityModifierMaskTexChannel(pub i32);
impl WeightVGProximityModifierMaskTexChannel {
    pub const MOD_WVG_MASK_TEX_USE_INT: Self = Self((1) as i32);
    pub const MOD_WVG_MASK_TEX_USE_RED: Self = Self((2) as i32);
    pub const MOD_WVG_MASK_TEX_USE_GREEN: Self = Self((3) as i32);
    pub const MOD_WVG_MASK_TEX_USE_BLUE: Self = Self((4) as i32);
    pub const MOD_WVG_MASK_TEX_USE_HUE: Self = Self((5) as i32);
    pub const MOD_WVG_MASK_TEX_USE_SAT: Self = Self((6) as i32);
    pub const MOD_WVG_MASK_TEX_USE_VAL: Self = Self((7) as i32);
    pub const MOD_WVG_MASK_TEX_USE_ALPHA: Self = Self((8) as i32);
}
impl core::ops::BitOr for WeightVGProximityModifierMaskTexChannel { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightVGProximityModifierMaskTexChannel { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightVGProximityModifierMaskTexChannel { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightVGProximityModifierMaskTexChannel { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightVGProximityModifierMaskTexChannel { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightVGProximityModifierMaskTexChannel { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WeightVGEditModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct WeightVGEditModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub edit_flags: WeightVGEditModifierEditFlags,
    pub falloff_type: WeightVGProximityFalloff,
    pub default_weight: f32,
    pub cmap_curve: Option<Box<CurveMapping>>,
    pub add_threshold: f32,
    pub rem_threshold: f32,
    pub mask_constant: f32,
    pub mask_defgrp_name: [u8; 64],
    pub mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel,
    pub mask_texture: Option<Box<Tex>>,
    pub mask_tex_map_obj: Option<Box<Object>>,
    pub mask_tex_map_bone: [u8; 64],
    pub mask_tex_mapping: DisplaceModifierTexMapping,
    pub mask_tex_uvlayer_name: [u8; 68],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for WeightVGEditModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            edit_flags: WeightVGEditModifierEditFlags(0),
            falloff_type: WeightVGProximityFalloff((WeightVGProximityFalloff::MOD_WVG_MAPPING_NONE.0) as i16),
            default_weight: 0.0,
            cmap_curve: None,
            add_threshold: 0.01,
            rem_threshold: 0.01,
            mask_constant: 1.0,
            mask_defgrp_name: dna_char_array::<64>(b""),
            mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel((WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_INT.0) as i32),
            mask_texture: None,
            mask_tex_map_obj: None,
            mask_tex_map_bone: dna_char_array::<64>(b""),
            mask_tex_mapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            mask_tex_uvlayer_name: dna_char_array::<68>(b""),
            _pad1: None,
        }
    }
}

/// DNA struct `WeightVGMixModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct WeightVGMixModifierData {
    pub modifier: ModifierData,
    pub defgrp_name_a: [u8; 64],
    pub defgrp_name_b: [u8; 64],
    pub default_weight_a: f32,
    pub default_weight_b: f32,
    pub mix_mode: WeightVGMixModifierMixMode,
    pub mix_set: WeightVGMixModifierMixSet,
    pub _pad0: [u8; 6],
    pub mask_constant: f32,
    pub mask_defgrp_name: [u8; 64],
    pub mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel,
    pub mask_texture: Option<Box<Tex>>,
    pub mask_tex_map_obj: Option<Box<Object>>,
    pub mask_tex_map_bone: [u8; 64],
    pub mask_tex_mapping: DisplaceModifierTexMapping,
    pub mask_tex_uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub flag: WeightVGMixModifierFlag,
    pub _pad2: [u8; 3],
}
impl Default for WeightVGMixModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name_a: dna_char_array::<64>(b""),
            defgrp_name_b: dna_char_array::<64>(b""),
            default_weight_a: 0.0,
            default_weight_b: 0.0,
            mix_mode: WeightVGMixModifierMixMode((WeightVGMixModifierMixMode::MOD_WVG_MIX_SET.0) as i8),
            mix_set: WeightVGMixModifierMixSet((WeightVGMixModifierMixSet::MOD_WVG_SET_AND.0) as i8),
            _pad0: [0; 6],
            mask_constant: 1.0,
            mask_defgrp_name: dna_char_array::<64>(b""),
            mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel((WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_INT.0) as i32),
            mask_texture: None,
            mask_tex_map_obj: None,
            mask_tex_map_bone: dna_char_array::<64>(b""),
            mask_tex_mapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            mask_tex_uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            flag: WeightVGMixModifierFlag(0),
            _pad2: [0; 3],
        }
    }
}

/// DNA struct `WeightVGProximityModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct WeightVGProximityModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub cmap_curve: Option<Box<CurveMapping>>,
    pub proximity_mode: WeightVGProximityModifierProximityMode,
    pub proximity_flags: WeightVGProximityModifierFlag,
    pub proximity_ob_target: Option<Box<Object>>,
    pub mask_constant: f32,
    pub mask_defgrp_name: [u8; 64],
    pub mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel,
    pub mask_texture: Option<Box<Tex>>,
    pub mask_tex_map_obj: Option<Box<Object>>,
    pub mask_tex_map_bone: [u8; 64],
    pub mask_tex_mapping: DisplaceModifierTexMapping,
    pub mask_tex_uvlayer_name: [u8; 68],
    pub _pad1: [u8; 4],
    pub min_dist: f32,
    pub max_dist: f32,
    pub falloff_type: WeightVGProximityFalloff,
    pub _pad0: [u8; 2],
}
impl Default for WeightVGProximityModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            cmap_curve: None,
            proximity_mode: WeightVGProximityModifierProximityMode((WeightVGProximityModifierProximityMode::MOD_WVG_PROXIMITY_OBJECT.0) as i32),
            proximity_flags: WeightVGProximityModifierFlag((WeightVGProximityModifierFlag::MOD_WVG_PROXIMITY_GEOM_VERTS.0) as i32),
            proximity_ob_target: None,
            mask_constant: 1.0,
            mask_defgrp_name: dna_char_array::<64>(b""),
            mask_tex_use_channel: WeightVGProximityModifierMaskTexChannel((WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_INT.0) as i32),
            mask_texture: None,
            mask_tex_map_obj: None,
            mask_tex_map_bone: dna_char_array::<64>(b""),
            mask_tex_mapping: DisplaceModifierTexMapping((DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0) as i32),
            mask_tex_uvlayer_name: dna_char_array::<68>(b""),
            _pad1: [0; 4],
            min_dist: 0.0,
            max_dist: 1.0,
            falloff_type: WeightVGProximityFalloff((WeightVGProximityFalloff::MOD_WVG_MAPPING_NONE.0) as i16),
            _pad0: [0; 2],
        }
    }
}

/// DNA enum `DynamicPaintModifierType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DynamicPaintModifierType(pub i32);
impl DynamicPaintModifierType {
    pub const MOD_DYNAMICPAINT_TYPE_CANVAS: Self = Self(((1 << 0)) as i32);
    pub const MOD_DYNAMICPAINT_TYPE_BRUSH: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for DynamicPaintModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DynamicPaintModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DynamicPaintModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DynamicPaintModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DynamicPaintModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DynamicPaintModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `DynamicPaintModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct DynamicPaintModifierData {
    pub modifier: ModifierData,
    pub canvas: Option<Box<DynamicPaintCanvasSettings>>,
    pub brush: Option<Box<DynamicPaintBrushSettings>>,
    pub r#type: DynamicPaintModifierType,
    pub _pad: [u8; 4],
}
impl Default for DynamicPaintModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            canvas: None,
            brush: None,
            r#type: DynamicPaintModifierType((DynamicPaintModifierType::MOD_DYNAMICPAINT_TYPE_CANVAS.0) as i32),
            _pad: [0; 4],
        }
    }
}

/// DNA enum `eRemeshModifierFlags` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eRemeshModifierFlags(pub i8);
impl eRemeshModifierFlags {
    pub const MOD_REMESH_FLOOD_FILL: Self = Self(((1 << 0)) as i8);
    pub const MOD_REMESH_SMOOTH_SHADING: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for eRemeshModifierFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eRemeshModifierFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eRemeshModifierFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eRemeshModifierFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eRemeshModifierFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eRemeshModifierFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eRemeshModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eRemeshModifierMode(pub i8);
impl eRemeshModifierMode {
    pub const MOD_REMESH_CENTROID: Self = Self((0) as i8);
    pub const MOD_REMESH_MASS_POINT: Self = Self((1) as i8);
    pub const MOD_REMESH_SHARP_FEATURES: Self = Self((2) as i8);
    pub const MOD_REMESH_VOXEL: Self = Self((3) as i8);
}
impl core::ops::BitOr for eRemeshModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eRemeshModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eRemeshModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eRemeshModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eRemeshModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eRemeshModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `RemeshModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct RemeshModifierData {
    pub modifier: ModifierData,
    pub threshold: f32,
    pub scale: f32,
    pub hermite_num: f32,
    pub depth: i8,
    pub flag: eRemeshModifierFlags,
    pub mode: eRemeshModifierMode,
    pub _pad: i8,
    pub voxel_size: f32,
    pub adaptivity: f32,
}
impl Default for RemeshModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            threshold: 1.0,
            scale: 0.9,
            hermite_num: 1.0,
            depth: (4) as i8,
            flag: eRemeshModifierFlags((eRemeshModifierFlags::MOD_REMESH_FLOOD_FILL.0) as i8),
            mode: eRemeshModifierMode((eRemeshModifierMode::MOD_REMESH_VOXEL.0) as i8),
            _pad: 0,
            voxel_size: 0.1,
            adaptivity: 0.0,
        }
    }
}

/// DNA enum `SkinModifierSymmetryAxis` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SkinModifierSymmetryAxis(pub i8);
impl SkinModifierSymmetryAxis {
    pub const MOD_SKIN_SYMM_X: Self = Self(((1 << 0)) as i8);
    pub const MOD_SKIN_SYMM_Y: Self = Self(((1 << 1)) as i8);
    pub const MOD_SKIN_SYMM_Z: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for SkinModifierSymmetryAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SkinModifierSymmetryAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SkinModifierSymmetryAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SkinModifierSymmetryAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SkinModifierSymmetryAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SkinModifierSymmetryAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SkinModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SkinModifierFlag(pub i8);
impl SkinModifierFlag {
    pub const MOD_SKIN_SMOOTH_SHADING: Self = Self((1) as i8);
}
impl core::ops::BitOr for SkinModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SkinModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SkinModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SkinModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SkinModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SkinModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SkinModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SkinModifierData {
    pub modifier: ModifierData,
    pub branch_smoothing: f32,
    pub flag: SkinModifierFlag,
    pub symmetry_axes: SkinModifierSymmetryAxis,
    pub _pad: [u8; 2],
}
impl Default for SkinModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            branch_smoothing: 0.0,
            flag: SkinModifierFlag(0),
            symmetry_axes: SkinModifierSymmetryAxis((SkinModifierSymmetryAxis::MOD_SKIN_SYMM_X.0) as i8),
            _pad: [0; 2],
        }
    }
}

/// DNA enum `TriangulateModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct TriangulateModifierFlag(pub i32);
impl TriangulateModifierFlag {
    pub const MOD_TRIANGULATE_BEAUTY: Self = Self(((1 << 0)) as i32);
    pub const MOD_TRIANGULATE_KEEP_CUSTOMLOOP_NORMALS: Self = Self((1 << 1) as i32);
}
impl core::ops::BitOr for TriangulateModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for TriangulateModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for TriangulateModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for TriangulateModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for TriangulateModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for TriangulateModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `TriangulateModifierNgonMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct TriangulateModifierNgonMethod(pub i32);
impl TriangulateModifierNgonMethod {
    pub const MOD_TRIANGULATE_NGON_BEAUTY: Self = Self((0) as i32);
    pub const MOD_TRIANGULATE_NGON_EARCLIP: Self = Self((1) as i32);
}
impl core::ops::BitOr for TriangulateModifierNgonMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for TriangulateModifierNgonMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for TriangulateModifierNgonMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for TriangulateModifierNgonMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for TriangulateModifierNgonMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for TriangulateModifierNgonMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `TriangulateModifierQuadMethod` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct TriangulateModifierQuadMethod(pub i32);
impl TriangulateModifierQuadMethod {
    pub const MOD_TRIANGULATE_QUAD_BEAUTY: Self = Self((0) as i32);
    pub const MOD_TRIANGULATE_QUAD_FIXED: Self = Self((1) as i32);
    pub const MOD_TRIANGULATE_QUAD_ALTERNATE: Self = Self((2) as i32);
    pub const MOD_TRIANGULATE_QUAD_SHORTEDGE: Self = Self((3) as i32);
    pub const MOD_TRIANGULATE_QUAD_LONGEDGE: Self = Self((4) as i32);
}
impl core::ops::BitOr for TriangulateModifierQuadMethod { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for TriangulateModifierQuadMethod { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for TriangulateModifierQuadMethod { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for TriangulateModifierQuadMethod { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for TriangulateModifierQuadMethod { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for TriangulateModifierQuadMethod { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `TriangulateModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct TriangulateModifierData {
    pub modifier: ModifierData,
    pub flag: TriangulateModifierFlag,
    pub quad_method: TriangulateModifierQuadMethod,
    pub ngon_method: TriangulateModifierNgonMethod,
    pub min_vertices: i32,
}
impl Default for TriangulateModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            flag: TriangulateModifierFlag(0),
            quad_method: TriangulateModifierQuadMethod((TriangulateModifierQuadMethod::MOD_TRIANGULATE_QUAD_SHORTEDGE.0) as i32),
            ngon_method: TriangulateModifierNgonMethod((TriangulateModifierNgonMethod::MOD_TRIANGULATE_NGON_BEAUTY.0) as i32),
            min_vertices: (4) as i32,
        }
    }
}

/// DNA enum `LaplacianSmoothModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct LaplacianSmoothModifierFlag(pub i16);
impl LaplacianSmoothModifierFlag {
    pub const MOD_LAPLACIANSMOOTH_X: Self = Self(((1 << 1)) as i16);
    pub const MOD_LAPLACIANSMOOTH_Y: Self = Self(((1 << 2)) as i16);
    pub const MOD_LAPLACIANSMOOTH_Z: Self = Self(((1 << 3)) as i16);
    pub const MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME: Self = Self(((1 << 4)) as i16);
    pub const MOD_LAPLACIANSMOOTH_NORMALIZED: Self = Self(((1 << 5)) as i16);
    pub const MOD_LAPLACIANSMOOTH_INVERT_VGROUP: Self = Self(((1 << 6)) as i16);
}
impl core::ops::BitOr for LaplacianSmoothModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for LaplacianSmoothModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for LaplacianSmoothModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for LaplacianSmoothModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for LaplacianSmoothModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for LaplacianSmoothModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `LaplacianSmoothModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct LaplacianSmoothModifierData {
    pub modifier: ModifierData,
    pub lambda: f32,
    pub lambda_border: f32,
    pub _pad1: [u8; 4],
    pub defgrp_name: [u8; 64],
    pub flag: LaplacianSmoothModifierFlag,
    pub repeat: i16,
}
impl Default for LaplacianSmoothModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            lambda: 0.01,
            lambda_border: 0.01,
            _pad1: [0; 4],
            defgrp_name: dna_char_array::<64>(b""),
            flag: LaplacianSmoothModifierFlag((LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_X.0 | LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_Y.0 | LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_Z.0 | LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_PRESERVE_VOLUME.0 | LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_NORMALIZED.0) as i16),
            repeat: (1) as i16,
        }
    }
}

/// DNA enum `CorrectiveSmoothModifierType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CorrectiveSmoothModifierType(pub i8);
impl CorrectiveSmoothModifierType {
    pub const MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE: Self = Self((0) as i8);
    pub const MOD_CORRECTIVESMOOTH_SMOOTH_LENGTH_WEIGHT: Self = Self((1) as i8);
}
impl core::ops::BitOr for CorrectiveSmoothModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CorrectiveSmoothModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CorrectiveSmoothModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CorrectiveSmoothModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CorrectiveSmoothModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CorrectiveSmoothModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CorrectiveSmoothRestSource` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CorrectiveSmoothRestSource(pub i8);
impl CorrectiveSmoothRestSource {
    pub const MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO: Self = Self((0) as i8);
    pub const MOD_CORRECTIVESMOOTH_RESTSOURCE_BIND: Self = Self((1) as i8);
}
impl core::ops::BitOr for CorrectiveSmoothRestSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CorrectiveSmoothRestSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CorrectiveSmoothRestSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CorrectiveSmoothRestSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CorrectiveSmoothRestSource { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CorrectiveSmoothRestSource { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `CorrectiveSmoothModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct CorrectiveSmoothModifierFlag(pub i16);
impl CorrectiveSmoothModifierFlag {
    pub const MOD_CORRECTIVESMOOTH_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_CORRECTIVESMOOTH_ONLY_SMOOTH: Self = Self(((1 << 1)) as i16);
    pub const MOD_CORRECTIVESMOOTH_PIN_BOUNDARY: Self = Self(((1 << 2)) as i16);
}
impl core::ops::BitOr for CorrectiveSmoothModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for CorrectiveSmoothModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for CorrectiveSmoothModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for CorrectiveSmoothModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for CorrectiveSmoothModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for CorrectiveSmoothModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `CorrectiveSmoothDeltaCache`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CorrectiveSmoothDeltaCache {
    pub deltas: Option<Box<[f32; 3]>>,
    pub deltas_num: u32,
    pub lambda: f32,
    pub scale: f32,
    pub repeat: i16,
    pub flag: i16,
    pub smooth_type: i8,
    pub rest_source: i8,
    pub _pad: [u8; 6],
}
impl Default for CorrectiveSmoothDeltaCache {
    fn default() -> Self {
        Self {
            deltas: None,
            deltas_num: (0) as u32,
            lambda: 0.0,
            scale: 0.0,
            repeat: (0) as i16,
            flag: (0) as i16,
            smooth_type: (0) as i8,
            rest_source: (0) as i8,
            _pad: [0; 6],
        }
    }
}

/// DNA struct `CorrectiveSmoothModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct CorrectiveSmoothModifierData {
    pub modifier: ModifierData,
    pub bind_coords: Option<Box<[f32; 3]>>,
    pub bind_coords_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub bind_coords_num: u32,
    pub lambda: f32,
    pub scale: f32,
    pub repeat: i16,
    pub flag: CorrectiveSmoothModifierFlag,
    pub smooth_type: CorrectiveSmoothModifierType,
    pub rest_source: CorrectiveSmoothRestSource,
    pub _pad: [u8; 6],
    pub defgrp_name: [u8; 64],
    pub delta_cache: CorrectiveSmoothDeltaCache,
}
impl Default for CorrectiveSmoothModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            bind_coords: None,
            bind_coords_sharing_info: None,
            bind_coords_num: (0) as u32,
            lambda: 0.5,
            scale: 1.0,
            repeat: (5) as i16,
            flag: CorrectiveSmoothModifierFlag(0),
            smooth_type: CorrectiveSmoothModifierType((CorrectiveSmoothModifierType::MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE.0) as i8),
            rest_source: CorrectiveSmoothRestSource((CorrectiveSmoothRestSource::MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO.0) as i8),
            _pad: [0; 6],
            defgrp_name: dna_char_array::<64>(b""),
            delta_cache: Default::default(),
        }
    }
}

/// DNA enum `UVWarpModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct UVWarpModifierFlag(pub i16);
impl UVWarpModifierFlag {
    pub const MOD_UVWARP_INVERT_VGROUP: Self = Self((1 << 0) as i16);
}
impl core::ops::BitOr for UVWarpModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for UVWarpModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for UVWarpModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for UVWarpModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for UVWarpModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for UVWarpModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `UVWarpModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct UVWarpModifierData {
    pub modifier: ModifierData,
    pub axis_u: i8,
    pub axis_v: i8,
    pub flag: UVWarpModifierFlag,
    pub center: [f32; 2],
    pub offset: [f32; 2],
    pub scale: [f32; 2],
    pub rotation: f32,
    pub object_src: Option<Box<Object>>,
    pub bone_src: [u8; 64],
    pub object_dst: Option<Box<Object>>,
    pub bone_dst: [u8; 64],
    pub vgroup_name: [u8; 64],
    pub uvlayer_name: [u8; 68],
    pub _pad: [u8; 4],
}
impl Default for UVWarpModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            axis_u: (0) as i8,
            axis_v: (1) as i8,
            flag: UVWarpModifierFlag(0),
            center: [0.5, 0.5],
            offset: [0.0, 0.0],
            scale: [1.0, 1.0],
            rotation: 0.0,
            object_src: None,
            bone_src: dna_char_array::<64>(b""),
            object_dst: None,
            bone_dst: dna_char_array::<64>(b""),
            vgroup_name: dna_char_array::<64>(b""),
            uvlayer_name: dna_char_array::<68>(b""),
            _pad: [0; 4],
        }
    }
}

/// DNA enum `MeshCacheModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierFlag(pub i8);
impl MeshCacheModifierFlag {
    pub const MOD_MESHCACHE_INVERT_VERTEX_GROUP: Self = Self((1 << 0) as i8);
}
impl core::ops::BitOr for MeshCacheModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierType` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierType(pub i8);
impl MeshCacheModifierType {
    pub const MOD_MESHCACHE_TYPE_MDD: Self = Self((1) as i8);
    pub const MOD_MESHCACHE_TYPE_PC2: Self = Self((2) as i8);
}
impl core::ops::BitOr for MeshCacheModifierType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierDeformMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierDeformMode(pub i8);
impl MeshCacheModifierDeformMode {
    pub const MOD_MESHCACHE_DEFORM_OVERWRITE: Self = Self((0) as i8);
    pub const MOD_MESHCACHE_DEFORM_INTEGRATE: Self = Self((1) as i8);
}
impl core::ops::BitOr for MeshCacheModifierDeformMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierDeformMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierDeformMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierDeformMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierDeformMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierDeformMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierInterpolation` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierInterpolation(pub i8);
impl MeshCacheModifierInterpolation {
    pub const MOD_MESHCACHE_INTERP_NONE: Self = Self((0) as i8);
    pub const MOD_MESHCACHE_INTERP_LINEAR: Self = Self((1) as i8);
}
impl core::ops::BitOr for MeshCacheModifierInterpolation { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierInterpolation { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierInterpolation { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierInterpolation { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierInterpolation { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierInterpolation { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierTimeMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierTimeMode(pub i8);
impl MeshCacheModifierTimeMode {
    pub const MOD_MESHCACHE_TIME_FRAME: Self = Self((0) as i8);
    pub const MOD_MESHCACHE_TIME_SECONDS: Self = Self((1) as i8);
    pub const MOD_MESHCACHE_TIME_FACTOR: Self = Self((2) as i8);
}
impl core::ops::BitOr for MeshCacheModifierTimeMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierTimeMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierTimeMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierTimeMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierTimeMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierTimeMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierPlayMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierPlayMode(pub i8);
impl MeshCacheModifierPlayMode {
    pub const MOD_MESHCACHE_PLAY_CFEA: Self = Self((0) as i8);
    pub const MOD_MESHCACHE_PLAY_EVAL: Self = Self((1) as i8);
}
impl core::ops::BitOr for MeshCacheModifierPlayMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierPlayMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierPlayMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierPlayMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierPlayMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierPlayMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MeshCacheModifierFlipAxis` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshCacheModifierFlipAxis(pub i8);
impl MeshCacheModifierFlipAxis {
    pub const MOD_MESHCACHE_FLIP_AXIS_X: Self = Self((1 << 0) as i8);
    pub const MOD_MESHCACHE_FLIP_AXIS_Y: Self = Self((1 << 1) as i8);
    pub const MOD_MESHCACHE_FLIP_AXIS_Z: Self = Self((1 << 2) as i8);
}
impl core::ops::BitOr for MeshCacheModifierFlipAxis { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshCacheModifierFlipAxis { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshCacheModifierFlipAxis { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshCacheModifierFlipAxis { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshCacheModifierFlipAxis { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshCacheModifierFlipAxis { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MeshCacheModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MeshCacheModifierData {
    pub modifier: ModifierData,
    pub flag: MeshCacheModifierFlag,
    pub r#type: MeshCacheModifierType,
    pub time_mode: MeshCacheModifierTimeMode,
    pub play_mode: MeshCacheModifierPlayMode,
    pub forward_axis: i8,
    pub up_axis: i8,
    pub flip_axis: MeshCacheModifierFlipAxis,
    pub interp: MeshCacheModifierInterpolation,
    pub factor: f32,
    pub deform_mode: MeshCacheModifierDeformMode,
    pub defgrp_name: [u8; 64],
    pub _pad: [u8; 7],
    pub frame_start: f32,
    pub frame_scale: f32,
    pub eval_frame: f32,
    pub eval_time: f32,
    pub eval_factor: f32,
    pub filepath: [u8; 1024],
}
impl Default for MeshCacheModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            flag: MeshCacheModifierFlag(0),
            r#type: MeshCacheModifierType((MeshCacheModifierType::MOD_MESHCACHE_TYPE_MDD.0) as i8),
            time_mode: MeshCacheModifierTimeMode((MeshCacheModifierTimeMode::MOD_MESHCACHE_TIME_FRAME.0) as i8),
            play_mode: MeshCacheModifierPlayMode((MeshCacheModifierPlayMode::MOD_MESHCACHE_PLAY_CFEA.0) as i8),
            forward_axis: (1) as i8,
            up_axis: (2) as i8,
            flip_axis: MeshCacheModifierFlipAxis(0),
            interp: MeshCacheModifierInterpolation((MeshCacheModifierInterpolation::MOD_MESHCACHE_INTERP_LINEAR.0) as i8),
            factor: 1.0,
            deform_mode: MeshCacheModifierDeformMode((MeshCacheModifierDeformMode::MOD_MESHCACHE_DEFORM_OVERWRITE.0) as i8),
            defgrp_name: dna_char_array::<64>(b""),
            _pad: [0; 7],
            frame_start: 0.0,
            frame_scale: 1.0,
            eval_frame: 0.0,
            eval_time: 0.0,
            eval_factor: 0.0,
            filepath: dna_char_array::<1024>(b""),
        }
    }
}

/// DNA enum `LaplacianDeformModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct LaplacianDeformModifierFlag(pub i16);
impl LaplacianDeformModifierFlag {
    pub const MOD_LAPLACIANDEFORM_BIND: Self = Self((1 << 0) as i16);
    pub const MOD_LAPLACIANDEFORM_INVERT_VGROUP: Self = Self((1 << 1) as i16);
}
impl core::ops::BitOr for LaplacianDeformModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for LaplacianDeformModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for LaplacianDeformModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for LaplacianDeformModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for LaplacianDeformModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for LaplacianDeformModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `LaplacianDeformModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct LaplacianDeformModifierData {
    pub modifier: ModifierData,
    pub anchor_grp_name: [u8; 64],
    pub verts_num: i32,
    pub repeat: i32,
    pub vertexco: Option<Box<f32>>,
    pub vertexco_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub cache_system: Option<Box<core::ffi::c_void>>,
    pub flag: LaplacianDeformModifierFlag,
    pub _pad: [u8; 6],
}
impl Default for LaplacianDeformModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            anchor_grp_name: dna_char_array::<64>(b""),
            verts_num: (0) as i32,
            repeat: (1) as i32,
            vertexco: None,
            vertexco_sharing_info: None,
            cache_system: None,
            flag: LaplacianDeformModifierFlag(0),
            _pad: [0; 6],
        }
    }
}

/// DNA enum `WireframeModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WireframeModifierFlag(pub i16);
impl WireframeModifierFlag {
    pub const MOD_WIREFRAME_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_WIREFRAME_REPLACE: Self = Self(((1 << 1)) as i16);
    pub const MOD_WIREFRAME_BOUNDARY: Self = Self(((1 << 2)) as i16);
    pub const MOD_WIREFRAME_OFS_EVEN: Self = Self(((1 << 3)) as i16);
    pub const MOD_WIREFRAME_OFS_RELATIVE: Self = Self(((1 << 4)) as i16);
    pub const MOD_WIREFRAME_CREASE: Self = Self(((1 << 5)) as i16);
}
impl core::ops::BitOr for WireframeModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WireframeModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WireframeModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WireframeModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WireframeModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WireframeModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WireframeModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct WireframeModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub offset: f32,
    pub offset_fac: f32,
    pub offset_fac_vg: f32,
    pub crease_weight: f32,
    pub flag: WireframeModifierFlag,
    pub mat_ofs: i16,
    pub _pad: [u8; 4],
}
impl Default for WireframeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            offset: 0.02,
            offset_fac: 0.0,
            offset_fac_vg: 0.0,
            crease_weight: 1.0,
            flag: WireframeModifierFlag((WireframeModifierFlag::MOD_WIREFRAME_REPLACE.0 | WireframeModifierFlag::MOD_WIREFRAME_OFS_EVEN.0) as i16),
            mat_ofs: (0) as i16,
            _pad: [0; 4],
        }
    }
}

/// DNA enum `WeldModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeldModifierFlag(pub i8);
impl WeldModifierFlag {
    pub const MOD_WELD_INVERT_VGROUP: Self = Self(((1 << 0)) as i8);
    pub const MOD_WELD_LOOSE_EDGES: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for WeldModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeldModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeldModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeldModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeldModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeldModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeldModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeldModifierMode(pub i8);
impl WeldModifierMode {
    pub const MOD_WELD_MODE_ALL: Self = Self((0) as i8);
    pub const MOD_WELD_MODE_CONNECTED: Self = Self((1) as i8);
}
impl core::ops::BitOr for WeldModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeldModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeldModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeldModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeldModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeldModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WeldModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct WeldModifierData {
    pub modifier: ModifierData,
    pub merge_dist: f32,
    pub defgrp_name: [u8; 64],
    pub mode: WeldModifierMode,
    pub flag: WeldModifierFlag,
    pub _pad: [u8; 2],
}
impl Default for WeldModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            merge_dist: 0.001,
            defgrp_name: dna_char_array::<64>(b""),
            mode: WeldModifierMode((WeldModifierMode::MOD_WELD_MODE_ALL.0) as i8),
            flag: WeldModifierFlag(0),
            _pad: [0; 2],
        }
    }
}

/// DNA enum `DataTransferModifierFlag` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct DataTransferModifierFlag(pub u32);
impl DataTransferModifierFlag {
    pub const MOD_DATATRANSFER_OBSRC_TRANSFORM: Self = Self((1 << 0) as u32);
    pub const MOD_DATATRANSFER_MAP_MAXDIST: Self = Self((1 << 1) as u32);
    pub const MOD_DATATRANSFER_INVERT_VGROUP: Self = Self((1 << 2) as u32);
    pub const MOD_DATATRANSFER_USE_VERT: Self = Self((1 << 28) as u32);
    pub const MOD_DATATRANSFER_USE_EDGE: Self = Self((1 << 29) as u32);
    pub const MOD_DATATRANSFER_USE_LOOP: Self = Self((1 << 30) as u32);
    pub const MOD_DATATRANSFER_USE_POLY: Self = Self((1u32 << 31) as u32);
}
impl core::ops::BitOr for DataTransferModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for DataTransferModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for DataTransferModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for DataTransferModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for DataTransferModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for DataTransferModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `DataTransferModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct DataTransferModifierData {
    pub modifier: ModifierData,
    pub ob_source: Option<Box<Object>>,
    pub data_types: i32,
    pub vmap_mode: i32,
    pub emap_mode: i32,
    pub lmap_mode: i32,
    pub pmap_mode: i32,
    pub map_max_distance: f32,
    pub map_ray_radius: f32,
    pub islands_precision: f32,
    pub _pad1: [u8; 4],
    pub layers_select_src: [i32; 5],
    pub layers_select_dst: [i32; 5],
    pub mix_mode: i32,
    pub mix_factor: f32,
    pub defgrp_name: [u8; 64],
    pub flags: DataTransferModifierFlag,
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for DataTransferModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            ob_source: None,
            data_types: (0) as i32,
            vmap_mode: (MREMAP_MODE_VERT_NEAREST) as i32,
            emap_mode: (MREMAP_MODE_EDGE_NEAREST) as i32,
            lmap_mode: (MREMAP_MODE_LOOP_NEAREST_POLYNOR) as i32,
            pmap_mode: (MREMAP_MODE_POLY_NEAREST) as i32,
            map_max_distance: 1.0,
            map_ray_radius: 0.0,
            islands_precision: 0.0,
            _pad1: [0; 4],
            layers_select_src: [(DT_LAYERS_ALL_SRC) as i32, (DT_LAYERS_ALL_SRC) as i32, (DT_LAYERS_ALL_SRC) as i32, (DT_LAYERS_ALL_SRC) as i32, 0],
            layers_select_dst: [(DT_LAYERS_NAME_DST) as i32, (DT_LAYERS_NAME_DST) as i32, (DT_LAYERS_NAME_DST) as i32, (DT_LAYERS_NAME_DST) as i32, 0],
            mix_mode: (CDT_MIX_TRANSFER) as i32,
            mix_factor: 0.0,
            defgrp_name: dna_char_array::<64>(b""),
            flags: DataTransferModifierFlag((DataTransferModifierFlag::MOD_DATATRANSFER_OBSRC_TRANSFORM.0) as u32),
            _pad2: None,
        }
    }
}

/// DNA enum `NormalEditModifierMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NormalEditModifierMode(pub i16);
impl NormalEditModifierMode {
    pub const MOD_NORMALEDIT_MODE_RADIAL: Self = Self((0) as i16);
    pub const MOD_NORMALEDIT_MODE_DIRECTIONAL: Self = Self((1) as i16);
}
impl core::ops::BitOr for NormalEditModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NormalEditModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NormalEditModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NormalEditModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NormalEditModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NormalEditModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NormalEditModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NormalEditModifierFlag(pub i16);
impl NormalEditModifierFlag {
    pub const MOD_NORMALEDIT_INVERT_VGROUP: Self = Self(((1 << 0)) as i16);
    pub const MOD_NORMALEDIT_USE_DIRECTION_PARALLEL: Self = Self(((1 << 1)) as i16);
    pub const MOD_NORMALEDIT_NO_POLYNORS_FIX: Self = Self(((1 << 2)) as i16);
}
impl core::ops::BitOr for NormalEditModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NormalEditModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NormalEditModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NormalEditModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NormalEditModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NormalEditModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NormalEditModifierMixMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NormalEditModifierMixMode(pub i16);
impl NormalEditModifierMixMode {
    pub const MOD_NORMALEDIT_MIX_COPY: Self = Self((0) as i16);
    pub const MOD_NORMALEDIT_MIX_ADD: Self = Self((1) as i16);
    pub const MOD_NORMALEDIT_MIX_SUB: Self = Self((2) as i16);
    pub const MOD_NORMALEDIT_MIX_MUL: Self = Self((3) as i16);
}
impl core::ops::BitOr for NormalEditModifierMixMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NormalEditModifierMixMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NormalEditModifierMixMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NormalEditModifierMixMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NormalEditModifierMixMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NormalEditModifierMixMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `NormalEditModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct NormalEditModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub target: Option<Box<Object>>,
    pub mode: NormalEditModifierMode,
    pub flag: NormalEditModifierFlag,
    pub mix_mode: NormalEditModifierMixMode,
    pub _pad: [u8; 2],
    pub mix_factor: f32,
    pub mix_limit: f32,
    pub offset: [f32; 3],
    pub _pad0: [u8; 4],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for NormalEditModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            target: None,
            mode: NormalEditModifierMode((NormalEditModifierMode::MOD_NORMALEDIT_MODE_RADIAL.0) as i16),
            flag: NormalEditModifierFlag(0),
            mix_mode: NormalEditModifierMixMode((NormalEditModifierMixMode::MOD_NORMALEDIT_MIX_COPY.0) as i16),
            _pad: [0; 2],
            mix_factor: 1.0,
            mix_limit: core::f32::consts::PI,
            offset: [0.0, 0.0, 0.0],
            _pad0: [0; 4],
            _pad1: None,
        }
    }
}

/// DNA enum `MeshSeqCacheModifierReadFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshSeqCacheModifierReadFlag(pub i8);
impl MeshSeqCacheModifierReadFlag {
    pub const MOD_MESHSEQ_READ_VERT: Self = Self(((1 << 0)) as i8);
    pub const MOD_MESHSEQ_READ_POLY: Self = Self(((1 << 1)) as i8);
    pub const MOD_MESHSEQ_READ_UV: Self = Self(((1 << 2)) as i8);
    pub const MOD_MESHSEQ_READ_COLOR: Self = Self(((1 << 3)) as i8);
    pub const MOD_MESHSEQ_INTERPOLATE_VERTICES: Self = Self(((1 << 4)) as i8);
    pub const MOD_MESHSEQ_READ_ATTRIBUTES: Self = Self(((1 << 5)) as i8);
}
impl core::ops::BitOr for MeshSeqCacheModifierReadFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshSeqCacheModifierReadFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshSeqCacheModifierReadFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshSeqCacheModifierReadFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshSeqCacheModifierReadFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshSeqCacheModifierReadFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MeshSeqCacheModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MeshSeqCacheModifierData {
    pub modifier: ModifierData,
    pub cache_file: Option<Box<CacheFile>>,
    pub object_path: [u8; 1024],
    pub read_flag: MeshSeqCacheModifierReadFlag,
    pub _pad: [u8; 3],
    pub velocity_scale: f32,
    pub reader: Option<Box<CacheReader>>,
    pub reader_object_path: [u8; 1024],
}
impl Default for MeshSeqCacheModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            cache_file: None,
            object_path: dna_char_array::<1024>(b""),
            read_flag: MeshSeqCacheModifierReadFlag((MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_VERT.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_POLY.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_UV.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_COLOR.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_INTERPOLATE_VERTICES.0 | MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_ATTRIBUTES.0) as i8),
            _pad: [0; 3],
            velocity_scale: 1.0,
            reader: None,
            reader_object_path: dna_char_array::<1024>(b""),
        }
    }
}

/// DNA enum `SurfaceDeformModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SurfaceDeformModifierFlag(pub i32);
impl SurfaceDeformModifierFlag {
    pub const MOD_SDEF_BIND: Self = Self(((1 << 0)) as i32);
    pub const MOD_SDEF_INVERT_VGROUP: Self = Self(((1 << 1)) as i32);
    pub const MOD_SDEF_SPARSE_BIND: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for SurfaceDeformModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SurfaceDeformModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SurfaceDeformModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SurfaceDeformModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SurfaceDeformModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SurfaceDeformModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `SurfaceDeformModifierBindMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct SurfaceDeformModifierBindMode(pub i32);
impl SurfaceDeformModifierBindMode {
    pub const MOD_SDEF_MODE_CORNER_TRIS: Self = Self((0) as i32);
    pub const MOD_SDEF_MODE_NGONS: Self = Self((1) as i32);
    pub const MOD_SDEF_MODE_CENTROID: Self = Self((2) as i32);
}
impl core::ops::BitOr for SurfaceDeformModifierBindMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for SurfaceDeformModifierBindMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for SurfaceDeformModifierBindMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for SurfaceDeformModifierBindMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for SurfaceDeformModifierBindMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for SurfaceDeformModifierBindMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `SDefBind`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SDefBind {
    pub vert_inds: Option<Box<u32>>,
    pub verts_num: u32,
    pub mode: SurfaceDeformModifierBindMode,
    pub vert_weights: Option<Box<f32>>,
    pub normal_dist: f32,
    pub influence: f32,
}
impl Default for SDefBind {
    fn default() -> Self {
        Self {
            vert_inds: None,
            verts_num: (0) as u32,
            mode: SurfaceDeformModifierBindMode((SurfaceDeformModifierBindMode::MOD_SDEF_MODE_CORNER_TRIS.0) as i32),
            vert_weights: None,
            normal_dist: 0.0,
            influence: 0.0,
        }
    }
}

/// DNA struct `SDefVert`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SDefVert {
    pub binds: Option<Box<SDefBind>>,
    pub binds_num: u32,
    pub vertex_idx: u32,
}
impl Default for SDefVert {
    fn default() -> Self {
        Self {
            binds: None,
            binds_num: (0) as u32,
            vertex_idx: (0) as u32,
        }
    }
}

/// DNA struct `SurfaceDeformModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct SurfaceDeformModifierData {
    pub modifier: ModifierData,
    pub depsgraph: Option<Box<Depsgraph>>,
    pub target: Option<Box<Object>>,
    pub verts: Option<Box<SDefVert>>,
    pub verts_sharing_info: Option<Box<ImplicitSharingInfoHandle>>,
    pub falloff: f32,
    pub mesh_verts_num: u32,
    pub bind_verts_num: u32,
    pub target_verts_num: u32,
    pub target_polys_num: u32,
    pub flags: SurfaceDeformModifierFlag,
    pub mat: [[f32; 4]; 4],
    pub strength: f32,
    pub defgrp_name: [u8; 64],
    pub _pad2: i32,
}
impl Default for SurfaceDeformModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            depsgraph: None,
            target: None,
            verts: None,
            verts_sharing_info: None,
            falloff: 4.0,
            mesh_verts_num: (0) as u32,
            bind_verts_num: (0) as u32,
            target_verts_num: (0) as u32,
            target_polys_num: (0) as u32,
            flags: SurfaceDeformModifierFlag(0),
            mat: [[0.0; 4]; 4],
            strength: 1.0,
            defgrp_name: dna_char_array::<64>(b""),
            _pad2: 0,
        }
    }
}

/// DNA enum `WeightedNormalModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightedNormalModifierMode(pub i8);
impl WeightedNormalModifierMode {
    pub const MOD_WEIGHTEDNORMAL_MODE_FACE: Self = Self((0) as i8);
    pub const MOD_WEIGHTEDNORMAL_MODE_ANGLE: Self = Self((1) as i8);
    pub const MOD_WEIGHTEDNORMAL_MODE_FACE_ANGLE: Self = Self((2) as i8);
}
impl core::ops::BitOr for WeightedNormalModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightedNormalModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightedNormalModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightedNormalModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightedNormalModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightedNormalModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `WeightedNormalModifierFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct WeightedNormalModifierFlag(pub i8);
impl WeightedNormalModifierFlag {
    pub const MOD_WEIGHTEDNORMAL_KEEP_SHARP: Self = Self(((1 << 0)) as i8);
    pub const MOD_WEIGHTEDNORMAL_INVERT_VGROUP: Self = Self(((1 << 1)) as i8);
    pub const MOD_WEIGHTEDNORMAL_FACE_INFLUENCE: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for WeightedNormalModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for WeightedNormalModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for WeightedNormalModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for WeightedNormalModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for WeightedNormalModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for WeightedNormalModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `WeightedNormalModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct WeightedNormalModifierData {
    pub modifier: ModifierData,
    pub defgrp_name: [u8; 64],
    pub mode: WeightedNormalModifierMode,
    pub flag: WeightedNormalModifierFlag,
    pub weight: i16,
    pub thresh: f32,
}
impl Default for WeightedNormalModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            defgrp_name: dna_char_array::<64>(b""),
            mode: WeightedNormalModifierMode((WeightedNormalModifierMode::MOD_WEIGHTEDNORMAL_MODE_FACE.0) as i8),
            flag: WeightedNormalModifierFlag(0),
            weight: (50) as i16,
            thresh: 0.01,
        }
    }
}

/// DNA enum `NodesModifierPanelFlag` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodesModifierPanelFlag(pub u32);
impl NodesModifierPanelFlag {
    pub const NODES_MODIFIER_PANEL_OPEN: Self = Self((1 << 0) as u32);
}
impl core::ops::BitOr for NodesModifierPanelFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodesModifierPanelFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodesModifierPanelFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodesModifierPanelFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodesModifierPanelFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodesModifierPanelFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodesModifierBakeFlag` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodesModifierBakeFlag(pub u32);
impl NodesModifierBakeFlag {
    pub const NODES_MODIFIER_BAKE_CUSTOM_SIMULATION_FRAME_RANGE: Self = Self((1 << 0) as u32);
    pub const NODES_MODIFIER_BAKE_CUSTOM_PATH: Self = Self((1 << 1) as u32);
}
impl core::ops::BitOr for NodesModifierBakeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodesModifierBakeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodesModifierBakeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodesModifierBakeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodesModifierBakeFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodesModifierBakeFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodesModifierBakeTarget` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodesModifierBakeTarget(pub i8);
impl NodesModifierBakeTarget {
    pub const NODES_MODIFIER_BAKE_TARGET_INHERIT: Self = Self((0) as i8);
    pub const NODES_MODIFIER_BAKE_TARGET_PACKED: Self = Self((1) as i8);
    pub const NODES_MODIFIER_BAKE_TARGET_DISK: Self = Self((2) as i8);
}
impl core::ops::BitOr for NodesModifierBakeTarget { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodesModifierBakeTarget { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodesModifierBakeTarget { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodesModifierBakeTarget { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodesModifierBakeTarget { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodesModifierBakeTarget { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodesModifierBakeMode` (C++ underlying type `uint8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodesModifierBakeMode(pub u8);
impl NodesModifierBakeMode {
    pub const NODES_MODIFIER_BAKE_MODE_ANIMATION: Self = Self((0) as u8);
    pub const NODES_MODIFIER_BAKE_MODE_STILL: Self = Self((1) as u8);
}
impl core::ops::BitOr for NodesModifierBakeMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodesModifierBakeMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodesModifierBakeMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodesModifierBakeMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodesModifierBakeMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodesModifierBakeMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GeometryNodesModifierPanel` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GeometryNodesModifierPanel(pub i32);
impl GeometryNodesModifierPanel {
    pub const NODES_MODIFIER_PANEL_OUTPUT_ATTRIBUTES: Self = Self((0) as i32);
    pub const NODES_MODIFIER_PANEL_MANAGE: Self = Self((1) as i32);
    pub const NODES_MODIFIER_PANEL_BAKE: Self = Self((2) as i32);
    pub const NODES_MODIFIER_PANEL_NAMED_ATTRIBUTES: Self = Self((3) as i32);
    pub const NODES_MODIFIER_PANEL_BAKE_DATA_BLOCKS: Self = Self((4) as i32);
    pub const NODES_MODIFIER_PANEL_WARNINGS: Self = Self((5) as i32);
}
impl core::ops::BitOr for GeometryNodesModifierPanel { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GeometryNodesModifierPanel { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GeometryNodesModifierPanel { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GeometryNodesModifierPanel { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GeometryNodesModifierPanel { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GeometryNodesModifierPanel { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `NodesModifierFlag` (C++ underlying type `int8_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct NodesModifierFlag(pub i8);
impl NodesModifierFlag {
    pub const NODES_MODIFIER_HIDE_DATABLOCK_SELECTOR: Self = Self(((1 << 0)) as i8);
    pub const NODES_MODIFIER_HIDE_MANAGE_PANEL: Self = Self(((1 << 1)) as i8);
}
impl core::ops::BitOr for NodesModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for NodesModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for NodesModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for NodesModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for NodesModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for NodesModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `NodesModifierSettings`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodesModifierSettings {
    pub properties: Option<Box<IDProperty>>,
}
impl Default for NodesModifierSettings {
    fn default() -> Self {
        Self {
            properties: None,
        }
    }
}

/// DNA struct `NodesModifierDataBlock`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodesModifierDataBlock {
    pub id_name: Option<Box<[u8]>>,
    pub lib_name: Option<Box<[u8]>>,
    pub id: Option<Box<ID>>,
    pub id_type: i32,
    pub _pad: [u8; 4],
}
impl Default for NodesModifierDataBlock {
    fn default() -> Self {
        Self {
            id_name: None,
            lib_name: None,
            id: None,
            id_type: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `NodesModifierBakeFile`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodesModifierBakeFile {
    pub name: Option<Box<[u8]>>,
    pub packed_file: Option<Box<PackedFile>>,
}
impl Default for NodesModifierBakeFile {
    fn default() -> Self {
        Self {
            name: None,
            packed_file: None,
        }
    }
}

/// DNA struct `NodesModifierPackedBake`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodesModifierPackedBake {
    pub meta_files_num: i32,
    pub blob_files_num: i32,
    pub meta_files: Option<Box<NodesModifierBakeFile>>,
    pub blob_files: Option<Box<NodesModifierBakeFile>>,
}
impl Default for NodesModifierPackedBake {
    fn default() -> Self {
        Self {
            meta_files_num: (0) as i32,
            blob_files_num: (0) as i32,
            meta_files: None,
            blob_files: None,
        }
    }
}

/// DNA struct `NodesModifierBake`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct NodesModifierBake {
    pub id: i32,
    pub flag: NodesModifierBakeFlag,
    pub bake_mode: NodesModifierBakeMode,
    pub bake_target: NodesModifierBakeTarget,
    pub _pad: [u8; 6],
    pub directory: Option<Box<[u8]>>,
    pub frame_start: i32,
    pub frame_end: i32,
    pub data_blocks_num: i32,
    pub active_data_block: i32,
    pub data_blocks: Option<Box<NodesModifierDataBlock>>,
    pub packed: Option<Box<NodesModifierPackedBake>>,
    pub _pad2: Option<Box<core::ffi::c_void>>,
    pub bake_size: i64,
}
impl Default for NodesModifierBake {
    fn default() -> Self {
        Self {
            id: (0) as i32,
            flag: NodesModifierBakeFlag(0),
            bake_mode: NodesModifierBakeMode((NodesModifierBakeMode::NODES_MODIFIER_BAKE_MODE_ANIMATION.0) as u8),
            bake_target: NodesModifierBakeTarget((NodesModifierBakeTarget::NODES_MODIFIER_BAKE_TARGET_INHERIT.0) as i8),
            _pad: [0; 6],
            directory: None,
            frame_start: (0) as i32,
            frame_end: (0) as i32,
            data_blocks_num: (0) as i32,
            active_data_block: (0) as i32,
            data_blocks: None,
            packed: None,
            _pad2: None,
            bake_size: (0) as i64,
        }
    }
}

/// DNA struct `NodesModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct NodesModifierData {
    pub modifier: ModifierData,
    pub node_group: Option<Box<bNodeTree>>,
    pub settings_legacy: NodesModifierSettings,
    pub bake_directory: Option<Box<[u8]>>,
    pub flag: NodesModifierFlag,
    pub bake_target: NodesModifierBakeTarget,
    pub _pad: [u8; 2],
    pub bakes_num: i32,
    pub bakes: Option<Box<NodesModifierBake>>,
    pub runtime: Option<Box<NodesModifierRuntime>>,
}
impl Default for NodesModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            node_group: None,
            settings_legacy: Default::default(),
            bake_directory: None,
            flag: NodesModifierFlag(0),
            bake_target: NodesModifierBakeTarget((NodesModifierBakeTarget::NODES_MODIFIER_BAKE_TARGET_PACKED.0) as i8),
            _pad: [0; 2],
            bakes_num: (0) as i32,
            bakes: None,
            runtime: None,
        }
    }
}

/// DNA enum `MeshToVolumeModifierResolutionMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MeshToVolumeModifierResolutionMode(pub i32);
impl MeshToVolumeModifierResolutionMode {
    pub const MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_AMOUNT: Self = Self((0) as i32);
    pub const MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_SIZE: Self = Self((1) as i32);
}
impl core::ops::BitOr for MeshToVolumeModifierResolutionMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MeshToVolumeModifierResolutionMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MeshToVolumeModifierResolutionMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MeshToVolumeModifierResolutionMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MeshToVolumeModifierResolutionMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MeshToVolumeModifierResolutionMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MeshToVolumeModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct MeshToVolumeModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub resolution_mode: MeshToVolumeModifierResolutionMode,
    pub voxel_size: f32,
    pub voxel_amount: i32,
    pub interior_band_width: f32,
    pub density: f32,
    pub _pad2: [u8; 4],
    pub _pad3: Option<Box<core::ffi::c_void>>,
}
impl Default for MeshToVolumeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            resolution_mode: MeshToVolumeModifierResolutionMode((MeshToVolumeModifierResolutionMode::MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_AMOUNT.0) as i32),
            voxel_size: 0.0,
            voxel_amount: (0) as i32,
            interior_band_width: 0.0,
            density: 0.0,
            _pad2: [0; 4],
            _pad3: None,
        }
    }
}

/// DNA enum `VolumeDisplaceModifierTextureMapMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct VolumeDisplaceModifierTextureMapMode(pub i32);
impl VolumeDisplaceModifierTextureMapMode {
    pub const MOD_VOLUME_DISPLACE_MAP_LOCAL: Self = Self((0) as i32);
    pub const MOD_VOLUME_DISPLACE_MAP_GLOBAL: Self = Self((1) as i32);
    pub const MOD_VOLUME_DISPLACE_MAP_OBJECT: Self = Self((2) as i32);
}
impl core::ops::BitOr for VolumeDisplaceModifierTextureMapMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for VolumeDisplaceModifierTextureMapMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for VolumeDisplaceModifierTextureMapMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for VolumeDisplaceModifierTextureMapMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for VolumeDisplaceModifierTextureMapMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for VolumeDisplaceModifierTextureMapMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `VolumeDisplaceModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct VolumeDisplaceModifierData {
    pub modifier: ModifierData,
    pub texture: Option<Box<Tex>>,
    pub texture_map_object: Option<Box<Object>>,
    pub texture_map_mode: VolumeDisplaceModifierTextureMapMode,
    pub strength: f32,
    pub texture_mid_level: [f32; 3],
    pub texture_sample_radius: f32,
}
impl Default for VolumeDisplaceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            texture: None,
            texture_map_object: None,
            texture_map_mode: VolumeDisplaceModifierTextureMapMode((VolumeDisplaceModifierTextureMapMode::MOD_VOLUME_DISPLACE_MAP_LOCAL.0) as i32),
            strength: 0.0,
            texture_mid_level: [0.0; 3],
            texture_sample_radius: 0.0,
        }
    }
}

/// DNA enum `VolumeToMeshResolutionMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct VolumeToMeshResolutionMode(pub i32);
impl VolumeToMeshResolutionMode {
    pub const VOLUME_TO_MESH_RESOLUTION_MODE_GRID: Self = Self((0) as i32);
    pub const VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_AMOUNT: Self = Self((1) as i32);
    pub const VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_SIZE: Self = Self((2) as i32);
}
impl core::ops::BitOr for VolumeToMeshResolutionMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for VolumeToMeshResolutionMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for VolumeToMeshResolutionMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for VolumeToMeshResolutionMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for VolumeToMeshResolutionMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for VolumeToMeshResolutionMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `VolumeToMeshFlag` (C++ underlying type `uint32_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct VolumeToMeshFlag(pub u32);
impl VolumeToMeshFlag {
    pub const VOLUME_TO_MESH_USE_SMOOTH_SHADE: Self = Self((1 << 0) as u32);
}
impl core::ops::BitOr for VolumeToMeshFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for VolumeToMeshFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for VolumeToMeshFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for VolumeToMeshFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for VolumeToMeshFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for VolumeToMeshFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `VolumeToMeshModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct VolumeToMeshModifierData {
    pub modifier: ModifierData,
    pub object: Option<Box<Object>>,
    pub threshold: f32,
    pub adaptivity: f32,
    pub flag: VolumeToMeshFlag,
    pub resolution_mode: VolumeToMeshResolutionMode,
    pub voxel_size: f32,
    pub voxel_amount: i32,
    pub grid_name: [u8; 64],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for VolumeToMeshModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            object: None,
            threshold: 0.0,
            adaptivity: 0.0,
            flag: VolumeToMeshFlag(0),
            resolution_mode: VolumeToMeshResolutionMode((VolumeToMeshResolutionMode::VOLUME_TO_MESH_RESOLUTION_MODE_GRID.0) as i32),
            voxel_size: 0.0,
            voxel_amount: (0) as i32,
            grid_name: dna_char_array::<64>(b""),
            _pad1: None,
        }
    }
}

/// DNA enum `GreasePencilModifierInfluenceFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilModifierInfluenceFlag(pub i32);
impl GreasePencilModifierInfluenceFlag {
    pub const GREASE_PENCIL_INFLUENCE_INVERT_LAYER_FILTER: Self = Self(((1 << 0)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_USE_LAYER_PASS_FILTER: Self = Self(((1 << 1)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_INVERT_LAYER_PASS_FILTER: Self = Self(((1 << 2)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_FILTER: Self = Self(((1 << 3)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_USE_MATERIAL_PASS_FILTER: Self = Self(((1 << 4)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_INVERT_MATERIAL_PASS_FILTER: Self = Self(((1 << 5)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_INVERT_VERTEX_GROUP: Self = Self(((1 << 6)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_USE_CUSTOM_CURVE: Self = Self(((1 << 7)) as i32);
    pub const GREASE_PENCIL_INFLUENCE_USE_LAYER_GROUP_FILTER: Self = Self(((1 << 8)) as i32);
}
impl core::ops::BitOr for GreasePencilModifierInfluenceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilModifierInfluenceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilModifierInfluenceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilModifierInfluenceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilModifierInfluenceFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilModifierInfluenceFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilModifierInfluenceData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilModifierInfluenceData {
    pub flag: GreasePencilModifierInfluenceFlag,
    pub _pad1: [u8; 4],
    pub layer_name: [u8; 64],
    pub material: Option<Box<Material>>,
    pub layer_pass: i32,
    pub material_pass: i32,
    pub vertex_group_name: [u8; 64],
    pub custom_curve: Option<Box<CurveMapping>>,
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilModifierInfluenceData {
    fn default() -> Self {
        Self {
            flag: GreasePencilModifierInfluenceFlag(0),
            _pad1: [0; 4],
            layer_name: dna_char_array::<64>(b""),
            material: None,
            layer_pass: (0) as i32,
            material_pass: (0) as i32,
            vertex_group_name: dna_char_array::<64>(b""),
            custom_curve: None,
            _pad2: None,
        }
    }
}

/// DNA enum `GreasePencilModifierColorMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilModifierColorMode(pub i8);
impl GreasePencilModifierColorMode {
    pub const MOD_GREASE_PENCIL_COLOR_STROKE: Self = Self((0) as i8);
    pub const MOD_GREASE_PENCIL_COLOR_FILL: Self = Self((1) as i8);
    pub const MOD_GREASE_PENCIL_COLOR_BOTH: Self = Self((2) as i8);
    pub const MOD_GREASE_PENCIL_COLOR_HARDNESS: Self = Self((3) as i8);
}
impl core::ops::BitOr for GreasePencilModifierColorMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilModifierColorMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilModifierColorMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilModifierColorMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilModifierColorMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilModifierColorMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilOpacityModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilOpacityModifierFlag(pub i32);
impl GreasePencilOpacityModifierFlag {
    pub const MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for GreasePencilOpacityModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOpacityModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOpacityModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOpacityModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilOpacityModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilOpacityModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilOpacityModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilOpacityModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilOpacityModifierFlag,
    pub color_mode: GreasePencilModifierColorMode,
    pub _pad1: [u8; 3],
    pub color_factor: f32,
    pub hardness_factor: f32,
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilOpacityModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilOpacityModifierFlag(0),
            color_mode: GreasePencilModifierColorMode((GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_BOTH.0) as i8),
            _pad1: [0; 3],
            color_factor: 1.0,
            hardness_factor: 1.0,
            _pad2: None,
        }
    }
}

/// DNA enum `GreasePencilSubdivideType` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilSubdivideType(pub i32);
impl GreasePencilSubdivideType {
    pub const MOD_GREASE_PENCIL_SUBDIV_CATMULL: Self = Self((0) as i32);
    pub const MOD_GREASE_PENCIL_SUBDIV_SIMPLE: Self = Self((1) as i32);
}
impl core::ops::BitOr for GreasePencilSubdivideType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilSubdivideType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilSubdivideType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilSubdivideType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilSubdivideType { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilSubdivideType { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilSubdivModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilSubdivModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub r#type: GreasePencilSubdivideType,
    pub level: i32,
    pub _pad: [u8; 8],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilSubdivModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            r#type: GreasePencilSubdivideType((GreasePencilSubdivideType::MOD_GREASE_PENCIL_SUBDIV_CATMULL.0) as i32),
            level: (1) as i32,
            _pad: [0; 8],
            _pad1: None,
        }
    }
}

/// DNA struct `GreasePencilColorModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilColorModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub color_mode: GreasePencilModifierColorMode,
    pub _pad1: [u8; 3],
    pub hsv: [f32; 3],
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilColorModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            color_mode: GreasePencilModifierColorMode((GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_BOTH.0) as i8),
            _pad1: [0; 3],
            hsv: [0.5, 1.0, 1.0],
            _pad2: None,
        }
    }
}

/// DNA enum `GreasePencilTintModifierMode` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTintModifierMode(pub i8);
impl GreasePencilTintModifierMode {
    pub const MOD_GREASE_PENCIL_TINT_UNIFORM: Self = Self((0) as i8);
    pub const MOD_GREASE_PENCIL_TINT_GRADIENT: Self = Self((1) as i8);
}
impl core::ops::BitOr for GreasePencilTintModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTintModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTintModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTintModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTintModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTintModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilTintModifierFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTintModifierFlag(pub i16);
impl GreasePencilTintModifierFlag {
    pub const MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR: Self = Self(((1 << 0)) as i16);
}
impl core::ops::BitOr for GreasePencilTintModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTintModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTintModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTintModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTintModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTintModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilTintModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilTintModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilTintModifierFlag,
    pub color_mode: GreasePencilModifierColorMode,
    pub tint_mode: GreasePencilTintModifierMode,
    pub factor: f32,
    pub radius: f32,
    pub color: [f32; 3],
    pub object: Option<Box<Object>>,
    pub color_ramp: Option<Box<ColorBand>>,
    pub _pad: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilTintModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilTintModifierFlag(0),
            color_mode: GreasePencilModifierColorMode((GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_BOTH.0) as i8),
            tint_mode: GreasePencilTintModifierMode((GreasePencilTintModifierMode::MOD_GREASE_PENCIL_TINT_UNIFORM.0) as i8),
            factor: 0.5,
            radius: 1.0,
            color: [1.0, 1.0, 1.0],
            object: None,
            color_ramp: None,
            _pad: None,
        }
    }
}

/// DNA enum `eGreasePencilSmooth_Flag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eGreasePencilSmooth_Flag(pub i32);
impl eGreasePencilSmooth_Flag {
    pub const MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH: Self = Self(((1 << 1)) as i32);
    pub const MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS: Self = Self(((1 << 2)) as i32);
    pub const MOD_GREASE_PENCIL_SMOOTH_MOD_UV: Self = Self(((1 << 3)) as i32);
    pub const MOD_GREASE_PENCIL_SMOOTH_KEEP_SHAPE: Self = Self(((1 << 4)) as i32);
    pub const MOD_GREASE_PENCIL_SMOOTH_SMOOTH_ENDS: Self = Self(((1 << 5)) as i32);
}
impl core::ops::BitOr for eGreasePencilSmooth_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGreasePencilSmooth_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGreasePencilSmooth_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGreasePencilSmooth_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eGreasePencilSmooth_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGreasePencilSmooth_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilSmoothModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilSmoothModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: eGreasePencilSmooth_Flag,
    pub factor: f32,
    pub step: i32,
    pub _pad: [u8; 4],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilSmoothModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: eGreasePencilSmooth_Flag((eGreasePencilSmooth_Flag::MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION.0) as i32),
            factor: 1.0,
            step: (1) as i32,
            _pad: [0; 4],
            _pad1: None,
        }
    }
}

/// DNA enum `GreasePencilOffsetModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilOffsetModifierFlag(pub i32);
impl GreasePencilOffsetModifierFlag {
    pub const MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for GreasePencilOffsetModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOffsetModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOffsetModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOffsetModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilOffsetModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilOffsetModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilOffsetModifierMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilOffsetModifierMode(pub i32);
impl GreasePencilOffsetModifierMode {
    pub const MOD_GREASE_PENCIL_OFFSET_RANDOM: Self = Self((0) as i32);
    pub const MOD_GREASE_PENCIL_OFFSET_LAYER: Self = Self((1) as i32);
    pub const MOD_GREASE_PENCIL_OFFSET_MATERIAL: Self = Self((2) as i32);
    pub const MOD_GREASE_PENCIL_OFFSET_STROKE: Self = Self((3) as i32);
}
impl core::ops::BitOr for GreasePencilOffsetModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOffsetModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOffsetModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOffsetModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilOffsetModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilOffsetModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilOffsetModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilOffsetModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilOffsetModifierFlag,
    pub offset_mode: GreasePencilOffsetModifierMode,
    pub loc: [f32; 3],
    pub rot: [f32; 3],
    pub scale: [f32; 3],
    pub stroke_loc: [f32; 3],
    pub stroke_rot: [f32; 3],
    pub stroke_scale: [f32; 3],
    pub seed: i32,
    pub stroke_step: i32,
    pub stroke_start_offset: i32,
    pub _pad1: [u8; 4],
    pub _pad2: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilOffsetModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilOffsetModifierFlag(0),
            offset_mode: GreasePencilOffsetModifierMode((GreasePencilOffsetModifierMode::MOD_GREASE_PENCIL_OFFSET_RANDOM.0) as i32),
            loc: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [0.0, 0.0, 0.0],
            stroke_loc: [0.0; 3],
            stroke_rot: [0.0; 3],
            stroke_scale: [0.0; 3],
            seed: (0) as i32,
            stroke_step: (1) as i32,
            stroke_start_offset: (0) as i32,
            _pad1: [0; 4],
            _pad2: None,
        }
    }
}

/// DNA struct `GreasePencilNoiseModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilNoiseModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: i32,
    pub factor: f32,
    pub factor_strength: f32,
    pub factor_thickness: f32,
    pub factor_uvs: f32,
    pub noise_scale: f32,
    pub noise_offset: f32,
    pub noise_mode: i16,
    pub _pad: [u8; 2],
    pub step: i32,
    pub seed: i32,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilNoiseModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: (GP_NOISE_FULL_STROKE | GP_NOISE_USE_RANDOM) as i32,
            factor: 0.5,
            factor_strength: 0.0,
            factor_thickness: 0.0,
            factor_uvs: 0.0,
            noise_scale: 0.0,
            noise_offset: 0.0,
            noise_mode: (0) as i16,
            _pad: [0; 2],
            step: (4) as i32,
            seed: (1) as i32,
            _pad1: None,
        }
    }
}

/// DNA enum `GreasePencilMirrorModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilMirrorModifierFlag(pub i32);
impl GreasePencilMirrorModifierFlag {
    pub const MOD_GREASE_PENCIL_MIRROR_AXIS_X: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_MIRROR_AXIS_Y: Self = Self(((1 << 1)) as i32);
    pub const MOD_GREASE_PENCIL_MIRROR_AXIS_Z: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for GreasePencilMirrorModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilMirrorModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilMirrorModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilMirrorModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilMirrorModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilMirrorModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilMirrorModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilMirrorModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub flag: GreasePencilMirrorModifierFlag,
    pub _pad: [u8; 4],
}
impl Default for GreasePencilMirrorModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            flag: GreasePencilMirrorModifierFlag((GreasePencilMirrorModifierFlag::MOD_GREASE_PENCIL_MIRROR_AXIS_X.0) as i32),
            _pad: [0; 4],
        }
    }
}

/// DNA enum `GreasePencilThicknessModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilThicknessModifierFlag(pub i32);
impl GreasePencilThicknessModifierFlag {
    pub const MOD_GREASE_PENCIL_THICK_NORMALIZE: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for GreasePencilThicknessModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilThicknessModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilThicknessModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilThicknessModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilThicknessModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilThicknessModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilThickModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilThickModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilThicknessModifierFlag,
    pub thickness_fac: f32,
    pub thickness: f32,
    pub _pad: [u8; 4],
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilThickModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilThicknessModifierFlag(0),
            thickness_fac: 1.0,
            thickness: 0.02,
            _pad: [0; 4],
            _pad1: None,
        }
    }
}

/// DNA struct `GreasePencilLatticeModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilLatticeModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub strength: f32,
    pub _pad: [u8; 4],
}
impl Default for GreasePencilLatticeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            strength: 1.0,
            _pad: [0; 4],
        }
    }
}

/// DNA enum `GreasePencilDashModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilDashModifierFlag(pub i32);
impl GreasePencilDashModifierFlag {
    pub const MOD_GREASE_PENCIL_DASH_USE_CYCLIC: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for GreasePencilDashModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilDashModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilDashModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilDashModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilDashModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilDashModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilDashModifierSegment`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilDashModifierSegment {
    pub name: [u8; 64],
    pub dash: i32,
    pub gap: i32,
    pub radius: f32,
    pub opacity: f32,
    pub mat_nr: i32,
    pub flag: GreasePencilDashModifierFlag,
}
impl Default for GreasePencilDashModifierSegment {
    fn default() -> Self {
        Self {
            name: dna_char_array::<64>(b"Segment"),
            dash: (2) as i32,
            gap: (1) as i32,
            radius: 1.0,
            opacity: 1.0,
            mat_nr: (- 1) as i32,
            flag: GreasePencilDashModifierFlag(0),
        }
    }
}

/// DNA struct `GreasePencilDashModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilDashModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub segments_array: Option<Box<GreasePencilDashModifierSegment>>,
    pub segments_num: i32,
    pub segment_active_index: i32,
    pub dash_offset: i32,
    pub _pad: [u8; 4],
}
impl Default for GreasePencilDashModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            segments_array: None,
            segments_num: (0) as i32,
            segment_active_index: (0) as i32,
            dash_offset: (0) as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA enum `GreasePencilMultiplyModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilMultiplyModifierFlag(pub i32);
impl GreasePencilMultiplyModifierFlag {
    pub const MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for GreasePencilMultiplyModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilMultiplyModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilMultiplyModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilMultiplyModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilMultiplyModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilMultiplyModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilMultiModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilMultiModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilMultiplyModifierFlag,
    pub duplications: i32,
    pub distance: f32,
    pub offset: f32,
    pub fading_center: f32,
    pub fading_thickness: f32,
    pub fading_opacity: f32,
    pub _pad0: i32,
    pub _pad: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilMultiModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilMultiplyModifierFlag(0),
            duplications: (3) as i32,
            distance: 0.1,
            offset: 0.0,
            fading_center: 0.5,
            fading_thickness: 0.5,
            fading_opacity: 0.5,
            _pad0: 0,
            _pad: None,
        }
    }
}

/// DNA struct `GreasePencilLengthModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilLengthModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: i32,
    pub start_fac: f32,
    pub end_fac: f32,
    pub rand_start_fac: f32,
    pub rand_end_fac: f32,
    pub rand_offset: f32,
    pub overshoot_fac: f32,
    pub seed: i32,
    pub step: i32,
    pub mode: i32,
    pub _pad: [u8; 4],
    pub point_density: f32,
    pub segment_influence: f32,
    pub max_angle: f32,
    pub _pad1: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilLengthModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: (GP_LENGTH_USE_CURVATURE) as i32,
            start_fac: 0.1,
            end_fac: 0.1,
            rand_start_fac: 0.0,
            rand_end_fac: 0.0,
            rand_offset: 0.0,
            overshoot_fac: 0.1,
            seed: (0) as i32,
            step: (4) as i32,
            mode: (0) as i32,
            _pad: [0; 4],
            point_density: 30.0,
            segment_influence: 0.0,
            max_angle: (170.0 as f32).to_radians(),
            _pad1: None,
        }
    }
}

/// DNA enum `GreasePencilWeightAngleModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilWeightAngleModifierFlag(pub i32);
impl GreasePencilWeightAngleModifierFlag {
    pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_MULTIPLY_DATA: Self = Self(((1 << 5)) as i32);
    pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_INVERT_OUTPUT: Self = Self(((1 << 6)) as i32);
}
impl core::ops::BitOr for GreasePencilWeightAngleModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilWeightAngleModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilWeightAngleModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilWeightAngleModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilWeightAngleModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilWeightAngleModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilWeightAngleModifierSpace` (C++ underlying type `int16_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilWeightAngleModifierSpace(pub i16);
impl GreasePencilWeightAngleModifierSpace {
    pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_LOCAL: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_WORLD: Self = Self((1) as i16);
}
impl core::ops::BitOr for GreasePencilWeightAngleModifierSpace { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilWeightAngleModifierSpace { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilWeightAngleModifierSpace { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilWeightAngleModifierSpace { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilWeightAngleModifierSpace { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilWeightAngleModifierSpace { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilWeightAngleModifierData`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct GreasePencilWeightAngleModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilWeightAngleModifierFlag,
    pub min_weight: f32,
    pub axis: i16,
    pub space: GreasePencilWeightAngleModifierSpace,
    pub angle: f32,
    pub target_vgname: [u8; 64],
    pub _pad: Option<Box<core::ffi::c_void>>,
}
impl Default for GreasePencilWeightAngleModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilWeightAngleModifierFlag(0),
            min_weight: 0.0,
            axis: (1) as i16,
            space: GreasePencilWeightAngleModifierSpace((GreasePencilWeightAngleModifierSpace::MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_LOCAL.0) as i16),
            angle: 0.0,
            target_vgname: dna_char_array::<64>(b""),
            _pad: None,
        }
    }
}

/// DNA enum `GreasePencilArrayModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilArrayModifierFlag(pub i32);
impl GreasePencilArrayModifierFlag {
    pub const MOD_GREASE_PENCIL_ARRAY_USE_OFFSET: Self = Self(((1 << 7)) as i32);
    pub const MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE: Self = Self(((1 << 8)) as i32);
    pub const MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET: Self = Self(((1 << 9)) as i32);
    pub const MOD_GREASE_PENCIL_ARRAY_UNIFORM_RANDOM_SCALE: Self = Self(((1 << 10)) as i32);
}
impl core::ops::BitOr for GreasePencilArrayModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilArrayModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilArrayModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilArrayModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilArrayModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilArrayModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilArrayModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilArrayModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub count: i32,
    pub flag: GreasePencilArrayModifierFlag,
    pub offset: [f32; 3],
    pub shift: [f32; 3],
    pub rnd_offset: [f32; 3],
    pub rnd_rot: [f32; 3],
    pub rnd_scale: [f32; 3],
    pub _pad: [u8; 4],
    pub seed: i32,
    pub mat_rpl: i32,
}
impl Default for GreasePencilArrayModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            count: (2) as i32,
            flag: GreasePencilArrayModifierFlag((GreasePencilArrayModifierFlag::MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE.0) as i32),
            offset: [0.0, 0.0, 0.0],
            shift: [1.0, 0.0, 0.0],
            rnd_offset: [0.0, 0.0, 0.0],
            rnd_rot: [0.0, 0.0, 0.0],
            rnd_scale: [0.0, 0.0, 0.0],
            _pad: [0; 4],
            seed: (1) as i32,
            mat_rpl: (0) as i32,
        }
    }
}

/// DNA struct `GreasePencilWeightProximityModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilWeightProximityModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilWeightProximityFlag,
    pub target_vgname: [u8; 64],
    pub min_weight: f32,
    pub dist_start: f32,
    pub dist_end: f32,
    pub object: Option<Box<Object>>,
}
impl Default for GreasePencilWeightProximityModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilWeightProximityFlag(0),
            target_vgname: dna_char_array::<64>(b""),
            min_weight: 0.0,
            dist_start: 0.0,
            dist_end: 20.0,
            object: None,
        }
    }
}

/// DNA enum `GreasePencilHookFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilHookFlag(pub i32);
impl GreasePencilHookFlag {
    pub const MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for GreasePencilHookFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilHookFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilHookFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilHookFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilHookFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilHookFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilHookFalloff` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilHookFalloff(pub i8);
impl GreasePencilHookFalloff {
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_None: Self = Self((0) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Curve: Self = Self((1) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Sharp: Self = Self((2) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Smooth: Self = Self((3) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Root: Self = Self((4) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Linear: Self = Self((5) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Const: Self = Self((6) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_Sphere: Self = Self((7) as i8);
    pub const MOD_GREASE_PENCIL_HOOK_Falloff_InvSquare: Self = Self((8) as i8);
}
impl core::ops::BitOr for GreasePencilHookFalloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilHookFalloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilHookFalloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilHookFalloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilHookFalloff { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilHookFalloff { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilHookModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilHookModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub subtarget: [u8; 64],
    pub _pad: [u8; 4],
    pub flag: GreasePencilHookFlag,
    pub falloff_type: GreasePencilHookFalloff,
    pub _pad1: [u8; 3],
    pub parentinv: [[f32; 4]; 4],
    pub cent: [f32; 3],
    pub falloff: f32,
    pub force: f32,
}
impl Default for GreasePencilHookModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            subtarget: dna_char_array::<64>(b""),
            _pad: [0; 4],
            flag: GreasePencilHookFlag(0),
            falloff_type: GreasePencilHookFalloff((GreasePencilHookFalloff::MOD_GREASE_PENCIL_HOOK_Falloff_Smooth.0) as i8),
            _pad1: [0; 3],
            parentinv: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]],
            cent: [0.0, 0.0, 0.0],
            falloff: 0.0,
            force: 0.5,
        }
    }
}

/// DNA enum `eGreasePencilLineartFlags` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eGreasePencilLineartFlags(pub i32);
impl eGreasePencilLineartFlags {
    pub const LINEART_GPENCIL_BINARY_WEIGHTS: Self = Self(((1 << 2)) as i32);
    pub const LINEART_GPENCIL_IS_BAKED: Self = Self(((1 << 3)) as i32);
    pub const LINEART_GPENCIL_USE_CACHE: Self = Self(((1 << 4)) as i32);
    pub const LINEART_GPENCIL_OFFSET_TOWARDS_CUSTOM_CAMERA: Self = Self(((1 << 5)) as i32);
    pub const LINEART_GPENCIL_INVERT_COLLECTION: Self = Self(((1 << 6)) as i32);
    pub const LINEART_GPENCIL_INVERT_SILHOUETTE_FILTER: Self = Self(((1 << 7)) as i32);
}
impl core::ops::BitOr for eGreasePencilLineartFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGreasePencilLineartFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGreasePencilLineartFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGreasePencilLineartFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eGreasePencilLineartFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGreasePencilLineartFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilLineartModifierSource` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilLineartModifierSource(pub i8);
impl GreasePencilLineartModifierSource {
    pub const LINEART_SOURCE_COLLECTION: Self = Self((0) as i8);
    pub const LINEART_SOURCE_OBJECT: Self = Self((1) as i8);
    pub const LINEART_SOURCE_SCENE: Self = Self((2) as i8);
}
impl core::ops::BitOr for GreasePencilLineartModifierSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLineartModifierSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLineartModifierSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLineartModifierSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilLineartModifierSource { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilLineartModifierSource { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilLineartModifierShadowFilter` (C++ underlying type `uchar`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilLineartModifierShadowFilter(pub i32);
impl GreasePencilLineartModifierShadowFilter {
    pub const LINEART_SHADOW_FILTER_NONE: Self = Self((0) as i32);
    pub const LINEART_SHADOW_FILTER_ILLUMINATED: Self = Self((1) as i32);
    pub const LINEART_SHADOW_FILTER_SHADED: Self = Self((2) as i32);
    pub const LINEART_SHADOW_FILTER_ILLUMINATED_ENCLOSED_SHAPES: Self = Self((3) as i32);
}
impl core::ops::BitOr for GreasePencilLineartModifierShadowFilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLineartModifierShadowFilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLineartModifierShadowFilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLineartModifierShadowFilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilLineartModifierShadowFilter { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilLineartModifierShadowFilter { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilLineartMaskSwitches` (C++ underlying type `uchar`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilLineartMaskSwitches(pub i32);
impl GreasePencilLineartMaskSwitches {
    pub const MOD_LINEART_MATERIAL_MASK_ENABLE: Self = Self(((1 << 0)) as i32);
    pub const MOD_LINEART_MATERIAL_MASK_MATCH: Self = Self(((1 << 1)) as i32);
    pub const MOD_LINEART_INTERSECTION_MATCH: Self = Self(((1 << 2)) as i32);
}
impl core::ops::BitOr for GreasePencilLineartMaskSwitches { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilLineartMaskSwitches { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilLineartMaskSwitches { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilLineartMaskSwitches { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilLineartMaskSwitches { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilLineartMaskSwitches { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eGreasePencilLineartMaskSwitches` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eGreasePencilLineartMaskSwitches(pub i8);
impl eGreasePencilLineartMaskSwitches {
    pub const LINEART_GPENCIL_MATERIAL_MASK_ENABLE: Self = Self(((1 << 0)) as i8);
    pub const LINEART_GPENCIL_MATERIAL_MASK_MATCH: Self = Self(((1 << 1)) as i8);
    pub const LINEART_GPENCIL_INTERSECTION_MATCH: Self = Self(((1 << 2)) as i8);
}
impl core::ops::BitOr for eGreasePencilLineartMaskSwitches { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGreasePencilLineartMaskSwitches { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGreasePencilLineartMaskSwitches { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGreasePencilLineartMaskSwitches { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eGreasePencilLineartMaskSwitches { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGreasePencilLineartMaskSwitches { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eGreasePencilLineartSilhouetteFilter` (C++ underlying type `uchar`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eGreasePencilLineartSilhouetteFilter(pub i32);
impl eGreasePencilLineartSilhouetteFilter {
    pub const LINEART_SILHOUETTE_FILTER_NONE: Self = Self((0) as i32);
    pub const LINEART_SILHOUETTE_FILTER_GROUP: Self = Self(((1 << 0)) as i32);
    pub const LINEART_SILHOUETTE_FILTER_INDIVIDUAL: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for eGreasePencilLineartSilhouetteFilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eGreasePencilLineartSilhouetteFilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eGreasePencilLineartSilhouetteFilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eGreasePencilLineartSilhouetteFilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eGreasePencilLineartSilhouetteFilter { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eGreasePencilLineartSilhouetteFilter { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilLineartModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilLineartModifierData {
    pub modifier: ModifierData,
    pub edge_types: u16,
    pub source_type: GreasePencilLineartModifierSource,
    pub use_multiple_levels: i8,
    pub level_start: i16,
    pub level_end: i16,
    pub source_camera: Option<Box<Object>>,
    pub light_contour_object: Option<Box<Object>>,
    pub source_object: Option<Box<Object>>,
    pub source_collection: Option<Box<Collection>>,
    pub target_material: Option<Box<Material>>,
    pub target_layer: [u8; 64],
    pub source_vertex_group: [u8; 64],
    pub vgname: [u8; 64],
    pub overscan: f32,
    pub shadow_camera_fov: f32,
    pub shadow_camera_size: f32,
    pub shadow_camera_near: f32,
    pub shadow_camera_far: f32,
    pub opacity: f32,
    pub radius: f32,
    pub thickness_legacy: i16,
    pub mask_switches: eGreasePencilLineartMaskSwitches,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_selection: u8,
    pub silhouette_selection: u8,
    pub fill_strokes: u8,
    pub _pad: [u8; 4],
    pub crease_threshold: f32,
    pub angle_splitting_threshold: f32,
    pub chain_smooth_tolerance: f32,
    pub chaining_image_threshold: f32,
    pub calculation_flags: i32,
    pub flags: eGreasePencilLineartFlags,
    pub stroke_depth_offset: f32,
    pub level_start_override: i8,
    pub level_end_override: i8,
    pub edge_types_override: i16,
    pub shadow_selection_override: i8,
    pub shadow_use_silhouette_override: i8,
    pub _pad2: [u8; 6],
    pub shared_cache: Option<Box<LineartCache>>,
    pub cache: Option<Box<LineartCache>>,
    pub la_data_ptr: Option<Box<LineartData>>,
    pub runtime: Option<Box<LineartModifierRuntime>>,
}
impl Default for GreasePencilLineartModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            edge_types: (MOD_LINEART_EDGE_FLAG_INIT_TYPE) as u16,
            source_type: GreasePencilLineartModifierSource((GreasePencilLineartModifierSource::LINEART_SOURCE_COLLECTION.0) as i8),
            use_multiple_levels: (0) as i8,
            level_start: (0) as i16,
            level_end: (0) as i16,
            source_camera: None,
            light_contour_object: None,
            source_object: None,
            source_collection: None,
            target_material: None,
            target_layer: dna_char_array::<64>(b""),
            source_vertex_group: dna_char_array::<64>(b""),
            vgname: dna_char_array::<64>(b""),
            overscan: 0.1,
            shadow_camera_fov: 0.0,
            shadow_camera_size: 200.0,
            shadow_camera_near: 0.1,
            shadow_camera_far: 200.0,
            opacity: 1.0,
            radius: 0.0025,
            thickness_legacy: (25) as i16,
            mask_switches: eGreasePencilLineartMaskSwitches(0),
            material_mask_bits: (0) as u8,
            intersection_mask: (0) as u8,
            shadow_selection: (0) as u8,
            silhouette_selection: (0) as u8,
            fill_strokes: (0) as u8,
            _pad: [0; 4],
            crease_threshold: (140.0 as f32).to_radians(),
            angle_splitting_threshold: 0.0,
            chain_smooth_tolerance: 0.0,
            chaining_image_threshold: 0.001,
            calculation_flags: (MOD_LINEART_ALLOW_DUPLI_OBJECTS | MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES | MOD_LINEART_USE_CREASE_ON_SHARP_EDGES | MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR | MOD_LINEART_MATCH_OUTPUT_VGROUP) as i32,
            flags: eGreasePencilLineartFlags(0),
            stroke_depth_offset: 0.05,
            level_start_override: (0) as i8,
            level_end_override: (0) as i8,
            edge_types_override: (0) as i16,
            shadow_selection_override: (0) as i8,
            shadow_use_silhouette_override: (0) as i8,
            _pad2: [0; 6],
            shared_cache: None,
            cache: None,
            la_data_ptr: None,
            runtime: None,
        }
    }
}

/// DNA struct `GreasePencilArmatureModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilArmatureModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub deformflag: i16,
    pub _pad: [u8; 6],
}
impl Default for GreasePencilArmatureModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            deformflag: (ARM_DEF_VGROUP) as i16,
            _pad: [0; 6],
        }
    }
}

/// DNA enum `GreasePencilTimeModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTimeModifierFlag(pub i32);
impl GreasePencilTimeModifierFlag {
    pub const MOD_GREASE_PENCIL_TIME_KEEP_LOOP: Self = Self(((1 << 0)) as i32);
    pub const MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE: Self = Self(((1 << 1)) as i32);
}
impl core::ops::BitOr for GreasePencilTimeModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTimeModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTimeModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTimeModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTimeModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTimeModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilTimeModifierMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTimeModifierMode(pub i32);
impl GreasePencilTimeModifierMode {
    pub const MOD_GREASE_PENCIL_TIME_MODE_NORMAL: Self = Self((0) as i32);
    pub const MOD_GREASE_PENCIL_TIME_MODE_REVERSE: Self = Self((1) as i32);
    pub const MOD_GREASE_PENCIL_TIME_MODE_FIX: Self = Self((2) as i32);
    pub const MOD_GREASE_PENCIL_TIME_MODE_PINGPONG: Self = Self((3) as i32);
    pub const MOD_GREASE_PENCIL_TIME_MODE_CHAIN: Self = Self((4) as i32);
}
impl core::ops::BitOr for GreasePencilTimeModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTimeModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTimeModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTimeModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTimeModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTimeModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilTimeModifierSegmentMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTimeModifierSegmentMode(pub i32);
impl GreasePencilTimeModifierSegmentMode {
    pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_NORMAL: Self = Self((0) as i32);
    pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_REVERSE: Self = Self((1) as i32);
    pub const MOD_GREASE_PENCIL_TIME_SEG_MODE_PINGPONG: Self = Self((2) as i32);
}
impl core::ops::BitOr for GreasePencilTimeModifierSegmentMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTimeModifierSegmentMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTimeModifierSegmentMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTimeModifierSegmentMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTimeModifierSegmentMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTimeModifierSegmentMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilTimeModifierSegment`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilTimeModifierSegment {
    pub name: [u8; 64],
    pub segment_start: i32,
    pub segment_end: i32,
    pub segment_mode: GreasePencilTimeModifierSegmentMode,
    pub segment_repeat: i32,
}
impl Default for GreasePencilTimeModifierSegment {
    fn default() -> Self {
        Self {
            name: dna_char_array::<64>(b"Segment"),
            segment_start: (1) as i32,
            segment_end: (2) as i32,
            segment_mode: GreasePencilTimeModifierSegmentMode((GreasePencilTimeModifierSegmentMode::MOD_GREASE_PENCIL_TIME_SEG_MODE_NORMAL.0) as i32),
            segment_repeat: (1) as i32,
        }
    }
}

/// DNA struct `GreasePencilTimeModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilTimeModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub flag: GreasePencilTimeModifierFlag,
    pub offset: i32,
    pub frame_scale: f32,
    pub mode: GreasePencilTimeModifierMode,
    pub sfra: i32,
    pub efra: i32,
    pub segments_array: Option<Box<GreasePencilTimeModifierSegment>>,
    pub segments_num: i32,
    pub segment_active_index: i32,
}
impl Default for GreasePencilTimeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            flag: GreasePencilTimeModifierFlag((GreasePencilTimeModifierFlag::MOD_GREASE_PENCIL_TIME_KEEP_LOOP.0) as i32),
            offset: (1) as i32,
            frame_scale: 1.0,
            mode: GreasePencilTimeModifierMode((GreasePencilTimeModifierMode::MOD_GREASE_PENCIL_TIME_MODE_NORMAL.0) as i32),
            sfra: (1) as i32,
            efra: (250) as i32,
            segments_array: None,
            segments_num: (1) as i32,
            segment_active_index: (0) as i32,
        }
    }
}

/// DNA enum `GreasePencilEnvelopeModifierMode` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilEnvelopeModifierMode(pub i32);
impl GreasePencilEnvelopeModifierMode {
    pub const MOD_GREASE_PENCIL_ENVELOPE_DEFORM: Self = Self((0) as i32);
    pub const MOD_GREASE_PENCIL_ENVELOPE_SEGMENTS: Self = Self((1) as i32);
    pub const MOD_GREASE_PENCIL_ENVELOPE_FILLS: Self = Self((2) as i32);
}
impl core::ops::BitOr for GreasePencilEnvelopeModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilEnvelopeModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilEnvelopeModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilEnvelopeModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilEnvelopeModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilEnvelopeModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilEnvelopeModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilEnvelopeModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub mode: GreasePencilEnvelopeModifierMode,
    pub mat_nr: i32,
    pub thickness: f32,
    pub strength: f32,
    pub skip: i32,
    pub spread: i32,
}
impl Default for GreasePencilEnvelopeModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            mode: GreasePencilEnvelopeModifierMode((GreasePencilEnvelopeModifierMode::MOD_GREASE_PENCIL_ENVELOPE_SEGMENTS.0) as i32),
            mat_nr: (- 1) as i32,
            thickness: 1.0,
            strength: 1.0,
            skip: (0) as i32,
            spread: (10) as i32,
        }
    }
}

/// DNA enum `GreasePencilOutlineModifierFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilOutlineModifierFlag(pub i32);
impl GreasePencilOutlineModifierFlag {
    pub const MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE: Self = Self(((1 << 0)) as i32);
}
impl core::ops::BitOr for GreasePencilOutlineModifierFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilOutlineModifierFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilOutlineModifierFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilOutlineModifierFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilOutlineModifierFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilOutlineModifierFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilOutlineModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilOutlineModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub object: Option<Box<Object>>,
    pub flag: GreasePencilOutlineModifierFlag,
    pub thickness: i32,
    pub sample_length: f32,
    pub subdiv: i32,
    pub outline_material: Option<Box<Material>>,
}
impl Default for GreasePencilOutlineModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            object: None,
            flag: GreasePencilOutlineModifierFlag((GreasePencilOutlineModifierFlag::MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE.0) as i32),
            thickness: (1) as i32,
            sample_length: 0.0,
            subdiv: (3) as i32,
            outline_material: None,
        }
    }
}

/// DNA struct `GreasePencilShrinkwrapModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilShrinkwrapModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub target: Option<Box<Object>>,
    pub aux_target: Option<Box<Object>>,
    pub keep_dist: f32,
    pub shrink_type: i16,
    pub shrink_opts: i8,
    pub shrink_mode: i8,
    pub proj_limit: f32,
    pub proj_axis: i8,
    pub subsurf_levels: i8,
    pub _pad: [u8; 2],
    pub smooth_factor: f32,
    pub smooth_step: i32,
    pub cache_data: Option<Box<ShrinkwrapTreeData>>,
}
impl Default for GreasePencilShrinkwrapModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            target: None,
            aux_target: None,
            keep_dist: 0.05,
            shrink_type: (MOD_SHRINKWRAP_NEAREST_SURFACE) as i16,
            shrink_opts: (MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR) as i8,
            shrink_mode: (MOD_SHRINKWRAP_ON_SURFACE) as i8,
            proj_limit: 0.0,
            proj_axis: (MOD_SHRINKWRAP_PROJECT_OVER_NORMAL) as i8,
            subsurf_levels: (0) as i8,
            _pad: [0; 2],
            smooth_factor: 0.05,
            smooth_step: (1) as i32,
            cache_data: None,
        }
    }
}

/// DNA enum `GreasePencilBuildMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilBuildMode(pub i16);
impl GreasePencilBuildMode {
    pub const MOD_GREASE_PENCIL_BUILD_MODE_SEQUENTIAL: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_MODE_CONCURRENT: Self = Self((1) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_MODE_ADDITIVE: Self = Self((2) as i16);
}
impl core::ops::BitOr for GreasePencilBuildMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilBuildMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilBuildMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilBuildMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilBuildMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilBuildMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilBuildTransition` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilBuildTransition(pub i16);
impl GreasePencilBuildTransition {
    pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_GROW: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_SHRINK: Self = Self((1) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_TRANSITION_VANISH: Self = Self((2) as i16);
}
impl core::ops::BitOr for GreasePencilBuildTransition { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilBuildTransition { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilBuildTransition { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilBuildTransition { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilBuildTransition { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilBuildTransition { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilBuildTimeAlignment` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilBuildTimeAlignment(pub i16);
impl GreasePencilBuildTimeAlignment {
    pub const MOD_GREASE_PENCIL_BUILD_TIMEALIGN_START: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_TIMEALIGN_END: Self = Self((1) as i16);
}
impl core::ops::BitOr for GreasePencilBuildTimeAlignment { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilBuildTimeAlignment { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilBuildTimeAlignment { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilBuildTimeAlignment { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilBuildTimeAlignment { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilBuildTimeAlignment { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilBuildTimeMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilBuildTimeMode(pub i16);
impl GreasePencilBuildTimeMode {
    pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_FRAMES: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_PERCENTAGE: Self = Self((1) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_TIMEMODE_DRAWSPEED: Self = Self((2) as i16);
}
impl core::ops::BitOr for GreasePencilBuildTimeMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilBuildTimeMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilBuildTimeMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilBuildTimeMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilBuildTimeMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilBuildTimeMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilBuildFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilBuildFlag(pub i16);
impl GreasePencilBuildFlag {
    pub const MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME: Self = Self(((1 << 0)) as i16);
    pub const MOD_GREASE_PENCIL_BUILD_USE_FADING: Self = Self(((1 << 14)) as i16);
}
impl core::ops::BitOr for GreasePencilBuildFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilBuildFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilBuildFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilBuildFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilBuildFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilBuildFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilBuildModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilBuildModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub start_frame: f32,
    pub end_frame: f32,
    pub start_delay: f32,
    pub length: f32,
    pub flag: GreasePencilBuildFlag,
    pub mode: GreasePencilBuildMode,
    pub transition: GreasePencilBuildTransition,
    pub time_alignment: GreasePencilBuildTimeAlignment,
    pub speed_fac: f32,
    pub speed_maxgap: f32,
    pub time_mode: GreasePencilBuildTimeMode,
    pub _pad: [u8; 6],
    pub object: Option<Box<Object>>,
    pub percentage_fac: f32,
    pub fade_fac: f32,
    pub target_vgname: [u8; 64],
    pub fade_opacity_strength: f32,
    pub fade_thickness_strength: f32,
}
impl Default for GreasePencilBuildModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            start_frame: 1.0,
            end_frame: 125.0,
            start_delay: 0.0,
            length: 100.0,
            flag: GreasePencilBuildFlag(0),
            mode: GreasePencilBuildMode((GreasePencilBuildMode::MOD_GREASE_PENCIL_BUILD_MODE_SEQUENTIAL.0) as i16),
            transition: GreasePencilBuildTransition((GreasePencilBuildTransition::MOD_GREASE_PENCIL_BUILD_TRANSITION_GROW.0) as i16),
            time_alignment: GreasePencilBuildTimeAlignment((GreasePencilBuildTimeAlignment::MOD_GREASE_PENCIL_BUILD_TIMEALIGN_START.0) as i16),
            speed_fac: 1.2,
            speed_maxgap: 0.5,
            time_mode: GreasePencilBuildTimeMode((GreasePencilBuildTimeMode::MOD_GREASE_PENCIL_BUILD_TIMEMODE_FRAMES.0) as i16),
            _pad: [0; 6],
            object: None,
            percentage_fac: 0.0,
            fade_fac: 0.0,
            target_vgname: dna_char_array::<64>(b""),
            fade_opacity_strength: 0.0,
            fade_thickness_strength: 0.0,
        }
    }
}

/// DNA enum `GreasePencilSimplifyModifierMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilSimplifyModifierMode(pub i16);
impl GreasePencilSimplifyModifierMode {
    pub const MOD_GREASE_PENCIL_SIMPLIFY_FIXED: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_SIMPLIFY_ADAPTIVE: Self = Self((1) as i16);
    pub const MOD_GREASE_PENCIL_SIMPLIFY_SAMPLE: Self = Self((2) as i16);
    pub const MOD_GREASE_PENCIL_SIMPLIFY_MERGE: Self = Self((3) as i16);
}
impl core::ops::BitOr for GreasePencilSimplifyModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilSimplifyModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilSimplifyModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilSimplifyModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilSimplifyModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilSimplifyModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilSimplifyModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilSimplifyModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub mode: GreasePencilSimplifyModifierMode,
    pub _pad: [u8; 4],
    pub step: i16,
    pub factor: f32,
    pub length: f32,
    pub sharp_threshold: f32,
    pub distance: f32,
}
impl Default for GreasePencilSimplifyModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            mode: GreasePencilSimplifyModifierMode((GreasePencilSimplifyModifierMode::MOD_GREASE_PENCIL_SIMPLIFY_FIXED.0) as i16),
            _pad: [0; 4],
            step: (1) as i16,
            factor: 0.0,
            length: 0.1,
            sharp_threshold: 0.0,
            distance: 0.1,
        }
    }
}

/// DNA enum `GreasePencilTextureModifierFit` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTextureModifierFit(pub i16);
impl GreasePencilTextureModifierFit {
    pub const MOD_GREASE_PENCIL_TEXTURE_FIT_STROKE: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_TEXTURE_CONSTANT_LENGTH: Self = Self((1) as i16);
}
impl core::ops::BitOr for GreasePencilTextureModifierFit { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTextureModifierFit { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTextureModifierFit { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTextureModifierFit { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTextureModifierFit { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTextureModifierFit { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `GreasePencilTextureModifierMode` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct GreasePencilTextureModifierMode(pub i16);
impl GreasePencilTextureModifierMode {
    pub const MOD_GREASE_PENCIL_TEXTURE_STROKE: Self = Self((0) as i16);
    pub const MOD_GREASE_PENCIL_TEXTURE_FILL: Self = Self((1) as i16);
    pub const MOD_GREASE_PENCIL_TEXTURE_STROKE_AND_FILL: Self = Self((2) as i16);
}
impl core::ops::BitOr for GreasePencilTextureModifierMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for GreasePencilTextureModifierMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for GreasePencilTextureModifierMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for GreasePencilTextureModifierMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for GreasePencilTextureModifierMode { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for GreasePencilTextureModifierMode { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `GreasePencilTextureModifierData`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct GreasePencilTextureModifierData {
    pub modifier: ModifierData,
    pub influence: GreasePencilModifierInfluenceData,
    pub uv_offset: f32,
    pub uv_scale: f32,
    pub fill_rotation: f32,
    pub fill_offset: [f32; 2],
    pub fill_scale: f32,
    pub layer_pass: i32,
    pub fit_method: GreasePencilTextureModifierFit,
    pub mode: GreasePencilTextureModifierMode,
    pub alignment_rotation: f32,
    pub _pad: [u8; 4],
}
impl Default for GreasePencilTextureModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            influence: Default::default(),
            uv_offset: 0.0,
            uv_scale: 1.0,
            fill_rotation: 0.0,
            fill_offset: [0.0, 0.0],
            fill_scale: 1.0,
            layer_pass: (0) as i32,
            fit_method: GreasePencilTextureModifierFit((GreasePencilTextureModifierFit::MOD_GREASE_PENCIL_TEXTURE_CONSTANT_LENGTH.0) as i16),
            mode: GreasePencilTextureModifierMode((GreasePencilTextureModifierMode::MOD_GREASE_PENCIL_TEXTURE_STROKE.0) as i16),
            alignment_rotation: 0.0,
            _pad: [0; 4],
        }
    }
}

// Neighbour constants duplicated locally with their verified values.
/// From eArmature_DeformFlag in DNA_armature_types.h.
pub const ARM_DEF_VGROUP: i32 = 1;
/// From eCDTMixMode in DNA_modifier_enums.h.
pub const CDT_MIX_TRANSFER: i32 = 0;
/// From eDTLayersSrc in DNA_modifier_enums.h.
pub const DT_LAYERS_ALL_SRC: i32 = -2;
/// From eDTLayersDst in DNA_modifier_enums.h.
pub const DT_LAYERS_NAME_DST: i32 = -2;
/// From eLengthGpencil_Flag in DNA_modifier_enums.h.
pub const GP_LENGTH_USE_CURVATURE: i32 = 16;
/// From eNoiseGpencil_Flag in DNA_modifier_enums.h.
pub const GP_NOISE_FULL_STROKE: i32 = 16;
/// From eNoiseGpencil_Flag in DNA_modifier_enums.h.
pub const GP_NOISE_USE_RANDOM: i32 = 1;
/// From eLineartMainFlags in DNA_lineart_types.h.
pub const MOD_LINEART_ALLOW_CLIPPING_BOUNDARIES: i32 = 16;
/// From eLineartMainFlags in DNA_lineart_types.h.
pub const MOD_LINEART_ALLOW_DUPLI_OBJECTS: i32 = 4;
/// From #define in DNA_lineart_types.h.
pub const MOD_LINEART_EDGE_FLAG_INIT_TYPE: i32 = 55;
/// From eLineartMainFlags in DNA_lineart_types.h.
pub const MOD_LINEART_FILTER_FACE_MARK_KEEP_CONTOUR: i32 = 262144;
/// From eLineartMainFlags in DNA_lineart_types.h.
pub const MOD_LINEART_MATCH_OUTPUT_VGROUP: i32 = 256;
/// From eLineartMainFlags in DNA_lineart_types.h.
pub const MOD_LINEART_USE_CREASE_ON_SHARP_EDGES: i32 = 65536;
/// From eShrinkwrap_Type in DNA_modifier_enums.h.
pub const MOD_SHRINKWRAP_NEAREST_SURFACE: i32 = 0;
/// From eShrinkwrap_Mode in DNA_modifier_enums.h.
pub const MOD_SHRINKWRAP_ON_SURFACE: i32 = 0;
/// From eShrinkwrap_Opts in DNA_modifier_enums.h.
pub const MOD_SHRINKWRAP_PROJECT_ALLOW_POS_DIR: i32 = 1;
/// From eShrinkwrap_ProjAxis in DNA_modifier_enums.h.
pub const MOD_SHRINKWRAP_PROJECT_OVER_NORMAL: i32 = 0;
/// From eMRemapMode in DNA_modifier_enums.h.
pub const MREMAP_MODE_EDGE_NEAREST: i32 = 33554720;
/// From eMRemapMode in DNA_modifier_enums.h.
pub const MREMAP_MODE_LOOP_NEAREST_POLYNOR: i32 = 67108866;
/// From eMRemapMode in DNA_modifier_enums.h.
pub const MREMAP_MODE_POLY_NEAREST: i32 = 134218112;
/// From eMRemapMode in DNA_modifier_enums.h.
pub const MREMAP_MODE_VERT_NEAREST: i32 = 16777488;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = ModifierData::default();
        let _ = MappingInfoModifierData::default();
        let _ = SubsurfModifierData::default();
        let _ = LatticeModifierData::default();
        let _ = CurveModifierData::default();
        let _ = BuildModifierData::default();
        let _ = MaskModifierData::default();
        let _ = ArrayModifierData::default();
        let _ = MirrorModifierData::default();
        let _ = EdgeSplitModifierData::default();
        let _ = BevelModifierData::default();
        let _ = FluidModifierData::default();
        let _ = DisplaceModifierData::default();
        let _ = UVProjectModifierData::default();
        let _ = DecimateModifierData::default();
        let _ = SmoothModifierData::default();
        let _ = CastModifierData::default();
        let _ = WaveModifierData::default();
        let _ = ArmatureModifierData::default();
        let _ = HookModifierData::default();
        let _ = SoftbodyModifierData::default();
        let _ = ClothModifierData::default();
        let _ = CollisionModifierData::default();
        let _ = SurfaceModifierData_Runtime::default();
        let _ = SurfaceModifierData::default();
        let _ = BooleanModifierData::default();
        let _ = MDefInfluence::default();
        let _ = MDefCell::default();
        let _ = MeshDeformModifierData::default();
        let _ = ParticleSystemModifierData::default();
        let _ = ParticleInstanceModifierData::default();
        let _ = ExplodeModifierData::default();
        let _ = MultiresModifierData::default();
        let _ = FluidsimModifierData::default();
        let _ = SmokeModifierData::default();
        let _ = ShrinkwrapModifierData::default();
        let _ = SimpleDeformModifierData::default();
        let _ = ShapeKeyModifierData::default();
        let _ = SolidifyModifierData::default();
        let _ = ScrewModifierData::default();
        let _ = OceanModifierData::default();
        let _ = WarpModifierData::default();
        let _ = WeightVGEditModifierData::default();
        let _ = WeightVGMixModifierData::default();
        let _ = WeightVGProximityModifierData::default();
        let _ = DynamicPaintModifierData::default();
        let _ = RemeshModifierData::default();
        let _ = SkinModifierData::default();
        let _ = TriangulateModifierData::default();
        let _ = LaplacianSmoothModifierData::default();
        let _ = CorrectiveSmoothDeltaCache::default();
        let _ = CorrectiveSmoothModifierData::default();
        let _ = UVWarpModifierData::default();
        let _ = MeshCacheModifierData::default();
        let _ = LaplacianDeformModifierData::default();
        let _ = WireframeModifierData::default();
        let _ = WeldModifierData::default();
        let _ = DataTransferModifierData::default();
        let _ = NormalEditModifierData::default();
        let _ = MeshSeqCacheModifierData::default();
        let _ = SDefBind::default();
        let _ = SDefVert::default();
        let _ = SurfaceDeformModifierData::default();
        let _ = WeightedNormalModifierData::default();
        let _ = NodesModifierSettings::default();
        let _ = NodesModifierDataBlock::default();
        let _ = NodesModifierBakeFile::default();
        let _ = NodesModifierPackedBake::default();
        let _ = NodesModifierBake::default();
        let _ = NodesModifierData::default();
        let _ = MeshToVolumeModifierData::default();
        let _ = VolumeDisplaceModifierData::default();
        let _ = VolumeToMeshModifierData::default();
        let _ = GreasePencilModifierInfluenceData::default();
        let _ = GreasePencilOpacityModifierData::default();
        let _ = GreasePencilSubdivModifierData::default();
        let _ = GreasePencilColorModifierData::default();
        let _ = GreasePencilTintModifierData::default();
        let _ = GreasePencilSmoothModifierData::default();
        let _ = GreasePencilOffsetModifierData::default();
        let _ = GreasePencilNoiseModifierData::default();
        let _ = GreasePencilMirrorModifierData::default();
        let _ = GreasePencilThickModifierData::default();
        let _ = GreasePencilLatticeModifierData::default();
        let _ = GreasePencilDashModifierSegment::default();
        let _ = GreasePencilDashModifierData::default();
        let _ = GreasePencilMultiModifierData::default();
        let _ = GreasePencilLengthModifierData::default();
        let _ = GreasePencilWeightAngleModifierData::default();
        let _ = GreasePencilArrayModifierData::default();
        let _ = GreasePencilWeightProximityModifierData::default();
        let _ = GreasePencilHookModifierData::default();
        let _ = GreasePencilLineartModifierData::default();
        let _ = GreasePencilArmatureModifierData::default();
        let _ = GreasePencilTimeModifierSegment::default();
        let _ = GreasePencilTimeModifierData::default();
        let _ = GreasePencilEnvelopeModifierData::default();
        let _ = GreasePencilOutlineModifierData::default();
        let _ = GreasePencilShrinkwrapModifierData::default();
        let _ = GreasePencilBuildModifierData::default();
        let _ = GreasePencilSimplifyModifierData::default();
        let _ = GreasePencilTextureModifierData::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(ModifierType::eModifierType_None.0, 0 as i32);
        assert_eq!(ModifierType::eModifierType_Subsurf.0, 1 as i32);
        assert_eq!(ModifierType::eModifierType_Lattice.0, 2 as i32);
        assert_eq!(ModifierMode::eModifierMode_Realtime.0, 1 as u32);
        assert_eq!(ModifierMode::eModifierMode_Render.0, 2 as u32);
        assert_eq!(ModifierMode::eModifierMode_Editmode.0, 4 as u32);
        assert_eq!(ModifierFlag::eModifierFlag_OverrideLibrary_Local.0, 1 as i16);
        assert_eq!(ModifierFlag::eModifierFlag_SharedCaches.0, 2 as i16);
        assert_eq!(ModifierFlag::eModifierFlag_Active.0, 4 as i16);
        assert_eq!(SubsurfModifierFlag::eSubsurfModifierFlag_Incremental.0, 1 as i16);
        assert_eq!(SubsurfModifierFlag::eSubsurfModifierFlag_DebugIncr.0, 2 as i16);
        assert_eq!(SubsurfModifierFlag::eSubsurfModifierFlag_ControlEdges.0, 4 as i16);
        assert_eq!(eSubsurfAdaptiveSpace::SUBSURF_ADAPTIVE_SPACE_PIXEL.0, 0 as i16);
        assert_eq!(eSubsurfAdaptiveSpace::SUBSURF_ADAPTIVE_SPACE_OBJECT.0, 1 as i16);
        assert_eq!(eSubsurfModifierType::SUBSURF_TYPE_CATMULL_CLARK.0, 0 as i16);
        assert_eq!(eSubsurfModifierType::SUBSURF_TYPE_SIMPLE.0, 1 as i16);
        assert_eq!(eSubsurfUVSmooth::SUBSURF_UV_SMOOTH_NONE.0, 0 as i16);
        assert_eq!(eSubsurfUVSmooth::SUBSURF_UV_SMOOTH_PRESERVE_CORNERS.0, 1 as i16);
        assert_eq!(eSubsurfUVSmooth::SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS.0, 2 as i16);
        assert_eq!(eSubsurfBoundarySmooth::SUBSURF_BOUNDARY_SMOOTH_ALL.0, 0 as i16);
        assert_eq!(eSubsurfBoundarySmooth::SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS.0, 1 as i16);
        assert_eq!(LatticeModifierFlag::MOD_LATTICE_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(CurveModifierFlag::MOD_CURVE_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(CurveModifierDefaultAxis::MOD_CURVE_POSX.0, 1 as i16);
        assert_eq!(CurveModifierDefaultAxis::MOD_CURVE_POSY.0, 2 as i16);
        assert_eq!(CurveModifierDefaultAxis::MOD_CURVE_POSZ.0, 3 as i16);
        assert_eq!(BuildModifierFlag::MOD_BUILD_FLAG_RANDOMIZE.0, 1 as i16);
        assert_eq!(BuildModifierFlag::MOD_BUILD_FLAG_REVERSE.0, 2 as i16);
        assert_eq!(MaskModifierMode::MOD_MASK_MODE_VGROUP.0, 0 as i16);
        assert_eq!(MaskModifierMode::MOD_MASK_MODE_ARM.0, 1 as i16);
        assert_eq!(MaskModifierFlag::MOD_MASK_INV.0, 1 as i16);
        assert_eq!(MaskModifierFlag::MOD_MASK_SMOOTH.0, 2 as i16);
        assert_eq!(ArrayModifierFitType::MOD_ARR_FIXEDCOUNT.0, 0 as i32);
        assert_eq!(ArrayModifierFitType::MOD_ARR_FITLENGTH.0, 1 as i32);
        assert_eq!(ArrayModifierFitType::MOD_ARR_FITCURVE.0, 2 as i32);
        assert_eq!(ArrayModifierOffsetType::MOD_ARR_OFF_CONST.0, 1 as i32);
        assert_eq!(ArrayModifierOffsetType::MOD_ARR_OFF_RELATIVE.0, 2 as i32);
        assert_eq!(ArrayModifierOffsetType::MOD_ARR_OFF_OBJ.0, 4 as i32);
        assert_eq!(ArrayModifierFlag::MOD_ARR_MERGE.0, 1 as i32);
        assert_eq!(ArrayModifierFlag::MOD_ARR_MERGEFINAL.0, 2 as i32);
        assert_eq!(MirrorModifierFlag::MOD_MIR_CLIPPING.0, 1 as i16);
        assert_eq!(MirrorModifierFlag::MOD_MIR_MIRROR_U.0, 2 as i16);
        assert_eq!(MirrorModifierFlag::MOD_MIR_MIRROR_V.0, 4 as i16);
        assert_eq!(EdgeSplitModifierFlag::MOD_EDGESPLIT_FROMANGLE.0, 2 as i32);
        assert_eq!(EdgeSplitModifierFlag::MOD_EDGESPLIT_FROMFLAG.0, 4 as i32);
        assert_eq!(BevelModifierFlag::MOD_BEVEL_VERT_DEPRECATED.0, 2 as i16);
        assert_eq!(BevelModifierFlag::MOD_BEVEL_INVERT_VGROUP.0, 4 as i16);
        assert_eq!(BevelModifierFlag::MOD_BEVEL_ANGLE.0, 8 as i16);
        assert_eq!(BevelModifierValFlag::MOD_BEVEL_AMT_OFFSET.0, 0 as i16);
        assert_eq!(BevelModifierValFlag::MOD_BEVEL_AMT_WIDTH.0, 1 as i16);
        assert_eq!(BevelModifierValFlag::MOD_BEVEL_AMT_DEPTH.0, 2 as i16);
        assert_eq!(BevelModifierProfileType::MOD_BEVEL_PROFILE_SUPERELLIPSE.0, 0 as i16);
        assert_eq!(BevelModifierProfileType::MOD_BEVEL_PROFILE_CUSTOM.0, 1 as i16);
        assert_eq!(BevelModifierEdgeFlag::MOD_BEVEL_MARK_SEAM.0, 1 as i16);
        assert_eq!(BevelModifierEdgeFlag::MOD_BEVEL_MARK_SHARP.0, 2 as i16);
        assert_eq!(BevelModifierFaceStrengthMode::MOD_BEVEL_FACE_STRENGTH_NONE.0, 0 as i16);
        assert_eq!(BevelModifierFaceStrengthMode::MOD_BEVEL_FACE_STRENGTH_NEW.0, 1 as i16);
        assert_eq!(BevelModifierFaceStrengthMode::MOD_BEVEL_FACE_STRENGTH_AFFECTED.0, 2 as i16);
        assert_eq!(BevelModifierMiter::MOD_BEVEL_MITER_SHARP.0, 0 as i16);
        assert_eq!(BevelModifierMiter::MOD_BEVEL_MITER_PATCH.0, 1 as i16);
        assert_eq!(BevelModifierMiter::MOD_BEVEL_MITER_ARC.0, 2 as i16);
        assert_eq!(BevelModifierVMeshMethod::MOD_BEVEL_VMESH_ADJ.0, 0 as i16);
        assert_eq!(BevelModifierVMeshMethod::MOD_BEVEL_VMESH_CUTOFF.0, 1 as i16);
        assert_eq!(BevelModifierAffectType::MOD_BEVEL_AFFECT_VERTICES.0, 0 as i8);
        assert_eq!(BevelModifierAffectType::MOD_BEVEL_AFFECT_EDGES.0, 1 as i8);
        assert_eq!(FluidModifierType::MOD_FLUID_TYPE_DOMAIN.0, 1 as i32);
        assert_eq!(FluidModifierType::MOD_FLUID_TYPE_FLOW.0, 2 as i32);
        assert_eq!(FluidModifierType::MOD_FLUID_TYPE_EFFEC.0, 4 as i32);
        assert_eq!(DisplaceModifierFlag::MOD_DISP_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(DisplaceModifierDirection::MOD_DISP_DIR_X.0, 0 as i32);
        assert_eq!(DisplaceModifierDirection::MOD_DISP_DIR_Y.0, 1 as i32);
        assert_eq!(DisplaceModifierDirection::MOD_DISP_DIR_Z.0, 2 as i32);
        assert_eq!(DisplaceModifierTexMapping::MOD_DISP_MAP_LOCAL.0, 0 as i32);
        assert_eq!(DisplaceModifierTexMapping::MOD_DISP_MAP_GLOBAL.0, 1 as i32);
        assert_eq!(DisplaceModifierTexMapping::MOD_DISP_MAP_OBJECT.0, 2 as i32);
        assert_eq!(DisplaceModifierSpace::MOD_DISP_SPACE_LOCAL.0, 0 as i32);
        assert_eq!(DisplaceModifierSpace::MOD_DISP_SPACE_GLOBAL.0, 1 as i32);
        assert_eq!(DecimateModifierFlag::MOD_DECIM_FLAG_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(DecimateModifierFlag::MOD_DECIM_FLAG_TRIANGULATE.0, 2 as i16);
        assert_eq!(DecimateModifierFlag::MOD_DECIM_FLAG_ALL_BOUNDARY_VERTS.0, 4 as i16);
        assert_eq!(DecimateModifierMode::MOD_DECIM_MODE_COLLAPSE.0, 0 as i16);
        assert_eq!(DecimateModifierMode::MOD_DECIM_MODE_UNSUBDIV.0, 1 as i16);
        assert_eq!(DecimateModifierMode::MOD_DECIM_MODE_DISSOLVE.0, 2 as i16);
        assert_eq!(SmoothModifierFlag::MOD_SMOOTH_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(SmoothModifierFlag::MOD_SMOOTH_X.0, 2 as i16);
        assert_eq!(SmoothModifierFlag::MOD_SMOOTH_Y.0, 4 as i16);
        assert_eq!(CastModifierFlag::MOD_CAST_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(CastModifierFlag::MOD_CAST_X.0, 2 as i16);
        assert_eq!(CastModifierFlag::MOD_CAST_Y.0, 4 as i16);
        assert_eq!(CastModifierType::MOD_CAST_TYPE_SPHERE.0, 0 as i16);
        assert_eq!(CastModifierType::MOD_CAST_TYPE_CYLINDER.0, 1 as i16);
        assert_eq!(CastModifierType::MOD_CAST_TYPE_CUBOID.0, 2 as i16);
        assert_eq!(WaveModifierFlag::MOD_WAVE_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(WaveModifierFlag::MOD_WAVE_X.0, 2 as i16);
        assert_eq!(WaveModifierFlag::MOD_WAVE_Y.0, 4 as i16);
        assert_eq!(HookModifierFlag::MOD_HOOK_UNIFORM_SPACE.0, 1 as i8);
        assert_eq!(HookModifierFlag::MOD_HOOK_INVERT_VGROUP.0, 2 as i8);
        assert_eq!(HookModifierFalloff::eHook_Falloff_None.0, 0 as i8);
        assert_eq!(HookModifierFalloff::eHook_Falloff_Curve.0, 1 as i8);
        assert_eq!(HookModifierFalloff::eHook_Falloff_Sharp.0, 2 as i8);
        assert_eq!(BooleanModifierMaterialMode::eBooleanModifierMaterialMode_Index.0, 0 as i8);
        assert_eq!(BooleanModifierMaterialMode::eBooleanModifierMaterialMode_Transfer.0, 1 as i8);
        assert_eq!(BooleanModifierOp::eBooleanModifierOp_Intersect.0, 0 as i8);
        assert_eq!(BooleanModifierOp::eBooleanModifierOp_Union.0, 1 as i8);
        assert_eq!(BooleanModifierOp::eBooleanModifierOp_Difference.0, 2 as i8);
        assert_eq!(BooleanModifierSolver::eBooleanModifierSolver_Float.0, 0 as i8);
        assert_eq!(BooleanModifierSolver::eBooleanModifierSolver_Mesh_Arr.0, 1 as i8);
        assert_eq!(BooleanModifierSolver::eBooleanModifierSolver_Manifold.0, 2 as i8);
        assert_eq!(BooleanModifierFlag::eBooleanModifierFlag_Self.0, 1 as i8);
        assert_eq!(BooleanModifierFlag::eBooleanModifierFlag_Object.0, 2 as i8);
        assert_eq!(BooleanModifierFlag::eBooleanModifierFlag_Collection.0, 4 as i8);
        assert_eq!(BooleanModifierBMeshFlag::eBooleanModifierBMeshFlag_BMesh_Separate.0, 1 as i8);
        assert_eq!(BooleanModifierBMeshFlag::eBooleanModifierBMeshFlag_BMesh_NoDissolve.0, 2 as i8);
        assert_eq!(BooleanModifierBMeshFlag::eBooleanModifierBMeshFlag_BMesh_NoConnectRegions.0, 4 as i8);
        assert_eq!(MeshDeformModifierFlag::MOD_MDEF_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(MeshDeformModifierFlag::MOD_MDEF_DYNAMIC_BIND.0, 2 as i16);
        assert_eq!(ParticleSystemModifierFlag::eParticleSystemFlag_Pars.0, 1 as i16);
        assert_eq!(ParticleSystemModifierFlag::eParticleSystemFlag_psys_updated.0, 2 as i16);
        assert_eq!(ParticleSystemModifierFlag::eParticleSystemFlag_file_loaded.0, 4 as i16);
        assert_eq!(ParticleInstanceModifierFlag::eParticleInstanceFlag_Parents.0, 1 as i16);
        assert_eq!(ParticleInstanceModifierFlag::eParticleInstanceFlag_Children.0, 2 as i16);
        assert_eq!(ParticleInstanceModifierFlag::eParticleInstanceFlag_Path.0, 4 as i16);
        assert_eq!(ParticleInstanceModifierSpace::eParticleInstanceSpace_World.0, 0 as i16);
        assert_eq!(ParticleInstanceModifierSpace::eParticleInstanceSpace_Local.0, 1 as i16);
        assert_eq!(ExplodeModifierFlag::eExplodeFlag_CalcFaces.0, 1 as i16);
        assert_eq!(ExplodeModifierFlag::eExplodeFlag_PaSize.0, 2 as i16);
        assert_eq!(ExplodeModifierFlag::eExplodeFlag_EdgeCut.0, 4 as i16);
        assert_eq!(MultiresModifierFlag::eMultiresModifierFlag_ControlEdges.0, 1 as i8);
        assert_eq!(MultiresModifierFlag::eMultiresModifierFlag_PlainUv_DEPRECATED.0, 2 as i8);
        assert_eq!(MultiresModifierFlag::eMultiresModifierFlag_UseCrease.0, 4 as i8);
        assert_eq!(SimpleDeformModifierFlag::MOD_SIMPLEDEFORM_FLAG_INVERT_VGROUP.0, 1 as i8);
        assert_eq!(SimpleDeformModifierMode::MOD_SIMPLEDEFORM_MODE_TWIST.0, 1 as i8);
        assert_eq!(SimpleDeformModifierMode::MOD_SIMPLEDEFORM_MODE_BEND.0, 2 as i8);
        assert_eq!(SimpleDeformModifierMode::MOD_SIMPLEDEFORM_MODE_TAPER.0, 3 as i8);
        assert_eq!(SimpleDeformModifierLockAxis::MOD_SIMPLEDEFORM_LOCK_AXIS_X.0, 1 as i8);
        assert_eq!(SimpleDeformModifierLockAxis::MOD_SIMPLEDEFORM_LOCK_AXIS_Y.0, 2 as i8);
        assert_eq!(SimpleDeformModifierLockAxis::MOD_SIMPLEDEFORM_LOCK_AXIS_Z.0, 4 as i8);
        assert_eq!(SolidifyModifierFlag::MOD_SOLIDIFY_RIM.0, 1 as i32);
        assert_eq!(SolidifyModifierFlag::MOD_SOLIDIFY_EVEN.0, 2 as i32);
        assert_eq!(SolidifyModifierFlag::MOD_SOLIDIFY_NORMAL_CALC.0, 4 as i32);
        assert_eq!(SolidifyModifierMode::MOD_SOLIDIFY_MODE_EXTRUDE.0, 0 as i8);
        assert_eq!(SolidifyModifierMode::MOD_SOLIDIFY_MODE_NONMANIFOLD.0, 1 as i8);
        assert_eq!(SolidifyModifierNonManifoldOffsetMode::MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_FIXED.0, 0 as i8);
        assert_eq!(SolidifyModifierNonManifoldOffsetMode::MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_EVEN.0, 1 as i8);
        assert_eq!(SolidifyModifierNonManifoldOffsetMode::MOD_SOLIDIFY_NONMANIFOLD_OFFSET_MODE_CONSTRAINTS.0, 2 as i8);
        assert_eq!(SolidifyModifierNonManifoldBoundaryMode::MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_NONE.0, 0 as i8);
        assert_eq!(SolidifyModifierNonManifoldBoundaryMode::MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_ROUND.0, 1 as i8);
        assert_eq!(SolidifyModifierNonManifoldBoundaryMode::MOD_SOLIDIFY_NONMANIFOLD_BOUNDARY_MODE_FLAT.0, 2 as i8);
        assert_eq!(ScrewModifierFlag::MOD_SCREW_NORMAL_FLIP.0, 1 as i16);
        assert_eq!(ScrewModifierFlag::MOD_SCREW_NORMAL_CALC.0, 2 as i16);
        assert_eq!(ScrewModifierFlag::MOD_SCREW_OBJECT_OFFSET.0, 4 as i16);
        assert_eq!(OceanModifierGeometryMode::MOD_OCEAN_GEOM_GENERATE.0, 0 as i8);
        assert_eq!(OceanModifierGeometryMode::MOD_OCEAN_GEOM_DISPLACE.0, 1 as i8);
        assert_eq!(OceanModifierGeometryMode::MOD_OCEAN_GEOM_SIM_ONLY.0, 2 as i8);
        assert_eq!(OceanModifierSpectrum::MOD_OCEAN_SPECTRUM_PHILLIPS.0, 0 as i32);
        assert_eq!(OceanModifierSpectrum::MOD_OCEAN_SPECTRUM_PIERSON_MOSKOWITZ.0, 1 as i32);
        assert_eq!(OceanModifierSpectrum::MOD_OCEAN_SPECTRUM_JONSWAP.0, 2 as i32);
        assert_eq!(OceanModifierFlag::MOD_OCEAN_GENERATE_FOAM.0, 1 as i8);
        assert_eq!(OceanModifierFlag::MOD_OCEAN_GENERATE_NORMALS.0, 2 as i8);
        assert_eq!(OceanModifierFlag::MOD_OCEAN_GENERATE_SPRAY.0, 4 as i8);
        assert_eq!(WarpModifierFlag::MOD_WARP_VOLUME_PRESERVE.0, 1 as i8);
        assert_eq!(WarpModifierFlag::MOD_WARP_INVERT_VGROUP.0, 2 as i8);
        assert_eq!(WarpModifierFalloff::eWarp_Falloff_None.0, 0 as i8);
        assert_eq!(WarpModifierFalloff::eWarp_Falloff_Curve.0, 1 as i8);
        assert_eq!(WarpModifierFalloff::eWarp_Falloff_Sharp.0, 2 as i8);
        assert_eq!(WeightVGEditModifierEditFlags::MOD_WVG_EDIT_WEIGHTS_NORMALIZE.0, 1 as i16);
        assert_eq!(WeightVGEditModifierEditFlags::MOD_WVG_INVERT_FALLOFF.0, 2 as i16);
        assert_eq!(WeightVGEditModifierEditFlags::MOD_WVG_EDIT_INVERT_VGROUP_MASK.0, 4 as i16);
        assert_eq!(WeightVGMixModifierMixMode::MOD_WVG_MIX_SET.0, 1 as i8);
        assert_eq!(WeightVGMixModifierMixMode::MOD_WVG_MIX_ADD.0, 2 as i8);
        assert_eq!(WeightVGMixModifierMixMode::MOD_WVG_MIX_SUB.0, 3 as i8);
        assert_eq!(WeightVGMixModifierMixSet::MOD_WVG_SET_ALL.0, 1 as i8);
        assert_eq!(WeightVGMixModifierMixSet::MOD_WVG_SET_A.0, 2 as i8);
        assert_eq!(WeightVGMixModifierMixSet::MOD_WVG_SET_B.0, 3 as i8);
        assert_eq!(WeightVGMixModifierFlag::MOD_WVG_MIX_INVERT_VGROUP_MASK.0, 1 as i8);
        assert_eq!(WeightVGMixModifierFlag::MOD_WVG_MIX_WEIGHTS_NORMALIZE.0, 2 as i8);
        assert_eq!(WeightVGMixModifierFlag::MOD_WVG_MIX_INVERT_VGROUP_A.0, 4 as i8);
        assert_eq!(GreasePencilWeightProximityFlag::MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT.0, 1 as i32);
        assert_eq!(GreasePencilWeightProximityFlag::MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA.0, 2 as i32);
        assert_eq!(WeightVGProximityModifierProximityMode::MOD_WVG_PROXIMITY_OBJECT.0, 1 as i32);
        assert_eq!(WeightVGProximityModifierProximityMode::MOD_WVG_PROXIMITY_GEOMETRY.0, 2 as i32);
        assert_eq!(WeightVGProximityModifierFlag::MOD_WVG_PROXIMITY_GEOM_VERTS.0, 1 as i32);
        assert_eq!(WeightVGProximityModifierFlag::MOD_WVG_PROXIMITY_GEOM_EDGES.0, 2 as i32);
        assert_eq!(WeightVGProximityModifierFlag::MOD_WVG_PROXIMITY_GEOM_FACES.0, 4 as i32);
        assert_eq!(WeightVGProximityFalloff::MOD_WVG_MAPPING_NONE.0, 0 as i16);
        assert_eq!(WeightVGProximityFalloff::MOD_WVG_MAPPING_CURVE.0, 1 as i16);
        assert_eq!(WeightVGProximityFalloff::MOD_WVG_MAPPING_SHARP.0, 2 as i16);
        assert_eq!(WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_INT.0, 1 as i32);
        assert_eq!(WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_RED.0, 2 as i32);
        assert_eq!(WeightVGProximityModifierMaskTexChannel::MOD_WVG_MASK_TEX_USE_GREEN.0, 3 as i32);
        assert_eq!(DynamicPaintModifierType::MOD_DYNAMICPAINT_TYPE_CANVAS.0, 1 as i32);
        assert_eq!(DynamicPaintModifierType::MOD_DYNAMICPAINT_TYPE_BRUSH.0, 2 as i32);
        assert_eq!(eRemeshModifierFlags::MOD_REMESH_FLOOD_FILL.0, 1 as i8);
        assert_eq!(eRemeshModifierFlags::MOD_REMESH_SMOOTH_SHADING.0, 2 as i8);
        assert_eq!(eRemeshModifierMode::MOD_REMESH_CENTROID.0, 0 as i8);
        assert_eq!(eRemeshModifierMode::MOD_REMESH_MASS_POINT.0, 1 as i8);
        assert_eq!(eRemeshModifierMode::MOD_REMESH_SHARP_FEATURES.0, 2 as i8);
        assert_eq!(SkinModifierSymmetryAxis::MOD_SKIN_SYMM_X.0, 1 as i8);
        assert_eq!(SkinModifierSymmetryAxis::MOD_SKIN_SYMM_Y.0, 2 as i8);
        assert_eq!(SkinModifierSymmetryAxis::MOD_SKIN_SYMM_Z.0, 4 as i8);
        assert_eq!(SkinModifierFlag::MOD_SKIN_SMOOTH_SHADING.0, 1 as i8);
        assert_eq!(TriangulateModifierFlag::MOD_TRIANGULATE_BEAUTY.0, 1 as i32);
        assert_eq!(TriangulateModifierFlag::MOD_TRIANGULATE_KEEP_CUSTOMLOOP_NORMALS.0, 2 as i32);
        assert_eq!(TriangulateModifierNgonMethod::MOD_TRIANGULATE_NGON_BEAUTY.0, 0 as i32);
        assert_eq!(TriangulateModifierNgonMethod::MOD_TRIANGULATE_NGON_EARCLIP.0, 1 as i32);
        assert_eq!(TriangulateModifierQuadMethod::MOD_TRIANGULATE_QUAD_BEAUTY.0, 0 as i32);
        assert_eq!(TriangulateModifierQuadMethod::MOD_TRIANGULATE_QUAD_FIXED.0, 1 as i32);
        assert_eq!(TriangulateModifierQuadMethod::MOD_TRIANGULATE_QUAD_ALTERNATE.0, 2 as i32);
        assert_eq!(LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_X.0, 2 as i16);
        assert_eq!(LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_Y.0, 4 as i16);
        assert_eq!(LaplacianSmoothModifierFlag::MOD_LAPLACIANSMOOTH_Z.0, 8 as i16);
        assert_eq!(CorrectiveSmoothModifierType::MOD_CORRECTIVESMOOTH_SMOOTH_SIMPLE.0, 0 as i8);
        assert_eq!(CorrectiveSmoothModifierType::MOD_CORRECTIVESMOOTH_SMOOTH_LENGTH_WEIGHT.0, 1 as i8);
        assert_eq!(CorrectiveSmoothRestSource::MOD_CORRECTIVESMOOTH_RESTSOURCE_ORCO.0, 0 as i8);
        assert_eq!(CorrectiveSmoothRestSource::MOD_CORRECTIVESMOOTH_RESTSOURCE_BIND.0, 1 as i8);
        assert_eq!(CorrectiveSmoothModifierFlag::MOD_CORRECTIVESMOOTH_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(CorrectiveSmoothModifierFlag::MOD_CORRECTIVESMOOTH_ONLY_SMOOTH.0, 2 as i16);
        assert_eq!(CorrectiveSmoothModifierFlag::MOD_CORRECTIVESMOOTH_PIN_BOUNDARY.0, 4 as i16);
        assert_eq!(UVWarpModifierFlag::MOD_UVWARP_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(MeshCacheModifierFlag::MOD_MESHCACHE_INVERT_VERTEX_GROUP.0, 1 as i8);
        assert_eq!(MeshCacheModifierType::MOD_MESHCACHE_TYPE_MDD.0, 1 as i8);
        assert_eq!(MeshCacheModifierType::MOD_MESHCACHE_TYPE_PC2.0, 2 as i8);
        assert_eq!(MeshCacheModifierDeformMode::MOD_MESHCACHE_DEFORM_OVERWRITE.0, 0 as i8);
        assert_eq!(MeshCacheModifierDeformMode::MOD_MESHCACHE_DEFORM_INTEGRATE.0, 1 as i8);
        assert_eq!(MeshCacheModifierInterpolation::MOD_MESHCACHE_INTERP_NONE.0, 0 as i8);
        assert_eq!(MeshCacheModifierInterpolation::MOD_MESHCACHE_INTERP_LINEAR.0, 1 as i8);
        assert_eq!(MeshCacheModifierTimeMode::MOD_MESHCACHE_TIME_FRAME.0, 0 as i8);
        assert_eq!(MeshCacheModifierTimeMode::MOD_MESHCACHE_TIME_SECONDS.0, 1 as i8);
        assert_eq!(MeshCacheModifierTimeMode::MOD_MESHCACHE_TIME_FACTOR.0, 2 as i8);
        assert_eq!(MeshCacheModifierPlayMode::MOD_MESHCACHE_PLAY_CFEA.0, 0 as i8);
        assert_eq!(MeshCacheModifierPlayMode::MOD_MESHCACHE_PLAY_EVAL.0, 1 as i8);
        assert_eq!(MeshCacheModifierFlipAxis::MOD_MESHCACHE_FLIP_AXIS_X.0, 1 as i8);
        assert_eq!(MeshCacheModifierFlipAxis::MOD_MESHCACHE_FLIP_AXIS_Y.0, 2 as i8);
        assert_eq!(MeshCacheModifierFlipAxis::MOD_MESHCACHE_FLIP_AXIS_Z.0, 4 as i8);
        assert_eq!(LaplacianDeformModifierFlag::MOD_LAPLACIANDEFORM_BIND.0, 1 as i16);
        assert_eq!(LaplacianDeformModifierFlag::MOD_LAPLACIANDEFORM_INVERT_VGROUP.0, 2 as i16);
        assert_eq!(WireframeModifierFlag::MOD_WIREFRAME_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(WireframeModifierFlag::MOD_WIREFRAME_REPLACE.0, 2 as i16);
        assert_eq!(WireframeModifierFlag::MOD_WIREFRAME_BOUNDARY.0, 4 as i16);
        assert_eq!(WeldModifierFlag::MOD_WELD_INVERT_VGROUP.0, 1 as i8);
        assert_eq!(WeldModifierFlag::MOD_WELD_LOOSE_EDGES.0, 2 as i8);
        assert_eq!(WeldModifierMode::MOD_WELD_MODE_ALL.0, 0 as i8);
        assert_eq!(WeldModifierMode::MOD_WELD_MODE_CONNECTED.0, 1 as i8);
        assert_eq!(DataTransferModifierFlag::MOD_DATATRANSFER_OBSRC_TRANSFORM.0, 1 as u32);
        assert_eq!(DataTransferModifierFlag::MOD_DATATRANSFER_MAP_MAXDIST.0, 2 as u32);
        assert_eq!(DataTransferModifierFlag::MOD_DATATRANSFER_INVERT_VGROUP.0, 4 as u32);
        assert_eq!(NormalEditModifierMode::MOD_NORMALEDIT_MODE_RADIAL.0, 0 as i16);
        assert_eq!(NormalEditModifierMode::MOD_NORMALEDIT_MODE_DIRECTIONAL.0, 1 as i16);
        assert_eq!(NormalEditModifierFlag::MOD_NORMALEDIT_INVERT_VGROUP.0, 1 as i16);
        assert_eq!(NormalEditModifierFlag::MOD_NORMALEDIT_USE_DIRECTION_PARALLEL.0, 2 as i16);
        assert_eq!(NormalEditModifierFlag::MOD_NORMALEDIT_NO_POLYNORS_FIX.0, 4 as i16);
        assert_eq!(NormalEditModifierMixMode::MOD_NORMALEDIT_MIX_COPY.0, 0 as i16);
        assert_eq!(NormalEditModifierMixMode::MOD_NORMALEDIT_MIX_ADD.0, 1 as i16);
        assert_eq!(NormalEditModifierMixMode::MOD_NORMALEDIT_MIX_SUB.0, 2 as i16);
        assert_eq!(MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_VERT.0, 1 as i8);
        assert_eq!(MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_POLY.0, 2 as i8);
        assert_eq!(MeshSeqCacheModifierReadFlag::MOD_MESHSEQ_READ_UV.0, 4 as i8);
        assert_eq!(SurfaceDeformModifierFlag::MOD_SDEF_BIND.0, 1 as i32);
        assert_eq!(SurfaceDeformModifierFlag::MOD_SDEF_INVERT_VGROUP.0, 2 as i32);
        assert_eq!(SurfaceDeformModifierFlag::MOD_SDEF_SPARSE_BIND.0, 4 as i32);
        assert_eq!(SurfaceDeformModifierBindMode::MOD_SDEF_MODE_CORNER_TRIS.0, 0 as i32);
        assert_eq!(SurfaceDeformModifierBindMode::MOD_SDEF_MODE_NGONS.0, 1 as i32);
        assert_eq!(SurfaceDeformModifierBindMode::MOD_SDEF_MODE_CENTROID.0, 2 as i32);
        assert_eq!(WeightedNormalModifierMode::MOD_WEIGHTEDNORMAL_MODE_FACE.0, 0 as i8);
        assert_eq!(WeightedNormalModifierMode::MOD_WEIGHTEDNORMAL_MODE_ANGLE.0, 1 as i8);
        assert_eq!(WeightedNormalModifierMode::MOD_WEIGHTEDNORMAL_MODE_FACE_ANGLE.0, 2 as i8);
        assert_eq!(WeightedNormalModifierFlag::MOD_WEIGHTEDNORMAL_KEEP_SHARP.0, 1 as i8);
        assert_eq!(WeightedNormalModifierFlag::MOD_WEIGHTEDNORMAL_INVERT_VGROUP.0, 2 as i8);
        assert_eq!(WeightedNormalModifierFlag::MOD_WEIGHTEDNORMAL_FACE_INFLUENCE.0, 4 as i8);
        assert_eq!(NodesModifierPanelFlag::NODES_MODIFIER_PANEL_OPEN.0, 1 as u32);
        assert_eq!(NodesModifierBakeFlag::NODES_MODIFIER_BAKE_CUSTOM_SIMULATION_FRAME_RANGE.0, 1 as u32);
        assert_eq!(NodesModifierBakeFlag::NODES_MODIFIER_BAKE_CUSTOM_PATH.0, 2 as u32);
        assert_eq!(NodesModifierBakeTarget::NODES_MODIFIER_BAKE_TARGET_INHERIT.0, 0 as i8);
        assert_eq!(NodesModifierBakeTarget::NODES_MODIFIER_BAKE_TARGET_PACKED.0, 1 as i8);
        assert_eq!(NodesModifierBakeTarget::NODES_MODIFIER_BAKE_TARGET_DISK.0, 2 as i8);
        assert_eq!(NodesModifierBakeMode::NODES_MODIFIER_BAKE_MODE_ANIMATION.0, 0 as u8);
        assert_eq!(NodesModifierBakeMode::NODES_MODIFIER_BAKE_MODE_STILL.0, 1 as u8);
        assert_eq!(GeometryNodesModifierPanel::NODES_MODIFIER_PANEL_OUTPUT_ATTRIBUTES.0, 0 as i32);
        assert_eq!(GeometryNodesModifierPanel::NODES_MODIFIER_PANEL_MANAGE.0, 1 as i32);
        assert_eq!(GeometryNodesModifierPanel::NODES_MODIFIER_PANEL_BAKE.0, 2 as i32);
        assert_eq!(NodesModifierFlag::NODES_MODIFIER_HIDE_DATABLOCK_SELECTOR.0, 1 as i8);
        assert_eq!(NodesModifierFlag::NODES_MODIFIER_HIDE_MANAGE_PANEL.0, 2 as i8);
        assert_eq!(MeshToVolumeModifierResolutionMode::MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_AMOUNT.0, 0 as i32);
        assert_eq!(MeshToVolumeModifierResolutionMode::MESH_TO_VOLUME_RESOLUTION_MODE_VOXEL_SIZE.0, 1 as i32);
        assert_eq!(VolumeDisplaceModifierTextureMapMode::MOD_VOLUME_DISPLACE_MAP_LOCAL.0, 0 as i32);
        assert_eq!(VolumeDisplaceModifierTextureMapMode::MOD_VOLUME_DISPLACE_MAP_GLOBAL.0, 1 as i32);
        assert_eq!(VolumeDisplaceModifierTextureMapMode::MOD_VOLUME_DISPLACE_MAP_OBJECT.0, 2 as i32);
        assert_eq!(VolumeToMeshResolutionMode::VOLUME_TO_MESH_RESOLUTION_MODE_GRID.0, 0 as i32);
        assert_eq!(VolumeToMeshResolutionMode::VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_AMOUNT.0, 1 as i32);
        assert_eq!(VolumeToMeshResolutionMode::VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_SIZE.0, 2 as i32);
        assert_eq!(VolumeToMeshFlag::VOLUME_TO_MESH_USE_SMOOTH_SHADE.0, 1 as u32);
        assert_eq!(GreasePencilModifierInfluenceFlag::GREASE_PENCIL_INFLUENCE_INVERT_LAYER_FILTER.0, 1 as i32);
        assert_eq!(GreasePencilModifierInfluenceFlag::GREASE_PENCIL_INFLUENCE_USE_LAYER_PASS_FILTER.0, 2 as i32);
        assert_eq!(GreasePencilModifierInfluenceFlag::GREASE_PENCIL_INFLUENCE_INVERT_LAYER_PASS_FILTER.0, 4 as i32);
        assert_eq!(GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_STROKE.0, 0 as i8);
        assert_eq!(GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_FILL.0, 1 as i8);
        assert_eq!(GreasePencilModifierColorMode::MOD_GREASE_PENCIL_COLOR_BOTH.0, 2 as i8);
        assert_eq!(GreasePencilOpacityModifierFlag::MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR.0, 1 as i32);
        assert_eq!(GreasePencilOpacityModifierFlag::MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY.0, 2 as i32);
        assert_eq!(GreasePencilSubdivideType::MOD_GREASE_PENCIL_SUBDIV_CATMULL.0, 0 as i32);
        assert_eq!(GreasePencilSubdivideType::MOD_GREASE_PENCIL_SUBDIV_SIMPLE.0, 1 as i32);
        assert_eq!(GreasePencilTintModifierMode::MOD_GREASE_PENCIL_TINT_UNIFORM.0, 0 as i8);
        assert_eq!(GreasePencilTintModifierMode::MOD_GREASE_PENCIL_TINT_GRADIENT.0, 1 as i8);
        assert_eq!(GreasePencilTintModifierFlag::MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR.0, 1 as i16);
        assert_eq!(eGreasePencilSmooth_Flag::MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION.0, 1 as i32);
        assert_eq!(eGreasePencilSmooth_Flag::MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH.0, 2 as i32);
        assert_eq!(eGreasePencilSmooth_Flag::MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS.0, 4 as i32);
        assert_eq!(GreasePencilOffsetModifierFlag::MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE.0, 1 as i32);
        assert_eq!(GreasePencilOffsetModifierMode::MOD_GREASE_PENCIL_OFFSET_RANDOM.0, 0 as i32);
        assert_eq!(GreasePencilOffsetModifierMode::MOD_GREASE_PENCIL_OFFSET_LAYER.0, 1 as i32);
        assert_eq!(GreasePencilOffsetModifierMode::MOD_GREASE_PENCIL_OFFSET_MATERIAL.0, 2 as i32);
        assert_eq!(GreasePencilMirrorModifierFlag::MOD_GREASE_PENCIL_MIRROR_AXIS_X.0, 1 as i32);
        assert_eq!(GreasePencilMirrorModifierFlag::MOD_GREASE_PENCIL_MIRROR_AXIS_Y.0, 2 as i32);
        assert_eq!(GreasePencilMirrorModifierFlag::MOD_GREASE_PENCIL_MIRROR_AXIS_Z.0, 4 as i32);
        assert_eq!(GreasePencilThicknessModifierFlag::MOD_GREASE_PENCIL_THICK_NORMALIZE.0, 1 as i32);
        assert_eq!(GreasePencilThicknessModifierFlag::MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR.0, 2 as i32);
        assert_eq!(GreasePencilDashModifierFlag::MOD_GREASE_PENCIL_DASH_USE_CYCLIC.0, 1 as i32);
        assert_eq!(GreasePencilMultiplyModifierFlag::MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING.0, 4 as i32);
        assert_eq!(GreasePencilWeightAngleModifierFlag::MOD_GREASE_PENCIL_WEIGHT_ANGLE_MULTIPLY_DATA.0, 32 as i32);
        assert_eq!(GreasePencilWeightAngleModifierFlag::MOD_GREASE_PENCIL_WEIGHT_ANGLE_INVERT_OUTPUT.0, 64 as i32);
        assert_eq!(GreasePencilWeightAngleModifierSpace::MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_LOCAL.0, 0 as i16);
        assert_eq!(GreasePencilWeightAngleModifierSpace::MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_WORLD.0, 1 as i16);
        assert_eq!(GreasePencilArrayModifierFlag::MOD_GREASE_PENCIL_ARRAY_USE_OFFSET.0, 128 as i32);
        assert_eq!(GreasePencilArrayModifierFlag::MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE.0, 256 as i32);
        assert_eq!(GreasePencilArrayModifierFlag::MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET.0, 512 as i32);
        assert_eq!(GreasePencilHookFlag::MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE.0, 1 as i32);
        assert_eq!(GreasePencilHookFalloff::MOD_GREASE_PENCIL_HOOK_Falloff_None.0, 0 as i8);
        assert_eq!(GreasePencilHookFalloff::MOD_GREASE_PENCIL_HOOK_Falloff_Curve.0, 1 as i8);
        assert_eq!(GreasePencilHookFalloff::MOD_GREASE_PENCIL_HOOK_Falloff_Sharp.0, 2 as i8);
        assert_eq!(eGreasePencilLineartFlags::LINEART_GPENCIL_BINARY_WEIGHTS.0, 4 as i32);
        assert_eq!(eGreasePencilLineartFlags::LINEART_GPENCIL_IS_BAKED.0, 8 as i32);
        assert_eq!(eGreasePencilLineartFlags::LINEART_GPENCIL_USE_CACHE.0, 16 as i32);
        assert_eq!(GreasePencilLineartModifierSource::LINEART_SOURCE_COLLECTION.0, 0 as i8);
        assert_eq!(GreasePencilLineartModifierSource::LINEART_SOURCE_OBJECT.0, 1 as i8);
        assert_eq!(GreasePencilLineartModifierSource::LINEART_SOURCE_SCENE.0, 2 as i8);
        assert_eq!(GreasePencilLineartModifierShadowFilter::LINEART_SHADOW_FILTER_NONE.0, 0 as i32);
        assert_eq!(GreasePencilLineartModifierShadowFilter::LINEART_SHADOW_FILTER_ILLUMINATED.0, 1 as i32);
        assert_eq!(GreasePencilLineartModifierShadowFilter::LINEART_SHADOW_FILTER_SHADED.0, 2 as i32);
        assert_eq!(GreasePencilLineartMaskSwitches::MOD_LINEART_MATERIAL_MASK_ENABLE.0, 1 as i32);
        assert_eq!(GreasePencilLineartMaskSwitches::MOD_LINEART_MATERIAL_MASK_MATCH.0, 2 as i32);
        assert_eq!(GreasePencilLineartMaskSwitches::MOD_LINEART_INTERSECTION_MATCH.0, 4 as i32);
        assert_eq!(eGreasePencilLineartMaskSwitches::LINEART_GPENCIL_MATERIAL_MASK_ENABLE.0, 1 as i8);
        assert_eq!(eGreasePencilLineartMaskSwitches::LINEART_GPENCIL_MATERIAL_MASK_MATCH.0, 2 as i8);
        assert_eq!(eGreasePencilLineartMaskSwitches::LINEART_GPENCIL_INTERSECTION_MATCH.0, 4 as i8);
        assert_eq!(eGreasePencilLineartSilhouetteFilter::LINEART_SILHOUETTE_FILTER_NONE.0, 0 as i32);
        assert_eq!(eGreasePencilLineartSilhouetteFilter::LINEART_SILHOUETTE_FILTER_GROUP.0, 1 as i32);
        assert_eq!(eGreasePencilLineartSilhouetteFilter::LINEART_SILHOUETTE_FILTER_INDIVIDUAL.0, 2 as i32);
        assert_eq!(GreasePencilTimeModifierFlag::MOD_GREASE_PENCIL_TIME_KEEP_LOOP.0, 1 as i32);
        assert_eq!(GreasePencilTimeModifierFlag::MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE.0, 2 as i32);
        assert_eq!(GreasePencilTimeModifierMode::MOD_GREASE_PENCIL_TIME_MODE_NORMAL.0, 0 as i32);
        assert_eq!(GreasePencilTimeModifierMode::MOD_GREASE_PENCIL_TIME_MODE_REVERSE.0, 1 as i32);
        assert_eq!(GreasePencilTimeModifierMode::MOD_GREASE_PENCIL_TIME_MODE_FIX.0, 2 as i32);
        assert_eq!(GreasePencilTimeModifierSegmentMode::MOD_GREASE_PENCIL_TIME_SEG_MODE_NORMAL.0, 0 as i32);
        assert_eq!(GreasePencilTimeModifierSegmentMode::MOD_GREASE_PENCIL_TIME_SEG_MODE_REVERSE.0, 1 as i32);
        assert_eq!(GreasePencilTimeModifierSegmentMode::MOD_GREASE_PENCIL_TIME_SEG_MODE_PINGPONG.0, 2 as i32);
        assert_eq!(GreasePencilEnvelopeModifierMode::MOD_GREASE_PENCIL_ENVELOPE_DEFORM.0, 0 as i32);
        assert_eq!(GreasePencilEnvelopeModifierMode::MOD_GREASE_PENCIL_ENVELOPE_SEGMENTS.0, 1 as i32);
        assert_eq!(GreasePencilEnvelopeModifierMode::MOD_GREASE_PENCIL_ENVELOPE_FILLS.0, 2 as i32);
        assert_eq!(GreasePencilOutlineModifierFlag::MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE.0, 1 as i32);
        assert_eq!(GreasePencilBuildMode::MOD_GREASE_PENCIL_BUILD_MODE_SEQUENTIAL.0, 0 as i16);
        assert_eq!(GreasePencilBuildMode::MOD_GREASE_PENCIL_BUILD_MODE_CONCURRENT.0, 1 as i16);
        assert_eq!(GreasePencilBuildMode::MOD_GREASE_PENCIL_BUILD_MODE_ADDITIVE.0, 2 as i16);
        assert_eq!(GreasePencilBuildTransition::MOD_GREASE_PENCIL_BUILD_TRANSITION_GROW.0, 0 as i16);
        assert_eq!(GreasePencilBuildTransition::MOD_GREASE_PENCIL_BUILD_TRANSITION_SHRINK.0, 1 as i16);
        assert_eq!(GreasePencilBuildTransition::MOD_GREASE_PENCIL_BUILD_TRANSITION_VANISH.0, 2 as i16);
        assert_eq!(GreasePencilBuildTimeAlignment::MOD_GREASE_PENCIL_BUILD_TIMEALIGN_START.0, 0 as i16);
        assert_eq!(GreasePencilBuildTimeAlignment::MOD_GREASE_PENCIL_BUILD_TIMEALIGN_END.0, 1 as i16);
        assert_eq!(GreasePencilBuildTimeMode::MOD_GREASE_PENCIL_BUILD_TIMEMODE_FRAMES.0, 0 as i16);
        assert_eq!(GreasePencilBuildTimeMode::MOD_GREASE_PENCIL_BUILD_TIMEMODE_PERCENTAGE.0, 1 as i16);
        assert_eq!(GreasePencilBuildTimeMode::MOD_GREASE_PENCIL_BUILD_TIMEMODE_DRAWSPEED.0, 2 as i16);
        assert_eq!(GreasePencilBuildFlag::MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME.0, 1 as i16);
        assert_eq!(GreasePencilBuildFlag::MOD_GREASE_PENCIL_BUILD_USE_FADING.0, 16384 as i16);
        assert_eq!(GreasePencilSimplifyModifierMode::MOD_GREASE_PENCIL_SIMPLIFY_FIXED.0, 0 as i16);
        assert_eq!(GreasePencilSimplifyModifierMode::MOD_GREASE_PENCIL_SIMPLIFY_ADAPTIVE.0, 1 as i16);
        assert_eq!(GreasePencilSimplifyModifierMode::MOD_GREASE_PENCIL_SIMPLIFY_SAMPLE.0, 2 as i16);
        assert_eq!(GreasePencilTextureModifierFit::MOD_GREASE_PENCIL_TEXTURE_FIT_STROKE.0, 0 as i16);
        assert_eq!(GreasePencilTextureModifierFit::MOD_GREASE_PENCIL_TEXTURE_CONSTANT_LENGTH.0, 1 as i16);
        assert_eq!(GreasePencilTextureModifierMode::MOD_GREASE_PENCIL_TEXTURE_STROKE.0, 0 as i16);
        assert_eq!(GreasePencilTextureModifierMode::MOD_GREASE_PENCIL_TEXTURE_FILL.0, 1 as i16);
        assert_eq!(GreasePencilTextureModifierMode::MOD_GREASE_PENCIL_TEXTURE_STROKE_AND_FILL.0, 2 as i16);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ModifierData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), r#type: self.r#type.clone(), mode: self.mode.clone(), execution_time: self.execution_time.clone(), flag: self.flag.clone(), ui_expand_flag: self.ui_expand_flag.clone(), layout_panel_open_flag: self.layout_panel_open_flag.clone(), _pad: self._pad.clone(), persistent_uid: self.persistent_uid.clone(), name: self.name.clone(), error: self.error.clone(), system_properties: self.system_properties.clone(), runtime: None }
    }
}
impl PartialEq for ModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.r#type == other.r#type && self.mode == other.mode && self.execution_time == other.execution_time && self.flag == other.flag && self.ui_expand_flag == other.ui_expand_flag && self.layout_panel_open_flag == other.layout_panel_open_flag && self._pad == other._pad && self.persistent_uid == other.persistent_uid && self.name == other.name && self.error == other.error && self.system_properties == other.system_properties && match (&self.runtime, &other.runtime) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for LatticeModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), name: self.name.clone(), strength: self.strength.clone(), flag: self.flag.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for LatticeModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.name == other.name && self.strength == other.strength && self.flag == other.flag && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for CurveModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), name: self.name.clone(), defaxis: self.defaxis.clone(), flag: self.flag.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for CurveModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.name == other.name && self.defaxis == other.defaxis && self.flag == other.flag && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for MaskModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), ob_arm: self.ob_arm.clone(), vgroup: self.vgroup.clone(), mode: self.mode.clone(), flag: self.flag.clone(), threshold: self.threshold.clone(), _pad1: None }
    }
}
impl PartialEq for MaskModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.ob_arm == other.ob_arm && self.vgroup == other.vgroup && self.mode == other.mode && self.flag == other.flag && self.threshold == other.threshold && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for MirrorModifierData {
    fn clone(&self) -> Self {
        Self { axis: self.axis.clone(), flag: self.flag.clone(), tolerance: self.tolerance.clone(), bisect_threshold: self.bisect_threshold.clone(), use_correct_order_on_merge: self.use_correct_order_on_merge.clone(), _pad: self._pad.clone(), uv_offset: self.uv_offset.clone(), uv_offset_copy: self.uv_offset_copy.clone(), mirror_ob: self.mirror_ob.clone(), _pad1: None }
    }
}
impl PartialEq for MirrorModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.axis == other.axis && self.flag == other.flag && self.tolerance == other.tolerance && self.bisect_threshold == other.bisect_threshold && self.use_correct_order_on_merge == other.use_correct_order_on_merge && self._pad == other._pad && self.uv_offset == other.uv_offset && self.uv_offset_copy == other.uv_offset_copy && self.mirror_ob == other.mirror_ob && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for FluidModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), domain: self.domain.clone(), flow: self.flow.clone(), effector: self.effector.clone(), time: self.time.clone(), r#type: self.r#type.clone(), _pad1: None }
    }
}
impl PartialEq for FluidModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.domain == other.domain && self.flow == other.flow && self.effector == other.effector && self.time == other.time && self.r#type == other.r#type && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for CastModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), fac: self.fac.clone(), radius: self.radius.clone(), size: self.size.clone(), defgrp_name: self.defgrp_name.clone(), flag: self.flag.clone(), r#type: self.r#type.clone(), _pad1: None }
    }
}
impl PartialEq for CastModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.fac == other.fac && self.radius == other.radius && self.size == other.size && self.defgrp_name == other.defgrp_name && self.flag == other.flag && self.r#type == other.r#type && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for WaveModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), texture: self.texture.clone(), map_object: self.map_object.clone(), map_bone: self.map_bone.clone(), uvlayer_name: self.uvlayer_name.clone(), _pad1: self._pad1.clone(), uvlayer_tmp: self.uvlayer_tmp.clone(), texmapping: self.texmapping.clone(), objectcenter: self.objectcenter.clone(), defgrp_name: self.defgrp_name.clone(), flag: self.flag.clone(), _pad2: self._pad2.clone(), startx: self.startx.clone(), starty: self.starty.clone(), height: self.height.clone(), width: self.width.clone(), narrow: self.narrow.clone(), speed: self.speed.clone(), damp: self.damp.clone(), falloff: self.falloff.clone(), timeoffs: self.timeoffs.clone(), lifetime: self.lifetime.clone(), _pad3: self._pad3.clone(), _pad4: None }
    }
}
impl PartialEq for WaveModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.texture == other.texture && self.map_object == other.map_object && self.map_bone == other.map_bone && self.uvlayer_name == other.uvlayer_name && self._pad1 == other._pad1 && self.uvlayer_tmp == other.uvlayer_tmp && self.texmapping == other.texmapping && self.objectcenter == other.objectcenter && self.defgrp_name == other.defgrp_name && self.flag == other.flag && self._pad2 == other._pad2 && self.startx == other.startx && self.starty == other.starty && self.height == other.height && self.width == other.width && self.narrow == other.narrow && self.speed == other.speed && self.damp == other.damp && self.falloff == other.falloff && self.timeoffs == other.timeoffs && self.lifetime == other.lifetime && self._pad3 == other._pad3 && match (&self._pad4, &other._pad4) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for HookModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), subtarget: self.subtarget.clone(), flag: self.flag.clone(), falloff_type: self.falloff_type.clone(), _pad: self._pad.clone(), parentinv: self.parentinv.clone(), cent: self.cent.clone(), falloff: self.falloff.clone(), curfalloff: self.curfalloff.clone(), indexar: self.indexar.clone(), indexar_num: self.indexar_num.clone(), force: self.force.clone(), name: self.name.clone(), _pad1: None }
    }
}
impl PartialEq for HookModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.subtarget == other.subtarget && self.flag == other.flag && self.falloff_type == other.falloff_type && self._pad == other._pad && self.parentinv == other.parentinv && self.cent == other.cent && self.falloff == other.falloff && self.curfalloff == other.curfalloff && self.indexar == other.indexar && self.indexar_num == other.indexar_num && self.force == other.force && self.name == other.name && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for ParticleSystemModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), psys: self.psys.clone(), mesh_final: self.mesh_final.clone(), mesh_original: self.mesh_original.clone(), totdmvert: self.totdmvert.clone(), totdmedge: self.totdmedge.clone(), totdmface: self.totdmface.clone(), flag: self.flag.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for ParticleSystemModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.psys == other.psys && self.mesh_final == other.mesh_final && self.mesh_original == other.mesh_original && self.totdmvert == other.totdmvert && self.totdmedge == other.totdmedge && self.totdmface == other.totdmface && self.flag == other.flag && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for ParticleInstanceModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), ob: self.ob.clone(), psys: self.psys.clone(), flag: self.flag.clone(), axis: self.axis.clone(), space: self.space.clone(), position: self.position.clone(), random_position: self.random_position.clone(), rotation: self.rotation.clone(), random_rotation: self.random_rotation.clone(), particle_amount: self.particle_amount.clone(), particle_offset: self.particle_offset.clone(), index_layer_name: self.index_layer_name.clone(), value_layer_name: self.value_layer_name.clone(), _pad1: None }
    }
}
impl PartialEq for ParticleInstanceModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.ob == other.ob && self.psys == other.psys && self.flag == other.flag && self.axis == other.axis && self.space == other.space && self.position == other.position && self.random_position == other.random_position && self.rotation == other.rotation && self.random_rotation == other.random_rotation && self.particle_amount == other.particle_amount && self.particle_offset == other.particle_offset && self.index_layer_name == other.index_layer_name && self.value_layer_name == other.value_layer_name && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for ExplodeModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), facepa: None, flag: self.flag.clone(), vgroup: self.vgroup.clone(), protect: self.protect.clone(), uvname: self.uvname.clone(), _pad1: self._pad1.clone(), _pad2: None }
    }
}
impl PartialEq for ExplodeModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && match (&self.facepa, &other.facepa) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.flag == other.flag && self.vgroup == other.vgroup && self.protect == other.protect && self.uvname == other.uvname && self._pad1 == other._pad1 && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for FluidsimModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), fss: self.fss.clone(), _pad1: None }
    }
}
impl PartialEq for FluidsimModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.fss == other.fss && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for SimpleDeformModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), origin: self.origin.clone(), vgroup_name: self.vgroup_name.clone(), factor: self.factor.clone(), limit: self.limit.clone(), mode: self.mode.clone(), axis: self.axis.clone(), deform_axis: self.deform_axis.clone(), flag: self.flag.clone(), _pad1: None }
    }
}
impl PartialEq for SimpleDeformModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.origin == other.origin && self.vgroup_name == other.vgroup_name && self.factor == other.factor && self.limit == other.limit && self.mode == other.mode && self.axis == other.axis && self.deform_axis == other.deform_axis && self.flag == other.flag && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for ScrewModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), ob_axis: self.ob_axis.clone(), steps: self.steps.clone(), render_steps: self.render_steps.clone(), iter: self.iter.clone(), screw_ofs: self.screw_ofs.clone(), angle: self.angle.clone(), merge_dist: self.merge_dist.clone(), flag: self.flag.clone(), axis: self.axis.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for ScrewModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.ob_axis == other.ob_axis && self.steps == other.steps && self.render_steps == other.render_steps && self.iter == other.iter && self.screw_ofs == other.screw_ofs && self.angle == other.angle && self.merge_dist == other.merge_dist && self.flag == other.flag && self.axis == other.axis && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for WarpModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), texture: self.texture.clone(), map_object: self.map_object.clone(), map_bone: self.map_bone.clone(), uvlayer_name: self.uvlayer_name.clone(), _pad1: self._pad1.clone(), uvlayer_tmp: self.uvlayer_tmp.clone(), texmapping: self.texmapping.clone(), object_from: self.object_from.clone(), object_to: self.object_to.clone(), bone_from: self.bone_from.clone(), bone_to: self.bone_to.clone(), curfalloff: self.curfalloff.clone(), defgrp_name: self.defgrp_name.clone(), strength: self.strength.clone(), falloff_radius: self.falloff_radius.clone(), flag: self.flag.clone(), falloff_type: self.falloff_type.clone(), _pad2: self._pad2.clone(), _pad3: None }
    }
}
impl PartialEq for WarpModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.texture == other.texture && self.map_object == other.map_object && self.map_bone == other.map_bone && self.uvlayer_name == other.uvlayer_name && self._pad1 == other._pad1 && self.uvlayer_tmp == other.uvlayer_tmp && self.texmapping == other.texmapping && self.object_from == other.object_from && self.object_to == other.object_to && self.bone_from == other.bone_from && self.bone_to == other.bone_to && self.curfalloff == other.curfalloff && self.defgrp_name == other.defgrp_name && self.strength == other.strength && self.falloff_radius == other.falloff_radius && self.flag == other.flag && self.falloff_type == other.falloff_type && self._pad2 == other._pad2 && match (&self._pad3, &other._pad3) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for WeightVGEditModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), defgrp_name: self.defgrp_name.clone(), edit_flags: self.edit_flags.clone(), falloff_type: self.falloff_type.clone(), default_weight: self.default_weight.clone(), cmap_curve: self.cmap_curve.clone(), add_threshold: self.add_threshold.clone(), rem_threshold: self.rem_threshold.clone(), mask_constant: self.mask_constant.clone(), mask_defgrp_name: self.mask_defgrp_name.clone(), mask_tex_use_channel: self.mask_tex_use_channel.clone(), mask_texture: self.mask_texture.clone(), mask_tex_map_obj: self.mask_tex_map_obj.clone(), mask_tex_map_bone: self.mask_tex_map_bone.clone(), mask_tex_mapping: self.mask_tex_mapping.clone(), mask_tex_uvlayer_name: self.mask_tex_uvlayer_name.clone(), _pad1: None }
    }
}
impl PartialEq for WeightVGEditModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.defgrp_name == other.defgrp_name && self.edit_flags == other.edit_flags && self.falloff_type == other.falloff_type && self.default_weight == other.default_weight && self.cmap_curve == other.cmap_curve && self.add_threshold == other.add_threshold && self.rem_threshold == other.rem_threshold && self.mask_constant == other.mask_constant && self.mask_defgrp_name == other.mask_defgrp_name && self.mask_tex_use_channel == other.mask_tex_use_channel && self.mask_texture == other.mask_texture && self.mask_tex_map_obj == other.mask_tex_map_obj && self.mask_tex_map_bone == other.mask_tex_map_bone && self.mask_tex_mapping == other.mask_tex_mapping && self.mask_tex_uvlayer_name == other.mask_tex_uvlayer_name && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for LaplacianDeformModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), anchor_grp_name: self.anchor_grp_name.clone(), verts_num: self.verts_num.clone(), repeat: self.repeat.clone(), vertexco: self.vertexco.clone(), vertexco_sharing_info: self.vertexco_sharing_info.clone(), cache_system: None, flag: self.flag.clone(), _pad: self._pad.clone() }
    }
}
impl PartialEq for LaplacianDeformModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.anchor_grp_name == other.anchor_grp_name && self.verts_num == other.verts_num && self.repeat == other.repeat && self.vertexco == other.vertexco && self.vertexco_sharing_info == other.vertexco_sharing_info && match (&self.cache_system, &other.cache_system) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.flag == other.flag && self._pad == other._pad
    }
}
impl Clone for DataTransferModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), ob_source: self.ob_source.clone(), data_types: self.data_types.clone(), vmap_mode: self.vmap_mode.clone(), emap_mode: self.emap_mode.clone(), lmap_mode: self.lmap_mode.clone(), pmap_mode: self.pmap_mode.clone(), map_max_distance: self.map_max_distance.clone(), map_ray_radius: self.map_ray_radius.clone(), islands_precision: self.islands_precision.clone(), _pad1: self._pad1.clone(), layers_select_src: self.layers_select_src.clone(), layers_select_dst: self.layers_select_dst.clone(), mix_mode: self.mix_mode.clone(), mix_factor: self.mix_factor.clone(), defgrp_name: self.defgrp_name.clone(), flags: self.flags.clone(), _pad2: None }
    }
}
impl PartialEq for DataTransferModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.ob_source == other.ob_source && self.data_types == other.data_types && self.vmap_mode == other.vmap_mode && self.emap_mode == other.emap_mode && self.lmap_mode == other.lmap_mode && self.pmap_mode == other.pmap_mode && self.map_max_distance == other.map_max_distance && self.map_ray_radius == other.map_ray_radius && self.islands_precision == other.islands_precision && self._pad1 == other._pad1 && self.layers_select_src == other.layers_select_src && self.layers_select_dst == other.layers_select_dst && self.mix_mode == other.mix_mode && self.mix_factor == other.mix_factor && self.defgrp_name == other.defgrp_name && self.flags == other.flags && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for NormalEditModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), defgrp_name: self.defgrp_name.clone(), target: self.target.clone(), mode: self.mode.clone(), flag: self.flag.clone(), mix_mode: self.mix_mode.clone(), _pad: self._pad.clone(), mix_factor: self.mix_factor.clone(), mix_limit: self.mix_limit.clone(), offset: self.offset.clone(), _pad0: self._pad0.clone(), _pad1: None }
    }
}
impl PartialEq for NormalEditModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.defgrp_name == other.defgrp_name && self.target == other.target && self.mode == other.mode && self.flag == other.flag && self.mix_mode == other.mix_mode && self._pad == other._pad && self.mix_factor == other.mix_factor && self.mix_limit == other.mix_limit && self.offset == other.offset && self._pad0 == other._pad0 && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for NodesModifierBake {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), flag: self.flag.clone(), bake_mode: self.bake_mode.clone(), bake_target: self.bake_target.clone(), _pad: self._pad.clone(), directory: self.directory.clone(), frame_start: self.frame_start.clone(), frame_end: self.frame_end.clone(), data_blocks_num: self.data_blocks_num.clone(), active_data_block: self.active_data_block.clone(), data_blocks: self.data_blocks.clone(), packed: self.packed.clone(), _pad2: None, bake_size: self.bake_size.clone() }
    }
}
impl PartialEq for NodesModifierBake {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.flag == other.flag && self.bake_mode == other.bake_mode && self.bake_target == other.bake_target && self._pad == other._pad && self.directory == other.directory && self.frame_start == other.frame_start && self.frame_end == other.frame_end && self.data_blocks_num == other.data_blocks_num && self.active_data_block == other.active_data_block && self.data_blocks == other.data_blocks && self.packed == other.packed && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.bake_size == other.bake_size
    }
}
impl Clone for MeshToVolumeModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), resolution_mode: self.resolution_mode.clone(), voxel_size: self.voxel_size.clone(), voxel_amount: self.voxel_amount.clone(), interior_band_width: self.interior_band_width.clone(), density: self.density.clone(), _pad2: self._pad2.clone(), _pad3: None }
    }
}
impl PartialEq for MeshToVolumeModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.resolution_mode == other.resolution_mode && self.voxel_size == other.voxel_size && self.voxel_amount == other.voxel_amount && self.interior_band_width == other.interior_band_width && self.density == other.density && self._pad2 == other._pad2 && match (&self._pad3, &other._pad3) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for VolumeToMeshModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), object: self.object.clone(), threshold: self.threshold.clone(), adaptivity: self.adaptivity.clone(), flag: self.flag.clone(), resolution_mode: self.resolution_mode.clone(), voxel_size: self.voxel_size.clone(), voxel_amount: self.voxel_amount.clone(), grid_name: self.grid_name.clone(), _pad1: None }
    }
}
impl PartialEq for VolumeToMeshModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.object == other.object && self.threshold == other.threshold && self.adaptivity == other.adaptivity && self.flag == other.flag && self.resolution_mode == other.resolution_mode && self.voxel_size == other.voxel_size && self.voxel_amount == other.voxel_amount && self.grid_name == other.grid_name && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilModifierInfluenceData {
    fn clone(&self) -> Self {
        Self { flag: self.flag.clone(), _pad1: self._pad1.clone(), layer_name: self.layer_name.clone(), material: self.material.clone(), layer_pass: self.layer_pass.clone(), material_pass: self.material_pass.clone(), vertex_group_name: self.vertex_group_name.clone(), custom_curve: self.custom_curve.clone(), _pad2: None }
    }
}
impl PartialEq for GreasePencilModifierInfluenceData {
    fn eq(&self, other: &Self) -> bool {
        self.flag == other.flag && self._pad1 == other._pad1 && self.layer_name == other.layer_name && self.material == other.material && self.layer_pass == other.layer_pass && self.material_pass == other.material_pass && self.vertex_group_name == other.vertex_group_name && self.custom_curve == other.custom_curve && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilOpacityModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), color_mode: self.color_mode.clone(), _pad1: self._pad1.clone(), color_factor: self.color_factor.clone(), hardness_factor: self.hardness_factor.clone(), _pad2: None }
    }
}
impl PartialEq for GreasePencilOpacityModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.color_mode == other.color_mode && self._pad1 == other._pad1 && self.color_factor == other.color_factor && self.hardness_factor == other.hardness_factor && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilSubdivModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), r#type: self.r#type.clone(), level: self.level.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for GreasePencilSubdivModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.r#type == other.r#type && self.level == other.level && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilColorModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), color_mode: self.color_mode.clone(), _pad1: self._pad1.clone(), hsv: self.hsv.clone(), _pad2: None }
    }
}
impl PartialEq for GreasePencilColorModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.color_mode == other.color_mode && self._pad1 == other._pad1 && self.hsv == other.hsv && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilTintModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), color_mode: self.color_mode.clone(), tint_mode: self.tint_mode.clone(), factor: self.factor.clone(), radius: self.radius.clone(), color: self.color.clone(), object: self.object.clone(), color_ramp: self.color_ramp.clone(), _pad: None }
    }
}
impl PartialEq for GreasePencilTintModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.color_mode == other.color_mode && self.tint_mode == other.tint_mode && self.factor == other.factor && self.radius == other.radius && self.color == other.color && self.object == other.object && self.color_ramp == other.color_ramp && match (&self._pad, &other._pad) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilSmoothModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), factor: self.factor.clone(), step: self.step.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for GreasePencilSmoothModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.factor == other.factor && self.step == other.step && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilOffsetModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), offset_mode: self.offset_mode.clone(), loc: self.loc.clone(), rot: self.rot.clone(), scale: self.scale.clone(), stroke_loc: self.stroke_loc.clone(), stroke_rot: self.stroke_rot.clone(), stroke_scale: self.stroke_scale.clone(), seed: self.seed.clone(), stroke_step: self.stroke_step.clone(), stroke_start_offset: self.stroke_start_offset.clone(), _pad1: self._pad1.clone(), _pad2: None }
    }
}
impl PartialEq for GreasePencilOffsetModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.offset_mode == other.offset_mode && self.loc == other.loc && self.rot == other.rot && self.scale == other.scale && self.stroke_loc == other.stroke_loc && self.stroke_rot == other.stroke_rot && self.stroke_scale == other.stroke_scale && self.seed == other.seed && self.stroke_step == other.stroke_step && self.stroke_start_offset == other.stroke_start_offset && self._pad1 == other._pad1 && match (&self._pad2, &other._pad2) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilNoiseModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), factor: self.factor.clone(), factor_strength: self.factor_strength.clone(), factor_thickness: self.factor_thickness.clone(), factor_uvs: self.factor_uvs.clone(), noise_scale: self.noise_scale.clone(), noise_offset: self.noise_offset.clone(), noise_mode: self.noise_mode.clone(), _pad: self._pad.clone(), step: self.step.clone(), seed: self.seed.clone(), _pad1: None }
    }
}
impl PartialEq for GreasePencilNoiseModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.factor == other.factor && self.factor_strength == other.factor_strength && self.factor_thickness == other.factor_thickness && self.factor_uvs == other.factor_uvs && self.noise_scale == other.noise_scale && self.noise_offset == other.noise_offset && self.noise_mode == other.noise_mode && self._pad == other._pad && self.step == other.step && self.seed == other.seed && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilThickModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), thickness_fac: self.thickness_fac.clone(), thickness: self.thickness.clone(), _pad: self._pad.clone(), _pad1: None }
    }
}
impl PartialEq for GreasePencilThickModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.thickness_fac == other.thickness_fac && self.thickness == other.thickness && self._pad == other._pad && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilMultiModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), duplications: self.duplications.clone(), distance: self.distance.clone(), offset: self.offset.clone(), fading_center: self.fading_center.clone(), fading_thickness: self.fading_thickness.clone(), fading_opacity: self.fading_opacity.clone(), _pad0: self._pad0.clone(), _pad: None }
    }
}
impl PartialEq for GreasePencilMultiModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.duplications == other.duplications && self.distance == other.distance && self.offset == other.offset && self.fading_center == other.fading_center && self.fading_thickness == other.fading_thickness && self.fading_opacity == other.fading_opacity && self._pad0 == other._pad0 && match (&self._pad, &other._pad) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilLengthModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), start_fac: self.start_fac.clone(), end_fac: self.end_fac.clone(), rand_start_fac: self.rand_start_fac.clone(), rand_end_fac: self.rand_end_fac.clone(), rand_offset: self.rand_offset.clone(), overshoot_fac: self.overshoot_fac.clone(), seed: self.seed.clone(), step: self.step.clone(), mode: self.mode.clone(), _pad: self._pad.clone(), point_density: self.point_density.clone(), segment_influence: self.segment_influence.clone(), max_angle: self.max_angle.clone(), _pad1: None }
    }
}
impl PartialEq for GreasePencilLengthModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.start_fac == other.start_fac && self.end_fac == other.end_fac && self.rand_start_fac == other.rand_start_fac && self.rand_end_fac == other.rand_end_fac && self.rand_offset == other.rand_offset && self.overshoot_fac == other.overshoot_fac && self.seed == other.seed && self.step == other.step && self.mode == other.mode && self._pad == other._pad && self.point_density == other.point_density && self.segment_influence == other.segment_influence && self.max_angle == other.max_angle && match (&self._pad1, &other._pad1) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
impl Clone for GreasePencilWeightAngleModifierData {
    fn clone(&self) -> Self {
        Self { modifier: self.modifier.clone(), influence: self.influence.clone(), flag: self.flag.clone(), min_weight: self.min_weight.clone(), axis: self.axis.clone(), space: self.space.clone(), angle: self.angle.clone(), target_vgname: self.target_vgname.clone(), _pad: None }
    }
}
impl PartialEq for GreasePencilWeightAngleModifierData {
    fn eq(&self, other: &Self) -> bool {
        self.modifier == other.modifier && self.influence == other.influence && self.flag == other.flag && self.min_weight == other.min_weight && self.axis == other.axis && self.space == other.space && self.angle == other.angle && self.target_vgname == other.target_vgname && match (&self._pad, &other._pad) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false }
    }
}
