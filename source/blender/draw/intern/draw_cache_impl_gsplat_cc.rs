//! Gaussian-splat draw batch cache over a stand-in point cloud.
//! Shape/radiance packing arithmetic is converted exactly (bit widths
//! and quantization verified against the original); GPU buffers and
//! compute outputs are recorded requests.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_gsplat.cc";
pub const ORIGINAL_LINES: u32 = 684;
pub const STATUS: &str = "written-partial: packing, bounds scaling, builtin/edit/attribute \
    extraction converted; GPU/compute buffers are recorded requests";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

/// Draw engines cap spherical harmonics at degree 3 for cost reasons.
pub const RADIANCE_DEGS_MAX: u32 = 3;
pub const RADIANCE_COEFFS_MAX: u32 = (RADIANCE_DEGS_MAX + 1) * (RADIANCE_DEGS_MAX + 1);
pub const VALUE_SCALE_DEFAULT: f32 = 1e-3;
pub const VALUE_OPACITY_DEFAULT: f32 = 0.5;
pub const ZERO_LOG_SCALE: f32 = -1e6;
pub const GPU_MAX_ATTR: usize = 15;
pub const BATCH_DIRTY_ALL: i32 = 0;

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: String, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    UniformBuf { name: &'static str },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
    pub procedural: bool,
}

/// Stand-in splat point cloud.
#[derive(Clone, Debug, Default)]
pub struct GSplatCloud {
    pub positions: Vec<Vec3>,
    pub scale: Option<Vec<Vec3>>,
    /// Quaternion per point, xyzw order.
    pub rotation: Option<Vec<Vec4>>,
    /// Base radiance rgb plus opacity in w.
    pub radiance_base: Option<Vec<Vec4>>,
    /// Higher SH coefficients, `radiance:sh_0..` in order.
    pub radiance_sh: Vec<Vec<Vec3>>,
    pub selection: Option<Vec<bool>>,
    pub attributes: Vec<(String, Vec<Vec4>)>,
    pub material_count: i32,
    pub cache: Option<GSplatBatchCache>,
}

impl GSplatCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalingRange {
    pub range_add: Vec3,
    pub range_mul: Vec3,
}

