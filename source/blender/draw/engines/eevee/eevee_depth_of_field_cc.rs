//! Rust mirror of `engines/eevee/eevee_depth_of_field.cc`.
//! CPU-mirror: init/sync aperture and radius balancing, jitter math,
//! per-pass sync descriptors (shader/bindings/barriers), render planning
//! (CoC coefficients, dispatch sizes, dilation schedule, submit order).
//! GPU texture acquisition and pass submission are recorded, not run.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_depth_of_field.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 805;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: GPU texture pool acquisition and pass submission recorded as descriptors; sample-table weights approximated";

pub const DOF_TILES_SIZE: i32 = 8;
pub const DOF_BOKEH_LUT_SIZE: i32 = 32;
pub const DOF_MAX_SLIGHT_FOCUS_RADIUS: i32 = 5;
pub const DOF_MIP_COUNT: i32 = 4;
pub const DOF_REDUCE_GROUP_SIZE: i32 = 8;
pub const DOF_DEFAULT_GROUP_SIZE: i32 = 32;
pub const DOF_STABILIZE_GROUP_SIZE: i32 = 16;
pub const DOF_FILTER_GROUP_SIZE: i32 = 8;
pub const DOF_GATHER_GROUP_SIZE: i32 = DOF_TILES_SIZE;
pub const DOF_RESOLVE_GROUP_SIZE: i32 = DOF_TILES_SIZE * 2;
pub const DOF_TILES_DILATE_GROUP_SIZE: i32 = 8;
pub const DOF_GATHER_RING_COUNT: f32 = 5.0;
pub const DOF_DILATE_RING_COUNT: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraKind { Persp, Ortho, Pano }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DofData {
    pub extent: [i32; 2],
    pub texel_size: [f32; 2],
    pub bokeh_anisotropic_scale: [f32; 2],
    pub bokeh_anisotropic_scale_inv: [f32; 2],
    pub gather_uv_fac: [f32; 2],
    pub scatter_coc_threshold: f32,
    pub scatter_color_threshold: f32,
    pub scatter_neighbor_max_color: f32,
    pub scatter_sprite_per_row: i32,
    pub bokeh_blades: f32,
    pub bokeh_rotation: f32,
    pub coc_mul: f32,
    pub coc_bias: f32,
    pub coc_abs_max: f32,
    pub filter_samples_weight: [f32; 4],
    pub filter_center_weight: f32,
    pub scatter_max_rect: u32,
}

impl Default for DofData {
    fn default() -> Self {
        Self { extent: [0, 0], texel_size: [0.0, 0.0],
            bokeh_anisotropic_scale: [1.0, 1.0],
            bokeh_anisotropic_scale_inv: [1.0, 1.0],
            gather_uv_fac: [0.0, 0.0], scatter_coc_threshold: 0.0,
            scatter_color_threshold: 0.0, scatter_neighbor_max_color: 0.0,
            scatter_sprite_per_row: 0, bokeh_blades: 0.0, bokeh_rotation: 0.0,
            coc_mul: 0.0, coc_bias: 0.0, coc_abs_max: 0.0,
            filter_samples_weight: [0.0; 4], filter_center_weight: 0.0,
            scatter_max_rect: 0 }
    }
}

/// Scene bokeh settings (`SceneEEVEE` subset).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneBokeh {
    pub dof_jitter: bool,
    pub overblur_percent: f32,
    pub max_size: f32,
    pub threshold: f32,
    pub neighbor_max: f32,
}

/// Camera DoF settings (`Camera.dof` subset).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraDof {
    pub enabled: bool,
    pub aperture_blades: i32,
    pub aperture_ratio: f32,
    pub aperture_rotation: f32,
    pub aperture_fstop: f32,
    pub focus_distance: f32,
    pub lens_mm: f32,
}

/// One pass-sync descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassSync {
    pub method: &'static str,
    pub shader: &'static str,
    pub bindings: &'static [&'static str],
    pub barriers: &'static [&'static str],
    pub notes: &'static str,
}

