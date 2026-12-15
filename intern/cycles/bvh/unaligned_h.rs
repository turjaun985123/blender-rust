//! Rust port of `intern/cycles/bvh/unaligned.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/unaligned.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

/// Bounding box stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn empty() -> Self {
        Self { min: [f32::INFINITY; 3], max: [f32::NEG_INFINITY; 3] }
    }
    pub fn grow_point(&mut self, p: [f32; 3]) {
        for i in 0..3 {
            self.min[i] = self.min[i].min(p[i]);
            self.max[i] = self.max[i].max(p[i]);
        }
    }
    pub fn grow(&mut self, other: &BoundBox) {
        self.grow_point(other.min);
        self.grow_point(other.max);
    }
}

/// Affine transform stand-in (3x4 row major).
pub type Transform = [[f32; 4]; 3];

pub fn transform_identity() -> Transform {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]
}

pub fn transform_point(t: &Transform, p: [f32; 3]) -> [f32; 3] {
    [
        t[0][0] * p[0] + t[0][1] * p[1] + t[0][2] * p[2] + t[0][3],
        t[1][0] * p[0] + t[1][1] * p[1] + t[1][2] * p[2] + t[1][3],
        t[2][0] * p[0] + t[2][1] * p[1] + t[2][2] * p[2] + t[2][3],
    ]
}

/// Reference/range stand-ins carrying object identity and bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub bounds: BoundBox,
    pub prim_object: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange {
    pub start: i32,
    pub size: i32,
}

/// Object stand-in: only its orientation matters for aligned spaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectStandIn {
    pub rotation: Transform,
    pub has_rotation: bool,
}

/// Helper computing oriented (unaligned) node spaces from the objects
/// the BVH is built for.
#[derive(Clone, Debug, PartialEq)]
pub struct BvhUnaligned {
    pub objects: Vec<ObjectStandIn>,
}

impl BvhUnaligned {
    pub fn new(objects: Vec<ObjectStandIn>) -> Self {
        Self { objects }
    }
    /// Aligned space for one reference; false when its object has no
    /// usable orientation.
    pub fn compute_aligned_space_ref(&self, reference: &BvhReference) -> Option<Transform> {
        let object = self.objects.get(reference.prim_object as usize)?;
        if object.has_rotation {
            Some(object.rotation)
        } else {
            None
        }
    }
    /// Aligned space for a range: first reference that yields one,
    /// else identity.
    pub fn compute_aligned_space_range(&self, range: BvhRange, references: &[BvhReference]) -> Transform {
        let start = range.start.max(0) as usize;
        let end = (range.start + range.size).max(0) as usize;
        for reference in references.get(start..end.min(references.len())).unwrap_or(&[]) {
            if let Some(space) = self.compute_aligned_space_ref(reference) {
                return space;
            }
        }
        transform_identity()
    }
    pub fn compute_aligned_prim_boundbox(&self, prim: &BvhReference, aligned_space: &Transform) -> BoundBox {
        let mut out = BoundBox::empty();
        for corner in box_corners(&prim.bounds) {
            out.grow_point(transform_point(aligned_space, corner));
        }
        out
    }
    /// Bounds (and optionally centroid bounds) of a range in aligned space.
    pub fn compute_aligned_boundbox(
        &self,
        range: BvhRange,
        references: &[BvhReference],
        aligned_space: &Transform,
        want_cent_bounds: bool,
    ) -> (BoundBox, Option<BoundBox>) {
        let mut bounds = BoundBox::empty();
        let mut cent = BoundBox::empty();
        let start = range.start.max(0) as usize;
        let end = ((range.start + range.size).max(0) as usize).min(references.len());
        for reference in &references[start.min(end)..end] {
            let aligned = self.compute_aligned_prim_boundbox(reference, aligned_space);
            bounds.grow(&aligned);
            cent.grow_point([
                0.5 * (aligned.min[0] + aligned.max[0]),
                0.5 * (aligned.min[1] + aligned.max[1]),
                0.5 * (aligned.min[2] + aligned.max[2]),
            ]);
        }
        (bounds, want_cent_bounds.then_some(cent))
    }
    /// Affine transform mapping node bounds into the 0..1 cube, for
    /// packing; composed after the aligned space by the caller.
    pub fn compute_node_transform(bounds: &BoundBox, aligned_space: &Transform) -> Transform {
        let mut out = *aligned_space;
        for i in 0..3 {
            let extent = bounds.max[i] - bounds.min[i];
            let scale = if extent > 0.0 { 1.0 / extent } else { 1.0 };
            for j in 0..3 {
                out[i][j] *= scale;
            }
            out[i][3] = (out[i][3] - bounds.min[i]) * scale;
        }
        out
    }
}

pub fn box_corners(b: &BoundBox) -> [[f32; 3]; 8] {
    let mut corners = [[0.0; 3]; 8];
    for (i, corner) in corners.iter_mut().enumerate() {
        for axis in 0..3 {
            corner[axis] = if i & (1 << axis) != 0 { b.max[axis] } else { b.min[axis] };
        }
    }
    corners
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligned_bounds_and_node_transform() {
        let obj = ObjectStandIn { rotation: transform_identity(), has_rotation: true };
        let helper = BvhUnaligned::new(vec![obj]);
        let reference = BvhReference {
            bounds: BoundBox { min: [0.0; 3], max: [2.0, 1.0, 1.0] },
            prim_object: 0,
        };
        let (bounds, cent) = helper.compute_aligned_boundbox(
            BvhRange { start: 0, size: 1 },
            &[reference],
            &transform_identity(),
            true,
        );
        assert_eq!(bounds.max, [2.0, 1.0, 1.0]);
        assert_eq!(cent.unwrap().min, [1.0, 0.5, 0.5]);
        let node = BvhUnaligned::compute_node_transform(&bounds, &transform_identity());
        assert_eq!(node[0][0], 0.5);
    }
}
