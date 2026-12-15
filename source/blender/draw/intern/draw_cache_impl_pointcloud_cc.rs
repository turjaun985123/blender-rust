//! Point-cloud draw batch cache over stand-in points and attributes.
//! Position/radius packing, attribute slots, material surfaces and
//! edit-selection indices are extracted for real; GPU uploads are
//! recorded requests.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_pointcloud.cc";
pub const ORIGINAL_LINES: u32 = 483;
pub const STATUS: &str = "written-partial: pos/radius, attribute, surface and edit-selection \
    extraction converted; GSplat forwarding is a flag, GPU buffers are recorded requests";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub const GPU_MAX_ATTR: usize = 15;
/// Radius written when the point cloud has no `radius` attribute.
pub const DEFAULT_RADIUS: f32 = 0.01;
pub const POS_RAD_FORMAT: &str = "pos:SFLOAT_32_32_32_32 (alias pos_rad)";
pub const ATTR_FORMAT: &str = "attr:SFLOAT_32_32_32_32";
pub const BATCH_DIRTY_ALL: i32 = 0;

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: String, format: &'static str, vert_count: usize, buffer_texture: bool },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Discard { name: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
    pub procedural: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub positions: Vec<Vec3>,
    pub radii: Option<Vec<f32>>,
    pub selection: Option<Vec<bool>>,
    /// Named float4 attributes (already converted upstream).
    pub attributes: Vec<(String, Vec<Vec4>)>,
    pub material_count: i32,
    pub is_gsplat: bool,
    pub cache: Option<PointCloudBatchCache>,
}

