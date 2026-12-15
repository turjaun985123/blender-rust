//! BVH construction: primitive references are gathered per geometry kind,
//! then recursively split with a binned SAH search until leaves are small
//! or splitting stops paying. Own-word implementation over stand-in
//! geometry (explicit primitive bounds); see STATUS for omissions.
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/build.cpp";
pub const ORIGINAL_LINES: u32 = 1293;
pub const STATUS: &str = "written-partial: threaded task-pool build, spatial (SBVH) splits with reference clipping, unaligned-node heuristic, tree rotations, motion-step reference generation";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn splat(v: f32) -> Self { Self { x: v, y: v, z: v } }
    pub fn axis(&self, d: usize) -> f32 { [self.x, self.y, self.z][d] }
    pub fn set_axis(&mut self, d: usize, v: f32) {
        match d { 0 => self.x = v, 1 => self.y = v, _ => self.z = v }
    }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self { x: self.x+o.x, y: self.y+o.y, z: self.z+o.z } } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self { x: self.x-o.x, y: self.y-o.y, z: self.z-o.z } } }
impl std::ops::Mul<Vec3> for Vec3 { type Output = Self;
    fn mul(self, o: Self) -> Self { Self { x: self.x*o.x, y: self.y*o.y, z: self.z*o.z } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Vec3, pub max: Vec3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) } }
    pub fn is_empty(&self) -> bool { self.min.x > self.max.x }
    pub fn grow_point(&mut self, p: Vec3) {
        for d in 0..3 {
            self.min.set_axis(d, self.min.axis(d).min(p.axis(d)));
            self.max.set_axis(d, self.max.axis(d).max(p.axis(d)));
        }
    }
    pub fn grow_box(&mut self, o: &BoundBox) {
        if !o.is_empty() { self.grow_point(o.min); self.grow_point(o.max); }
    }
    pub fn center(&self) -> Vec3 { (self.min + self.max) * Vec3::splat(0.5) }
    pub fn half_area(&self) -> f32 {
        if self.is_empty() { return 0.0; }
        let s = self.max - self.min;
        (s.x * s.y + s.y * s.z + s.z * s.x).max(0.0)
    }
    pub fn union(a: &BoundBox, b: &BoundBox) -> BoundBox {
        let mut u = *a; u.grow_box(b); u
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub bounds: BoundBox, pub prim_index: i32, pub object_index: i32,
    pub prim_type: i32, pub visibility: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange { pub start: usize, pub end: usize, pub bounds: BoundBox }
impl BvhRange { pub fn size(&self) -> usize { self.end.saturating_sub(self.start) } }
#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Leaf { start: usize, end: usize, bounds: BoundBox, visibility: u32 },
    Inner { bounds: BoundBox, visibility: u32, left: Box<BvhNode>, right: Box<BvhNode> },
}
impl BvhNode {
    pub fn bounds(&self) -> BoundBox {
        match self { Self::Leaf { bounds, .. } | Self::Inner { bounds, .. } => *bounds }
    }
    pub fn visibility(&self) -> u32 {
        match self { Self::Leaf { visibility, .. } | Self::Inner { visibility, .. } => *visibility }
    }
    pub fn is_leaf(&self) -> bool { matches!(self, Self::Leaf { .. }) }
    pub fn leaf_count(&self) -> usize {
        match self { Self::Leaf { .. } => 1,
            Self::Inner { left, right, .. } => left.leaf_count() + right.leaf_count() }
    }
    pub fn prim_count(&self) -> usize {
        match self { Self::Leaf { start, end, .. } => end - start,
            Self::Inner { left, right, .. } => left.prim_count() + right.prim_count() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryKind { #[default] Mesh, Hair, PointCloud, Volume, Object }
/// Geometry stand-in: per-primitive bounds plus curve segment structure.
#[derive(Clone, Debug, Default)]
pub struct Geometry {
    pub kind: GeometryKind,
    pub prim_bounds: Vec<BoundBox>,
    /// For hair: keys per curve (segments = keys - 1).
    pub curve_keys: Vec<usize>,
    pub visibility: u32,
}
#[derive(Clone, Debug, Default)]
pub struct SceneObject { pub geometry_index: usize, pub is_instance: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhParams {
    pub use_spatial_split: bool, pub use_unaligned_nodes: bool,
    pub max_leaf_size: usize, pub spatial_split_alpha: f32,
    pub num_motion_steps: usize,
}
impl Default for BvhParams {
    fn default() -> Self { Self { use_spatial_split: false, use_unaligned_nodes: false,
        max_leaf_size: 1, spatial_split_alpha: 1e-5, num_motion_steps: 1 } }
}
#[derive(Clone, Debug, Default)]
pub struct Progress { pub fraction: f64, pub status: String }
pub const THREAD_TASK_SIZE: usize = 4096;
const MAX_BINS: usize = 32;
fn blocks(a: usize) -> f32 { ((a + 3) >> 2) as f32 }

pub fn count_curve_segments(geom: &Geometry) -> usize {
    geom.curve_keys.iter().map(|k| k.saturating_sub(1)).sum()
}
pub fn count_primitives(geom: &Geometry) -> usize {
    match geom.kind {
        GeometryKind::Hair => count_curve_segments(geom),
        _ => geom.prim_bounds.len(),
    }
}

pub struct BvhBuild {
    pub objects: Vec<SceneObject>,
    pub geometry: Vec<Geometry>,
    pub references: Vec<BvhReference>,
    pub num_original_references: usize,
    pub prim_type: Vec<i32>,
    pub prim_index: Vec<i32>,
    pub prim_object: Vec<i32>,
    pub prim_time: Vec<[f32; 2]>,
    pub need_prim_time: bool,
    pub params: BvhParams,
    pub progress: Progress,
    pub progress_count: usize,
    pub progress_total: usize,
    pub spatial_min_overlap: f32,
}
impl BvhBuild {
    pub fn new(objects: Vec<SceneObject>, geometry: Vec<Geometry>, params: BvhParams) -> Self {
        Self { need_prim_time: params.num_motion_steps > 1, objects, geometry,
            references: Vec::new(), num_original_references: 0,
            prim_type: Vec::new(), prim_index: Vec::new(), prim_object: Vec::new(),
            prim_time: Vec::new(), params, progress: Progress::default(),
            progress_count: 0, progress_total: 0, spatial_min_overlap: 0.0 }
    }
    fn push_ref(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                bounds: BoundBox, prim_index: i32, object_index: i32, prim_type: i32,
                visibility: u32) {
        root.grow_box(&bounds);
        center.grow_point(bounds.center());
        self.references.push(BvhReference { bounds, prim_index, object_index,
                                            prim_type, visibility });
    }
    pub fn add_reference_triangles(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                                   geom_index: usize, object_index: i32) {
        let (bounds, vis) = { let g = &self.geometry[geom_index];
            (g.prim_bounds.clone(), g.visibility) };
        for (i, b) in bounds.into_iter().enumerate() {
            self.push_ref(root, center, b, i as i32, object_index, 0, vis);
        }
    }
    pub fn add_reference_curves(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                                geom_index: usize, object_index: i32) {
        // One reference per curve segment; bounds list is per segment here.
        let (bounds, vis) = { let g = &self.geometry[geom_index];
            (g.prim_bounds.clone(), g.visibility) };
        for (i, b) in bounds.into_iter().enumerate() {
            self.push_ref(root, center, b, i as i32, object_index, 1, vis);
        }
    }
    pub fn add_reference_points(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                                geom_index: usize, object_index: i32) {
        let (bounds, vis) = { let g = &self.geometry[geom_index];
            (g.prim_bounds.clone(), g.visibility) };
        for (i, b) in bounds.into_iter().enumerate() {
            self.push_ref(root, center, b, i as i32, object_index, 2, vis);
        }
    }
    pub fn add_reference_geometry(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                                  geom_index: usize, object_index: i32) {
        match self.geometry[geom_index].kind {
            GeometryKind::Mesh => self.add_reference_triangles(root, center, geom_index, object_index),
            GeometryKind::Hair => self.add_reference_curves(root, center, geom_index, object_index),
            GeometryKind::PointCloud => self.add_reference_points(root, center, geom_index, object_index),
            // Volumes/objects contribute one whole-geometry reference.
            GeometryKind::Volume | GeometryKind::Object => {
                let mut b = BoundBox::empty();
                for p in &self.geometry[geom_index].prim_bounds { b.grow_box(p); }
                let vis = self.geometry[geom_index].visibility;
                if !b.is_empty() { self.push_ref(root, center, b, 0, object_index, 3, vis); }
            }
        }
    }
    pub fn add_reference_object(&mut self, root: &mut BoundBox, center: &mut BoundBox,
                                object_index: usize) {
        let geom_index = self.objects[object_index].geometry_index;
        self.add_reference_geometry(root, center, geom_index, object_index as i32);
    }
    /// Gather references for every object; returns the root range.
    pub fn add_references(&mut self) -> BvhRange {
        let mut root = BoundBox::empty();
        let mut center = BoundBox::empty();
        for i in 0..self.objects.len() { self.add_reference_object(&mut root, &mut center, i); }
        self.num_original_references = self.references.len();
        self.progress_total = self.num_original_references;
        BvhRange { start: 0, end: self.references.len(), bounds: root }
    }
    pub fn progress_update(&mut self) {
        if self.progress_total > 0 {
            self.progress.fraction =
                (self.progress_count as f64 / self.progress_total as f64).min(1.0);
        }
    }
    /// Leaf-size rule: object leaves may hold more when every reference
    /// is a whole object; otherwise the configured maximum applies.
    pub fn range_within_max_leaf_size(&self, range: &BvhRange) -> bool {
        if range.size() <= self.params.max_leaf_size.max(1) { return true; }
        let slice = &self.references[range.start..range.end];
        !slice.is_empty() && slice.iter().all(|r| r.prim_type == 3)
            && range.size() <= self.params.max_leaf_size.max(1) * 4
    }
    pub fn create_leaf_node(&mut self, range: &BvhRange) -> BvhNode {
        let mut bounds = BoundBox::empty();
        let mut visibility = 0u32;
        for r in &self.references[range.start..range.end] {
            bounds.grow_box(&r.bounds); visibility |= r.visibility;
            self.prim_type.push(r.prim_type);
            self.prim_index.push(r.prim_index);
            self.prim_object.push(r.object_index);
            if self.need_prim_time { self.prim_time.push([0.0, 1.0]); }
        }
        self.progress_count += range.size();
        self.progress_update();
        BvhNode::Leaf { start: range.start, end: range.end, bounds, visibility }
    }
    /// Whole-object references become one leaf per object under an inner
    /// node when there are several, matching the object-BVH shape.
    pub fn create_object_leaf_nodes(&mut self, range: &BvhRange) -> BvhNode {
        if range.size() <= 1 { return self.create_leaf_node(range); }
        let mid = range.start + range.size() / 2;
        let left = self.create_object_leaf_nodes(
            &BvhRange { start: range.start, end: mid, bounds: range.bounds });
        let right = self.create_object_leaf_nodes(
            &BvhRange { start: mid, end: range.end, bounds: range.bounds });
        BvhNode::Inner { bounds: BoundBox::union(&left.bounds(), &right.bounds()),
            visibility: left.visibility() | right.visibility(),
            left: Box::new(left), right: Box::new(right) }
    }
    /// Binned SAH split of a range; None when no split beats a leaf.
    fn best_split(&self, range: &BvhRange) -> Option<(usize, i32, f32, f32)> {
        let slice = &self.references[range.start..range.end];
        if slice.len() < 2 { return None; }
        let mut cent = BoundBox::empty();
        let mut bounds = BoundBox::empty();
        for r in slice { bounds.grow_box(&r.bounds); cent.grow_point(r.bounds.center()); }
        let leaf_sah = bounds.half_area() * blocks(slice.len());
        let num_bins = slice.len().clamp(2, MAX_BINS);
        let cent_size = cent.max - cent.min;
        let mut best: Option<(usize, i32, f32)> = None;
        for d in 0..3 {
            if cent_size.axis(d) <= 0.0 { continue; }
            let scale = num_bins as f32 / cent_size.axis(d);
            let bin_of = |r: &BvhReference| -> usize {
                let v = (r.bounds.center().axis(d) - cent.min.axis(d)) * scale - 0.5;
                (v as i32).clamp(0, num_bins as i32 - 1) as usize
            };
            let mut bin_bounds: Vec<Option<BoundBox>> = vec![None; num_bins];
            let mut bin_count = vec![0usize; num_bins];
            for r in slice {
                let i = bin_of(r);
                match &mut bin_bounds[i] { Some(b) => b.grow_box(&r.bounds),
                                           None => bin_bounds[i] = Some(r.bounds) }
                bin_count[i] += 1;
            }
            let mut suffix: Vec<Option<BoundBox>> = vec![None; num_bins + 1];
            let mut suffix_count = vec![0usize; num_bins + 1];
            for i in (0..num_bins).rev() {
                suffix[i] = suffix[i + 1];
                if let Some(b) = bin_bounds[i] {
                    match &mut suffix[i] { Some(bb) => bb.grow_box(&b), None => suffix[i] = Some(b) }
                }
                suffix_count[i] = suffix_count[i + 1] + bin_count[i];
            }
            let mut left: Option<BoundBox> = None;
            let mut left_count = 0usize;
            for i in 0..num_bins - 1 {
                if let Some(b) = bin_bounds[i] {
                    match &mut left { Some(bb) => bb.grow_box(&b), None => left = Some(b) }
                }
                left_count += bin_count[i];
                let right_count = suffix_count[i + 1];
                if left_count == 0 || right_count == 0 { continue; }
                let cost = left.map_or(0.0, |b| b.half_area()) * blocks(left_count)
                    + suffix[i + 1].map_or(0.0, |b| b.half_area()) * blocks(right_count);
                if best.map_or(true, |(_, _, c)| cost < c) {
                    best = Some((d, i as i32, cost));
                }
            }
            let _ = bin_of;
        }
        best.map(|(d, pos, cost)| (d, pos, cost, leaf_sah))
    }
    fn partition(&mut self, range: &BvhRange, dim: usize, pos: i32) -> usize {
        let slice = &self.references[range.start..range.end];
        let mut cent = BoundBox::empty();
        for r in slice { cent.grow_point(r.bounds.center()); }
        let num_bins = slice.len().clamp(2, MAX_BINS);
        let extent = (cent.max - cent.min).axis(dim);
        let scale = if extent > 0.0 { num_bins as f32 / extent } else { 0.0 };
        let bin_of = |r: &BvhReference| -> i32 {
            (((r.bounds.center().axis(dim) - cent.min.axis(dim)) * scale - 0.5) as i32)
                .clamp(0, num_bins as i32 - 1)
        };
        let (mut lo, mut hi) = (range.start, range.end);
        while lo < hi {
            if bin_of(&self.references[lo]) <= pos { lo += 1; }
            else { hi -= 1; self.references.swap(lo, hi); }
        }
        lo.clamp(range.start, range.end)
    }
    pub fn build_node(&mut self, range: BvhRange, level: i32) -> BvhNode {
        if range.size() == 0 {
            return BvhNode::Leaf { start: range.start, end: range.end,
                                   bounds: BoundBox::empty(), visibility: 0 };
        }
        let all_objects = self.references[range.start..range.end]
            .iter().all(|r| r.prim_type == 3);
        if self.range_within_max_leaf_size(&range) {
            return if all_objects && range.size() > 1 {
                self.create_object_leaf_nodes(&range)
            } else { self.create_leaf_node(&range) };
        }
        match self.best_split(&range) {
            Some((dim, pos, split_sah, leaf_sah)) if split_sah < leaf_sah || level < 2 => {
                let mid = self.partition(&range, dim, pos);
                if mid == range.start || mid == range.end {
                    return self.create_leaf_node(&range);
                }
                let left = self.build_node(
                    BvhRange { start: range.start, end: mid, bounds: range.bounds }, level + 1);
                let right = self.build_node(
                    BvhRange { start: mid, end: range.end, bounds: range.bounds }, level + 1);
                BvhNode::Inner { bounds: BoundBox::union(&left.bounds(), &right.bounds()),
                    visibility: left.visibility() | right.visibility(),
                    left: Box::new(left), right: Box::new(right) }
            }
            _ => self.create_leaf_node(&range),
        }
    }
    /// Full build: gather references, build the tree, report completion.
    pub fn run(&mut self) -> Option<BvhNode> {
        let root = self.add_references();
        if root.size() == 0 { self.progress.fraction = 1.0; return None; }
        let tree = self.build_node(root, 0);
        self.progress.fraction = 1.0;
        Some(tree)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn box_at(x: f32) -> BoundBox {
        BoundBox { min: Vec3 { x, y: 0.0, z: 0.0 }, max: Vec3 { x: x + 1.0, y: 1.0, z: 1.0 } }
    }
    #[test] fn builds_tree_over_two_clusters() {
        let geom = Geometry { kind: GeometryKind::Mesh, visibility: 1,
            prim_bounds: (0..8).map(|i| box_at(if i < 4 { i as f32 } else { 100.0 + i as f32 })).collect(),
            curve_keys: vec![] };
        let mut b = BvhBuild::new(vec![SceneObject { geometry_index: 0, is_instance: false }],
                                  vec![geom], BvhParams::default());
        let tree = b.run().unwrap();
        assert_eq!(tree.prim_count(), 8);
        assert_eq!(b.prim_index.len(), 8);
        assert!(tree.bounds().max.x > 100.0);
        assert_eq!(b.progress.fraction, 1.0);
    }
    #[test] fn empty_scene_builds_nothing() {
        let mut b = BvhBuild::new(vec![], vec![], BvhParams::default());
        assert!(b.run().is_none());
    }
    #[test] fn curve_segment_count() {
        let g = Geometry { kind: GeometryKind::Hair, curve_keys: vec![4, 2, 1],
                           ..Default::default() };
        assert_eq!(count_primitives(&g), 4);
    }
}