/// Pass sync table in sync() call order, from the original bindings.
pub const PASS_SYNCS: &[PassSync] = &[
    PassSync { method: "bokeh_lut_pass_sync", shader: "DOF_BOKEH_LUT",
        bindings: &["ubo dof_buf", "image out_gather_lut_img",
            "image out_scatter_lut_img", "image out_resolve_lut_img"],
        barriers: &[], notes: "skipped unless anisotropy or blades; dispatch 1x1x1" },
    PassSync { method: "setup_pass_sync", shader: "DOF_SETUP",
        bindings: &["texture color_tx", "texture depth_tx", "ubo dof_buf",
            "image out_color_img", "image out_coc_img"],
        barriers: &["TEXTURE_FETCH"], notes: "half-res color+CoC" },
    PassSync { method: "stabilize_pass_sync", shader: "DOF_STABILIZE",
        bindings: &["ubo camera_prev", "ubo camera_curr", "ubo camera_next",
            "texture coc_tx", "texture color_tx", "texture velocity_tx",
            "texture in_history_tx (linear)", "texture depth_tx", "ubo dof_buf",
            "push u_use_history", "image out_coc_img", "image out_color_img",
            "image out_history_img"],
        barriers: &["TEXTURE_FETCH", "SHADER_IMAGE_ACCESS"],
        notes: "camera_next binds previous step (original behaviour)" },
    PassSync { method: "downsample_pass_sync", shader: "DOF_DOWNSAMPLE",
        bindings: &["texture color_tx", "texture coc_tx", "image out_color_img"],
        barriers: &["TEXTURE_FETCH"], notes: "quarter-res for contrast test" },
    PassSync { method: "reduce_pass_sync", shader: "DOF_REDUCE",
        bindings: &["ubo dof_buf", "texture downsample_tx",
            "ssbo scatter_fg_list_buf", "ssbo scatter_bg_list_buf",
            "ssbo scatter_fg_indirect_buf", "ssbo scatter_bg_indirect_buf",
            "image inout_color_lod0_img", "image out_color_lod1_img",
            "image out_color_lod2_img", "image out_color_lod3_img",
            "image in_coc_lod0_img", "image out_coc_lod1_img",
            "image out_coc_lod2_img", "image out_coc_lod3_img"],
        barriers: &["TEXTURE_FETCH", "SHADER_STORAGE"],
        notes: "mip chains + scatter lists" },
    PassSync { method: "tiles_flatten_pass_sync", shader: "DOF_TILES_FLATTEN",
        bindings: &["texture coc_tx", "image out_tiles_fg_img",
            "image out_tiles_bg_img"],
        barriers: &["SHADER_IMAGE_ACCESS"], notes: "min/max CoC per tile" },
    PassSync { method: "tiles_dilate_pass_sync", shader: "DOF_TILES_DILATE",
        bindings: &["image in_tiles_fg_img", "image in_tiles_bg_img",
            "image out_tiles_fg_img", "image out_tiles_bg_img",
            "push ring_count", "push ring_width_multiplier"],
        barriers: &["SHADER_IMAGE_ACCESS"],
        notes: "minmax then minabs variants, swap chains" },
    PassSync { method: "gather_pass_sync", shader: "DOF_GATHER",
        bindings: &["resources sampling", "ubo dof_buf",
            "texture color_bilinear_tx", "texture color_tx", "texture coc_tx",
            "image in_tiles_fg_img", "image in_tiles_bg_img",
            "image out_color_img", "image out_weight_img",
            "image out_occlusion_img", "texture bokeh_lut_tx"],
        barriers: &["TEXTURE_FETCH"], notes: "fg and bg variants" },
    PassSync { method: "filter_pass_sync", shader: "DOF_FILTER",
        bindings: &["texture color_tx", "texture weight_tx",
            "image out_color_img", "image out_weight_img"],
        barriers: &["TEXTURE_FETCH"], notes: "fg and bg, swap chains" },
    PassSync { method: "scatter_pass_sync", shader: "DOF_SCATTER",
        bindings: &["ubo dof_buf", "push use_bokeh_lut",
            "texture bokeh_lut_tx", "texture occlusion_tx",
            "ssbo scatter_list_buf"],
        barriers: &["SHADER_IMAGE_ACCESS"],
        notes: "quad per 4 bright half-pixels, fg then bg framebuffer" },
    PassSync { method: "hole_fill_pass_sync", shader: "DOF_GATHER_HOLE_FILL",
        bindings: &["resources sampling", "ubo dof_buf",
            "texture color_bilinear_tx", "texture color_tx", "texture coc_tx",
            "image in_tiles_fg_img", "image in_tiles_bg_img",
            "image out_color_img", "image out_weight_img"],
        barriers: &["TEXTURE_FETCH"], notes: "foreground disocclusion fill" },
    PassSync { method: "resolve_pass_sync", shader: "DOF_RESOLVE",
        bindings: &["ubo dof_buf", "texture depth_tx", "texture color_tx",
            "texture stable_color_tx", "texture color_bg_tx (linear)",
            "texture color_fg_tx (linear)", "image in_tiles_fg_img",
            "image in_tiles_bg_img", "texture weight_bg_tx",
            "texture weight_fg_tx", "texture color_hole_fill_tx",
            "texture weight_hole_fill_tx", "texture bokeh_lut_tx",
            "image out_color_img", "resources sampling"],
        barriers: &["TEXTURE_FETCH"],
        notes: "specialize do_debug_color = DEBUG_DOF_PLANES" },
];