impl ScalingRange {
    pub fn from_bounds(min: Vec3, max: Vec3) -> Self {
        Self {
            range_add: min,
            range_mul: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
        }
    }
    pub fn scale_to_unit(&self, value: Vec3) -> Vec3 {
        let mut out = [0.0; 3];
        for i in 0..3 {
            out[i] = if self.range_mul[i].abs() > f32::EPSILON {
                ((value[i] - self.range_add[i]) / self.range_mul[i]).clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct GSplatInfos {
    pub splat_mean_range: ScalingRange,
    pub splat_scale_range: ScalingRange,
    pub radiance_base_range: ScalingRange,
    pub radiance_sh_range: ScalingRange,
}

#[derive(Clone, Debug, Default)]
pub struct GSplatBatchCache {
    pub shape_data: Option<Vec<[u32; 4]>>,
    pub radiance_data: Option<Vec<RadiancePack>>,
    pub infos: Option<GSplatInfos>,
    pub ellipses_comp_count: Option<usize>,
    pub radiance_comp_count: Option<usize>,
    pub dots: Option<Batch>,
    pub edit_dots: Option<Batch>,
    pub edit_dots_indices: Option<Vec<u32>>,
    pub surface: Option<Batch>,
    pub surface_per_mat: Vec<Option<Batch>>,
    pub attributes_buf: Vec<Option<Vec<Vec4>>>,
    pub attr_used: Vec<String>,
    pub attr_used_over_time: Vec<String>,
    pub last_attr_matching_time: i32,
    pub mat_len: i32,
    pub is_dirty: bool,
    pub uploads: Vec<UploadRequest>,
}

/// 48 bytes: 16 coefficients x 3 channels x 8 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RadiancePack {
    pub radiance_sh: [u8; 48],
}

impl Default for RadiancePack {
    fn default() -> Self {
        Self { radiance_sh: [0; 48] }
    }
}

fn round_u32(value: f32) -> u32 {
    value.round().max(0.0) as u32
}

/// Exponential-map packing of a unit quaternion (xyzw) to three floats.
pub fn pack_quaternion_4_to_3(q: Vec4) -> Vec3 {
    let w = q[3];
    let a = 1.0 - w * w;
    let b = 1.0 / (a + 1.0e-8).sqrt();
    let k = a * b;
    let s = (2.0 / std::f32::consts::PI) * (k / w).atan() * b;
    [s * q[0], s * q[1], s * q[2]]
}

/// Pack one Gaussian into four words. Bit layout (verified):
/// word0 mean.x 22 + mean.y low 10; word1 mean.y high 12 + mean.z low
/// 20; word2 mean.z high 2 + rotation 3x9 + scale.x low 3; word3
/// scale.x high 6 + scale.y 9 + scale.z 9 + opacity 8. Scale value 0
/// is reserved for the zero-scale case.
pub fn pack_gaussian(
    bounded_mean: Vec3,
    bounded_log_scale: Vec3,
    log_scale_is_zero: bool,
    rotation_xyzw: Vec4,
    opacity: f32,
) -> [u32; 4] {
    let pu = [
        round_u32(bounded_mean[0] * ((1 << 22) - 1) as f32),
        round_u32(bounded_mean[1] * ((1 << 22) - 1) as f32),
        round_u32(bounded_mean[2] * ((1 << 22) - 1) as f32),
    ];
    let su = if log_scale_is_zero {
        [0; 3]
    } else {
        [
            round_u32(bounded_log_scale[0] * 510.0) + 1,
            round_u32(bounded_log_scale[1] * 510.0) + 1,
            round_u32(bounded_log_scale[2] * 510.0) + 1,
        ]
    };
    let au = round_u32(opacity.clamp(0.0, 1.0) * 255.0);
    // Normalize, force w positive, then expmap-pack.
    let len = (rotation_xyzw.iter().map(|v| v * v).sum::<f32>()).sqrt().max(1e-12);
    let mut q = [
        rotation_xyzw[0] / len,
        rotation_xyzw[1] / len,
        rotation_xyzw[2] / len,
        rotation_xyzw[3] / len,
    ];
    if q[3] < 0.0 {
        q = [-q[0], -q[1], -q[2], -q[3]];
    }
    let vr = pack_quaternion_4_to_3(q);
    let ru = [
        round_u32(((vr[0] + 1.0) * 0.5).clamp(0.0, 1.0) * 511.0),
        round_u32(((vr[1] + 1.0) * 0.5).clamp(0.0, 1.0) * 511.0),
        round_u32(((vr[2] + 1.0) * 0.5).clamp(0.0, 1.0) * 511.0),
    ];
    [
        (pu[0] & 0x3f_ffff) | ((pu[1] & 0x3ff) << 22),
        ((pu[1] >> 10) & 0xfff) | ((pu[2] & 0xf_ffff) << 12),
        ((pu[2] >> 20) & 0x3)
            | ((ru[0] & 0x1ff) << 2)
            | ((ru[1] & 0x1ff) << 11)
            | ((ru[2] & 0x1ff) << 20)
            | ((su[0] & 0x7) << 29),
        ((su[0] >> 3) & 0x3f)
            | ((su[1] & 0x1ff) << 6)
            | ((su[2] & 0x1ff) << 15)
            | ((au & 0xff) << 24),
    ]
}

/// Quantize 16 rgb coefficients to 8 bits each, tightly packed.
pub fn pack_radiance(coeffs: &[Vec3; RADIANCE_COEFFS_MAX as usize]) -> RadiancePack {
    let mut pack = RadiancePack::default();
    for (i, coeff) in coeffs.iter().enumerate() {
        for c in 0..3 {
            pack.radiance_sh[3 * i + c] =
                (coeff[c] * 255.0).clamp(0.0, 255.0).round() as u8;
        }
    }
    pack
}

fn bounds_of(values: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let mut iter = values.iter();
    let first = *iter.next()?;
    let mut min = first;
    let mut max = first;
    for v in iter {
        for i in 0..3 {
            min[i] = min[i].min(v[i]);
            max[i] = max[i].max(v[i]);
        }
    }
    Some((min, max))
}

fn cache_valid(cloud: &GSplatCloud) -> bool {
    match &cloud.cache {
        None => false,
        Some(c) => !c.is_dirty && c.mat_len == cloud.material_count.max(1),
    }
}

fn discard_attributes(cache: &mut GSplatBatchCache) {
    for slot in cache.attributes_buf.iter_mut() {
        *slot = None;
    }
    cache.attr_used.clear();
}

fn discard_buffers(cache: &mut GSplatBatchCache) {
    for (present, name) in [
        (cache.shape_data.take().is_some(), "shape_data"),
        (cache.radiance_data.take().is_some(), "radiance_data"),
        (cache.ellipses_comp_count.take().is_some(), "ellipses_comp"),
        (cache.radiance_comp_count.take().is_some(), "radiance_comp"),
        (cache.infos.take().is_some(), "infos"),
    ] {
        if present {
            cache.uploads.push(UploadRequest::Discard { name });
        }
    }
    cache.dots = None;
    cache.edit_dots = None;
    cache.edit_dots_indices = None;
    cache.surface = None;
    cache.surface_per_mat.clear();
    discard_attributes(cache);
}

fn cache_init(cloud: &mut GSplatCloud) {
    let uploads = cloud.cache.take().map(|c| c.uploads).unwrap_or_default();
    let mat_len = cloud.material_count.max(1);
    cloud.cache = Some(GSplatBatchCache {
        surface_per_mat: vec![None; mat_len as usize],
        attributes_buf: vec![None; GPU_MAX_ATTR],
        mat_len,
        is_dirty: false,
        uploads,
        ..Default::default()
    });
}

pub fn drw_gsplat_batch_cache_validate(cloud: &mut GSplatCloud) {
    if !cache_valid(cloud) {
        if let Some(cache) = &mut cloud.cache {
            discard_buffers(cache);
        }
        cache_init(cloud);
    }
}

fn cache_get(cloud: &mut GSplatCloud) -> &mut GSplatBatchCache {
    drw_gsplat_batch_cache_validate(cloud);
    cloud.cache.as_mut().expect("validated cache")
}

pub fn drw_gsplat_batch_cache_dirty_tag(cloud: &mut GSplatCloud, mode: i32) -> bool {
    match &mut cloud.cache {
        Some(c) if mode == BATCH_DIRTY_ALL => {
            c.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_gsplat_batch_cache_free(cloud: &mut GSplatCloud) {
    if let Some(cache) = &mut cloud.cache {
        discard_buffers(cache);
    }
    cloud.cache = None;
}

pub fn drw_gsplat_batch_cache_free_old(cloud: &mut GSplatCloud, ctime: i32, vbo_timeout: i32) {
    let cache = cache_get(cloud);
    let overlap = cache
        .attr_used_over_time
        .iter()
        .any(|n| cache.attr_used.contains(n));
    if overlap {
        cache.last_attr_matching_time = ctime;
    }
    let discard = ctime - cache.last_attr_matching_time > vbo_timeout;
    cache.attr_used_over_time.clear();
    if discard {
        discard_attributes(cache);
    }
}

/// Log-scale per point; any zero component marks the whole splat with
/// the zero sentinel so it can be excluded from bounds.
pub fn log_scales(cloud: &GSplatCloud) -> Vec<Vec3> {
    (0..cloud.totpoint())
        .map(|i| {
            let s = cloud
                .scale
                .as_ref()
                .and_then(|v| v.get(i).copied())
                .unwrap_or([VALUE_SCALE_DEFAULT; 3]);
            if s.iter().any(|v| *v == 0.0) {
                [ZERO_LOG_SCALE; 3]
            } else {
                [s[0].abs().ln(), s[1].abs().ln(), s[2].abs().ln()]
            }
        })
        .collect()
}

/// Build shape + radiance buffers and the infos ranges.
pub fn ensure_builtin_buffers(cloud: &mut GSplatCloud) {
    drw_gsplat_batch_cache_validate(cloud);
    if cloud.cache.as_ref().map(|c| c.shape_data.is_some()).unwrap_or(false) {
        return;
    }
    let n = cloud.totpoint();
    let scales = log_scales(cloud);
    let nonzero_scales: Vec<Vec3> = scales
        .iter()
        .copied()
        .filter(|s| s[0] != ZERO_LOG_SCALE)
        .collect();
    let mean_bounds = bounds_of(&cloud.positions).unwrap_or(([0.0; 3], [0.0; 3]));
    let scale_bounds = bounds_of(&nonzero_scales).unwrap_or(([0.0; 3], [0.0; 3]));
    let base: Vec<Vec4> = (0..n)
        .map(|i| {
            cloud
                .radiance_base
                .as_ref()
                .and_then(|v| v.get(i).copied())
                .unwrap_or([0.0, 0.0, 0.0, VALUE_OPACITY_DEFAULT])
        })
        .collect();
    let base_rgb: Vec<Vec3> = base.iter().map(|b| [b[0], b[1], b[2]]).collect();
    let base_bounds = bounds_of(&base_rgb).unwrap_or(([0.0; 3], [0.0; 3]));
    // SH bounds accumulate from zero, matching upstream.
    let mut sh_min = [0.0f32; 3];
    let mut sh_max = [0.0f32; 3];
    for coeff in cloud.radiance_sh.iter().take((RADIANCE_COEFFS_MAX - 1) as usize) {
        if let Some((mn, mx)) = bounds_of(coeff) {
            for i in 0..3 {
                sh_min[i] = sh_min[i].min(mn[i]);
                sh_max[i] = sh_max[i].max(mx[i]);
            }
        }
    }
    let infos = GSplatInfos {
        splat_mean_range: ScalingRange::from_bounds(mean_bounds.0, mean_bounds.1),
        splat_scale_range: ScalingRange::from_bounds(scale_bounds.0, scale_bounds.1),
        radiance_base_range: ScalingRange::from_bounds(base_bounds.0, base_bounds.1),
        radiance_sh_range: ScalingRange::from_bounds(sh_min, sh_max),
    };
    let mut shape = Vec::with_capacity(n);
    let mut radiance = Vec::with_capacity(n);
    for i in 0..n {
        let rotation = cloud
            .rotation
            .as_ref()
            .and_then(|v| v.get(i).copied())
            .unwrap_or([0.0, 0.0, 0.0, 1.0]);
        shape.push(pack_gaussian(
            infos.splat_mean_range.scale_to_unit(cloud.positions[i]),
            infos.splat_scale_range.scale_to_unit(scales[i]),
            scales[i][0] == ZERO_LOG_SCALE,
            rotation,
            base[i][3],
        ));
        let sh_default = infos.radiance_sh_range.scale_to_unit([0.0; 3]);
        let mut coeffs = [sh_default; RADIANCE_COEFFS_MAX as usize];
        coeffs[0] = infos.radiance_base_range.scale_to_unit(base_rgb[i]);
        for (j, coeff) in cloud
            .radiance_sh
            .iter()
            .take((RADIANCE_COEFFS_MAX - 1) as usize)
            .enumerate()
        {
            if let Some(v) = coeff.get(i) {
                coeffs[j + 1] = infos.radiance_sh_range.scale_to_unit(*v);
            }
        }
        radiance.push(pack_radiance(&coeffs));
    }
    let cache = cloud.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::UniformBuf { name: "GSplatInfos" });
    cache.uploads.push(UploadRequest::VertBuf {
        name: "shape_data".to_string(),
        format: "uint4",
        vert_count: n,
    });
    cache.uploads.push(UploadRequest::VertBuf {
        name: "radiance_data".to_string(),
        format: "uint4x3",
        vert_count: n * 3,
    });
    cache.infos = Some(infos);
    cache.shape_data = Some(shape);
    cache.radiance_data = Some(radiance);
}

pub fn ensure_edit_dots_indices(cloud: &mut GSplatCloud) {
    drw_gsplat_batch_cache_validate(cloud);
    if cloud.cache.as_ref().map(|c| c.edit_dots_indices.is_some()).unwrap_or(false) {
        return;
    }
    let indices: Vec<u32> = (0..cloud.totpoint())
        .filter(|i| {
            cloud
                .selection
                .as_ref()
                .and_then(|s| s.get(*i).copied())
                .unwrap_or(true)
        })
        .map(|i| i as u32)
        .collect();
    let cache = cloud.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "edit_dots_indices",
        prim: "points",
        index_count: indices.len(),
    });
    cache.edit_dots_indices = Some(indices);
}

pub fn ensure_compute_buffers(cloud: &mut GSplatCloud) {
    let n = cloud.totpoint();
    let cache = cache_get(cloud);
    if cache.ellipses_comp_count.is_none() {
        cache.uploads.push(UploadRequest::VertBuf {
            name: "ellipses_comp".to_string(),
            format: "uint2",
            vert_count: n,
        });
        cache.uploads.push(UploadRequest::VertBuf {
            name: "radiance_comp".to_string(),
            format: "radiance_comp_tx:SFLOAT_16_16_16_16",
            vert_count: n,
        });
        cache.ellipses_comp_count = Some(n);
        cache.radiance_comp_count = Some(n);
    }
}

/// Request an evaluated attribute; returns its slot.
pub fn drw_gsplat_evaluated_attribute(cloud: &mut GSplatCloud, name: &str) -> Option<usize> {
    if !cloud.attributes.iter().any(|(n, _)| n == name) {
        return None;
    }
    let cache = cache_get(cloud);
    if !cache.attr_used.iter().any(|n| n == name) {
        if cache.attr_used.len() >= GPU_MAX_ATTR {
            return None;
        }
        cache.attr_used.push(name.to_string());
    }
    cache.attr_used.iter().position(|n| n == name)
}

fn ensure_attribute(cloud: &mut GSplatCloud, slot: usize) {
    let name = match cloud.cache.as_ref().and_then(|c| c.attr_used.get(slot).cloned()) {
        Some(n) => n,
        None => return,
    };
    if cloud.cache.as_ref().map(|c| c.attributes_buf[slot].is_some()).unwrap_or(false) {
        return;
    }
    let values: Vec<Vec4> = cloud
        .attributes
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| {
            (0..cloud.totpoint())
                .map(|i| v.get(i).copied().unwrap_or([0.0; 4]))
                .collect()
        })
        .unwrap_or_default();
    let cache = cloud.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: name.clone(),
        format: "attr:SFLOAT_32_32_32_32",
        vert_count: values.len(),
    });
    cache.attributes_buf[slot] = Some(values);
}

