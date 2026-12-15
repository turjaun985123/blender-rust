// Subdivision Surface modifier glue: translating DNA modifier settings
// into subdiv `Settings`, runtime-data lifecycle, custom-normal
// detection and GPU-evaluation eligibility.
//
// Constants verified against DNA_modifier_types.h / DNA_userdef_types.h.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_modifier.cc";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: GPU capability queries (backend type, SSBO limit) and subdiv descriptor update_from_mesh modelled as injected inputs/trait; mesh attribute lookup reduced to a descriptor struct";

pub mod flags {
    pub const INCREMENTAL: i16 = 1 << 0;
    pub const DEBUG_INCR: i16 = 1 << 1;
    pub const CONTROL_EDGES: i16 = 1 << 2;
    pub const USE_CREASE: i16 = 1 << 4;
    pub const USE_CUSTOM_NORMALS: i16 = 1 << 5;
    pub const USE_RECURSIVE_SUBDIVISION: i16 = 1 << 6;
    pub const USE_ADAPTIVE_SUBDIVISION: i16 = 1 << 7;
}
pub const SUBSURF_TYPE_CATMULL_CLARK: i16 = 0;
pub const SUBSURF_TYPE_SIMPLE: i16 = 1;
pub const USER_GPU_FLAG_SUBDIVISION_EVALUATION: i32 = 1 << 3;
pub mod modifier_mode {
    pub const REALTIME: i32 = 1 << 0;
    pub const RENDER: i32 = 1 << 1;
    pub const EDITMODE: i32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation {
    None,
    EdgeOnly,
    EdgeAndCorner,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolation {
    None,
    CornersOnly,
    CornersAndJunctions,
    CornersJunctionsAndConcave,
    Boundaries,
    All,
}

/// eSubsurfUVSmooth: NONE means smooth everywhere (linear interp ALL),
/// ALL means preserve everything (linear interp NONE); middle values
/// map in order. Verified against subdiv.cc conversion helpers.
pub fn fvar_interpolation_from_uv_smooth(uv_smooth: i16) -> FVarLinearInterpolation {
    use FVarLinearInterpolation::*;
    match uv_smooth {
        0 => All,
        1 => CornersOnly,
        2 => CornersAndJunctions,
        3 => CornersJunctionsAndConcave,
        4 => Boundaries,
        5 => None,
        _ => All,
    }
}
/// SUBSURF_BOUNDARY_SMOOTH_ALL=0 sharpens nothing extra beyond edges;
/// PRESERVE_CORNERS=1 also sharpens corners. (Mapping as in subdiv.cc:
/// all -> edge-only interpolation off, preserve -> edge+corner.)
pub fn vtx_boundary_interpolation_from_subsurf(boundary_smooth: i16) -> VtxBoundaryInterpolation {
    if boundary_smooth == 1 {
        VtxBoundaryInterpolation::EdgeAndCorner
    } else {
        VtxBoundaryInterpolation::EdgeOnly
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub is_simple: bool,
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            is_simple: false,
            is_adaptive: true,
            level: 0,
            use_creases: false,
            vtx_boundary_interpolation: VtxBoundaryInterpolation::EdgeOnly,
            fvar_linear_interpolation: FVarLinearInterpolation::Boundaries,
        }
    }
}

/// DNA SubsurfModifierData fields used here, with DNA defaults.
#[derive(Clone, Copy, Debug)]
pub struct SubsurfModifierData {
    pub subdiv_type: i16,
    pub levels: i16,
    pub render_levels: i16,
    pub flags: i16,
    pub uv_smooth: i16,
    pub quality: i16,
    pub boundary_smooth: i16,
}
impl Default for SubsurfModifierData {
    fn default() -> Self {
        Self {
            subdiv_type: SUBSURF_TYPE_CATMULL_CLARK,
            levels: 1,
            render_levels: 2,
            flags: flags::USE_CREASE | flags::CONTROL_EDGES,
            uv_smooth: 4, // PRESERVE_BOUNDARIES
            quality: 3,
            boundary_smooth: 0, // SMOOTH_ALL
        }
    }
}

pub fn bke_subsurf_modifier_settings_init(
    smd: &SubsurfModifierData,
    use_render_params: bool,
) -> Settings {
    let requested = if use_render_params {
        smd.render_levels
    } else {
        smd.levels
    } as i32;
    let is_simple = smd.subdiv_type == SUBSURF_TYPE_SIMPLE;
    let is_adaptive = smd.flags & flags::USE_RECURSIVE_SUBDIVISION == 0;
    Settings {
        is_simple,
        is_adaptive,
        // Simple subdivision always isolates one level; adaptive uses
        // quality as isolation level, recursive uses requested levels.
        level: if is_simple {
            1
        } else if is_adaptive {
            smd.quality as i32
        } else {
            requested
        },
        use_creases: smd.flags & flags::USE_CREASE != 0,
        vtx_boundary_interpolation: vtx_boundary_interpolation_from_subsurf(smd.boundary_smooth),
        fvar_linear_interpolation: fvar_interpolation_from_uv_smooth(smd.uv_smooth),
    }
}

#[derive(Clone, Debug)]
pub struct SubsurfRuntimeData<S = ()> {
    pub settings: Settings,
    pub used_cpu: i32,
    pub used_gpu: i32,
    pub subdiv_cpu: Option<S>,
    pub subdiv_gpu: Option<S>,
}
impl<S> Default for SubsurfRuntimeData<S> {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            used_cpu: 0,
            used_gpu: 0,
            subdiv_cpu: None,
            subdiv_gpu: None,
        }
    }
}