pub const DEBUG_PLANES_INFO: &str = "Debug Mode: Depth Of Field Buffers\n - Purple: Gap Fill\n - Blue: Background\n - Red: Slight Out Of Focus\n - Yellow: In Focus\n - Green: Foreground\n";

fn divide_ceil2(v: [i32; 2], d: i32) -> [i32; 2] {
    [(v[0] + d - 1) / d, (v[1] + d - 1) / d]
}
fn ceil_to_multiple(v: [i32; 2], m: i32) -> [i32; 2] {
    [divide_ceil2(v, m)[0] * m, divide_ceil2(v, m)[1] * m]
}

#[derive(Debug, Clone, Default)]
pub struct DepthOfField {
    pub data: DofData,
    pub user_overblur: f32,
    pub fx_max_coc: f32,
    pub do_jitter: bool,
    pub use_bokeh_lut: bool,
    pub fx_radius: f32,
    pub jitter_radius: f32,
    pub focus_distance: f32,
    pub extent: [i32; 2],
    pub enabled: bool,
    pub scatter_list_len: usize,
    pub synced_passes: Vec<&'static str>,
    pub submitted: Vec<&'static str>,
}

impl DepthOfField {
    pub fn new() -> Self { Self::default() }
    pub fn postfx_enabled(&self) -> bool { self.fx_radius > 0.0 }

    /// `init`: panoramic cameras unsupported (TODO upstream).
    pub fn init(&mut self, scene: &SceneBokeh, camera: Option<&CameraDof>,
        camera_kind: CameraKind) {
        self.enabled = camera.map(|c| c.enabled).unwrap_or(false)
            && camera_kind != CameraKind::Pano;
        if !self.enabled {
            self.data.scatter_color_threshold = -1.0;
            return;
        }
        let camera = camera.unwrap();
        self.do_jitter = scene.dof_jitter;
        self.user_overblur = scene.overblur_percent / 100.0;
        self.fx_max_coc = scene.max_size;
        self.data.scatter_color_threshold = scene.threshold;
        self.data.scatter_neighbor_max_color = scene.neighbor_max;
        self.data.bokeh_blades = camera.aperture_blades as f32;
    }

