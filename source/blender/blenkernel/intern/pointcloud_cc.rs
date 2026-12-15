// Point cloud data-block: positions/radii attributes, bounds caching,
// material slots, resizing, translation and the draw-cache tag callbacks.
//
// ID/libblock management, depsgraph modifier evaluation, blend-file IO and
// the BVH cache belong to subsystems outside a self-contained file; the
// geometry logic itself (including the modifier-evaluation shape: copy,
// run modifiers over a geometry set, take ownership back, fall back to an
// empty cloud) is implemented here with local stand-in types.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/pointcloud.cc";
pub const ORIGINAL_LINES: u32 = 532;
pub const STATUS: &str = "written-partial: Main/libblock ID management, depsgraph modifier evaluation, blend write/read, CustomData legacy conversion and BVH tree are external; geometry, bounds, resize, material remap and cache-tag logic are implemented";

pub const ATTR_POSITION: &str = "position";
pub const DEFAULT_RADIUS: f32 = 0.01;
/// `MAXMAT` from DNA_material_types.h.
pub const MAXMAT: i32 = 32767 - 1;
/// `ePointCloud_Flag`.
pub const PT_DS_EXPAND: i32 = 1 << 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum PointCloudType {
    Points = 0,
    GSplat = 1,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl Bounds {
    pub fn from_point(p: [f32; 3]) -> Self {
        Self { min: p, max: p }
    }
    pub fn expand(&mut self, p: [f32; 3]) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    pub fn pad(&mut self, amount: f32) {
        for i in 0..3 {
            self.min[i] -= amount;
            self.max[i] += amount;
        }
    }
    pub fn translate(&mut self, offset: [f32; 3]) {
        for i in 0..3 {
            self.min[i] += offset[i];
            self.max[i] += offset[i];
        }
    }
}

/// Lazily computed value with a dirty tag, like the runtime bounds caches.
#[derive(Debug, Clone)]
pub struct Cache<T> {
    data: Option<T>,
    dirty: bool,
}

impl<T> Default for Cache<T> {
    fn default() -> Self {
        Self { data: None, dirty: false }
    }
}

impl<T: Clone> Cache<T> {
    pub fn tag_dirty(&mut self) {
        self.dirty = true;
    }
    pub fn is_cached(&self) -> bool {
        self.data.is_some() && !self.dirty
    }
    pub fn data(&self) -> Option<T> {
        self.data.clone()
    }
    pub fn ensure<F: FnOnce() -> T>(&mut self, compute: F) -> T {
        if self.dirty || self.data.is_none() {
            self.data = Some(compute());
            self.dirty = false;
        }
        self.data.clone().unwrap()
    }
    pub fn set_eager(&mut self, value: T) {
        self.data = Some(value);
        self.dirty = false;
    }
}

/// Attribute values for the point domain. Positions are a dedicated array;
/// other attributes keep the single-or-array distinction upstream has
/// (radius in particular is commonly a single value).
#[derive(Debug, Clone, PartialEq)]
pub enum FloatAttr {
    Single(f32),
    Array(Vec<f32>),
}

impl FloatAttr {
    pub fn get(&self, index: usize) -> f32 {
        match self {
            FloatAttr::Single(v) => *v,
            FloatAttr::Array(values) => values.get(index).copied().unwrap_or(0.0),
        }
    }
    pub fn as_array(&self, size: usize) -> Vec<f32> {
        match self {
            FloatAttr::Single(v) => vec![*v; size],
            FloatAttr::Array(values) => {
                let mut out = values.clone();
                out.resize(size, 0.0);
                out
            }
        }
    }
    fn resize(&mut self, size: usize) {
        if let FloatAttr::Array(values) = self {
            values.resize(size, 0.0);
        }
    }
    fn byte_size(&self) -> usize {
        match self {
            FloatAttr::Single(_) => 4,
            FloatAttr::Array(values) => values.len() * 4,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IntAttr {
    Single(i32),
    Array(Vec<i32>),
}

impl IntAttr {
    pub fn max(&self) -> Option<i32> {
        match self {
            IntAttr::Single(v) => Some(*v),
            IntAttr::Array(values) => values.iter().copied().max(),
        }
    }
    fn resize(&mut self, size: usize) {
        if let IntAttr::Array(values) = self {
            values.resize(size, 0);
        }
    }
    fn byte_size(&self) -> usize {
        match self {
            IntAttr::Single(_) => 4,
            IntAttr::Array(values) => values.len() * 4,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PointCloudRuntime {
    pub bounds_cache: Cache<Bounds>,
    pub bounds_with_radius_cache: Cache<Bounds>,
    pub bvh_dirty: bool,
    /// Bake material names, copied with the data-block when present.
    pub bake_materials: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct PointCloud {
    pub name: String,
    pub cloud_type: PointCloudType,
    pub flag: i32,
    /// Material slot names (`mat`/`totcol` upstream; slots may be empty).
    pub materials: Vec<Option<String>>,
    positions: Vec<[f32; 3]>,
    has_position_attribute: bool,
    pub radius_attr: Option<FloatAttr>,
    pub material_index_attr: Option<IntAttr>,
    /// Other float point attributes by name.
    pub float_attributes: HashMap<String, FloatAttr>,
    pub runtime: PointCloudRuntime,
    pub has_batch_cache: bool,
    pub has_gsplat_batch_cache: bool,
    /// Set for evaluated copies that are not in Main.
    pub no_main: bool,
}

impl Default for PointCloud {
    fn default() -> Self {
        Self::new_no_attributes(PointCloudType::Points, 0)
    }
}

impl PointCloud {
    pub fn totpoint(&self) -> usize {
        self.positions.len()
    }

    /// New data-block with a position attribute (`BKE_pointcloud_new_nomain`
    /// when `no_main`, otherwise the Main-registered variant).
    pub fn new(cloud_type: PointCloudType, totpoint: usize, no_main: bool) -> Self {
        let mut pc = Self::new_no_attributes(cloud_type, totpoint);
        pc.no_main = no_main;
        pc.has_position_attribute = true;
        pc
    }

    pub fn new_no_attributes(cloud_type: PointCloudType, totpoint: usize) -> Self {
        Self {
            name: "PointCloud".to_string(),
            cloud_type,
            flag: 0,
            materials: Vec::new(),
            positions: vec![[0.0; 3]; totpoint],
            has_position_attribute: false,
            radius_attr: None,
            material_index_attr: None,
            float_attributes: HashMap::new(),
            runtime: PointCloudRuntime::default(),
            has_batch_cache: false,
            has_gsplat_batch_cache: false,
            no_main: true,
        }
    }

    pub fn positions(&self) -> &[[f32; 3]] {
        if self.has_position_attribute {
            &self.positions
        } else {
            &[]
        }
    }

    pub fn positions_for_write(&mut self) -> &mut [[f32; 3]] {
        self.has_position_attribute = true;
        &mut self.positions
    }

    /// Radius per point, defaulting to 0.01 when the attribute is absent.
    pub fn radius(&self) -> FloatAttr {
        self.radius_attr
            .clone()
            .unwrap_or(FloatAttr::Single(DEFAULT_RADIUS))
    }

    pub fn radius_for_write(&mut self) -> &mut Vec<f32> {
        let size = self.totpoint();
        let attr = self
            .radius_attr
            .get_or_insert(FloatAttr::Single(DEFAULT_RADIUS));
        if let FloatAttr::Single(v) = *attr {
            *attr = FloatAttr::Array(vec![v; size]);
        }
        match attr {
            FloatAttr::Array(values) => values,
            FloatAttr::Single(_) => unreachable!(),
        }
    }

    /// Move the geometry (and caches) of a no-main cloud into this one.
    pub fn take_from_nomain(&mut self, mut src: PointCloud) {
        debug_assert!(src.no_main);
        self.cloud_type = src.cloud_type;
        self.positions = std::mem::take(&mut src.positions);
        self.has_position_attribute = src.has_position_attribute;
        self.radius_attr = src.radius_attr.take();
        self.material_index_attr = src.material_index_attr.take();
        self.float_attributes = std::mem::take(&mut src.float_attributes);
        self.runtime.bounds_cache = src.runtime.bounds_cache.clone();
        self.runtime.bounds_with_radius_cache = src.runtime.bounds_with_radius_cache.clone();
        self.runtime.bvh_dirty = src.runtime.bvh_dirty;
    }

    pub fn bounds_min_max(&mut self, use_radius: bool) -> Option<Bounds> {
        if self.totpoint() == 0 {
            return None;
        }
        if use_radius {
            if self.runtime.bounds_with_radius_cache.is_cached() {
                return self.runtime.bounds_with_radius_cache.data();
            }
            let bounds = match &self.radius_attr {
                None | Some(FloatAttr::Single(_)) => {
                    let radius = self.radius().get(0);
                    let mut bounds = self.bounds_min_max(false)?;
                    bounds.pad(radius);
                    bounds
                }
                Some(FloatAttr::Array(radii)) => {
                    let mut bounds = Bounds::from_point(self.positions[0]);
                    bounds.pad(radii.first().copied().unwrap_or(DEFAULT_RADIUS));
                    for (pos, radius) in self.positions.iter().zip(radii.iter()) {
                        for i in 0..3 {
                            bounds.min[i] = bounds.min[i].min(pos[i] - radius);
                            bounds.max[i] = bounds.max[i].max(pos[i] + radius);
                        }
                    }
                    bounds
                }
            };
            self.runtime.bounds_with_radius_cache.set_eager(bounds);
            Some(bounds)
        } else {
            if self.runtime.bounds_cache.is_cached() {
                return self.runtime.bounds_cache.data();
            }
            let positions = self.positions.clone();
            let bounds = self.runtime.bounds_cache.ensure(|| {
                let mut bounds = Bounds::from_point(positions[0]);
                for pos in &positions[1..] {
                    bounds.expand(*pos);
                }
                bounds
            });
            Some(bounds)
        }
    }

    pub fn bounds_set_eager(&mut self, bounds: Bounds) {
        self.runtime.bounds_cache.set_eager(bounds);
    }

    pub fn material_index_max(&self) -> Option<i32> {
        if self.totpoint() == 0 {
            return None;
        }
        let max = self
            .material_index_attr
            .as_ref()
            .and_then(|attr| attr.max())
            .unwrap_or(0);
        Some(max.clamp(0, MAXMAT))
    }

    /// Approximate owned memory, for the memory counter.
    pub fn count_memory(&self) -> usize {
        let mut total = self.positions.len() * 12;
        if let Some(radius) = &self.radius_attr {
            total += radius.byte_size();
        }
        if let Some(indices) = &self.material_index_attr {
            total += indices.byte_size();
        }
        for attr in self.float_attributes.values() {
            total += attr.byte_size();
        }
        total
    }

    pub fn tag_positions_changed(&mut self) {
        self.runtime.bounds_cache.tag_dirty();
        self.runtime.bounds_with_radius_cache.tag_dirty();
        self.runtime.bvh_dirty = true;
    }

    pub fn tag_radii_changed(&mut self) {
        self.runtime.bounds_with_radius_cache.tag_dirty();
    }

    /// Copy type/flag/material slots from another cloud.
    pub fn copy_parameters_from(&mut self, src: &PointCloud) {
        self.cloud_type = src.cloud_type;
        self.flag = src.flag;
        self.materials = src.materials.clone();
    }

    /// Full copy for evaluation: geometry and caches copied, draw caches
    /// dropped, bake materials duplicated.
    pub fn copy_for_eval(&self) -> PointCloud {
        let mut copy = self.clone();
        copy.has_batch_cache = false;
        copy.has_gsplat_batch_cache = false;
        copy.no_main = true;
        copy
    }

    /// Material slots this cloud references (foreach-id walk).
    pub fn foreach_material(&self) -> impl Iterator<Item = &str> {
        self.materials.iter().filter_map(|m| m.as_deref())
    }
}

pub fn pointcloud_attribute_required(name: &str) -> bool {
    name == ATTR_POSITION
}

/// Remap material indices through `remap`; indices outside the table are
/// left alone, matching the material attribute remap helper.
pub fn pointcloud_material_remap(pc: &mut PointCloud, remap: &[u32]) {
    if let Some(IntAttr::Array(values)) = &mut pc.material_index_attr {
        for value in values.iter_mut() {
            if *value >= 0 && (*value as usize) < remap.len() {
                *value = remap[*value as usize] as i32;
            }
        }
    } else if let Some(IntAttr::Single(value)) = &mut pc.material_index_attr {
        if *value >= 0 && (*value as usize) < remap.len() {
            *value = remap[*value as usize] as i32;
        }
    }
}

/// Resize the point domain. New points get default attribute values; the
/// position attribute is created when growing from empty.
pub fn pointcloud_resize(pc: &mut PointCloud, size: usize) {
    assert!(size > 0, "pointcloud_resize requires a positive size");
    let old = pc.totpoint();
    if size == old {
        return;
    }
    if old == 0 {
        pc.has_position_attribute = true;
    }
    pc.positions.resize(size, [0.0; 3]);
    if let Some(radius) = &mut pc.radius_attr {
        radius.resize(size);
    }
    if let Some(indices) = &mut pc.material_index_attr {
        indices.resize(size);
    }
    for attr in pc.float_attributes.values_mut() {
        attr.resize(size);
    }
    pc.tag_positions_changed();
}

/// Translate all points, keeping a cached bounds value valid by shifting it
/// instead of invalidating.
pub fn pointcloud_translate(pc: &mut PointCloud, translation: [f32; 3]) {
    if translation == [0.0; 3] {
        return;
    }
    let cached_bounds = if pc.runtime.bounds_cache.is_cached() {
        pc.runtime.bounds_cache.data()
    } else {
        None
    };
    for pos in pc.positions_for_write().iter_mut() {
        for i in 0..3 {
            pos[i] += translation[i];
        }
    }
    pc.tag_positions_changed();
    if let Some(mut bounds) = cached_bounds {
        bounds.translate(translation);
        pc.runtime.bounds_cache.set_eager(bounds);
    }
}

/// Draw-cache callbacks, registered by the draw engine upstream.
pub struct BatchCacheCallbacks {
    pub pointcloud_dirty: Option<fn(&mut PointCloud, i32)>,
    pub pointcloud_free: Option<fn(&mut PointCloud)>,
    pub gsplat_dirty: Option<fn(&mut PointCloud, i32)>,
    pub gsplat_free: Option<fn(&mut PointCloud)>,
}

impl BatchCacheCallbacks {
    pub fn dirty_tag(&self, pc: &mut PointCloud, mode: i32) {
        if pc.has_batch_cache {
            if let Some(cb) = self.pointcloud_dirty {
                cb(pc, mode);
            }
        }
        if pc.has_gsplat_batch_cache {
            if let Some(cb) = self.gsplat_dirty {
                cb(pc, mode);
            }
        }
    }

    pub fn free(&self, pc: &mut PointCloud) {
        if pc.has_batch_cache {
            if let Some(cb) = self.pointcloud_free {
                cb(pc);
            }
            pc.has_batch_cache = false;
        }
        if pc.has_gsplat_batch_cache {
            if let Some(cb) = self.gsplat_free {
                cb(pc);
            }
            pc.has_gsplat_batch_cache = false;
        }
    }
}

/// Modifier evaluation shape: modifiers transform an owned cloud inside a
/// geometry set; ownership is taken back afterwards, and a set without a
/// point cloud yields an empty cloud of the original type.
pub fn pointcloud_data_update<F: FnOnce(Option<PointCloud>) -> Option<PointCloud>>(
    original: &PointCloud,
    evaluate_modifiers: F,
) -> PointCloud {
    let evaluated = evaluate_modifiers(Some(original.copy_for_eval()));
    evaluated.unwrap_or_else(|| PointCloud::new(original.cloud_type, 0, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cloud() -> PointCloud {
        let mut pc = PointCloud::new(PointCloudType::Points, 3, true);
        pc.positions_for_write()
            .copy_from_slice(&[[0.0, 0.0, 0.0], [1.0, 2.0, 3.0], [-1.0, 0.5, 2.0]]);
        pc
    }

    #[test]
    fn bounds_with_and_without_radius() {
        let mut pc = cloud();
        let bounds = pc.bounds_min_max(false).unwrap();
        assert_eq!(bounds.min, [-1.0, 0.0, 0.0]);
        assert_eq!(bounds.max, [1.0, 2.0, 3.0]);
        // Default single radius pads the plain bounds.
        let padded = pc.bounds_min_max(true).unwrap();
        assert!((padded.min[0] - (-1.01)).abs() < 1e-6);
        pc.radius_attr = Some(FloatAttr::Array(vec![0.0, 1.0, 0.0]));
        pc.tag_radii_changed();
        let with_radii = pc.bounds_min_max(true).unwrap();
        assert_eq!(with_radii.max, [2.0, 3.0, 4.0]);
    }

    #[test]
    fn empty_cloud_has_no_bounds_or_material_max() {
        let mut pc = PointCloud::new(PointCloudType::Points, 0, true);
        assert!(pc.bounds_min_max(false).is_none());
        assert!(pc.material_index_max().is_none());
    }

    #[test]
    fn resize_grows_with_defaults() {
        let mut pc = cloud();
        pc.radius_attr = Some(FloatAttr::Array(vec![1.0, 2.0, 3.0]));
        pointcloud_resize(&mut pc, 5);
        assert_eq!(pc.totpoint(), 5);
        assert_eq!(pc.positions()[4], [0.0; 3]);
        assert_eq!(pc.radius().get(4), 0.0);
        pointcloud_resize(&mut pc, 2);
        assert_eq!(pc.totpoint(), 2);
    }

    #[test]
    fn material_remap_and_max_clamp() {
        let mut pc = cloud();
        pc.material_index_attr = Some(IntAttr::Array(vec![0, 1, 99_999]));
        assert_eq!(pc.material_index_max(), Some(MAXMAT));
        pointcloud_material_remap(&mut pc, &[5, 6]);
        assert_eq!(
            pc.material_index_attr,
            Some(IntAttr::Array(vec![5, 6, 99_999]))
        );
    }

    #[test]
    fn translate_keeps_cached_bounds() {
        let mut pc = cloud();
        let before = pc.bounds_min_max(false).unwrap();
        pointcloud_translate(&mut pc, [10.0, 0.0, 0.0]);
        assert!(pc.runtime.bounds_cache.is_cached());
        let after = pc.bounds_min_max(false).unwrap();
        assert_eq!(after.min[0], before.min[0] + 10.0);
        assert_eq!(pc.positions()[1], [11.0, 2.0, 3.0]);
        pointcloud_translate(&mut pc, [0.0; 3]); // No-op.
        assert_eq!(pc.positions()[1], [11.0, 2.0, 3.0]);
    }

    #[test]
    fn nomain_transfer_and_eval_fallback() {
        let src = cloud();
        let mut dst = PointCloud::default();
        dst.take_from_nomain(src);
        assert_eq!(dst.totpoint(), 3);
        let evaluated = pointcloud_data_update(&dst, |_| None);
        assert_eq!(evaluated.totpoint(), 0);
        assert_eq!(evaluated.cloud_type, PointCloudType::Points);
    }

    #[test]
    fn required_attribute_and_memory() {
        assert!(pointcloud_attribute_required("position"));
        assert!(!pointcloud_attribute_required("radius"));
        assert_eq!(cloud().count_memory(), 36);
    }
}
