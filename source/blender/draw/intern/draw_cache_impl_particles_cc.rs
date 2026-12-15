//! Particle draw batch cache over stand-in path caches: hair strands,
//! point dots and edit strands/inner/tip points. GPU uploads are
//! recorded requests; counting and segment extraction are real.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_particles.cc";
pub const ORIGINAL_LINES: u32 = 1655;
pub const STATUS: &str = "written-partial: strand/dot/edit extraction, key weights and color \
    packing converted; emitter UV/mcol interpolation is a barycentric stand-in";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub const RESTART_INDEX: u32 = 0xffff_ffff;
pub const BATCH_DIRTY_ALL: i32 = 0;
pub const EDIT_POINT_FORMAT: &str = "pos:SFLOAT_32_32_32,selection:SFLOAT_32";
pub const HAIR_FORMAT: &str = "pos:SFLOAT_32_32_32,nor:SFLOAT_32_32_32,ind:SINT_32";
pub const POINT_FORMAT: &str =
    "part_pos:SFLOAT_32_32_32,part_val:SFLOAT_32,part_rot:SFLOAT_32_32_32_32";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleSource {
    Parent,
    Children,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: &'static str, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

/// One cached path key.
#[derive(Clone, Copy, Debug, Default)]
pub struct PathKey {
    pub co: Vec3,
    pub col: [f32; 4],
    pub time: f32,
}

/// One strand: keys plus edit/selection data.
#[derive(Clone, Debug, Default)]
pub struct Strand {
    pub keys: Vec<PathKey>,
    pub key_weights: Vec<f32>,
    pub key_selected: Vec<bool>,
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

impl Strand {
    pub fn segments(&self) -> usize {
        self.keys.len().saturating_sub(1)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ParticlePoint {
    pub pos: Vec3,
    pub value: f32,
    pub rotation: Vec4,
}

#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub parents: Vec<Strand>,
    pub children: Vec<Strand>,
    pub points: Vec<ParticlePoint>,
    /// Percentage of children displayed (0..=100 upstream).
    pub disp_percent: i32,
    pub draw_parent: bool,
    pub has_child_cache: bool,
    pub cache: Option<ParticleBatchCache>,
}

impl ParticleSystem {
    pub fn displayed_child_count(&self) -> usize {
        if !self.has_child_cache {
            return 0;
        }
        (self.children.len() as i64 * self.disp_percent as i64 / 100).max(0) as usize
    }
    pub fn display_parent(&self) -> bool {
        !self.has_child_cache || self.draw_parent
    }
    /// Strands that contribute to the hair cache, in draw order.
    pub fn visible_strands(&self) -> Vec<&Strand> {
        let mut out = Vec::new();
        if self.display_parent() {
            out.extend(self.parents.iter());
        }
        out.extend(self.children.iter().take(self.displayed_child_count()));
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct HairVert {
    pub pos: Vec3,
    pub tangent: Vec3,
    pub strand_index: i32,
    pub uv: [f32; 2],
    pub color: [u16; 4],
}

#[derive(Clone, Debug, Default)]
pub struct ParticleHairCache {
    pub pos: Option<Vec<HairVert>>,
    pub indices: Option<Vec<u32>>,
    pub hairs: Option<Batch>,
    pub strands_len: usize,
    pub elems_len: usize,
    pub point_len: usize,
}

#[derive(Clone, Debug, Default)]
pub struct ParticlePointCache {
    pub pos: Option<Vec<ParticlePoint>>,
    pub points: Option<Batch>,
    pub elems_len: usize,
    pub point_len: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EditStrandData {
    pub pos: Vec3,
    pub selection: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ParticleBatchCache {
    pub hair: ParticleHairCache,
    pub point: ParticlePointCache,
    pub edit_hair: ParticleHairCache,
    pub edit_pos: Option<Vec<EditStrandData>>,
    pub edit_inner_pos: Option<Vec<EditStrandData>>,
    pub edit_inner_points: Option<Batch>,
    pub edit_inner_point_len: usize,
    pub edit_tip_pos: Option<Vec<EditStrandData>>,
    pub edit_tip_points: Option<Batch>,
    pub edit_tip_point_len: usize,
    pub is_dirty: bool,
    pub edit_is_weight: bool,
    pub uploads: Vec<UploadRequest>,
}

fn cache_valid(psys: &ParticleSystem) -> bool {
    matches!(&psys.cache, Some(c) if !c.is_dirty)
}

fn clear_hair(cache: &mut ParticleHairCache, uploads: &mut Vec<UploadRequest>) {
    if cache.pos.take().is_some() {
        uploads.push(UploadRequest::Discard { name: "hair.pos" });
    }
    if cache.indices.take().is_some() {
        uploads.push(UploadRequest::Discard { name: "hair.indices" });
    }
    cache.hairs = None;
    cache.strands_len = 0;
    cache.elems_len = 0;
    cache.point_len = 0;
}

fn cache_clear(psys: &mut ParticleSystem) {
    if let Some(c) = &mut psys.cache {
        let mut uploads = std::mem::take(&mut c.uploads);
        clear_hair(&mut c.hair, &mut uploads);
        clear_hair(&mut c.edit_hair, &mut uploads);
        c.point = ParticlePointCache::default();
        c.edit_pos = None;
        c.edit_inner_pos = None;
        c.edit_inner_points = None;
        c.edit_tip_pos = None;
        c.edit_tip_points = None;
        c.uploads = uploads;
    }
}

fn cache_init(psys: &mut ParticleSystem) {
    let uploads = psys.cache.take().map(|c| c.uploads).unwrap_or_default();
    psys.cache = Some(ParticleBatchCache { is_dirty: false, uploads, ..Default::default() });
}

fn cache_get(psys: &mut ParticleSystem) -> &mut ParticleBatchCache {
    if !cache_valid(psys) {
        cache_clear(psys);
        cache_init(psys);
    }
    psys.cache.as_mut().expect("validated cache")
}

pub fn drw_particle_batch_cache_dirty_tag(psys: &mut ParticleSystem, mode: i32) -> bool {
    match &mut psys.cache {
        Some(c) if mode == BATCH_DIRTY_ALL => {
            c.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_particle_batch_cache_free(psys: &mut ParticleSystem) {
    cache_clear(psys);
    psys.cache = None;
}

/// Count points/elements: a strand with segments contributes
/// segments+1 points and segments+2 strip elements (restart slot).
pub fn count_segment_keys(strands: &[&Strand]) -> (usize, usize, usize) {
    let mut strands_len = 0;
    let mut elems_len = 0;
    let mut point_len = 0;
    for strand in strands {
        if strand.segments() > 0 {
            strands_len += 1;
            elems_len += strand.segments() + 2;
            point_len += strand.segments() + 1;
        }
    }
    (strands_len, elems_len, point_len)
}

/// sRGB byte to linear float (standard transfer curve).
pub fn srgb_to_linear(byte: u8) -> f32 {
    let v = byte as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Pack an 8-bit color into 16-bit linear lanes.
pub fn pack_mcol(color: [u8; 4]) -> [u16; 4] {
    let mut out = [0u16; 4];
    for i in 0..3 {
        out[i] = (srgb_to_linear(color[i]).clamp(0.0, 1.0) * 65535.0).round() as u16;
    }
    out[3] = color[3] as u16 * 257;
    out
}

/// Barycentric interpolation of face-corner UVs / colors: the
/// stand-in for emitter-face interpolation.
pub fn interpolate_uv(corners: [[f32; 2]; 3], weights: [f32; 3]) -> [f32; 2] {
    let mut out = [0.0; 2];
    for i in 0..2 {
        out[i] = corners[0][i] * weights[0]
            + corners[1][i] * weights[1]
            + corners[2][i] * weights[2];
    }
    out
}

pub fn interpolate_color(corners: [[u8; 4]; 3], weights: [f32; 3]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        let v = corners[0][i] as f32 * weights[0]
            + corners[1][i] as f32 * weights[1]
            + corners[2][i] as f32 * weights[2];
        out[i] = v.round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Hair radius profile: root/tip radii scaled by shape exponent.
pub fn hair_shape_radius(
    t: f32,
    shape: f32,
    rad_root: f32,
    rad_tip: f32,
    rad_scale: f32,
    close_tip: bool,
) -> f32 {
    let root = rad_root * rad_scale * 0.5;
    let tip = if close_tip { 0.0 } else { rad_tip * rad_scale * 0.5 };
    let shaped = if shape == 0.0 {
        t
    } else {
        t.powf(1.0 + shape.max(-0.999))
    };
    root + (tip - root) * shaped.clamp(0.0, 1.0)
}

fn tangent(keys: &[PathKey], i: usize) -> Vec3 {
    let a = keys[i.saturating_sub(1)].co;
    let b = keys[(i + 1).min(keys.len() - 1)].co;
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len > f32::EPSILON {
        [d[0] / len, d[1] / len, d[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Fill hair verts and strip indices for the visible strands.
pub fn fill_segments(strands: &[&Strand]) -> (Vec<HairVert>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    for (strand_index, strand) in strands.iter().enumerate() {
        if strand.segments() == 0 {
            continue;
        }
        let base = verts.len() as u32;
        for (i, key) in strand.keys.iter().enumerate() {
            verts.push(HairVert {
                pos: key.co,
                tangent: tangent(&strand.keys, i),
                strand_index: strand_index as i32,
                uv: strand.uv,
                color: pack_mcol(strand.color),
            });
            indices.push(base + i as u32);
        }
        indices.push(RESTART_INDEX);
    }
    (verts, indices)
}

pub fn drw_particles_batch_cache_get_hair(psys: &mut ParticleSystem) -> Batch {
    let strands: Vec<Strand> = psys.visible_strands().into_iter().cloned().collect();
    let refs: Vec<&Strand> = strands.iter().collect();
    let (strands_len, elems_len, point_len) = count_segment_keys(&refs);
    let cache = cache_get(psys);
    if cache.hair.hairs.is_none() {
        let (verts, indices) = fill_segments(&refs);
        cache.uploads.push(UploadRequest::VertBuf {
            name: "hair.pos",
            format: HAIR_FORMAT,
            vert_count: verts.len(),
        });
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "hair.indices",
            prim: "line_strip",
            index_count: indices.len(),
        });
        cache.hair.strands_len = strands_len;
        cache.hair.elems_len = elems_len;
        cache.hair.point_len = point_len;
        cache.hair.hairs = Some(Batch {
            name: "hairs",
            prim: "line_strip",
            vert_count: verts.len(),
            index_count: indices.len(),
        });
        cache.hair.pos = Some(verts);
        cache.hair.indices = Some(indices);
    }
    cache.hair.hairs.clone().unwrap()
}

pub fn drw_particles_batch_cache_get_dots(psys: &mut ParticleSystem) -> Batch {
    let points = psys.points.clone();
    let cache = cache_get(psys);
    if cache.point.points.is_none() {
        cache.uploads.push(UploadRequest::VertBuf {
            name: "point.pos",
            format: POINT_FORMAT,
            vert_count: points.len(),
        });
        cache.point.elems_len = points.len();
        cache.point.point_len = points.len();
        cache.point.points = Some(Batch {
            name: "dots",
            prim: "points",
            vert_count: points.len(),
            index_count: 0,
        });
        cache.point.pos = Some(points);
    }
    cache.point.points.clone().unwrap()
}

/// Interpolated key weight at strand parameter `t`.
pub fn particle_key_weight(strand: &Strand, t: f32) -> f32 {
    if strand.key_weights.is_empty() {
        return 1.0;
    }
    if strand.key_weights.len() == 1 {
        return strand.key_weights[0];
    }
    let scaled = t.clamp(0.0, 1.0) * (strand.key_weights.len() - 1) as f32;
    let index = (scaled.floor() as usize).min(strand.key_weights.len() - 2);
    let frac = scaled - index as f32;
    strand.key_weights[index] * (1.0 - frac) + strand.key_weights[index + 1] * frac
}

/// Edit strand verts: selection lane carries key selection, or the
/// interpolated weight (clamped to 1) in weight mode.
pub fn fill_segments_edit(strands: &[&Strand], use_weight: bool) -> (Vec<EditStrandData>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut indices = Vec::new();
    for strand in strands {
        if strand.segments() == 0 {
            continue;
        }
        let base = verts.len() as u32;
        for (j, key) in strand.keys.iter().enumerate() {
            let selection = if use_weight {
                let t = j as f32 / strand.segments() as f32;
                particle_key_weight(strand, t).min(1.0)
            } else {
                key.col[0]
            };
            verts.push(EditStrandData { pos: key.co, selection });
            indices.push(base + j as u32);
        }
        indices.push(RESTART_INDEX);
    }
    (verts, indices)
}

pub fn drw_particles_batch_cache_get_edit_strands(
    psys: &mut ParticleSystem,
    use_weight: bool,
) -> Batch {
    // Switching weight mode discards the edit hair cache upstream.
    let _ = cache_get(psys);
    if psys.cache.as_ref().map(|c| c.edit_is_weight != use_weight).unwrap_or(false) {
        let cache = psys.cache.as_mut().unwrap();
        let mut uploads = std::mem::take(&mut cache.uploads);
        clear_hair(&mut cache.edit_hair, &mut uploads);
        cache.edit_pos = None;
        cache.uploads = uploads;
    }
    let strands: Vec<Strand> = psys.parents.clone();
    let refs: Vec<&Strand> = strands.iter().collect();
    let (strands_len, elems_len, point_len) = count_segment_keys(&refs);
    let cache = psys.cache.as_mut().expect("validated");
    if cache.edit_hair.hairs.is_none() {
        let (verts, indices) = fill_segments_edit(&refs, use_weight);
        cache.uploads.push(UploadRequest::VertBuf {
            name: "edit_hair.pos",
            format: EDIT_POINT_FORMAT,
            vert_count: verts.len(),
        });
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "edit_hair.indices",
            prim: "line_strip",
            index_count: indices.len(),
        });
        cache.edit_hair.strands_len = strands_len;
        cache.edit_hair.elems_len = elems_len;
        cache.edit_hair.point_len = point_len;
        cache.edit_hair.hairs = Some(Batch {
            name: "edit_strands",
            prim: "line_strip",
            vert_count: verts.len(),
            index_count: indices.len(),
        });
        cache.edit_hair.indices = Some(indices);
        cache.edit_pos = Some(verts);
        cache.edit_is_weight = use_weight;
    }
    cache.edit_hair.hairs.clone().unwrap()
}

/// Inner edit points: every key except each strand's tip.
pub fn drw_particles_batch_cache_get_edit_inner_points(psys: &mut ParticleSystem) -> Batch {
    let parents = psys.parents.clone();
    let cache = cache_get(psys);
    if cache.edit_inner_points.is_none() {
        let mut verts = Vec::new();
        for strand in &parents {
            for (i, key) in strand.keys.iter().enumerate().take(strand.keys.len().saturating_sub(1)) {
                verts.push(EditStrandData {
                    pos: key.co,
                    selection: if strand.key_selected.get(i).copied().unwrap_or(false) {
                        1.0
                    } else {
                        0.0
                    },
                });
            }
        }
        cache.uploads.push(UploadRequest::VertBuf {
            name: "edit_inner_pos",
            format: EDIT_POINT_FORMAT,
            vert_count: verts.len(),
        });
        cache.edit_inner_point_len = verts.len();
        cache.edit_inner_points = Some(Batch {
            name: "edit_inner_points",
            prim: "points",
            vert_count: verts.len(),
            index_count: 0,
        });
        cache.edit_inner_pos = Some(verts);
    }
    cache.edit_inner_points.clone().unwrap()
}

/// Tip edit points: last key of each strand.
pub fn drw_particles_batch_cache_get_edit_tip_points(psys: &mut ParticleSystem) -> Batch {
    let parents = psys.parents.clone();
    let cache = cache_get(psys);
    if cache.edit_tip_points.is_none() {
        let mut verts = Vec::new();
        for strand in &parents {
            if let Some(key) = strand.keys.last() {
                let i = strand.keys.len() - 1;
                verts.push(EditStrandData {
                    pos: key.co,
                    selection: if strand.key_selected.get(i).copied().unwrap_or(false) {
                        1.0
                    } else {
                        0.0
                    },
                });
            }
        }
        cache.uploads.push(UploadRequest::VertBuf {
            name: "edit_tip_pos",
            format: EDIT_POINT_FORMAT,
            vert_count: verts.len(),
        });
        cache.edit_tip_point_len = verts.len();
        cache.edit_tip_points = Some(Batch {
            name: "edit_tip_points",
            prim: "points",
            vert_count: verts.len(),
            index_count: 0,
        });
        cache.edit_tip_pos = Some(verts);
    }
    cache.edit_tip_points.clone().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strand(n: usize, x: f32) -> Strand {
        Strand {
            keys: (0..n)
                .map(|i| PathKey { co: [x, i as f32, 0.0], col: [1.0, 0.0, 0.0, 1.0], time: i as f32 })
                .collect(),
            key_weights: (0..n).map(|i| i as f32 / (n - 1).max(1) as f32).collect(),
            key_selected: vec![true; n],
            ..Default::default()
        }
    }

    fn system() -> ParticleSystem {
        ParticleSystem {
            parents: vec![strand(3, 0.0), strand(2, 1.0)],
            children: vec![strand(3, 2.0), strand(3, 3.0), strand(3, 4.0), strand(3, 5.0)],
            points: vec![ParticlePoint::default(); 2],
            disp_percent: 50,
            draw_parent: true,
            has_child_cache: true,
            cache: None,
        }
    }

    #[test]
    fn child_display_percentage() {
        let psys = system();
        assert_eq!(psys.displayed_child_count(), 2);
        assert_eq!(psys.visible_strands().len(), 4);
    }

    #[test]
    fn hair_counts_and_restarts() {
        let mut psys = system();
        let batch = drw_particles_batch_cache_get_hair(&mut psys);
        // Points: 3+2 parents, 3+3 children = 11; one restart each.
        assert_eq!(batch.vert_count, 11);
        assert_eq!(batch.index_count, 15);
        let cache = psys.cache.as_ref().unwrap();
        assert_eq!(cache.hair.point_len, 11);
        assert_eq!(cache.hair.elems_len, 15);
    }

    #[test]
    fn edit_inner_tip_and_weight() {
        let mut psys = system();
        assert_eq!(drw_particles_batch_cache_get_edit_inner_points(&mut psys).vert_count, 3);
        assert_eq!(drw_particles_batch_cache_get_edit_tip_points(&mut psys).vert_count, 2);
        let _ = drw_particles_batch_cache_get_edit_strands(&mut psys, true);
        let verts = psys.cache.as_ref().unwrap().edit_pos.as_ref().unwrap();
        assert_eq!(verts[0].selection, 0.0);
        assert_eq!(verts[2].selection, 1.0);
    }

    #[test]
    fn color_and_radius_helpers() {
        assert_eq!(pack_mcol([0, 0, 0, 255])[3], 65535);
        assert!(pack_mcol([255, 0, 0, 255])[0] > 65000);
        assert_eq!(hair_shape_radius(0.0, 0.0, 2.0, 1.0, 1.0, false), 1.0);
        assert_eq!(hair_shape_radius(1.0, 0.0, 2.0, 1.0, 1.0, true), 0.0);
    }
}
