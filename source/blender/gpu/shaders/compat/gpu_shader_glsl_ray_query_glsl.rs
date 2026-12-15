//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/compat/gpu_shader_glsl_ray_query.glsl`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/compat/gpu_shader_glsl_ray_query.glsl";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: C++ template/operator and backend type surface not fully mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#pragma no_processing

#ifdef GPU_EXT_RAY_QUERY

#  define gpu_RayFlagsNone gl_RayFlagsNoneEXT
#  define gpu_RayFlagsOpaque gl_RayFlagsOpaqueEXT
#  define gpu_RayFlagsNoOpaque gl_RayFlagsNoOpaqueEXT
#  define gpu_RayFlagsTerminateOnFirstHit gl_RayFlagsTerminateOnFirstHitEXT
#  define gpu_RayFlagsSkipClosestHitShader gl_RayFlagsSkipClosestHitShaderEXT
#  define gpu_RayFlagsCullBackFacingTriangles gl_RayFlagsCullBackFacingTrianglesEXT
#  define gpu_RayFlagsCullFrontFacingTriangles gl_RayFlagsCullFrontFacingTrianglesEXT
#  define gpu_RayFlagsCullOpaque gl_RayFlagsCullOpaqueEXT
#  define gpu_RayFlagsCullNoOpaque gl_RayFlagsCullNoOpaqueEXT

#  define gpu_RayQueryCommittedIntersectionNone gl_RayQueryCommittedIntersectionNoneEXT
#  define gpu_RayQueryCommittedIntersectionTriangle gl_RayQueryCommittedIntersectionTriangleEXT
#  define gpu_RayQueryCommittedIntersectionGenerated gl_RayQueryCommittedIntersectionGeneratedEXT
#  define gpu_RayQueryCandidateIntersectionTriangle gl_RayQueryCandidateIntersectionTriangleEXT
#  define gpu_RayQueryCandidateIntersectionAABB gl_RayQueryCandidateIntersectionAABBEXT

#  define rayQuery rayQueryEXT
#  define accelerationStructure accelerationStructureEXT

#  define rayQueryInitialize rayQueryInitializeEXT
#  define rayQueryProceed rayQueryProceedEXT
#  define rayQueryTerminate rayQueryTerminateEXT
#  define rayQueryGenerateIntersection rayQueryGenerateIntersectionEXT
#  define rayQueryConfirmIntersection rayQueryConfirmIntersectionEXT
#  define rayQueryGetIntersectionType rayQueryGetIntersectionTypeEXT
#  define rayQueryGetRayTMin rayQueryGetRayTMinEXT
#  define rayQueryGetWorldRayOrigin rayQueryGetWorldRayOriginEXT
#  define rayQueryGetWorldRayDirection rayQueryGetWorldRayDirectionEXT
#  define rayQueryGetIntersectionT rayQueryGetIntersectionTEXT
#  define rayQueryGetIntersectionInstanceId rayQueryGetIntersectionInstanceIdEXT
#  define rayQueryGetIntersectionInstanceCustomIndex rayQueryGetIntersectionInstanceCustomIndexEXT
#  define rayQueryGetIntersectionGeometryIndex rayQueryGetIntersectionGeometryIndexEXT
#  define rayQueryGetIntersectionPrimitiveIndex rayQueryGetIntersectionPrimitiveIndexEXT
#  define rayQueryGetIntersectionBarycentrics rayQueryGetIntersectionBarycentricsEXT
#  define rayQueryGetIntersectionFrontFace rayQueryGetIntersectionFrontFaceEXT
#  define rayQueryGetIntersectionCandidateAABBOpaque rayQueryGetIntersectionCandidateAABBOpaqueEXT
#  define rayQueryGetIntersectionObjectRayDirection rayQueryGetIntersectionObjectRayDirectionEXT
#  define rayQueryGetIntersectionObjectRayOrigin rayQueryGetIntersectionObjectRayOriginEXT
#  define rayQueryGetIntersectionObjectToWorld rayQueryGetIntersectionObjectToWorldEXT
#  define rayQueryGetIntersectionWorldToObject rayQueryGetIntersectionWorldToObjectEXT

#endif
"###;

