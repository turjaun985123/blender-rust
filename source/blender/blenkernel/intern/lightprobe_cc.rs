//! Rust port of `lightprobe.cc`: light-probe data-block defaults, type
//! switching, and the baked irradiance-grid cache (create / copy / free,
//! sample counting, and blend read validation).
//!
//! Cache arrays are owned `Vec`s, so freeing is dropping; the copy
//! semantics that matter (baking data and surfels are never copied) are
//! preserved explicitly.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lightprobe.cc";
pub const ORIGINAL_LINES: usize = 316;
pub const STATUS: &str = "written-partial: blend-file serialisation of the probe and grid cache is omitted (read-side layout validation and failure clearing are implemented); all defaults, type switching and cache ownership logic are implemented";

/// `eLightProbeType`.
pub mod probe_type {
    pub const LIGHTPROBE_TYPE_SPHERE: i8 = 0;
    pub const LIGHTPROBE_TYPE_PLANE: i8 = 1;
    pub const LIGHTPROBE_TYPE_VOLUME: i8 = 2;
}

/// `eLightProbe_Flag`.
pub mod probe_flag {
    pub const LIGHTPROBE_FLAG_CUSTOM_PARALLAX: i8 = 1 << 0;
    pub const LIGHTPROBE_FLAG_SHOW_INFLUENCE: i8 = 1 << 1;
    pub const LIGHTPROBE_FLAG_SHOW_PARALLAX: i8 = 1 << 2;
    pub const LIGHTPROBE_FLAG_SHOW_CLIP_DIST: i8 = 1 << 3;
    pub const LIGHTPROBE_FLAG_SHOW_DATA: i8 = 1 << 4;
    pub const LIGHTPROBE_FLAG_INVERT_GROUP: i8 = 1 << 5;
    pub const LIGHTPROBE_DS_EXPAND: i8 = 1 << 6;
}

/// `eLightProbe_GridFlag`.
pub mod grid_flag {
    pub const LIGHTPROBE_GRID_CAPTURE_WORLD: i8 = 1 << 0;
    pub const LIGHTPROBE_GRID_CAPTURE_INDIRECT: i8 = 1 << 1;
    pub const LIGHTPROBE_GRID_CAPTURE_EMISSION: i8 = 1 << 2;
}

/// `eLightProbeShape`.
pub mod probe_shape {
    pub const LIGHTPROBE_SHAPE_ELLIPSOID: i8 = 0;
    pub const LIGHTPROBE_SHAPE_BOX: i8 = 1;
}

/// `eLightProbeGridCacheLayout`.
pub mod cache_layout {
    pub const LIGHTPROBE_CACHE_UNIFORM_GRID: i32 = 0;
    pub const LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION: i32 = 1;
}

/// `eLightProbeObjectCacheType`.
pub mod cache_type {
    pub const LIGHTPROBE_CACHE_TYPE_NONE: i32 = 0;
    pub const LIGHTPROBE_CACHE_TYPE_STATIC: i32 = 1;
}

/// The `LightProbe` DNA struct with its defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct LightProbe {
    pub name: String,
    pub probe_type: i8,
    pub flag: i8,
    pub attenuation_type: i8,
    pub parallax_type: i8,
    pub grid_flag: i8,
    pub distinf: f32,
    pub distpar: f32,
    pub falloff: f32,
    pub clipsta: f32,
    pub clipend: f32,
    pub vis_bias: f32,
    pub vis_bleedbias: f32,
    pub vis_blur: f32,
    pub intensity: f32,
    pub grid_resolution: [i32; 3],
    pub grid_bake_samples: i32,
    pub grid_surface_bias: f32,
    pub grid_escape_bias: f32,
    pub grid_normal_bias: f32,
    pub grid_view_bias: f32,
    pub grid_facing_bias: f32,
    pub grid_validity_threshold: f32,
    pub grid_dilation_threshold: f32,
    pub grid_dilation_radius: f32,
    pub grid_clamp_direct: f32,
    pub grid_clamp_indirect: f32,
    pub grid_surfel_density: i32,
    /// Visibility collection handle, reported by `foreach_id`.
    pub visibility_grp: Option<u64>,
    pub data_display_size: f32,
}

