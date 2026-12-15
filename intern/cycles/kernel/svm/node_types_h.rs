//! SVM node payload structs.
//! Rust conversion of upstream Cycles `svm/node_types.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/node_types.h";
pub const ORIGINAL_LINES: u32 = 1398;
pub const STATUS: &str = "written";

/// Packed SVM node payload structs; field order/types mirror the
/// original (enum fields stored as their integer type, packed inputs as
/// u32, stack offsets as u8). Sizes are word multiples as upstream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeShaderJump {
    pub offset_surface: i32, // original: int
    pub offset_volume: i32, // original: int
    pub offset_displacement: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeJumpIfZero {
    pub jump_offset: i32, // original: int
    pub stack_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeJumpIfOne {
    pub jump_offset: i32, // original: int
    pub stack_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMath {
    pub math_type: u32, // original: NodeMathType
    pub value1: u32, // original: SVMInputFloat
    pub value2: u32, // original: SVMInputFloat
    pub value3: u32, // original: SVMInputFloat
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeBooleanMath {
    pub math_type: u32, // original: NodeBooleanMathType
    pub value1: u32, // original: SVMInputInt
    pub value2: u32, // original: SVMInputInt
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeIntegerMath {
    pub math_type: u32, // original: NodeIntegerMathType
    pub value1: u32, // original: SVMInputInt
    pub value2: u32, // original: SVMInputInt
    pub value3: u32, // original: SVMInputInt
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClamp {
    pub clamp_type: u32, // original: NodeClampType
    pub min: u32, // original: SVMInputFloat
    pub max: u32, // original: SVMInputFloat
    pub value: u32, // original: SVMInputFloat
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMapping {
    pub mapping_type: u32, // original: NodeMappingType
    pub vector: u32, // original: SVMInputFloat3
    pub location: u32, // original: SVMInputFloat3
    pub rotation: u32, // original: SVMInputFloat3
    pub scale: u32, // original: SVMInputFloat3
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeNormalMap {
    pub space: u32, // original: NodeNormalMapSpace
    pub invert_green: i32, // original: int
    pub use_original_base: i32, // original: int
    pub attr: i32, // original: int
    pub attr_sign: i32, // original: int
    pub color: u32, // original: SVMInputFloat3
    pub strength: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeValueF {
    pub value: f32, // original: float
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeValueV {
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
    pub value: [f32; 3], // original: packed_float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeConvert {
    pub convert_type: u32, // original: NodeConvert
    pub from_offset: u8, // original: SVMStackOffset
    pub to_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeGeometry {
    pub geom_type: u8, // original: NodeGeometry
    pub bump_offset: u8, // original: NodeBumpOffset
    pub store_derivatives: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub bump_filter_width: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeObjectInfo {
    pub info_type: u32, // original: NodeObjectInfo
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeParticleInfo {
    pub info_type: u32, // original: NodeParticleInfo
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeHairInfo {
    pub info_type: u32, // original: NodeHairInfo
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodePointInfo {
    pub info_type: u32, // original: NodePointInfo
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeLightPath {
    pub path_type: u32, // original: NodeLightPath
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeAttr {
    pub attr: i32, // original: int
    pub missing: u32, // original: SVMInputFloat3
    pub missing_alpha: u32, // original: SVMInputFloat
    pub out_offset: u8, // original: SVMStackOffset
    pub output_type: u8, // original: NodeAttributeOutputType
    pub bump_offset: u8, // original: NodeBumpOffset
    pub store_derivatives: u8, // original: uint8_t
    pub bump_filter_width: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexCoord {
    pub texco_type: u8, // original: NodeTexCoord
    pub bump_offset: u8, // original: NodeBumpOffset
    pub store_derivatives: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub bump_filter_width: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeGamma {
    pub color: u32, // original: SVMInputFloat3
    pub gamma: u32, // original: SVMInputFloat
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeBrightContrast {
    pub color: u32, // original: SVMInputFloat3
    pub bright: u32, // original: SVMInputFloat
    pub contrast: u32, // original: SVMInputFloat
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeInvert {
    pub color: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeFresnel {
    pub ior: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeLayerWeight {
    pub weight_type: u32, // original: NodeBlendWeightType
    pub blend: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeHSV {
    pub color: u32, // original: SVMInputFloat3
    pub hue: u32, // original: SVMInputFloat
    pub sat: u32, // original: SVMInputFloat
    pub val: u32, // original: SVMInputFloat
    pub fac: u32, // original: SVMInputFloat
    pub out_color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeCamera {
    pub vector_offset: u8, // original: SVMStackOffset
    pub zdepth_offset: u8, // original: SVMStackOffset
    pub distance_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeBlackbody {
    pub temperature: u32, // original: SVMInputFloat
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeWavelength {
    pub wavelength: u32, // original: SVMInputFloat
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVectorMath {
    pub math_type: u32, // original: NodeVectorMathType
    pub a: u32, // original: SVMInputFloat3
    pub b: u32, // original: SVMInputFloat3
    pub c: u32, // original: SVMInputFloat3
    pub param1: u32, // original: SVMInputFloat
    pub value_offset: u8, // original: SVMStackOffset
    pub vector_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVectorRotate {
    pub rotate_type: u32, // original: NodeVectorRotateType
    pub vector: u32, // original: SVMInputFloat3
    pub center: u32, // original: SVMInputFloat3
    pub axis: u32, // original: SVMInputFloat3
    pub rotation: u32, // original: SVMInputFloat3
    pub angle: u32, // original: SVMInputFloat
    pub invert: u8, // original: uint8_t
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVectorTransform {
    pub transform_type: u32, // original: NodeVectorTransformType
    pub convert_from: u32, // original: NodeVectorTransformConvertSpace
    pub convert_to: u32, // original: NodeVectorTransformConvertSpace
    pub vector_in: u32, // original: SVMInputFloat3
    pub vector_out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSeparateVector {
    pub vector: u32, // original: SVMInputFloat3
    pub vector_index: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeCombineVector {
    pub in_: u32, // original: SVMInputFloat
    pub vector_index: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeGetVectorComponent {
    pub vector: u32, // original: SVMInputFloat3
    pub index: u32, // original: SVMInputInt
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSeparateColor {
    pub color_type: u32, // original: NodeCombSepColorType
    pub color: u32, // original: SVMInputFloat3
    pub red_offset: u8, // original: SVMStackOffset
    pub green_offset: u8, // original: SVMStackOffset
    pub blue_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeCombineColor {
    pub color_type: u32, // original: NodeCombSepColorType
    pub red: u32, // original: SVMInputFloat
    pub green: u32, // original: SVMInputFloat
    pub blue: u32, // original: SVMInputFloat
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMixColor {
    pub blend_type: u32, // original: NodeMix
    pub a: u32, // original: SVMInputFloat3
    pub b: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat
    pub use_clamp: u8, // original: uint8_t
    pub use_clamp_result: u8, // original: uint8_t
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMixFloat {
    pub fac: u32, // original: SVMInputFloat
    pub a: u32, // original: SVMInputFloat
    pub b: u32, // original: SVMInputFloat
    pub use_clamp: u8, // original: uint8_t
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMix {
    pub mix_type: u32, // original: NodeMix
    pub c1: u32, // original: SVMInputFloat3
    pub c2: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMixVector {
    pub a: u32, // original: SVMInputFloat3
    pub b: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat
    pub use_clamp: u8, // original: uint8_t
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMixVectorNonUniform {
    pub a: u32, // original: SVMInputFloat3
    pub b: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat3
    pub use_clamp: u8, // original: uint8_t
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMapRange {
    pub range_type: u32, // original: NodeMapRangeType
    pub value: u32, // original: SVMInputFloat
    pub from_min: u32, // original: SVMInputFloat
    pub from_max: u32, // original: SVMInputFloat
    pub to_min: u32, // original: SVMInputFloat
    pub to_max: u32, // original: SVMInputFloat
    pub steps: u32, // original: SVMInputFloat
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVectorMapRange {
    pub range_type: u32, // original: NodeMapRangeType
    pub use_clamp: u8, // original: uint8_t
    pub _pad: [u8; 3], // original: uint8_t
    pub value: u32, // original: SVMInputFloat3
    pub from_min: u32, // original: SVMInputFloat3
    pub from_max: u32, // original: SVMInputFloat3
    pub to_min: u32, // original: SVMInputFloat3
    pub to_max: u32, // original: SVMInputFloat3
    pub steps: u32, // original: SVMInputFloat3
    pub result_offset: u8, // original: SVMStackOffset
    pub _pad2: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeNormal {
    pub in_normal: u32, // original: SVMInputFloat3
    pub out_normal_offset: u8, // original: SVMStackOffset
    pub out_dot_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
    pub direction_x: f32, // original: float
    pub direction_y: f32, // original: float
    pub direction_z: f32, // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSetBump {
    pub scale: u32, // original: SVMInputFloat
    pub strength: u32, // original: SVMInputFloat
    pub bump_filter_width: f32, // original: float
    pub normal_offset: u8, // original: SVMStackOffset
    pub invert: u8, // original: uint8_t
    pub use_object_space: u8, // original: uint8_t
    pub center_offset: u8, // original: SVMStackOffset
    pub dx_offset: u8, // original: SVMStackOffset
    pub dy_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub bump_state_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeEnterBumpEval {
    pub state_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSetDisplacement {
    pub fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeDisplacement {
    pub space: u32, // original: NodeNormalMapSpace
    pub height: u32, // original: SVMInputFloat
    pub midlevel: u32, // original: SVMInputFloat
    pub scale: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVectorDisplacement {
    pub space: u32, // original: NodeNormalMapSpace
    pub vector: u32, // original: SVMInputFloat3
    pub midlevel: u32, // original: SVMInputFloat
    pub scale: u32, // original: SVMInputFloat
    pub attr: i32, // original: int
    pub attr_sign: i32, // original: int
    pub displacement_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeLeaveBumpEval {
    pub state_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexNoise {
    pub dimensions: u32, // original: uint
    pub noise_type: u32, // original: NodeNoiseType
    pub normalize: u32, // original: uint
    pub w: u32, // original: SVMInputFloat
    pub scale: u32, // original: SVMInputFloat
    pub detail: u32, // original: SVMInputFloat
    pub roughness: u32, // original: SVMInputFloat
    pub lacunarity: u32, // original: SVMInputFloat
    pub offset: u32, // original: SVMInputFloat
    pub gain: u32, // original: SVMInputFloat
    pub distortion: u32, // original: SVMInputFloat
    pub vector: u8, // original: SVMStackOffset
    pub value_offset: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexVoronoi {
    pub dimensions: u32, // original: uint
    pub feature: u32, // original: NodeVoronoiFeature
    pub metric: u32, // original: NodeVoronoiDistanceMetric
    pub w: u32, // original: SVMInputFloat
    pub scale: u32, // original: SVMInputFloat
    pub detail: u32, // original: SVMInputFloat
    pub roughness: u32, // original: SVMInputFloat
    pub lacunarity: u32, // original: SVMInputFloat
    pub smoothness: u32, // original: SVMInputFloat
    pub exponent: u32, // original: SVMInputFloat
    pub randomness: u32, // original: SVMInputFloat
    pub normalize: u8, // original: uint8_t
    pub coord: u8, // original: SVMStackOffset
    pub distance_offset: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub position_offset: u8, // original: SVMStackOffset
    pub w_out_offset: u8, // original: SVMStackOffset
    pub radius_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexGabor {
    pub gabor_type: u32, // original: NodeGaborType
    pub orientation_3d: u32, // original: SVMInputFloat3
    pub scale: u32, // original: SVMInputFloat
    pub frequency: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub orientation_2d: u32, // original: SVMInputFloat
    pub coordinates: u8, // original: SVMStackOffset
    pub value_offset: u8, // original: SVMStackOffset
    pub phase_offset: u8, // original: SVMStackOffset
    pub intensity_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexWave {
    pub wave_type: u32, // original: NodeWaveType
    pub bands_direction: u32, // original: NodeWaveBandsDirection
    pub rings_direction: u32, // original: NodeWaveRingsDirection
    pub profile: u32, // original: NodeWaveProfile
    pub scale: u32, // original: SVMInputFloat
    pub distortion: u32, // original: SVMInputFloat
    pub detail: u32, // original: SVMInputFloat
    pub dscale: u32, // original: SVMInputFloat
    pub droughness: u32, // original: SVMInputFloat
    pub phase: u32, // original: SVMInputFloat
    pub co: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexMagic {
    pub scale: u32, // original: SVMInputFloat
    pub distortion: u32, // original: SVMInputFloat
    pub depth: u8, // original: uint8_t
    pub co: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexChecker {
    pub color1: u32, // original: SVMInputFloat3
    pub color2: u32, // original: SVMInputFloat3
    pub scale: u32, // original: SVMInputFloat
    pub co: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexBrick {
    pub color1: u32, // original: SVMInputFloat3
    pub color2: u32, // original: SVMInputFloat3
    pub mortar: u32, // original: SVMInputFloat3
    pub scale: u32, // original: SVMInputFloat
    pub mortar_size: u32, // original: SVMInputFloat
    pub bias: u32, // original: SVMInputFloat
    pub brick_width: u32, // original: SVMInputFloat
    pub row_height: u32, // original: SVMInputFloat
    pub mortar_smooth: u32, // original: SVMInputFloat
    pub offset_amount: f32, // original: float
    pub squash_amount: f32, // original: float
    pub offset_frequency: u8, // original: uint8_t
    pub squash_frequency: u8, // original: uint8_t
    pub co: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexWhiteNoise {
    pub dimensions: u32, // original: uint
    pub vector: u32, // original: SVMInputFloat3
    pub w: u32, // original: SVMInputFloat
    pub value_offset: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexGradient {
    pub gradient_type: u32, // original: NodeGradientType
    pub co: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
    pub color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexImage {
    pub id: i32, // original: int
    pub projection: u32, // original: uint
    pub missing: u32, // original: SVMInputFloat3
    pub missing_alpha: u32, // original: SVMInputFloat
    pub flags: u8, // original: uint8_t
    pub co: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub alpha_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexImageBox {
    pub id: i32, // original: int
    pub blend: f32, // original: float
    pub missing: u32, // original: SVMInputFloat3
    pub missing_alpha: u32, // original: SVMInputFloat
    pub flags: u8, // original: uint8_t
    pub co: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub alpha_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexEnvironment {
    pub id: i32, // original: int
    pub projection: u32, // original: NodeEnvironmentProjection
    pub missing: u32, // original: SVMInputFloat3
    pub missing_alpha: u32, // original: SVMInputFloat
    pub flags: u8, // original: uint8_t
    pub co: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub alpha_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexSky {
    pub sky_type: u32, // original: NodeSkyType
    pub dir_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexSkyPreethamData {
    pub phi: f32, // original: float
    pub theta: f32, // original: float
    pub radiance_x: f32, // original: float
    pub radiance_y: f32, // original: float
    pub radiance_z: f32, // original: float
    pub config_x: [f32; 9], // original: float
    pub config_y: [f32; 9], // original: float
    pub config_z: [f32; 9], // original: float
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTexSkyNishitaData {
    pub pixel_bottom_x: f32, // original: float
    pub pixel_bottom_y: f32, // original: float
    pub pixel_bottom_z: f32, // original: float
    pub pixel_top_x: f32, // original: float
    pub pixel_top_y: f32, // original: float
    pub pixel_top_z: f32, // original: float
    pub sun_elevation: f32, // original: float
    pub sun_rotation: f32, // original: float
    pub angular_diameter: f32, // original: float
    pub sun_intensity: f32, // original: float
    pub earth_intersection_angle: f32, // original: float
    pub texture_id: u32, // original: uint
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeRGBRamp {
    pub table_size: u32, // original: uint
    pub fac: u32, // original: SVMInputFloat
    pub interpolate: u8, // original: uint8_t
    pub color_offset: u8, // original: SVMStackOffset
    pub alpha_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeCurves {
    pub color: u32, // original: SVMInputFloat3
    pub fac: u32, // original: SVMInputFloat
    pub min_x: f32, // original: float
    pub max_x: f32, // original: float
    pub table_size: u32, // original: uint
    pub extrapolate: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeFloatCurve {
    pub fac: u32, // original: SVMInputFloat
    pub value_in: u32, // original: SVMInputFloat
    pub min_x: f32, // original: float
    pub max_x: f32, // original: float
    pub table_size: u32, // original: uint
    pub extrapolate: u8, // original: uint8_t
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTangent {
    pub direction_type: u32, // original: NodeTangentDirectionType
    pub axis: u32, // original: NodeTangentAxis
    pub attr: i32, // original: int
    pub tangent_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeWireframe {
    pub in_size: u32, // original: SVMInputFloat
    pub bump_filter_width: f32, // original: float
    pub use_pixel_size: u8, // original: uint8_t
    pub bump_offset: u8, // original: NodeBumpOffset
    pub out_fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeIES {
    pub strength: u32, // original: SVMInputFloat
    pub slot: u32, // original: uint
    pub vector_offset: u8, // original: SVMStackOffset
    pub fac_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureSetWeight {
    pub rgb: [f32; 3], // original: packed_float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureWeight {
    pub weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureSetNormal {
    pub direction_offset: u8, // original: SVMStackOffset
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureEmission {
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureBackground {
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureHoldout {
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeEmissionWeight {
    pub color: u32, // original: SVMInputFloat3
    pub strength: u32, // original: SVMInputFloat
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMixClosure {
    pub fac: u32, // original: SVMInputFloat
    pub in_weight_offset: u8, // original: SVMStackOffset
    pub weight1_offset: u8, // original: SVMStackOffset
    pub weight2_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeLightFalloff {
    pub falloff_type: u32, // original: NodeLightFalloff
    pub strength: u32, // original: SVMInputFloat
    pub smooth: u32, // original: SVMInputFloat
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureVolume {
    pub closure_type: u32, // original: ClosureType
    pub density: u32, // original: SVMInputFloat
    pub param1: u32, // original: SVMInputFloat
    pub param_extra: u32, // original: SVMInputFloat
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeVolumeCoefficients {
    pub closure_type: u32, // original: ClosureType
    pub absorption_coeffs: u32, // original: SVMInputFloat3
    pub emission_coeffs: u32, // original: SVMInputFloat3
    pub param1: u32, // original: SVMInputFloat
    pub param_extra: u32, // original: SVMInputFloat
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodePrincipledVolume {
    pub absorption_color: u32, // original: SVMInputFloat3
    pub emission_color: u32, // original: SVMInputFloat3
    pub blackbody_tint: u32, // original: SVMInputFloat3
    pub density: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub emission: u32, // original: SVMInputFloat
    pub blackbody: u32, // original: SVMInputFloat
    pub temperature: u32, // original: SVMInputFloat
    pub attr_density: i32, // original: int
    pub attr_color: i32, // original: int
    pub attr_temperature: i32, // original: int
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeClosureBsdf {
    pub closure_type: u32, // original: ClosureType
    pub mix_weight_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSimpleBsdfData {
    pub param1: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeDiffuseBsdfData {
    pub color: u32, // original: SVMInputFloat3
    pub roughness: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeToonBsdfData {
    pub size: u32, // original: SVMInputFloat
    pub smooth: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeRayPortalBsdfData {
    pub direction: u32, // original: SVMInputFloat3
    pub position_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeGlossyBsdfData {
    pub color: u32, // original: SVMInputFloat3
    pub roughness: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub rotation: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub tangent_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeRefractionBsdfData {
    pub roughness: u32, // original: SVMInputFloat
    pub ior: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeGlassBsdfData {
    pub color: u32, // original: SVMInputFloat3
    pub roughness: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub rotation: u32, // original: SVMInputFloat
    pub ior: u32, // original: SVMInputFloat
    pub thin_film_thickness: u32, // original: SVMInputFloat
    pub thin_film_ior: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub tangent_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMetallicBsdfData {
    pub distribution: u32, // original: ClosureType
    pub base_ior: u32, // original: SVMInputFloat3
    pub edge_tint_k: u32, // original: SVMInputFloat3
    pub roughness: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub rotation: u32, // original: SVMInputFloat
    pub thin_film_thickness: u32, // original: SVMInputFloat
    pub thin_film_ior: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub tangent_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeHairBsdfData {
    pub roughness1: u32, // original: SVMInputFloat
    pub roughness2: u32, // original: SVMInputFloat
    pub offset: u32, // original: SVMInputFloat
    pub tangent_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeBssrdfData {
    pub radius: u32, // original: SVMInputFloat3
    pub scale: u32, // original: SVMInputFloat
    pub ior: u32, // original: SVMInputFloat
    pub anisotropy: u32, // original: SVMInputFloat
    pub roughness: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodePrincipledBsdfData {
    pub distribution: u32, // original: ClosureType
    pub ior: u32, // original: SVMInputFloat
    pub roughness: u32, // original: SVMInputFloat
    pub sheen_weight: u32, // original: SVMInputFloat
    pub coat_weight: u32, // original: SVMInputFloat
    pub metallic: u32, // original: SVMInputFloat
    pub transmission_weight: u32, // original: SVMInputFloat
    pub subsurface_weight: u32, // original: SVMInputFloat
    pub base_color: u32, // original: SVMInputFloat3
    pub alpha: u32, // original: SVMInputFloat
    pub diffuse_roughness: u32, // original: SVMInputFloat
    pub normal_offset: u8, // original: SVMStackOffset
    pub tangent_offset: u8, // original: SVMStackOffset
    pub coat_normal_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
    pub specular_tint: u32, // original: SVMInputFloat3
    pub specular_ior_level: u32, // original: SVMInputFloat
    pub anisotropic: u32, // original: SVMInputFloat
    pub anisotropic_rotation: u32, // original: SVMInputFloat
    pub transmission_dispersion_scale: u32, // original: SVMInputFloat
    pub transmission_dispersion_abbe_number: u32, // original: SVMInputFloat
    pub emission_color: u32, // original: SVMInputFloat3
    pub emission_strength: u32, // original: SVMInputFloat
    pub sheen_tint: u32, // original: SVMInputFloat3
    pub sheen_roughness: u32, // original: SVMInputFloat
    pub coat_tint: u32, // original: SVMInputFloat3
    pub coat_roughness: u32, // original: SVMInputFloat
    pub coat_ior: u32, // original: SVMInputFloat
    pub subsurface_method: u32, // original: ClosureType
    pub subsurface_radius: u32, // original: SVMInputFloat3
    pub subsurface_scale: u32, // original: SVMInputFloat
    pub subsurface_ior: u32, // original: SVMInputFloat
    pub subsurface_anisotropy: u32, // original: SVMInputFloat
    pub thin_film_thickness: u32, // original: SVMInputFloat
    pub thin_film_ior: u32, // original: SVMInputFloat
    pub thin_wall: u32, // original: SVMInputInt
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeOpenPBRBsdfData {
    pub base_weight: u32, // original: SVMInputFloat
    pub base_color: u32, // original: SVMInputFloat3
    pub base_metalness: u32, // original: SVMInputFloat
    pub base_diffuse_roughness: u32, // original: SVMInputFloat
    pub specular_weight: u32, // original: SVMInputFloat
    pub specular_color: u32, // original: SVMInputFloat3
    pub specular_roughness: u32, // original: SVMInputFloat
    pub specular_roughness_anisotropy: u32, // original: SVMInputFloat
    pub specular_ior: u32, // original: SVMInputFloat
    pub transmission_weight: u32, // original: SVMInputFloat
    pub transmission_color: u32, // original: SVMInputFloat3
    pub transmission_dispersion_scale: u32, // original: SVMInputFloat
    pub transmission_dispersion_abbe_number: u32, // original: SVMInputFloat
    pub subsurface_weight: u32, // original: SVMInputFloat
    pub subsurface_color: u32, // original: SVMInputFloat3
    pub subsurface_radius: u32, // original: SVMInputFloat
    pub subsurface_radius_scale: u32, // original: SVMInputFloat3
    pub subsurface_scatter_anisotropy: u32, // original: SVMInputFloat
    pub coat_weight: u32, // original: SVMInputFloat
    pub coat_color: u32, // original: SVMInputFloat3
    pub coat_roughness: u32, // original: SVMInputFloat
    pub coat_roughness_anisotropy: u32, // original: SVMInputFloat
    pub coat_ior: u32, // original: SVMInputFloat
    pub coat_darkening: u32, // original: SVMInputFloat
    pub fuzz_weight: u32, // original: SVMInputFloat
    pub fuzz_color: u32, // original: SVMInputFloat3
    pub fuzz_roughness: u32, // original: SVMInputFloat
    pub thin_film_weight: u32, // original: SVMInputFloat
    pub thin_film_thickness: u32, // original: SVMInputFloat
    pub thin_film_ior: u32, // original: SVMInputFloat
    pub emission_luminance: u32, // original: SVMInputFloat
    pub emission_color: u32, // original: SVMInputFloat3
    pub geometry_opacity: u32, // original: SVMInputFloat
    pub geometry_thin_walled: u32, // original: SVMInputInt
    pub geometry_normal_offset: u8, // original: SVMStackOffset
    pub geometry_tangent_offset: u8, // original: SVMStackOffset
    pub geometry_coat_normal_offset: u8, // original: SVMStackOffset
    pub geometry_coat_tangent_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodePrincipledHairBsdfData {
    pub parametrization: u32, // original: NodePrincipledHairParametrization
    pub color: u32, // original: SVMInputFloat3
    pub tint: u32, // original: SVMInputFloat3
    pub absorption_coefficient: u32, // original: SVMInputFloat3
    pub roughness: u32, // original: SVMInputFloat
    pub random_roughness: u32, // original: SVMInputFloat
    pub offset: u32, // original: SVMInputFloat
    pub ior: u32, // original: SVMInputFloat
    pub random: u32, // original: SVMInputFloat
    pub melanin: u32, // original: SVMInputFloat
    pub melanin_redness: u32, // original: SVMInputFloat
    pub coat: u32, // original: SVMInputFloat
    pub aspect_ratio: u32, // original: SVMInputFloat
    pub radial_roughness: u32, // original: SVMInputFloat
    pub random_color: u32, // original: SVMInputFloat
    pub R: u32, // original: SVMInputFloat
    pub TT: u32, // original: SVMInputFloat
    pub TRT: u32, // original: SVMInputFloat
    pub attr_random: i32, // original: int
    pub attr_normal: i32, // original: int
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeBevel {
    pub radius: u32, // original: SVMInputFloat
    pub num_samples: u8, // original: uint8_t
    pub normal_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 1], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeAmbientOcclusion {
    pub color: u32, // original: SVMInputFloat3
    pub dist: u32, // original: SVMInputFloat
    pub flags: u8, // original: uint8_t
    pub samples: u8, // original: uint8_t
    pub normal_offset: u8, // original: SVMStackOffset
    pub out_ao_offset: u8, // original: SVMStackOffset
    pub out_color_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeRaycast {
    pub position: u32, // original: SVMInputFloat3
    pub direction: u32, // original: SVMInputFloat3
    pub distance: u32, // original: SVMInputFloat
    pub bump_filter_width: f32, // original: float
    pub only_local: u8, // original: uint8_t
    pub num_attributes: u16, // original: uint16_t
    pub is_hit_offset: u8, // original: SVMStackOffset
    pub is_self_hit_offset: u8, // original: SVMStackOffset
    pub hit_distance_offset: u8, // original: SVMStackOffset
    pub hit_position_offset: u8, // original: SVMStackOffset
    pub hit_normal_offset: u8, // original: SVMStackOffset
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeAOVColor {
    pub aov_offset: i32, // original: int
    pub color: u32, // original: SVMInputFloat3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeAOVValue {
    pub aov_offset: i32, // original: int
    pub value: u32, // original: SVMInputFloat
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeRadialTiling {
    pub vector: u32, // original: SVMInputFloat3
    pub r_gon_sides: u32, // original: SVMInputFloat
    pub r_gon_roundness: u32, // original: SVMInputFloat
    pub normalize_r_gon_parameter: u8, // original: uint8_t
    pub segment_coordinates_offset: u8, // original: SVMStackOffset
    pub segment_id_offset: u8, // original: SVMStackOffset
    pub max_unit_parameter_offset: u8, // original: SVMStackOffset
    pub x_axis_A_angle_bisector_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 3], // original: uint8_t
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeTextureMapping {
    pub vec_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
    pub tfm: [[f32; 4]; 3], // original: PackedTransform
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeMinMax {
    pub vec_offset: u8, // original: SVMStackOffset
    pub out_offset: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
    pub mn: [f32; 3], // original: packed_float3
    pub mx: [f32; 3], // original: packed_float3
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SVMNodeSceneTime {
    pub seconds_out: u8, // original: SVMStackOffset
    pub frame_out: u8, // original: SVMStackOffset
    pub _pad: [u8; 2], // original: uint8_t
}

pub const SVM_NODE_STRUCT_COUNT: usize = 107;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert!(SVM_NODE_STRUCT_COUNT>80); assert_eq!(std::mem::size_of::<SVMNodeValueF>()%4,0); }
}