pub fn drw_gsplat_batch_cache_get_dots(cloud: &mut GSplatCloud) -> Batch {
    let n = cloud.totpoint();
    let cache = cache_get(cloud);
    if cache.dots.is_none() {
        cache.dots = Some(Batch {
            name: "dots",
            prim: "points",
            vert_count: n,
            index_count: 0,
            procedural: false,
        });
    }
    cache.dots.clone().unwrap()
}

pub fn drw_gsplat_batch_cache_get_edit_dots(cloud: &mut GSplatCloud) -> Batch {
    let n = cloud.totpoint();
    let cache = cache_get(cloud);
    if cache.edit_dots.is_none() {
        cache.edit_dots = Some(Batch {
            name: "edit_dots",
            prim: "points",
            vert_count: n,
            index_count: 0,
            procedural: false,
        });
    }
    cache.edit_dots.clone().unwrap()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Requested {
    pub dots: bool,
    pub edit_dots: bool,
    pub compute: bool,
}

pub fn drw_gsplat_batch_cache_create_requested(cloud: &mut GSplatCloud, requested: Requested) {
    drw_gsplat_batch_cache_validate(cloud);
    if requested.dots {
        let _ = drw_gsplat_batch_cache_get_dots(cloud);
        ensure_builtin_buffers(cloud);
    }
    if requested.edit_dots {
        let _ = drw_gsplat_batch_cache_get_edit_dots(cloud);
        ensure_builtin_buffers(cloud);
        ensure_edit_dots_indices(cloud);
    }
    if requested.compute {
        ensure_compute_buffers(cloud);
    }
    let slots: Vec<usize> = cloud
        .cache
        .as_ref()
        .map(|c| (0..c.attr_used.len()).collect())
        .unwrap_or_default();
    for slot in slots {
        ensure_attribute(cloud, slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(RADIANCE_COEFFS_MAX, 16);
        assert_eq!(std::mem::size_of::<RadiancePack>(), 48);
    }

    #[test]
    fn pack_gaussian_opacity_and_zero_scale() {
        let w = pack_gaussian([0.0; 3], [0.0; 3], true, [0.0, 0.0, 0.0, 1.0], 1.0);
        assert_eq!(w[3] >> 24, 255);
        // Zero scale reserves su == 0 in every scale field.
        assert_eq!(w[2] >> 29, 0);
        assert_eq!(w[3] & 0xff_ffff, 0);
        let w2 = pack_gaussian([1.0; 3], [1.0; 3], false, [0.0, 0.0, 0.0, 1.0], 0.0);
        assert_eq!(w2[0] & 0x3f_ffff, 0x3f_ffff);
    }

    #[test]
    fn pack_radiance_quantizes() {
        let mut coeffs = [[0.0; 3]; 16];
        coeffs[0] = [1.0, 0.5, 0.0];
        let pack = pack_radiance(&coeffs);
        assert_eq!(pack.radiance_sh[0], 255);
        assert_eq!(pack.radiance_sh[1], 128);
        assert_eq!(pack.radiance_sh[2], 0);
    }

    #[test]
    fn builtin_buffers_and_edit_indices() {
        let mut cloud = GSplatCloud {
            positions: vec![[0.0; 3], [1.0, 2.0, 3.0]],
            scale: Some(vec![[0.1; 3], [0.0; 3]]),
            selection: Some(vec![true, false]),
            ..Default::default()
        };
        drw_gsplat_batch_cache_create_requested(
            &mut cloud,
            Requested { dots: true, edit_dots: true, compute: true },
        );
        let cache = cloud.cache.as_ref().unwrap();
        assert_eq!(cache.shape_data.as_ref().unwrap().len(), 2);
        assert_eq!(cache.edit_dots_indices.as_ref().unwrap(), &vec![0]);
        assert_eq!(cache.ellipses_comp_count, Some(2));
    }
}