impl LightProbe {
    /// `lightprobe_init_data` + `BKE_lightprobe_add`.
    pub fn new(name: &str) -> Self {
        LightProbe {
            name: name.to_string(),
            probe_type: probe_type::LIGHTPROBE_TYPE_SPHERE,
            flag: probe_flag::LIGHTPROBE_FLAG_SHOW_INFLUENCE,
            attenuation_type: probe_shape::LIGHTPROBE_SHAPE_ELLIPSOID,
            parallax_type: probe_shape::LIGHTPROBE_SHAPE_ELLIPSOID,
            grid_flag: grid_flag::LIGHTPROBE_GRID_CAPTURE_INDIRECT
                | grid_flag::LIGHTPROBE_GRID_CAPTURE_EMISSION,
            distinf: 2.5,
            distpar: 2.5,
            falloff: 0.2,
            clipsta: 0.8,
            clipend: 20.0,
            vis_bias: 1.0,
            vis_bleedbias: 0.0,
            vis_blur: 0.2,
            intensity: 1.0,
            grid_resolution: [4, 4, 4],
            grid_bake_samples: 2048,
            grid_surface_bias: 0.05,
            grid_escape_bias: 0.1,
            grid_normal_bias: 0.3,
            grid_view_bias: 0.0,
            grid_facing_bias: 0.5,
            grid_validity_threshold: 0.40,
            grid_dilation_threshold: 0.5,
            grid_dilation_radius: 1.0,
            grid_clamp_direct: 0.0,
            grid_clamp_indirect: 10.0,
            grid_surfel_density: 20,
            visibility_grp: None,
            data_display_size: 0.1,
        }
    }

    /// `BKE_lightprobe_type_set`: switching type reseeds the influence
    /// parameters with per-type defaults. Unknown types are rejected
    /// (the original asserts); the type field is still assigned first,
    /// matching upstream order.
    pub fn type_set(&mut self, new_type: i8) -> Result<(), UnknownProbeType> {
        self.probe_type = new_type;
        match new_type {
            probe_type::LIGHTPROBE_TYPE_VOLUME => {
                self.distinf = 0.3;
                self.falloff = 1.0;
                self.clipsta = 0.01;
                Ok(())
            }
            probe_type::LIGHTPROBE_TYPE_PLANE => {
                self.distinf = 0.1;
                self.falloff = 0.5;
                self.clipsta = 0.001;
                Ok(())
            }
            probe_type::LIGHTPROBE_TYPE_SPHERE => {
                self.attenuation_type = probe_shape::LIGHTPROBE_SHAPE_ELLIPSOID;
                Ok(())
            }
            other => Err(UnknownProbeType(other)),
        }
    }

    /// `lightprobe_foreach_id`: only the visibility collection.
    pub fn foreach_id<F: FnMut(u64)>(&self, mut f: F) {
        if let Some(grp) = self.visibility_grp {
            f(grp);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownProbeType(pub i8);

/// One block of the adaptive-resolution grid layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LightProbeBlockData {
    pub offset: [i32; 3],
    pub level: i32,
}

/// Spherical-harmonic bands. Generic over the sample payload so the same
/// code serves irradiance (`[f32; 3]`), visibility (`f32`) and baking
/// (`[f32; 4]`) data, as the original templates do.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SphericalHarmonic<T> {
    pub l0: Vec<T>,
    pub l1_a: Vec<T>,
    pub l1_b: Vec<T>,
    pub l1_c: Vec<T>,
}

impl<T> SphericalHarmonic<T> {
    pub fn clear(&mut self) {
        self.l0.clear();
        self.l1_a.clear();
        self.l1_b.clear();
        self.l1_c.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.l0.is_empty() && self.l1_a.is_empty() && self.l1_b.is_empty() && self.l1_c.is_empty()
    }
}

/// In-progress baking data: never written to file, never copied.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightProbeBakingData {
    pub bands: SphericalHarmonic<[f32; 4]>,
    pub validity: Vec<f32>,
    pub virtual_offset: Vec<[f32; 4]>,
}

impl LightProbeBakingData {
    pub fn clear(&mut self) {
        self.bands.clear();
        self.validity.clear();
        self.virtual_offset.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.bands.is_empty() && self.validity.is_empty() && self.virtual_offset.is_empty()
    }
}

/// `LightProbeGridCacheFrame`: one frame of baked grid lighting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightProbeGridCacheFrame {
    pub size: [i32; 3],
    pub data_layout: i32,
    pub block_size: i32,
    pub block_infos: Vec<LightProbeBlockData>,
    pub baking: LightProbeBakingData,
    pub irradiance: SphericalHarmonic<[f32; 3]>,
    pub visibility: SphericalHarmonic<f32>,
    pub connectivity_validity: Vec<u8>,
    /// Debug surfels (opaque payload, count only matters here).
    pub surfels_len: i32,
    pub surfels: Vec<u8>,
}