/// Returns false when level is 0 (modifier effectively disabled), but
/// still refreshes settings on already-allocated runtime data.
pub fn bke_subsurf_modifier_runtime_init<S>(
    smd: &SubsurfModifierData,
    runtime: &mut Option<SubsurfRuntimeData<S>>,
    use_render_params: bool,
) -> bool {
    let settings = bke_subsurf_modifier_settings_init(smd, use_render_params);
    if settings.level == 0 {
        if let Some(rt) = runtime {
            rt.settings = settings;
            rt.used_cpu = 0;
            rt.used_gpu = 0;
        }
        return false;
    }
    let rt = runtime.get_or_insert_with(SubsurfRuntimeData::default);
    rt.settings = settings;
    true
}

/// What the mesh side must tell us about its `custom_normal` attribute
/// and normals domain.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeshNormalInfo {
    /// custom_normal exists, is corner-domain and Int16_2D typed.
    pub has_custom_loop_normals_attr: bool,
    pub normals_domain_is_corner: bool,
}

pub fn bke_subsurf_modifier_use_custom_loop_normals(
    smd: &SubsurfModifierData,
    mesh: &MeshNormalInfo,
) -> bool {
    smd.flags & flags::USE_CUSTOM_NORMALS != 0 && mesh.has_custom_loop_normals_attr
}
pub fn bke_subsurf_modifier_has_split_normals(
    smd: &SubsurfModifierData,
    mesh: &MeshNormalInfo,
) -> bool {
    bke_subsurf_modifier_use_custom_loop_normals(smd, mesh) || mesh.normals_domain_is_corner
}

/// Injected GPU capability snapshot (original queries GPU_context).
#[derive(Clone, Copy, Debug)]
pub struct GpuCapabilities {
    pub backend_is_none: bool,
    pub max_compute_shader_storage_blocks: i32,
    pub max_gpu_subdiv_ssbos: i32,
    pub user_gpu_flag: i32,
}
impl GpuCapabilities {
    fn gpu_subdiv_user_enabled(&self) -> bool {
        self.user_gpu_flag & USER_GPU_FLAG_SUBDIVISION_EVALUATION != 0
    }
}

pub fn is_subdivision_evaluation_possible_on_gpu(gpu: &GpuCapabilities) -> bool {
    !gpu.backend_is_none
        && gpu.max_compute_shader_storage_blocks >= gpu.max_gpu_subdiv_ssbos
}

/// Split normals force GPU subdiv off, but only report "force disable"
/// when GPU subdiv would otherwise actually run.
pub fn bke_subsurf_modifier_force_disable_gpu_evaluation_for_mesh(
    smd: &SubsurfModifierData,
    mesh: &MeshNormalInfo,
    gpu: &GpuCapabilities,
) -> bool {
    if !gpu.gpu_subdiv_user_enabled() || !is_subdivision_evaluation_possible_on_gpu(gpu) {
        return false;
    }
    bke_subsurf_modifier_has_split_normals(smd, mesh)
}
pub fn bke_subsurf_modifier_can_do_gpu_subdiv(
    smd: &SubsurfModifierData,
    mesh: &MeshNormalInfo,
    gpu: &GpuCapabilities,
) -> bool {
    gpu.gpu_subdiv_user_enabled()
        && is_subdivision_evaluation_possible_on_gpu(gpu)
        && !bke_subsurf_modifier_has_split_normals(smd, mesh)
}

