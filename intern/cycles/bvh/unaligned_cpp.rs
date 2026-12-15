//! Rust port of `intern/cycles/bvh/unaligned.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/unaligned.cpp";
pub const ORIGINAL_LINES: u32 = 152;
pub const STATUS: &str = "written";

/// Primitive type bits relevant to aligned-space computation.
pub const PRIMITIVE_CURVE: u32 = 1 << 2;
pub const PRIMITIVE_MOTION: u32 = 1 << 5;
pub const PRIMITIVE_ALL_MASK: u32 = (1 << 6) - 1;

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
    /// Twice the centre, as used for centroid bounds.
    pub fn center2(&self) -> [f32; 3] {
        [
            self.min[0] + self.max[0],
            self.min[1] + self.max[1],
            self.min[2] + self.max[2],
        ]
    }
    pub fn transformed(&self, t: &Transform) -> BoundBox {
        let mut out = BoundBox::empty();
        for i in 0..8 {
            let mut corner = [0.0; 3];
            for axis in 0..3 {
                corner[axis] = if i & (1 << axis) != 0 { self.max[axis] } else { self.min[axis] };
            }
            out.grow_point(transform_point(t, corner));
        }
        out
    }
}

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

/// Build a frame whose z axis follows `axis` (normalised by caller).
pub fn make_transform_frame(axis: [f32; 3]) -> Transform {
    let helper = if axis[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x = normalize(cross(helper, axis));
    let y = cross(axis, x);
    [
        [x[0], y[0], axis[0], 0.0],
        [x[1], y[1], axis[1], 0.0],
        [x[2], y[2], axis[2], 0.0],
    ]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        v
    }
}

/// Hair curve stand-in: key positions and radii.
#[derive(Clone, Debug, PartialEq)]
pub struct HairStandIn {
    pub first_key: Vec<usize>,
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
}