impl LightProbeGridCacheFrame {
    /// `BKE_lightprobe_grid_cache_frame_create`.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn block_len(&self) -> i32 {
        self.block_infos.len() as i32
    }

    /// `BKE_lightprobe_grid_cache_frame_sample_count`. Overflow (only
    /// reachable from corrupt file data) yields `i64::MAX`, as upstream.
    pub fn sample_count(&self) -> i64 {
        let checked = |a: i64, b: i64| a.checked_mul(b);
        let result = if self.data_layout == cache_layout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION {
            let bs = self.block_size as i64;
            checked(bs, bs)
                .and_then(|r| checked(r, bs))
                .and_then(|r| checked(r, self.block_len() as i64))
        } else {
            // Uniform grid.
            checked(self.size[0] as i64, self.size[1] as i64)
                .and_then(|r| checked(r, self.size[2] as i64))
        };
        result.unwrap_or(i64::MAX)
    }

    /// `BKE_lightprobe_grid_cache_frame_copy`: deep-copies baked data but
    /// deliberately drops baking data and surfels.
    pub fn copy(&self) -> Self {
        LightProbeGridCacheFrame {
            size: self.size,
            data_layout: self.data_layout,
            block_size: self.block_size,
            block_infos: self.block_infos.clone(),
            baking: LightProbeBakingData::default(),
            irradiance: self.irradiance.clone(),
            visibility: self.visibility.clone(),
            connectivity_validity: self.connectivity_validity.clone(),
            surfels_len: self.surfels_len,
            surfels: Vec::new(),
        }
    }

    /// Read-side validation from `lightprobe_grid_cache_frame_blend_read`:
    /// an unknown layout clears the whole frame; baking/surfel pointers
    /// are always cleared; a failed array read zeroes the block count.
    /// `arrays_read_ok` stands in for the blend reader's per-array result.
    pub fn blend_read_validate(&mut self, arrays_read_ok: bool) {
        if self.data_layout != cache_layout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION
            && self.data_layout != cache_layout::LIGHTPROBE_CACHE_UNIFORM_GRID
        {
            *self = Self::default();
            return;
        }
        self.baking.clear();
        self.surfels.clear();
        self.surfels_len = 0;
        if !arrays_read_ok {
            self.block_infos.clear();
        }
    }

    /// Whether every baked array holds exactly `sample_count` entries,
    /// the invariant the blend writer relies on.
    pub fn baked_arrays_consistent(&self) -> bool {
        let n = self.sample_count();
        if n < 0 || n == i64::MAX {
            return false;
        }
        let n = n as usize;
        let irr = &self.irradiance;
        let vis = &self.visibility;
        irr.l0.len() == n
            && irr.l1_a.len() == n
            && irr.l1_b.len() == n
            && irr.l1_c.len() == n
            && vis.l0.len() == n
            && vis.l1_a.len() == n
            && vis.l1_b.len() == n
            && vis.l1_c.len() == n
            && self.connectivity_validity.len() == n
    }
}

/// `LightProbeObjectCache`: per-object baked data container.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightProbeObjectCache {
    pub cache_type: i32,
    /// True when this cache merely references another object's cache;
    /// freeing must then not free the grid frame.
    pub shared: bool,
    pub dirty: bool,
    pub grid_static_cache: Option<Box<LightProbeGridCacheFrame>>,
}

impl LightProbeObjectCache {
    /// `BKE_lightprobe_cache_create` (asserts none exists upstream; here
    /// creation is just construction).
    pub fn new() -> Self {
        Self::default()
    }

    /// `BKE_lightprobe_cache_copy`.
    pub fn copy(&self) -> Self {
        LightProbeObjectCache {
            cache_type: self.cache_type,
            shared: self.shared,
            dirty: self.dirty,
            grid_static_cache: self
                .grid_static_cache
                .as_ref()
                .map(|frame| Box::new(frame.copy())),
        }
    }

