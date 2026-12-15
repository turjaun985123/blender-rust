//! Rust mirror of `engines/eevee/eevee_depth_of_field.hh`.
//! Two methods: projection-jitter accumulation (reference quality) and
//! post-process gather/scatter (after "Life of a Bokeh", SIGGRAPH 2018).
//! CPU-mirror: pass/texture/buffer descriptors and state; no GPU work.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_depth_of_field.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `DOF_MIP_COUNT` reduced-buffer mip levels.
pub const DOF_MIP_COUNT: usize = 4;
/// Inline capacity of scatter-list storage buffers.
pub const SCATTER_LIST_INLINE_CAPACITY: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamplerKind { NoFilter, Linear }

pub const NO_FILTER: SamplerKind = SamplerKind::NoFilter;
pub const WITH_FILTER: SamplerKind = SamplerKind::Linear;

/// Texture-from-pool descriptor (name only; allocation is GPU-side).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str }

const fn tex(name: &'static str) -> TextureDesc { TextureDesc { name } }

/// Per-view history texture for the stabilize pass; swapped with the
/// stabilize output to reuse previous history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthOfFieldBuffer {
    pub stabilize_history_tx: TextureDesc,
}

impl Default for DepthOfFieldBuffer {
    fn default() -> Self {
        Self { stabilize_history_tx: tex("dof_taa") }
    }
}

/// Two-deep swap chain of pooled textures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwapChain {
    pub textures: [TextureDesc; 2],
    pub current_index: usize,
}

impl SwapChain {
    pub const fn new(name: &'static str) -> Self {
        Self { textures: [tex(name), tex(name)], current_index: 0 }
    }
    pub fn current(&self) -> TextureDesc { self.textures[self.current_index] }
    pub fn previous(&self) -> TextureDesc { self.textures[1 - self.current_index] }
    pub fn swap(&mut self) { self.current_index = 1 - self.current_index; }
}

/// Pass descriptor with dispatch size (-1 = unset, as in the original).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc {
    pub name: &'static str,
    pub dispatch_size: [i32; 3],
}

impl PassDesc {
    pub const fn new(name: &'static str) -> Self {
        Self { name, dispatch_size: [-1, -1, -1] }
    }
}

/// All passes in pipeline order.
pub const PASS_NAMES: &[&str] = &[
    "BokehLut", "Setup", "Stabilize", "Downsample", "Reduce",
    "TilesFlatten", "TilesDilateMinmax", "TilesDilateMinabs",
    "GatherFg", "GatherBg", "HoleFill", "FilterFg", "FilterBg",
    "ScatterFg", "ScatterBg", "Resolve",
];

/// `DepthOfField` state and resource descriptors.
#[derive(Debug, Clone)]
pub struct DepthOfField {
    pub input_color_tx: Option<u64>,
    pub output_color_tx: Option<u64>,
    // Bokeh LUT precompute.
    pub bokeh_gather_lut_tx: TextureDesc,
    pub bokeh_resolve_lut_tx: TextureDesc,
    pub bokeh_scatter_lut_tx: TextureDesc,
    pub bokeh_lut_ps: PassDesc,
    // Setup: half-res color + CoC.
    pub setup_coc_tx: TextureDesc,
    pub setup_color_tx: TextureDesc,
    pub setup_ps: PassDesc,
    // Reduce mip chains.
    pub reduced_coc_tx: TextureDesc,
    pub reduced_color_tx: TextureDesc,
    pub reduced_coc_mip_views: [Option<u64>; DOF_MIP_COUNT],
    pub reduced_color_mip_views: [Option<u64>; DOF_MIP_COUNT],
    // Stabilize (flicker attenuation).
    pub stabilize_output_tx: TextureDesc,
    pub stabilize_input: Option<u64>,
    pub stabilize_valid_history: bool,
    pub stabilize_ps: PassDesc,
    // Downsample for local-contrast test in first reduce.
    pub downsample_tx: TextureDesc,
    pub downsample_ps: PassDesc,
    // Reduce + scatter lists.
    pub scatter_fg_list_len: usize,
    pub scatter_bg_list_len: usize,
    pub reduce_ps: PassDesc,
    // Tiles: min/max CoC per 8x8 half-res tile.
    pub tiles_fg_tx: SwapChain,
    pub tiles_bg_tx: SwapChain,
    pub tiles_flatten_ps: PassDesc,
    pub tiles_dilate_ring_count: i32,
    pub tiles_dilate_ring_width_mul: i32,
    pub tiles_dilate_minmax_ps: PassDesc,
    pub tiles_dilate_minabs_ps: PassDesc,
    // Gather.
    pub color_bg_tx: SwapChain,
    pub color_fg_tx: SwapChain,
    pub weight_bg_tx: SwapChain,
    pub weight_fg_tx: SwapChain,
    pub occlusion_tx: TextureDesc,
    pub gather_fg_ps: PassDesc,
    pub gather_bg_ps: PassDesc,
    // Hole fill.
    pub hole_fill_color_tx: TextureDesc,
    pub hole_fill_weight_tx: TextureDesc,
    pub hole_fill_ps: PassDesc,
    // Filter.
    pub filter_fg_ps: PassDesc,
    pub filter_bg_ps: PassDesc,
    // Scatter framebuffers.
    pub scatter_fg_fb: &'static str,
    pub scatter_bg_fb: &'static str,
    pub scatter_fg_ps: PassDesc,
    pub scatter_bg_ps: PassDesc,
    // Resolve.
    pub resolve_stable_color_tx: Option<u64>,
    pub resolve_ps: PassDesc,
    // Immutable scene settings / derived radii.
    pub user_overblur: f32,
    pub fx_max_coc: f32,
    pub do_jitter: bool,
    pub use_bokeh_lut: bool,
    /// FX CoC radius, view-X [0..1].
    pub fx_radius: f32,
    /// Jittered-DoF CoC radius, view-X [0..1].
    pub jitter_radius: f32,
    pub focus_distance: f32,
    pub extent: [i32; 2],
    pub enabled: bool,
}