impl PointCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }
    pub fn attribute(&self, name: &str) -> Option<&Vec<Vec4>> {
        self.attributes.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attribute(name).is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct PointCloudEvalCache {
    pub dots: Option<Batch>,
    pub surface: Option<Batch>,
    pub surface_per_mat: Vec<Option<Batch>>,
    pub pos_rad: Option<Vec<Vec4>>,
    pub attributes_buf: Vec<Option<Vec<Vec4>>>,
    pub attr_used: Vec<String>,
    pub attr_used_over_time: Vec<String>,
    pub last_attr_matching_time: i32,
    pub mat_len: i32,
}

#[derive(Clone, Debug, Default)]
pub struct PointCloudBatchCache {
    pub eval_cache: PointCloudEvalCache,
    pub edit_selection_indices: Option<Vec<u32>>,
    pub edit_selection: Option<Batch>,
    pub is_dirty: bool,
    pub uploads: Vec<UploadRequest>,
}

fn cache_valid(pc: &PointCloud) -> bool {
    match &pc.cache {
        None => false,
        Some(c) => !c.is_dirty && c.eval_cache.mat_len == pc.material_count.max(1),
    }
}

fn discard_attributes(cache: &mut PointCloudBatchCache) {
    for slot in cache.eval_cache.attributes_buf.iter_mut() {
        if slot.take().is_some() {
            cache.uploads.push(UploadRequest::Discard { name: "attribute".to_string() });
        }
    }
    cache.eval_cache.attr_used.clear();
}

fn cache_clear(pc: &mut PointCloud) {
    if let Some(c) = &mut pc.cache {
        discard_attributes(c);
        c.eval_cache.dots = None;
        c.eval_cache.surface = None;
        c.eval_cache.surface_per_mat.clear();
        if c.eval_cache.pos_rad.take().is_some() {
            c.uploads.push(UploadRequest::Discard { name: "pos_rad".to_string() });
        }
        c.edit_selection = None;
        c.edit_selection_indices = None;
    }
}

fn cache_init(pc: &mut PointCloud) {
    let uploads = pc.cache.take().map(|c| c.uploads).unwrap_or_default();
    let mat_len = pc.material_count.max(1);
    pc.cache = Some(PointCloudBatchCache {
        eval_cache: PointCloudEvalCache {
            surface_per_mat: vec![None; mat_len as usize],
            attributes_buf: vec![None; GPU_MAX_ATTR],
            mat_len,
            ..Default::default()
        },
        is_dirty: false,
        uploads,
        ..Default::default()
    });
}

pub fn drw_pointcloud_batch_cache_validate(pc: &mut PointCloud) {
    if !cache_valid(pc) {
        cache_clear(pc);
        cache_init(pc);
    }
}

fn cache_get(pc: &mut PointCloud) -> &mut PointCloudBatchCache {
    drw_pointcloud_batch_cache_validate(pc);
    pc.cache.as_mut().expect("validated cache")
}

pub fn drw_pointcloud_batch_cache_dirty_tag(pc: &mut PointCloud, mode: i32) -> bool {
    match &mut pc.cache {
        Some(c) if mode == BATCH_DIRTY_ALL => {
            c.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_pointcloud_batch_cache_free(pc: &mut PointCloud) {
    cache_clear(pc);
    pc.cache = None;
}

fn attributes_overlap(a: &[String], b: &[String]) -> bool {
    a.iter().any(|x| b.contains(x))
}

fn attributes_merge(dst: &mut Vec<String>, src: &[String]) {
    for name in src {
        if !dst.contains(name) {
            dst.push(name.clone());
        }
    }
}

/// Discard attribute buffers that have not matched the used set for
/// longer than the VBO timeout.
pub fn drw_pointcloud_batch_cache_free_old(pc: &mut PointCloud, ctime: i32, vbo_timeout: i32) {
    let cache = cache_get(pc);
    if attributes_overlap(&cache.eval_cache.attr_used_over_time, &cache.eval_cache.attr_used) {
        cache.eval_cache.last_attr_matching_time = ctime;
    }
    let do_discard = ctime - cache.eval_cache.last_attr_matching_time > vbo_timeout;
    cache.eval_cache.attr_used_over_time.clear();
    if do_discard {
        discard_attributes(cache);
    }
}

/// Pack positions with radius in the fourth lane.
pub fn extract_position_and_radius(pc: &PointCloud) -> Vec<Vec4> {
    pc.positions
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let radius = pc
                .radii
                .as_ref()
                .and_then(|r| r.get(i).copied())
                .unwrap_or(DEFAULT_RADIUS);
            [p[0], p[1], p[2], radius]
        })
        .collect()
}

fn ensure_pos_rad(pc: &mut PointCloud) {
    drw_pointcloud_batch_cache_validate(pc);
    if pc.cache.as_ref().map(|c| c.eval_cache.pos_rad.is_some()).unwrap_or(false) {
        return;
    }
    let data = extract_position_and_radius(pc);
    let cache = pc.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: "pos_rad".to_string(),
        format: POS_RAD_FORMAT,
        vert_count: data.len(),
        buffer_texture: true,
    });
    cache.eval_cache.pos_rad = Some(data);
}

pub fn drw_pointcloud_position_and_radius_buffer_get(pc: &mut PointCloud) -> usize {
    ensure_pos_rad(pc);
    pc.cache.as_ref().unwrap().eval_cache.pos_rad.as_ref().unwrap().len()
}

/// Extract one attribute into its slot; missing values read as zero.
pub fn extract_attribute(pc: &PointCloud, name: &str) -> Vec<Vec4> {
    match pc.attribute(name) {
        Some(values) => (0..pc.totpoint())
            .map(|i| values.get(i).copied().unwrap_or([0.0; 4]))
            .collect(),
        None => vec![[0.0; 4]; pc.totpoint()],
    }
}