/// Object stand-in; only hair geometry participates.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectStandIn {
    pub hair: Option<HairStandIn>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhReference {
    pub bounds: BoundBox,
    pub prim_index: i32,
    pub prim_object: i32,
    pub packed_type: u32,
    pub segment: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhRange {
    pub start: i32,
    pub size: i32,
}

impl BvhRange {
    pub fn end(&self) -> i32 {
        self.start + self.size
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BvhUnaligned {
    pub objects: Vec<ObjectStandIn>,
}

impl BvhUnaligned {
    pub fn new(objects: Vec<ObjectStandIn>) -> Self {
        Self { objects }
    }

    fn is_static_curve(reference: &BvhReference) -> bool {
        let ty = reference.packed_type & PRIMITIVE_ALL_MASK;
        ty & PRIMITIVE_CURVE != 0 && ty & PRIMITIVE_MOTION == 0
    }

    /// Aligned space for one reference: only non-motion curve segments
    /// define one, from the segment direction; identity + false else.
    pub fn compute_aligned_space_ref(&self, reference: &BvhReference) -> Option<Transform> {
        if !Self::is_static_curve(reference) {
            return None;
        }
        let hair = self.objects.get(reference.prim_object as usize)?.hair.as_ref()?;
        let first = *hair.first_key.get(reference.prim_index as usize)?;
        let key = first + reference.segment.max(0) as usize;
        let v1 = *hair.positions.get(key)?;
        let v2 = *hair.positions.get(key + 1)?;
        let delta = [v2[0] - v1[0], v2[1] - v1[1], v2[2] - v1[2]];
        let length = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if length > 1e-6 {
            Some(make_transform_frame([
                delta[0] / length,
                delta[1] / length,
                delta[2] / length,
            ]))
        } else {
            None
        }
    }

    /// First reference in the range that defines a direction wins.
    pub fn compute_aligned_space_range(&self, range: BvhRange, references: &[BvhReference]) -> Transform {
        let start = range.start.max(0) as usize;
        let end = (range.end().max(0) as usize).min(references.len());
        for reference in references.get(start..end).unwrap_or(&[]) {
            if let Some(space) = self.compute_aligned_space_ref(reference) {
                return space;
            }
        }
        transform_identity()
    }

    /// Primitive bounds in aligned space: curve segments grow from
    /// their keys inflated by radius, others transform their box.
    pub fn compute_aligned_prim_boundbox(&self, prim: &BvhReference, aligned_space: &Transform) -> BoundBox {
        if Self::is_static_curve(prim) {
            if let Some(hair) = self
                .objects
                .get(prim.prim_object as usize)
                .and_then(|o| o.hair.as_ref())
            {
                if let Some(first) = hair.first_key.get(prim.prim_index as usize) {
                    let key = first + prim.segment.max(0) as usize;
                    let mut bounds = BoundBox::empty();
                    for k in [key, key + 1] {
                        if let (Some(pos), Some(radius)) =
                            (hair.positions.get(k), hair.radii.get(k))
                        {
                            let centre = transform_point(aligned_space, *pos);
                            bounds.grow_point([
                                centre[0] - radius,
                                centre[1] - radius,
                                centre[2] - radius,
                            ]);
                            bounds.grow_point([
                                centre[0] + radius,
                                centre[1] + radius,
                                centre[2] + radius,
                            ]);
                        }
                    }
                    return bounds;
                }
            }
        }
        prim.bounds.transformed(aligned_space)
    }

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
        let end = (range.end().max(0) as usize).min(references.len());
        for reference in references.get(start..end).unwrap_or(&[]) {
            let ref_bounds = self.compute_aligned_prim_boundbox(reference, aligned_space);
            bounds.grow(&ref_bounds);
            if want_cent_bounds {
                cent.grow_point(ref_bounds.center2());
            }
        }
        (bounds, want_cent_bounds.then_some(cent))
    }

    /// Node packing transform: shift by -bounds.min, then scale each
    /// axis into 0..1 with a guarded reciprocal.
    pub fn compute_node_transform(bounds: &BoundBox, aligned_space: &Transform) -> Transform {
        let mut space = *aligned_space;
        for i in 0..3 {
            space[i][3] -= bounds.min[i];
        }
        let dim = [
            bounds.max[0] - bounds.min[0],
            bounds.max[1] - bounds.min[1],
            bounds.max[2] - bounds.min[2],
        ];
        for i in 0..3 {
            let scale = 1.0 / dim[i].max(1e-18);
            for j in 0..4 {
                space[i][j] *= scale;
            }
        }
        space
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hair_object() -> ObjectStandIn {
        ObjectStandIn {
            hair: Some(HairStandIn {
                first_key: vec![0],
                positions: vec![[0.0, 0.0, 0.0], [0.0, 0.0, 2.0]],
                radii: vec![0.1, 0.1],
            }),
        }
    }
    fn curve_ref() -> BvhReference {
        BvhReference {
            bounds: BoundBox { min: [0.0; 3], max: [1.0; 3] },
            prim_index: 0,
            prim_object: 0,
            packed_type: PRIMITIVE_CURVE,
            segment: 0,
        }
    }
    #[test]
    fn curve_segment_defines_space() {
        let helper = BvhUnaligned::new(vec![hair_object()]);
        let space = helper.compute_aligned_space_ref(&curve_ref()).unwrap();
        // z axis of the frame follows the segment direction (+z here).
        assert!((space[2][2] - 1.0).abs() < 1e-6);
        let mut motion = curve_ref();
        motion.packed_type |= PRIMITIVE_MOTION;
        assert!(helper.compute_aligned_space_ref(&motion).is_none());
    }
    #[test]
    fn bounds_and_node_transform() {
        let helper = BvhUnaligned::new(vec![hair_object()]);
        let bounds = helper.compute_aligned_prim_boundbox(&curve_ref(), &transform_identity());
        assert!((bounds.min[0] + 0.1).abs() < 1e-6);
        assert!((bounds.max[2] - 2.1).abs() < 1e-6);
        let node = BvhUnaligned::compute_node_transform(
            &BoundBox { min: [1.0; 3], max: [3.0; 3] },
            &transform_identity(),
        );
        assert_eq!(node[0][0], 0.5);
        assert_eq!(node[0][3], -0.5);
    }
}