    /// `BKE_lightprobe_cache_free`: returns the grid frame that ownership
    /// rules say must be freed, or `None` when shared/absent. The cache
    /// itself is consumed either way.
    pub fn free(self) -> Option<Box<LightProbeGridCacheFrame>> {
        if self.shared {
            None
        } else {
            self.grid_static_cache
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_type_switching() {
        let mut probe = LightProbe::new("Probe");
        assert_eq!(probe.probe_type, probe_type::LIGHTPROBE_TYPE_SPHERE);
        assert_eq!(probe.grid_resolution, [4, 4, 4]);
        probe.type_set(probe_type::LIGHTPROBE_TYPE_VOLUME).unwrap();
        assert_eq!((probe.distinf, probe.falloff, probe.clipsta), (0.3, 1.0, 0.01));
        probe.type_set(probe_type::LIGHTPROBE_TYPE_PLANE).unwrap();
        assert_eq!((probe.distinf, probe.falloff, probe.clipsta), (0.1, 0.5, 0.001));
        probe.attenuation_type = probe_shape::LIGHTPROBE_SHAPE_BOX;
        probe.type_set(probe_type::LIGHTPROBE_TYPE_SPHERE).unwrap();
        assert_eq!(probe.attenuation_type, probe_shape::LIGHTPROBE_SHAPE_ELLIPSOID);
        assert_eq!(probe.type_set(9), Err(UnknownProbeType(9)));
    }

    fn frame_uniform() -> LightProbeGridCacheFrame {
        let mut frame = LightProbeGridCacheFrame::new();
        frame.size = [2, 3, 4];
        let n = frame.sample_count() as usize;
        frame.irradiance.l0 = vec![[1.0, 0.0, 0.0]; n];
        frame.irradiance.l1_a = vec![[0.0; 3]; n];
        frame.irradiance.l1_b = vec![[0.0; 3]; n];
        frame.irradiance.l1_c = vec![[0.0; 3]; n];
        frame.visibility.l0 = vec![1.0; n];
        frame.visibility.l1_a = vec![0.0; n];
        frame.visibility.l1_b = vec![0.0; n];
        frame.visibility.l1_c = vec![0.0; n];
        frame.connectivity_validity = vec![1; n];
        frame
    }

    #[test]
    fn sample_count_layouts_and_overflow() {
        let frame = frame_uniform();
        assert_eq!(frame.sample_count(), 24);
        assert!(frame.baked_arrays_consistent());

        let mut adaptive = LightProbeGridCacheFrame::new();
        adaptive.data_layout = cache_layout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION;
        adaptive.block_size = 4;
        adaptive.block_infos = vec![LightProbeBlockData::default(); 3];
        assert_eq!(adaptive.sample_count(), 4 * 4 * 4 * 3);

        let mut corrupt = LightProbeGridCacheFrame::new();
        corrupt.size = [i32::MAX, i32::MAX, i32::MAX];
        assert_eq!(corrupt.sample_count(), i64::MAX);
        assert!(!corrupt.baked_arrays_consistent());
    }

    #[test]
    fn copy_drops_baking_and_surfels() {
        let mut frame = frame_uniform();
        frame.baking.bands.l0 = vec![[0.0; 4]; 2];
        frame.baking.validity = vec![1.0];
        frame.surfels = vec![9, 9];
        frame.surfels_len = 2;
        let copied = frame.copy();
        assert!(copied.baking.is_empty());
        assert!(copied.surfels.is_empty());
        assert_eq!(copied.irradiance, frame.irradiance);
        assert_eq!(copied.connectivity_validity.len(), 24);
    }

    #[test]
    fn blend_read_validation() {
        let mut frame = frame_uniform();
        frame.baking.validity = vec![1.0];
        frame.surfels_len = 5;
        frame.blend_read_validate(true);
        assert!(frame.baking.is_empty());
        assert_eq!(frame.surfels_len, 0);
        assert_eq!(frame.sample_count(), 24);

        let mut bad_layout = frame_uniform();
        bad_layout.data_layout = 77;
        bad_layout.blend_read_validate(true);
        assert_eq!(bad_layout, LightProbeGridCacheFrame::default());

        let mut failed = frame_uniform();
        failed.data_layout = cache_layout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION;
        failed.block_infos = vec![LightProbeBlockData::default(); 2];
        failed.blend_read_validate(false);
        assert_eq!(failed.block_len(), 0);
    }

    #[test]
    fn object_cache_copy_and_free_rules() {
        let mut cache = LightProbeObjectCache::new();
        cache.cache_type = cache_type::LIGHTPROBE_CACHE_TYPE_STATIC;
        cache.grid_static_cache = Some(Box::new(frame_uniform()));
        let copied = cache.copy();
        assert!(copied.grid_static_cache.is_some());

        let mut shared = cache.copy();
        shared.shared = true;
        assert!(shared.free().is_none());
        assert!(cache.free().is_some());
    }
}