/// Request an evaluated attribute buffer. Returns the slot index, or
/// `None` when the attribute does not exist, when this cloud is a
/// GSplat (forwarded upstream), or when all slots are taken.
pub fn drw_pointcloud_evaluated_attribute(pc: &mut PointCloud, name: &str) -> Option<usize> {
    if pc.is_gsplat || !pc.has_attribute(name) {
        return None;
    }
    let cache = cache_get(pc);
    attributes_merge(&mut cache.eval_cache.attr_used, &[name.to_string()]);
    let slot = cache.eval_cache.attr_used.iter().position(|n| n == name)?;
    if slot >= GPU_MAX_ATTR {
        return None;
    }
    Some(slot)
}

fn ensure_attribute(pc: &mut PointCloud, slot: usize) {
    let name = match pc.cache.as_ref().and_then(|c| c.eval_cache.attr_used.get(slot).cloned()) {
        Some(n) => n,
        None => return,
    };
    if pc.cache.as_ref().map(|c| c.eval_cache.attributes_buf[slot].is_some()).unwrap_or(false) {
        return;
    }
    let data = extract_attribute(pc, &name);
    let cache = pc.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: name.clone(),
        format: ATTR_FORMAT,
        vert_count: data.len(),
        buffer_texture: true,
    });
    cache.eval_cache.attributes_buf[slot] = Some(data);
}

/// Shaded surfaces, one per material slot. Attribute names needed by
/// the materials are merged into the used set; a non-overlapping set
/// discards previously extracted attribute buffers.
pub fn surface_shaded_get(pc: &mut PointCloud, needed_attrs: &[String]) -> Vec<Option<Batch>> {
    let existing: Vec<String> = pc
        .attributes
        .iter()
        .map(|(n, _)| n.clone())
        .filter(|n| needed_attrs.contains(n))
        .collect();
    ensure_pos_rad(pc);
    let cache = pc.cache.as_mut().expect("validated");
    if !attributes_overlap(&cache.eval_cache.attr_used, &existing) && !existing.is_empty() {
        discard_attributes(cache);
    }
    attributes_merge(&mut cache.eval_cache.attr_used, &existing);
    let over_time = existing.clone();
    attributes_merge(&mut cache.eval_cache.attr_used_over_time, &over_time);
    let count = cache.eval_cache.pos_rad.as_ref().map(|p| p.len()).unwrap_or(0);
    for slot in cache.eval_cache.surface_per_mat.iter_mut() {
        if slot.is_none() {
            *slot = Some(Batch {
                name: "surface_per_mat",
                prim: "tris",
                vert_count: count,
                index_count: 0,
                procedural: true,
            });
        }
    }
    cache.eval_cache.surface_per_mat.clone()
}

/// Unshaded procedural surface (triangle strip over point indices).
pub fn surface_get(pc: &mut PointCloud) -> Batch {
    ensure_pos_rad(pc);
    let cache = pc.cache.as_mut().expect("validated");
    if cache.eval_cache.surface.is_none() {
        cache.eval_cache.surface = Some(Batch {
            name: "surface",
            prim: "tri_strip",
            vert_count: cache.eval_cache.pos_rad.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: 0,
            procedural: true,
        });
    }
    cache.eval_cache.surface.clone().unwrap()
}

pub fn drw_pointcloud_batch_cache_get_dots(pc: &mut PointCloud) -> Batch {
    ensure_pos_rad(pc);
    let cache = pc.cache.as_mut().expect("validated");
    if cache.eval_cache.dots.is_none() {
        cache.eval_cache.dots = Some(Batch {
            name: "dots",
            prim: "points",
            vert_count: cache.eval_cache.pos_rad.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: 0,
            procedural: false,
        });
    }
    cache.eval_cache.dots.clone().unwrap()
}

/// Selected point indices; selection defaults to all-selected.
pub fn build_edit_selection_indices(pc: &PointCloud) -> Vec<u32> {
    (0..pc.totpoint())
        .filter(|i| {
            pc.selection
                .as_ref()
                .and_then(|s| s.get(*i).copied())
                .unwrap_or(true)
        })
        .map(|i| i as u32)
        .collect()
}

