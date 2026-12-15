//! Rust port of the draw shader cache.
//!
//! Upstream lazily compiles one shader per create-info name and keeps
//! them in a static cache released on shutdown. Here the cache stores
//! the resolved info names; accessors return the same records, and
//! `drw_shaders_free` drops the cache contents.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_shader.cc";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written";

pub const SHADER_CUSTOM_DATA_INTERP_MAX_DIMENSIONS: usize = 4;
pub const SUBDIVISION_MAX_SHADERS: usize = 17;
pub const GPU_COMP_MAX: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shader {
    pub info_name: &'static str,
}

impl Shader {
    pub const fn new(info_name: &'static str) -> Self {
        Self { info_name }
    }
}

/// Owned-name variant for the generated custom-data shader names.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OwnedShader {
    pub info_name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CurvesEvalShader {
    #[default]
    Position = 0,
    Float = 1,
    Float2 = 2,
    Float3 = 3,
    Float4 = 4,
    LengthIntercept = 5,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GSplatEvalShader {
    #[default]
    Ellipses = 0,
    Radiance = 1,
    EllipsesRadiance = 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GpuVertCompType {
    #[default]
    I8 = 0,
    U8 = 1,
    I16 = 2,
    U16 = 3,
    I32 = 4,
    U32 = 5,
    F32 = 6,
    I10 = 7,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SubdivShaderType {
    #[default]
    BufferLines = 0,
    BufferLinesLoose = 1,
    BufferEdgeFac = 2,
    BufferLnor = 3,
    BufferTris = 4,
    BufferTrisMultipleMaterials = 5,
    BufferNormalsAccumulate = 6,
    BufferPaintOverlayFlag = 7,
    PatchEvaluation = 8,
    PatchEvaluationFvar = 9,
    PatchEvaluationFaceDots = 10,
    PatchEvaluationFaceDotsWithNormals = 11,
    PatchEvaluationOrco = 12,
    CompCustomDataInterp = 13,
    BufferSculptData = 14,
    BufferUvStretchAngle = 15,
    BufferUvStretchArea = 16,
}

impl SubdivShaderType {
    fn from_index(index: usize) -> Option<Self> {
        use SubdivShaderType::*;
        Some(match index {
            0 => BufferLines,
            1 => BufferLinesLoose,
            2 => BufferEdgeFac,
            3 => BufferLnor,
            4 => BufferTris,
            5 => BufferTrisMultipleMaterials,
            6 => BufferNormalsAccumulate,
            7 => BufferPaintOverlayFlag,
            8 => PatchEvaluation,
            9 => PatchEvaluationFvar,
            10 => PatchEvaluationFaceDots,
            11 => PatchEvaluationFaceDotsWithNormals,
            12 => PatchEvaluationOrco,
            13 => CompCustomDataInterp,
            14 => BufferSculptData,
            15 => BufferUvStretchAngle,
            16 => BufferUvStretchArea,
            _ => return None,
        })
    }
}

/// Create-info name for a subdivision shader. The custom-data kind has
/// no single name (it is parameterized), so it yields `None`.
pub fn get_subdiv_shader_info_name(shader_type: SubdivShaderType) -> Option<&'static str> {
    use SubdivShaderType::*;
    Some(match shader_type {
        BufferLines => "subdiv_lines",
        BufferLinesLoose => "subdiv_lines_loose",
        BufferTris => "subdiv_tris_single_material",
        BufferTrisMultipleMaterials => "subdiv_tris_multiple_materials",
        BufferEdgeFac => "subdiv_edge_fac",
        BufferSculptData => "subdiv_sculpt_data",
        PatchEvaluation => "subdiv_patch_evaluation_verts",
        PatchEvaluationFvar => "subdiv_patch_evaluation_fvar",
        PatchEvaluationFaceDots => "subdiv_patch_evaluation_fdots",
        PatchEvaluationFaceDotsWithNormals => "subdiv_patch_evaluation_fdots_normals",
        PatchEvaluationOrco => "subdiv_patch_evaluation_verts_orcos",
        BufferUvStretchAngle => "subdiv_edituv_stretch_angle",
        BufferUvStretchArea => "subdiv_edituv_stretch_area",
        BufferNormalsAccumulate => "subdiv_normals_accumulate",
        BufferPaintOverlayFlag => "subdiv_paint_overlay_flag",
        BufferLnor => "subdiv_loop_normals",
        CompCustomDataInterp => return None,
    })
}

/// Generated name for a custom-data interpolation shader, or `None`
/// for component types upstream never builds.
pub fn subdiv_custom_data_info_name(comp_type: GpuVertCompType, dimensions: i32) -> Option<String> {
    debug_assert!((1..=SHADER_CUSTOM_DATA_INTERP_MAX_DIMENSIONS as i32).contains(&dimensions));
    if comp_type == GpuVertCompType::U16 {
        debug_assert_eq!(dimensions, 4);
    }
    let dimension_name = ["_1d", "_2d", "_3d", "_4d"].get((dimensions - 1) as usize)?;
    let comp_suffix = match comp_type {
        GpuVertCompType::U16 => "_u16",
        GpuVertCompType::I32 => "_i32",
        GpuVertCompType::F32 => "_f32",
        _ => return None,
    };
    Some(format!("subdiv_custom_data_interp{dimension_name}{comp_suffix}"))
}

/// The static shader cache: one slot per accessor family.
#[derive(Clone, Debug)]
pub struct ShaderCache {
    pub curves_topology: Shader,
    pub curves_evaluate_position: Shader,
    pub curves_evaluate_float4: Shader,
    pub curves_evaluate_float3: Shader,
    pub curves_evaluate_float2: Shader,
    pub curves_evaluate_float: Shader,
    pub curves_evaluate_length_intercept: Shader,
    pub gsplat_compute_ellipses: Shader,
    pub gsplat_compute_radiance: Shader,
    pub gsplat_compute_ellipses_radiance: Shader,
    pub debug_draw_display: Shader,
    pub draw_visibility_compute: Shader,
    pub draw_view_finalize: Shader,
    pub draw_resource_finalize: Shader,
    pub draw_command_generate: Shader,
    /// Indexed by element size in 32-bit words, minus one.
    pub mesh_gather: [Shader; 4],
    pub mesh_scatter_faces: [Shader; 4],
    pub mesh_compress_normals_lq: Shader,
    pub mesh_compress_normals_hq: Shader,
    pub subdiv: [Option<Shader>; SUBDIVISION_MAX_SHADERS],
    pub subdiv_custom_data: [[Option<OwnedShader>; GPU_COMP_MAX];
        SHADER_CUSTOM_DATA_INTERP_MAX_DIMENSIONS],
    pub subdiv_interp_corner_normals_lq: Shader,
    pub subdiv_interp_corner_normals_hq: Shader,
}

impl Default for ShaderCache {
    fn default() -> Self {
        Self::new()
    }
}

impl ShaderCache {
    pub fn new() -> Self {
        let mut subdiv = [None; SUBDIVISION_MAX_SHADERS];
        for (index, slot) in subdiv.iter_mut().enumerate() {
            let kind = SubdivShaderType::from_index(index).expect("index in range");
            if kind == SubdivShaderType::CompCustomDataInterp {
                continue;
            }
            *slot = get_subdiv_shader_info_name(kind).map(Shader::new);
        }
        let mut subdiv_custom_data: [[Option<OwnedShader>; GPU_COMP_MAX];
            SHADER_CUSTOM_DATA_INTERP_MAX_DIMENSIONS] = Default::default();
        for dimension in 0..SHADER_CUSTOM_DATA_INTERP_MAX_DIMENSIONS {
            for comp_type in [GpuVertCompType::U16, GpuVertCompType::I32, GpuVertCompType::F32] {
                let name = subdiv_custom_data_info_name(comp_type, dimension as i32 + 1)
                    .expect("built combination");
                subdiv_custom_data[dimension][comp_type as usize] =
                    Some(OwnedShader { info_name: name });
            }
        }
        Self {
            curves_topology: Shader::new("draw_curves_topology"),
            curves_evaluate_position: Shader::new("draw_curves_interpolate_position"),
            curves_evaluate_float4: Shader::new("draw_curves_interpolate_float4_attribute"),
            curves_evaluate_float3: Shader::new("draw_curves_interpolate_float3_attribute"),
            curves_evaluate_float2: Shader::new("draw_curves_interpolate_float2_attribute"),
            curves_evaluate_float: Shader::new("draw_curves_interpolate_float_attribute"),
            curves_evaluate_length_intercept: Shader::new("draw_curves_evaluate_length_intercept"),
            gsplat_compute_ellipses: Shader::new("draw_gsplat_compute_ellipses"),
            gsplat_compute_radiance: Shader::new("draw_gsplat_compute_radiance"),
            gsplat_compute_ellipses_radiance: Shader::new("draw_gsplat_compute_ellipses_radiance"),
            debug_draw_display: Shader::new("draw_debug_draw_display"),
            draw_visibility_compute: Shader::new("draw_visibility_compute"),
            draw_view_finalize: Shader::new("draw_view_finalize"),
            draw_resource_finalize: Shader::new("draw_resource_finalize"),
            draw_command_generate: Shader::new("draw_command_generate"),
            mesh_gather: [
                Shader::new("draw_mesh_gather_4"),
                Shader::new("draw_mesh_gather_8"),
                Shader::new("draw_mesh_gather_12"),
                Shader::new("draw_mesh_gather_16"),
            ],
            mesh_scatter_faces: [
                Shader::new("draw_mesh_scatter_faces_4"),
                Shader::new("draw_mesh_scatter_faces_8"),
                Shader::new("draw_mesh_scatter_faces_12"),
                Shader::new("draw_mesh_scatter_faces_16"),
            ],
            mesh_compress_normals_lq: Shader::new("draw_mesh_compress_normal_lq"),
            mesh_compress_normals_hq: Shader::new("draw_mesh_compress_normal_hq"),
            subdiv,
            subdiv_custom_data,
            subdiv_interp_corner_normals_lq: Shader::new("subdiv_custom_data_interp_4d_i10_normalize"),
            subdiv_interp_corner_normals_hq: Shader::new("subdiv_custom_data_interp_4d_i16_normalize"),
        }
    }

    pub fn curves_topology_get(&self) -> Shader {
        self.curves_topology
    }
    pub fn curves_refine_get(&self, kind: CurvesEvalShader) -> Shader {
        match kind {
            CurvesEvalShader::Position => self.curves_evaluate_position,
            CurvesEvalShader::Float4 => self.curves_evaluate_float4,
            CurvesEvalShader::Float3 => self.curves_evaluate_float3,
            CurvesEvalShader::Float2 => self.curves_evaluate_float2,
            CurvesEvalShader::Float => self.curves_evaluate_float,
            CurvesEvalShader::LengthIntercept => self.curves_evaluate_length_intercept,
        }
    }
    pub fn gsplat_compute_get(&self, kind: GSplatEvalShader) -> Shader {
        match kind {
            GSplatEvalShader::Ellipses => self.gsplat_compute_ellipses,
            GSplatEvalShader::Radiance => self.gsplat_compute_radiance,
            GSplatEvalShader::EllipsesRadiance => self.gsplat_compute_ellipses_radiance,
        }
    }
    pub fn debug_draw_display_get(&self) -> Shader {
        self.debug_draw_display
    }
    pub fn draw_visibility_compute_get(&self) -> Shader {
        self.draw_visibility_compute
    }
    pub fn draw_view_finalize_get(&self) -> Shader {
        self.draw_view_finalize
    }
    pub fn draw_resource_finalize_get(&self) -> Shader {
        self.draw_resource_finalize
    }
    pub fn draw_command_generate_get(&self) -> Shader {
        self.draw_command_generate
    }
    pub fn mesh_gather_get(&self, element_size: i32) -> Shader {
        debug_assert!(matches!(element_size, 4 | 8 | 12 | 16));
        self.mesh_gather[(element_size / 4 - 1) as usize]
    }
    pub fn mesh_scatter_faces_get(&self, element_size: i32) -> Shader {
        debug_assert!(matches!(element_size, 4 | 8 | 12 | 16));
        self.mesh_scatter_faces[(element_size / 4 - 1) as usize]
    }
    pub fn mesh_compress_normals_get(&self, use_hq: bool) -> Shader {
        if use_hq { self.mesh_compress_normals_hq } else { self.mesh_compress_normals_lq }
    }
    pub fn subdiv_get(&self, kind: SubdivShaderType) -> Option<Shader> {
        debug_assert_ne!(kind, SubdivShaderType::CompCustomDataInterp);
        self.subdiv[kind as usize]
    }
    pub fn subdiv_custom_data_get(
        &self,
        comp_type: GpuVertCompType,
        dimensions: i32,
    ) -> Option<&OwnedShader> {
        self.subdiv_custom_data
            .get((dimensions - 1) as usize)?
            .get(comp_type as usize)?
            .as_ref()
    }
    pub fn subdiv_interp_corner_normals_get(&self, use_hq: bool) -> Shader {
        if use_hq {
            self.subdiv_interp_corner_normals_hq
        } else {
            self.subdiv_interp_corner_normals_lq
        }
    }
}

/// Release the cache (upstream also unbinds the current shader).
pub fn drw_shaders_free(cache: &mut Option<ShaderCache>) {
    *cache = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subdiv_names_cover_all_but_custom_data() {
        let cache = ShaderCache::new();
        for index in 0..SUBDIVISION_MAX_SHADERS {
            let kind = SubdivShaderType::from_index(index).unwrap();
            if kind == SubdivShaderType::CompCustomDataInterp {
                assert_eq!(get_subdiv_shader_info_name(kind), None);
                assert_eq!(cache.subdiv[index], None);
            } else {
                assert!(cache.subdiv_get(kind).is_some());
            }
        }
        assert_eq!(
            cache.subdiv_get(SubdivShaderType::BufferTris).unwrap().info_name,
            "subdiv_tris_single_material"
        );
    }

    #[test]
    fn custom_data_names_are_generated() {
        let cache = ShaderCache::new();
        assert_eq!(
            cache.subdiv_custom_data_get(GpuVertCompType::F32, 2).unwrap().info_name,
            "subdiv_custom_data_interp_2d_f32"
        );
        assert_eq!(
            cache.subdiv_custom_data_get(GpuVertCompType::U16, 4).unwrap().info_name,
            "subdiv_custom_data_interp_4d_u16"
        );
        assert_eq!(cache.subdiv_custom_data_get(GpuVertCompType::I8, 1), None);
    }

    #[test]
    fn accessor_tables() {
        let cache = ShaderCache::new();
        assert_eq!(cache.mesh_gather_get(12).info_name, "draw_mesh_gather_12");
        assert_eq!(cache.mesh_scatter_faces_get(4).info_name, "draw_mesh_scatter_faces_4");
        assert_eq!(
            cache.curves_refine_get(CurvesEvalShader::Float).info_name,
            "draw_curves_interpolate_float_attribute"
        );
        assert_eq!(
            cache.gsplat_compute_get(GSplatEvalShader::Radiance).info_name,
            "draw_gsplat_compute_radiance"
        );
        assert_eq!(cache.mesh_compress_normals_get(true).info_name, "draw_mesh_compress_normal_hq");
        let mut slot = Some(cache);
        drw_shaders_free(&mut slot);
        assert!(slot.is_none());
    }
}