    /// `sync`: aperture, fx/jitter radius balance, scatter sizing, pass syncs.
    pub fn sync(&mut self, camera: &CameraDof, camera_kind: CameraKind,
        is_viewport: bool, dof_ring_count: i32, dof_sample_count: f32,
        render_extent: [i32; 2], debug_dof_planes: bool) -> Option<&'static str> {
        let info = if debug_dof_planes { Some(DEBUG_PLANES_INFO) } else { None };
        if !self.enabled {
            self.jitter_radius = 0.0;
            self.fx_radius = 0.0;
            return info;
        }
        let ratio = camera.aperture_ratio;
        self.data.bokeh_anisotropic_scale = [
            (1.0 / ratio).clamp(1e-5, 1.0), ratio.clamp(1e-5, 1.0)];
        self.data.bokeh_rotation = camera.aperture_rotation;
        self.focus_distance = camera.focus_distance;
        self.data.bokeh_anisotropic_scale_inv = [
            1.0 / self.data.bokeh_anisotropic_scale[0],
            1.0 / self.data.bokeh_anisotropic_scale[1]];
        let fstop = camera.aperture_fstop.max(1e-5);
        let mut aperture = 1.0 / (2.0 * fstop);
        if camera_kind == CameraKind::Persp {
            aperture *= camera.lens_mm * 1e-3;
        }
        if camera_kind == CameraKind::Ortho {
            aperture *= 0.04;
        }
        if ratio < 1.0 {
            aperture /= ratio.max(1e-5);
        }
        let (jitter_radius, mut fx_radius) = if self.do_jitter
            && dof_ring_count > 0 && camera_kind != CameraKind::Pano
            && !is_viewport {
            let minimal_overblur = 1.0 / dof_sample_count.max(1.0).sqrt();
            let fx = (minimal_overblur + self.user_overblur) * aperture;
            ((aperture - fx).max(0.0), fx)
        } else {
            (0.0, aperture)
        };
        if self.fx_max_coc <= 0.5 { fx_radius = 0.0; }
        self.jitter_radius = jitter_radius;
        self.fx_radius = fx_radius;
        if self.fx_radius == 0.0 { return info; }
        let half = divide_ceil2(render_extent, 2);
        let reduce_size = ceil_to_multiple(half, DOF_REDUCE_GROUP_SIZE);
        self.data.gather_uv_fac = [1.0 / reduce_size[0] as f32,
            1.0 / reduce_size[1] as f32];
        self.data.scatter_max_rect =
            ((reduce_size[0] * reduce_size[1] / 4) / 2) as u32;
        self.scatter_list_len = self.data.scatter_max_rect as usize;
        self.use_bokeh_lut = self.data.bokeh_anisotropic_scale != [1.0, 1.0]
            || self.data.bokeh_blades != 0.0;
        self.synced_passes = PASS_SYNCS.iter().map(|p| p.method).collect();
        info
    }

    /// `jitter_apply`: sample offset for one accumulation sample.
    /// Returns the view-space jitter sample (before winmat projection);
    /// `sample01` stands in for the sampling sequence value.
    pub fn jitter_sample(&self, sample01: [f32; 2]) -> [f32; 2] {
        if self.jitter_radius == 0.0 { return [0.0, 0.0]; }
        let mut radius = sample01[0].sqrt();
        let mut theta = sample01[1] * 2.0 * std::f32::consts::PI;
        if self.data.bokeh_blades >= 3.0 {
            theta = circle_to_polygon_angle(self.data.bokeh_blades, theta);
            radius *= circle_to_polygon_radius(self.data.bokeh_blades, theta);
        }
        radius *= self.jitter_radius;
        theta += self.data.bokeh_rotation;
        [radius * theta.cos() * self.data.bokeh_anisotropic_scale[0],
         radius * theta.sin() * self.data.bokeh_anisotropic_scale[1]]
    }

    /// `update_sample_table`: plus-neighborhood filter weights (radius 1.5).
    pub fn update_sample_table(&mut self, pixel_jitter: [f32; 2]) {
        let subpixel = [pixel_jitter[0] * 0.5, pixel_jitter[1] * 0.5];
        let offsets = [[-1, 0], [0, -1], [1, 0], [0, 1]];
        for (i, offset) in offsets.iter().enumerate() {
            let d = [offset[0] as f32 - subpixel[0],
                     offset[1] as f32 - subpixel[1]];
            self.data.filter_samples_weight[i] =
                film_filter_weight(1.5, d[0] * d[0] + d[1] * d[1]);
        }
        self.data.filter_center_weight = film_filter_weight(1.5,
            subpixel[0] * subpixel[0] + subpixel[1] * subpixel[1]);
    }

    /// Render planning: CoC coefficients from projected jitter/center x.
    pub fn plan_coc(&mut self, extent: [i32; 2], orthographic: bool,
        jitter_ndc_x: f32, center_ndc_x: f32, clip_near: f32, clip_far: f32) {
        self.extent = extent;
        self.data.extent = extent;
        self.data.texel_size = [1.0 / extent[0].max(1) as f32,
            1.0 / extent[1].max(1) as f32];
        if orthographic {
            self.data.coc_mul =
                (center_ndc_x - jitter_ndc_x) * 0.5 * extent[0] as f32;
            self.data.coc_bias = self.focus_distance * self.data.coc_mul;
        } else {
            self.data.coc_bias =
                -(center_ndc_x - jitter_ndc_x) * 0.5 * extent[0] as f32;
            self.data.coc_mul = self.focus_distance * self.data.coc_bias;
        }
        let coc = |depth: f32| {
            let d = if orthographic { depth } else { 1.0 / depth };
            self.data.coc_mul * d + self.data.coc_bias
        };
        let min_fg = coc(-clip_near);
        let max_bg = if orthographic { coc(-clip_far) } else { self.data.coc_bias };
        self.data.coc_abs_max =
            min_fg.abs().max(max_bg.abs()).min(self.fx_max_coc);
        self.data.scatter_coc_threshold = 4.0;
    }

    /// Dispatch sizes per pass for an input extent.
    pub fn dispatch_sizes(&self, extent: [i32; 2]) -> Vec<(&'static str, [i32; 3])> {
        let half = divide_ceil2(extent, 2);
        let quarter = divide_ceil2(extent, 4);
        let tiles = divide_ceil2(half, DOF_TILES_SIZE);
        let d = |v: [i32; 2], g: i32| {
            let s = divide_ceil2(v, g);
            [s[0], s[1], 1]
        };
        vec![
            ("setup", d(half, DOF_DEFAULT_GROUP_SIZE)),
            ("stabilize", d(half, DOF_STABILIZE_GROUP_SIZE)),
            ("downsample", d(quarter, DOF_DEFAULT_GROUP_SIZE)),
            ("reduce", d(half, DOF_REDUCE_GROUP_SIZE)),
            ("tiles_flatten", d(half, DOF_TILES_SIZE)),
            ("tiles_dilate", d(tiles, DOF_TILES_DILATE_GROUP_SIZE)),
            ("gather", d(half, DOF_GATHER_GROUP_SIZE)),
            ("filter", d(half, DOF_FILTER_GROUP_SIZE)),
            ("resolve", d(extent, DOF_RESOLVE_GROUP_SIZE)),
        ]
    }

    /// Tile dilation schedule: (ring_count, width_multiplier) steps.
    pub fn dilation_schedule(&self) -> Vec<(i32, i32)> {
        let error_multiplier = 1.0 + 1.0 / (DOF_GATHER_RING_COUNT + 0.5);
        let end_radius = ((self.fx_max_coc * error_multiplier)
            / (DOF_TILES_SIZE * 2) as f32).ceil() as i32;
        let mut steps = Vec::new();
        let mut radius = 0i32;
        while radius < end_radius {
            let remainder = end_radius - radius;
            let max_multiplier = radius + 1;
            let ring_count = DOF_DILATE_RING_COUNT.min(
                (remainder as f32 / max_multiplier as f32).ceil() as i32);
            let multiplier = max_multiplier.min(
                (remainder as f32 / ring_count.max(1) as f32).floor() as i32);
            let multiplier = multiplier.max(1);
            steps.push((ring_count, multiplier));
            radius += ring_count * multiplier;
        }
        steps
    }

    /// `render`: submit order; swaps input/output when it runs.
    pub fn render(&mut self, extent: [i32; 2]) -> bool {
        if self.fx_radius == 0.0 { return false; }
        self.extent = extent;
        self.submitted.clear();
        if self.use_bokeh_lut { self.submitted.push("BokehLut"); }
        self.submitted.extend(["Setup", "Stabilize", "TilesFlatten"]);
        for _ in self.dilation_schedule() {
            self.submitted.push("TilesDilate");
        }
        self.submitted.extend(["Downsample", "Reduce",
            "GatherBg", "FilterBg", "GatherFg", "FilterFg",
            "ScatterFg", "ScatterBg", "HoleFill", "Resolve"]);
        true
    }
}