/// Ensure the CPU or GPU subdiv descriptor, refreshing the frame
/// countdown. `update` stands in for subdiv::update_from_mesh.
pub fn bke_subsurf_modifier_subdiv_descriptor_ensure<S, F>(
    runtime: &mut SubsurfRuntimeData<S>,
    for_draw_code: bool,
    update: F,
) -> &mut Option<S>
where
    F: FnOnce(Option<S>, &Settings) -> Option<S>,
{
    if for_draw_code {
        runtime.used_gpu = 2;
        let old = runtime.subdiv_gpu.take();
        runtime.subdiv_gpu = update(old, &runtime.settings);
        &mut runtime.subdiv_gpu
    } else {
        runtime.used_cpu = 2;
        let old = runtime.subdiv_cpu.take();
        runtime.subdiv_cpu = update(old, &runtime.settings);
        &mut runtime.subdiv_cpu
    }
}

pub fn bke_subsurf_modifier_eval_required_mode(is_final_render: bool, is_edit_mode: bool) -> i32 {
    if is_final_render {
        modifier_mode::RENDER
    } else {
        modifier_mode::REALTIME | if is_edit_mode { modifier_mode::EDITMODE } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_levels() {
        let mut smd = SubsurfModifierData::default();
        // Adaptive: quality wins over levels.
        assert_eq!(bke_subsurf_modifier_settings_init(&smd, false).level, 3);
        smd.flags |= flags::USE_RECURSIVE_SUBDIVISION;
        assert_eq!(bke_subsurf_modifier_settings_init(&smd, false).level, 1);
        assert_eq!(bke_subsurf_modifier_settings_init(&smd, true).level, 2);
        smd.subdiv_type = SUBSURF_TYPE_SIMPLE;
        assert_eq!(bke_subsurf_modifier_settings_init(&smd, true).level, 1);
    }
    #[test]
    fn runtime_disabled_at_zero() {
        let mut smd = SubsurfModifierData::default();
        smd.flags |= flags::USE_RECURSIVE_SUBDIVISION;
        smd.levels = 0;
        let mut rt: Option<SubsurfRuntimeData> = None;
        assert!(!bke_subsurf_modifier_runtime_init(&smd, &mut rt, false));
        assert!(rt.is_none());
        smd.levels = 2;
        assert!(bke_subsurf_modifier_runtime_init(&smd, &mut rt, false));
        assert_eq!(rt.unwrap().settings.level, 2);
    }
    #[test]
    fn gpu_rules() {
        let mut smd = SubsurfModifierData::default();
        smd.flags |= flags::USE_CUSTOM_NORMALS;
        let mesh = MeshNormalInfo {
            has_custom_loop_normals_attr: true,
            normals_domain_is_corner: false,
        };
        let gpu = GpuCapabilities {
            backend_is_none: false,
            max_compute_shader_storage_blocks: 16,
            max_gpu_subdiv_ssbos: 8,
            user_gpu_flag: USER_GPU_FLAG_SUBDIVISION_EVALUATION,
        };
        assert!(bke_subsurf_modifier_has_split_normals(&smd, &mesh));
        assert!(!bke_subsurf_modifier_can_do_gpu_subdiv(&smd, &mesh, &gpu));
        assert!(bke_subsurf_modifier_force_disable_gpu_evaluation_for_mesh(
            &smd, &mesh, &gpu
        ));
        let gpu_off = GpuCapabilities {
            user_gpu_flag: 0,
            ..gpu
        };
        assert!(!bke_subsurf_modifier_force_disable_gpu_evaluation_for_mesh(
            &smd, &mesh, &gpu_off
        ));
    }
    #[test]
    fn required_mode() {
        assert_eq!(bke_subsurf_modifier_eval_required_mode(true, true), 2);
        assert_eq!(bke_subsurf_modifier_eval_required_mode(false, true), 1 | 4);
        assert_eq!(bke_subsurf_modifier_eval_required_mode(false, false), 1);
    }
}