pub fn drw_pointcloud_batch_cache_get_edit_dots(pc: &mut PointCloud) -> Batch {
    ensure_pos_rad(pc);
    let cache = pc.cache.as_mut().expect("validated");
    if cache.edit_selection.is_none() {
        cache.edit_selection = Some(Batch {
            name: "edit_selection",
            prim: "points",
            vert_count: cache.eval_cache.pos_rad.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: 0,
            procedural: false,
        });
    }
    cache.edit_selection.clone().unwrap()
}

/// Which buffers the caller marked requested.
#[derive(Clone, Copy, Debug, Default)]
pub struct Requested {
    pub dots: bool,
    pub edit_selection: bool,
    pub surface_tris: bool,
    pub pos_rad: bool,
}

pub fn drw_pointcloud_batch_cache_create_requested(pc: &mut PointCloud, requested: Requested) {
    drw_pointcloud_batch_cache_validate(pc);
    if requested.dots {
        let _ = drw_pointcloud_batch_cache_get_dots(pc);
    }
    if requested.edit_selection {
        let _ = drw_pointcloud_batch_cache_get_edit_dots(pc);
        let indices = build_edit_selection_indices(pc);
        let cache = pc.cache.as_mut().expect("validated");
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "edit_selection_indices",
            prim: "points",
            index_count: indices.len(),
        });
        cache.edit_selection_indices = Some(indices);
    }
    if requested.surface_tris {
        let _ = surface_shaded_get(pc, &[]);
    }
    // Attribute buffers that were requested through the used set.
    let slots: Vec<usize> = pc
        .cache
        .as_ref()
        .map(|c| (0..c.eval_cache.attr_used.len().min(GPU_MAX_ATTR)).collect())
        .unwrap_or_default();
    for slot in slots {
        ensure_attribute(pc, slot);
    }
    if requested.pos_rad {
        ensure_pos_rad(pc);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud() -> PointCloud {
        PointCloud {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            selection: Some(vec![true, false, true]),
            attributes: vec![("color".to_string(), vec![[1.0, 0.0, 0.0, 1.0]; 3])],
            material_count: 2,
            ..Default::default()
        }
    }

    #[test]
    fn default_radius_and_selection() {
        let pc = cloud();
        assert_eq!(extract_position_and_radius(&pc)[1][3], DEFAULT_RADIUS);
        assert_eq!(build_edit_selection_indices(&pc), vec![0, 2]);
    }

    #[test]
    fn attribute_slots_and_gsplat_forwarding() {
        let mut pc = cloud();
        assert_eq!(drw_pointcloud_evaluated_attribute(&mut pc, "color"), Some(0));
        assert_eq!(drw_pointcloud_evaluated_attribute(&mut pc, "nope"), None);
        pc.is_gsplat = true;
        assert_eq!(drw_pointcloud_evaluated_attribute(&mut pc, "color"), None);
    }

    #[test]
    fn create_requested_extracts() {
        let mut pc = cloud();
        let _ = drw_pointcloud_evaluated_attribute(&mut pc, "color");
        drw_pointcloud_batch_cache_create_requested(
            &mut pc,
            Requested { dots: true, edit_selection: true, surface_tris: true, pos_rad: true },
        );
        let cache = pc.cache.as_ref().unwrap();
        assert_eq!(cache.edit_selection_indices.as_ref().unwrap(), &vec![0, 2]);
        assert_eq!(cache.eval_cache.surface_per_mat.len(), 2);
        assert!(cache.eval_cache.attributes_buf[0].is_some());
    }

    #[test]
    fn free_old_discards_after_timeout() {
        let mut pc = cloud();
        let _ = drw_pointcloud_evaluated_attribute(&mut pc, "color");
        drw_pointcloud_batch_cache_create_requested(&mut pc, Requested::default());
        drw_pointcloud_batch_cache_free_old(&mut pc, 100, 10);
        assert!(pc.cache.as_ref().unwrap().eval_cache.attr_used.is_empty());
    }
}