impl Default for DepthOfField {
    fn default() -> Self {
        Self {
            input_color_tx: None, output_color_tx: None,
            bokeh_gather_lut_tx: tex("dof_bokeh_gather_lut"),
            bokeh_resolve_lut_tx: tex("dof_bokeh_resolve_lut"),
            bokeh_scatter_lut_tx: tex("dof_bokeh_scatter_lut"),
            bokeh_lut_ps: PassDesc::new("BokehLut"),
            setup_coc_tx: tex("dof_setup_coc"),
            setup_color_tx: tex("dof_setup_color"),
            setup_ps: PassDesc::new("Setup"),
            reduced_coc_tx: tex("dof_reduced_coc"),
            reduced_color_tx: tex("dof_reduced_color"),
            reduced_coc_mip_views: [None; DOF_MIP_COUNT],
            reduced_color_mip_views: [None; DOF_MIP_COUNT],
            stabilize_output_tx: tex("dof_taa"),
            stabilize_input: None, stabilize_valid_history: false,
            stabilize_ps: PassDesc::new("Stabilize"),
            downsample_tx: tex("dof_downsample"),
            downsample_ps: PassDesc::new("Downsample"),
            scatter_fg_list_len: 0, scatter_bg_list_len: 0,
            reduce_ps: PassDesc::new("Reduce"),
            tiles_fg_tx: SwapChain::new("dof_tiles_fg"),
            tiles_bg_tx: SwapChain::new("dof_tiles_bg"),
            tiles_flatten_ps: PassDesc::new("TilesFlatten"),
            tiles_dilate_ring_count: -1, tiles_dilate_ring_width_mul: -1,
            tiles_dilate_minmax_ps: PassDesc::new("TilesDilateMinmax"),
            tiles_dilate_minabs_ps: PassDesc::new("TilesDilateMinabs"),
            color_bg_tx: SwapChain::new("dof_color_bg"),
            color_fg_tx: SwapChain::new("dof_color_fg"),
            weight_bg_tx: SwapChain::new("dof_weight_bg"),
            weight_fg_tx: SwapChain::new("dof_weight_fg"),
            occlusion_tx: tex("dof_occlusion"),
            gather_fg_ps: PassDesc::new("GatherFg"),
            gather_bg_ps: PassDesc::new("GatherBg"),
            hole_fill_color_tx: tex("dof_color_hole_fill"),
            hole_fill_weight_tx: tex("dof_weight_hole_fill"),
            hole_fill_ps: PassDesc::new("HoleFill"),
            filter_fg_ps: PassDesc::new("FilterFg"),
            filter_bg_ps: PassDesc::new("FilterBg"),
            scatter_fg_fb: "dof_scatter_fg", scatter_bg_fb: "dof_scatter_bg",
            scatter_fg_ps: PassDesc::new("ScatterFg"),
            scatter_bg_ps: PassDesc::new("ScatterBg"),
            resolve_stable_color_tx: None,
            resolve_ps: PassDesc::new("Resolve"),
            user_overblur: 0.0, fx_max_coc: 0.0, do_jitter: false,
            use_bokeh_lut: false, fx_radius: 0.0, jitter_radius: 0.0,
            focus_distance: 0.0, extent: [0, 0], enabled: false,
        }
    }
}

impl DepthOfField {
    pub fn new() -> Self { Self::default() }
    pub fn postfx_enabled(&self) -> bool { self.fx_radius > 0.0 }
    pub fn enabled(&self) -> bool { self.enabled }
    /// Private pass-sync entry points, in declaration order.
    pub fn pass_sync_methods() -> &'static [&'static str] {
        &["bokeh_lut_pass_sync", "setup_pass_sync", "stabilize_pass_sync",
          "downsample_pass_sync", "reduce_pass_sync", "tiles_flatten_pass_sync",
          "tiles_dilate_pass_sync", "gather_pass_sync", "filter_pass_sync",
          "scatter_pass_sync", "hole_fill_pass_sync", "resolve_pass_sync",
          "update_sample_table"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_swap() {
        let mut dof = DepthOfField::new();
        assert!(!dof.enabled() && !dof.postfx_enabled());
        assert_eq!(dof.setup_ps.dispatch_size, [-1, -1, -1]);
        assert_eq!(PASS_NAMES.len(), 16);
        let before = dof.tiles_fg_tx.current_index;
        dof.tiles_fg_tx.swap();
        assert_ne!(dof.tiles_fg_tx.current_index, before);
        assert_eq!(DepthOfFieldBuffer::default().stabilize_history_tx.name,
            "dof_taa");
    }
}