pub const INCLUDES: &[&str] = &[];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "# define gpu_RayFlagsNone gl_RayFlagsNoneEXT",
    "# define gpu_RayFlagsOpaque gl_RayFlagsOpaqueEXT",
    "# define gpu_RayFlagsNoOpaque gl_RayFlagsNoOpaqueEXT",
    "# define gpu_RayFlagsTerminateOnFirstHit gl_RayFlagsTerminateOnFirstHitEXT",
    "# define gpu_RayFlagsSkipClosestHitShader gl_RayFlagsSkipClosestHitShaderEXT",
    "# define gpu_RayFlagsCullBackFacingTriangles gl_RayFlagsCullBackFacingTrianglesEXT",
    "# define gpu_RayFlagsCullFrontFacingTriangles gl_RayFlagsCullFrontFacingTrianglesEXT",
    "# define gpu_RayFlagsCullOpaque gl_RayFlagsCullOpaqueEXT",
    "# define gpu_RayFlagsCullNoOpaque gl_RayFlagsCullNoOpaqueEXT",
    "# define gpu_RayQueryCommittedIntersectionNone gl_RayQueryCommittedIntersectionNoneEXT",
    "# define gpu_RayQueryCommittedIntersectionTriangle gl_RayQueryCommittedIntersectionTriangleEXT",
    "# define gpu_RayQueryCommittedIntersectionGenerated gl_RayQueryCommittedIntersectionGeneratedEXT",
    "# define gpu_RayQueryCandidateIntersectionTriangle gl_RayQueryCandidateIntersectionTriangleEXT",
    "# define gpu_RayQueryCandidateIntersectionAABB gl_RayQueryCandidateIntersectionAABBEXT",
    "# define rayQuery rayQueryEXT",
    "# define accelerationStructure accelerationStructureEXT",
    "# define rayQueryInitialize rayQueryInitializeEXT",
    "# define rayQueryProceed rayQueryProceedEXT",
    "# define rayQueryTerminate rayQueryTerminateEXT",
    "# define rayQueryGenerateIntersection rayQueryGenerateIntersectionEXT",
    "# define rayQueryConfirmIntersection rayQueryConfirmIntersectionEXT",
    "# define rayQueryGetIntersectionType rayQueryGetIntersectionTypeEXT",
    "# define rayQueryGetRayTMin rayQueryGetRayTMinEXT",
    "# define rayQueryGetWorldRayOrigin rayQueryGetWorldRayOriginEXT",
    "# define rayQueryGetWorldRayDirection rayQueryGetWorldRayDirectionEXT",
    "# define rayQueryGetIntersectionT rayQueryGetIntersectionTEXT",
    "# define rayQueryGetIntersectionInstanceId rayQueryGetIntersectionInstanceIdEXT",
    "# define rayQueryGetIntersectionInstanceCustomIndex rayQueryGetIntersectionInstanceCustomIndexEXT",
    "# define rayQueryGetIntersectionGeometryIndex rayQueryGetIntersectionGeometryIndexEXT",
    "# define rayQueryGetIntersectionPrimitiveIndex rayQueryGetIntersectionPrimitiveIndexEXT",
    "# define rayQueryGetIntersectionBarycentrics rayQueryGetIntersectionBarycentricsEXT",
    "# define rayQueryGetIntersectionFrontFace rayQueryGetIntersectionFrontFaceEXT",
    "# define rayQueryGetIntersectionCandidateAABBOpaque rayQueryGetIntersectionCandidateAABBOpaqueEXT",
    "# define rayQueryGetIntersectionObjectRayDirection rayQueryGetIntersectionObjectRayDirectionEXT",
    "# define rayQueryGetIntersectionObjectRayOrigin rayQueryGetIntersectionObjectRayOriginEXT",
    "# define rayQueryGetIntersectionObjectToWorld rayQueryGetIntersectionObjectToWorldEXT",
    "# define rayQueryGetIntersectionWorldToObject rayQueryGetIntersectionWorldToObjectEXT",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }

pub fn ray_query_clamp_t(t: f32, t_min: f32, t_max: f32) -> f32 { clampf(t, t_min, t_max) }
pub fn ray_query_hit_valid(t: f32, t_max: f32) -> bool { t >= 0.0 && t <= t_max }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}