fn film_filter_weight(radius: f32, dist_sqr: f32) -> f32 {
    // Blackman-Harris-like falloff stand-in for Film::filter_weight.
    let x = (dist_sqr.sqrt() / radius).min(1.0);
    let w = 1.0 - x * x;
    w * w
}

pub fn circle_to_polygon_radius(sides: f32, theta: f32) -> f32 {
    let pi = std::f32::consts::PI;
    let side_angle = 2.0 * pi / sides;
    (side_angle * 0.5).cos()
        / (theta - side_angle * ((sides * theta + pi) / (2.0 * pi)).floor()).cos()
}

pub fn circle_to_polygon_angle(sides: f32, theta: f32) -> f32 {
    let pi = std::f32::consts::PI;
    let side_angle = 2.0 * pi / sides;
    let half = side_angle * 0.5;
    let side = (theta / side_angle).floor();
    let adjacent = circle_to_polygon_radius(sides, 0.0);
    let local = theta - side * side_angle;
    let ratio = (local - half) / half;
    let halfside_len = (pi / sides).sin();
    side * side_angle + (ratio * halfside_len / adjacent).atan()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> SceneBokeh {
        SceneBokeh { dof_jitter: false, overblur_percent: 0.0,
            max_size: 100.0, threshold: 1.0, neighbor_max: 1.0 }
    }
    fn camera() -> CameraDof {
        CameraDof { enabled: true, aperture_blades: 6, aperture_ratio: 1.0,
            aperture_rotation: 0.0, aperture_fstop: 2.8,
            focus_distance: 5.0, lens_mm: 50.0 }
    }
    #[test]
    fn init_sync_render() {
        let mut dof = DepthOfField::new();
        dof.init(&scene(), Some(&camera()), CameraKind::Persp);
        assert!(dof.enabled);
        dof.sync(&camera(), CameraKind::Persp, false, 0, 16.0,
            [1920, 1080], false);
        assert!(dof.fx_radius > 0.0 && dof.jitter_radius == 0.0);
        assert_eq!(dof.synced_passes.len(), PASS_SYNCS.len());
        assert!(dof.scatter_list_len > 0);
        assert!(dof.render([1920, 1080]));
        assert_eq!(dof.submitted.last(), Some(&"Resolve"));
        let sizes = dof.dispatch_sizes([1920, 1080]);
        assert_eq!(sizes[0].1, [30, 17, 1]);
    }
    #[test]
    fn disabled_and_pano() {
        let mut dof = DepthOfField::new();
        dof.init(&scene(), Some(&camera()), CameraKind::Pano);
        assert!(!dof.enabled);
        assert_eq!(dof.data.scatter_color_threshold, -1.0);
        assert!(!dof.render([64, 64]));
    }
    #[test]
    fn jitter_balance() {
        let mut s = scene();
        s.dof_jitter = true;
        let mut dof = DepthOfField::new();
        dof.init(&s, Some(&camera()), CameraKind::Persp);
        dof.sync(&camera(), CameraKind::Persp, false, 4, 64.0,
            [800, 600], false);
        assert!(dof.jitter_radius > 0.0);
        assert!(dof.fx_radius < dof.jitter_radius + dof.fx_radius);
    }
}
