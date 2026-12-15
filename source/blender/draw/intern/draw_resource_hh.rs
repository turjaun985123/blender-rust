//! Rust port of per-object draw resource synchronization.
//!
//! Each resource record is filled from the evaluated object once per
//! frame and uploaded by resource index. Object data specifics
//! (texspace, bounds) arrive as plain records from the caller.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_resource.hh";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written";

pub const BASE_SELECTED: i32 = 1 << 0;
pub const BASE_FROM_DUPLI: i32 = 1 << 3;
pub const BASE_FROM_SET: i32 = 1 << 5;
pub const BASE_HOLDOUT: i32 = 1 << 10;
pub const OB_NEG_SCALE: i32 = 1 << 2;
pub const OB_HOLDOUT: i32 = 1 << 9;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
/// Column-major 4x4: `m[col][row]`, translation in `m[3]`.
pub type Float4x4 = [[f32; 4]; 4];

pub const IDENTITY4: Float4x4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// General 4x4 inverse via Gauss-Jordan with partial pivoting.
/// Returns identity for a singular matrix, where upstream's
/// `math::invert` would produce garbage/NaNs.
pub fn invert(m: &Float4x4) -> Float4x4 {
    // Work in row-major augmented form [m | I].
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&r1, &r2| a[r1][col].abs().total_cmp(&a[r2][col].abs()))
            .unwrap();
        if a[pivot][col].abs() < f32::EPSILON {
            return IDENTITY4;
        }
        a.swap(col, pivot);
        let inv_pivot = 1.0 / a[col][col];
        for value in &mut a[col] {
            *value *= inv_pivot;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for k in 0..8 {
                        let pivot_value = a[col][k];
                        a[row][k] -= factor * pivot_value;
                    }
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    out
}

/// Per-axis scale: lengths of the three basis columns.
pub fn to_scale(m: &Float4x4) -> Float3 {
    let mut scale = [0.0; 3];
    for (axis, column) in m.iter().take(3).enumerate() {
        scale[axis] = (column[0] * column[0] + column[1] * column[1] + column[2] * column[2])
            .sqrt();
    }
    scale
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectMatrices {
    pub model: Float4x4,
    pub model_inverse: Float4x4,
}

impl Default for ObjectMatrices {
    fn default() -> Self {
        Self { model: IDENTITY4, model_inverse: IDENTITY4 }
    }
}

impl ObjectMatrices {
    pub fn sync_from_object(&mut self, object: &ObjectRecord) {
        self.model = object.object_to_world;
        self.model_inverse = object.world_to_object;
    }
    pub fn sync_from_matrix(&mut self, model_matrix: Float4x4) {
        self.model = model_matrix;
        self.model_inverse = invert(&model_matrix);
    }
}

impl std::fmt::Display for ObjectMatrices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ObjectMatrices(\nmodel={:?}, \nmodel_inverse={:?})", self.model, self.model_inverse)
    }
}

/// Object data flavor, for texspace (orco) derivation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ObjectData {
    None,
    Volume { bounds: Option<(Float3, Float3)> },
    Mesh { texspace_location: Float3, texspace_size: Float3 },
    Curve { texspace_location: Float3, texspace_size: Float3 },
    MetaBall { texspace_location: Float3, texspace_size: Float3 },
    Other,
}

/// Evaluated object facts the sync functions read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectRecord {
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    pub base_flag: i32,
    pub visibility_flag: i32,
    pub transflag: i32,
    pub color: Float4,
    pub index: u32,
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub data: ObjectData,
    /// Local-space bounds, when the object type has a bound box.
    pub boundbox: Option<(Float3, Float3)>,
}

impl Default for ObjectRecord {
    fn default() -> Self {
        Self {
            object_to_world: IDENTITY4,
            world_to_object: IDENTITY4,
            base_flag: 0,
            visibility_flag: 0,
            transflag: 0,
            color: [0.0; 4],
            index: 0,
            shadow_terminator_normal_offset: 0.0,
            shadow_terminator_geometry_offset: 0.0,
            data: ObjectData::None,
            boundbox: None,
        }
    }
}

/// Reference to an evaluated object plus instance facts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectRef {
    pub object: ObjectRecord,
    pub receiver_light_set: u32,
    pub blocker_shadow_set: u32,
    pub is_dupli: bool,
    pub random: f32,
}

pub type EObjectInfoFlag = u32;
pub const OBJECT_SELECTED: EObjectInfoFlag = 1 << 0;
pub const OBJECT_FROM_DUPLI: EObjectInfoFlag = 1 << 1;
pub const OBJECT_FROM_SET: EObjectInfoFlag = 1 << 2;
pub const OBJECT_ACTIVE: EObjectInfoFlag = 1 << 3;
pub const OBJECT_NEGATIVE_SCALE: EObjectInfoFlag = 1 << 4;
pub const OBJECT_HOLDOUT: EObjectInfoFlag = 1 << 5;
pub const OBJECT_ACTIVE_EDIT_MODE: EObjectInfoFlag = 1 << 6;
pub const OBJECT_NO_INFO: EObjectInfoFlag = !OBJECT_HOLDOUT;

/// Shadow-terminator normal offset scaled by the largest object axis.
pub fn shadow_terminator_normal_offset_get(object: &ObjectRecord, object_to_world: &Float4x4) -> f32 {
    if object.shadow_terminator_normal_offset == 0.0 {
        return 0.0;
    }
    let scale = to_scale(object_to_world);
    object.shadow_terminator_normal_offset * scale[0].max(scale[1]).max(scale[2])
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectInfos {
    pub orco_add: Float3,
    pub object_attrs_offset: u32,
    pub orco_mul: Float3,
    pub object_attrs_len: u32,
    pub ob_color: Float4,
    pub index: u32,
    pub light_and_shadow_set_membership: u32,
    pub random: f32,
    pub flag: EObjectInfoFlag,
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub _pad1: f32,
    pub _pad2: f32,
}

impl Default for ObjectInfos {
    fn default() -> Self {
        Self {
            orco_add: [0.0; 3],
            object_attrs_offset: 0,
            orco_mul: [0.0; 3],
            object_attrs_len: 0,
            ob_color: [0.0; 4],
            index: 0,
            light_and_shadow_set_membership: 0,
            random: 0.0,
            flag: OBJECT_NO_INFO,
            shadow_terminator_normal_offset: 0.0,
            shadow_terminator_geometry_offset: 0.0,
            _pad1: 0.0,
            _pad2: 0.0,
        }
    }
}

fn set_flag_from_test(flag: &mut EObjectInfoFlag, test: bool, bit: EObjectInfoFlag) {
    if test {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

impl ObjectInfos {
    /// Reset to the "skipped" record.
    pub fn sync_empty(&mut self) {
        self.object_attrs_len = 0;
        self.object_attrs_offset = 0;
        self.orco_add = [0.0; 3];
        self.orco_mul = [0.0; 3];
        self.ob_color = [0.0; 4];
        self.index = 0;
        self.light_and_shadow_set_membership = 0;
        self.random = 0.0;
        self.flag = OBJECT_NO_INFO;
        self.shadow_terminator_normal_offset = 0.0;
        self.shadow_terminator_geometry_offset = 0.0;
    }

    pub fn sync(&mut self, object_ref: &ObjectRef, is_active_object: bool, is_active_edit_mode: bool) {
        let object = &object_ref.object;
        self.object_attrs_len = 0;
        self.object_attrs_offset = 0;
        self.light_and_shadow_set_membership = object_ref.receiver_light_set
            | (object_ref.blocker_shadow_set << 8);

        let is_holdout =
            object.base_flag & BASE_HOLDOUT != 0 || object.visibility_flag & OB_HOLDOUT != 0;

        self.ob_color = object.color;
        self.index = object.index;
        set_flag_from_test(&mut self.flag, is_active_object, OBJECT_ACTIVE);
        set_flag_from_test(&mut self.flag, object.base_flag & BASE_SELECTED != 0, OBJECT_SELECTED);
        set_flag_from_test(&mut self.flag, object.base_flag & BASE_FROM_DUPLI != 0, OBJECT_FROM_DUPLI);
        set_flag_from_test(&mut self.flag, object.base_flag & BASE_FROM_SET != 0, OBJECT_FROM_SET);
        set_flag_from_test(
            &mut self.flag,
            object.transflag & OB_NEG_SCALE != 0,
            OBJECT_NEGATIVE_SCALE,
        );
        set_flag_from_test(&mut self.flag, is_holdout, OBJECT_HOLDOUT);
        set_flag_from_test(&mut self.flag, is_active_edit_mode, OBJECT_ACTIVE_EDIT_MODE);

        if object.shadow_terminator_normal_offset > 0.0 {
            self.shadow_terminator_geometry_offset = object.shadow_terminator_geometry_offset;
            self.shadow_terminator_normal_offset = 0.0;
            if !object_ref.is_dupli {
                self.shadow_terminator_normal_offset =
                    shadow_terminator_normal_offset_get(object, &object.object_to_world);
            }
        } else {
            self.shadow_terminator_geometry_offset = 0.0;
            self.shadow_terminator_normal_offset = 0.0;
        }

        self.random = object_ref.random;

        match object.data {
            ObjectData::None => {
                self.orco_add = [0.0; 3];
                self.orco_mul = [1.0; 3];
            }
            ObjectData::Volume { bounds: Some((min, max)) } => {
                for i in 0..3 {
                    self.orco_add[i] = (min[i] + max[i]) * 0.5;
                    self.orco_mul[i] = (max[i] - min[i]) * 0.5;
                }
            }
            ObjectData::Volume { bounds: None } => {
                self.orco_add = [0.0; 3];
                self.orco_mul = [1.0; 3];
            }
            ObjectData::Mesh { texspace_location, texspace_size }
            | ObjectData::Curve { texspace_location, texspace_size }
            | ObjectData::MetaBall { texspace_location, texspace_size } => {
                self.orco_add = texspace_location;
                self.orco_mul = texspace_size;
            }
            ObjectData::Other => {
                self.orco_add = [0.0; 3];
                self.orco_mul = [1.0; 3];
            }
        }
    }
}

impl std::fmt::Display for ObjectInfos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.flag == OBJECT_NO_INFO {
            return write!(f, "ObjectInfos(skipped)");
        }
        write!(
            f,
            "ObjectInfos(orco_add={:?}, orco_mul={:?}, ob_color={:?}, index={}, random={}, flag={})",
            self.orco_add, self.orco_mul, self.ob_color, self.index, self.random, self.flag
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct ObjectBounds {
    pub bounding_corners: [Float4; 4],
    pub bounding_sphere: Float4,
}

impl Default for ObjectBounds {
    fn default() -> Self {
        Self {
            bounding_corners: [[f32::NAN; 4]; 4],
            bounding_sphere: [f32::NAN, f32::NAN, f32::NAN, -1.0],
        }
    }
}

/// The eight bbox corners in Blender's order: index bits are
/// (x = bit2? ) — corner 0 is min, 1 is (min,min,max) style ordering
/// used by `bounds::corners`: 0:--- 1:--+ 2:-++ 3:-+- 4:+-- 5:+-+ 6:+++ 7:++-.
pub fn bounds_corners(min: Float3, max: Float3) -> [Float3; 8] {
    [
        [min[0], min[1], min[2]],
        [min[0], min[1], max[2]],
        [min[0], max[1], max[2]],
        [min[0], max[1], min[2]],
        [max[0], min[1], min[2]],
        [max[0], min[1], max[2]],
        [max[0], max[1], max[2]],
        [max[0], max[1], min[2]],
    ]
}

impl ObjectBounds {
    /// Reset to the invalid/skipped record.
    pub fn sync_empty(&mut self) {
        self.bounding_corners = [[f32::NAN; 4]; 4];
        self.bounding_sphere = [f32::NAN, f32::NAN, f32::NAN, -1.0];
    }

    /// Fill from the object's bound box, optionally inflated.
    /// Stored corners are bbox vertices 0, 4, 3, 1.
    pub fn sync_from_object(&mut self, object: &ObjectRecord, inflate_bounds: f32) {
        let Some((min, max)) = object.boundbox else {
            self.sync_empty();
            return;
        };
        let corners = bounds_corners(min, max);
        for (slot, corner) in [0usize, 4, 3, 1].into_iter().enumerate() {
            let c = corners[corner];
            self.bounding_corners[slot] = [c[0], c[1], c[2], self.bounding_corners[slot][3]];
        }
        self.bounding_sphere[3] = 0.0;
        if inflate_bounds != 0.0 {
            debug_assert!(inflate_bounds >= 0.0);
            let p = inflate_bounds;
            let n = -inflate_bounds;
            let offsets = [[n, n, n], [p, n, n], [n, p, n], [n, n, p]];
            for (corner, offset) in self.bounding_corners.iter_mut().zip(offsets) {
                corner[0] += offset[0];
                corner[1] += offset[1];
                corner[2] += offset[2];
            }
        }
    }

    /// Fill from a center and half-size.
    pub fn sync_from_center_size(&mut self, center: Float3, size: Float3) {
        let corners = [
            [center[0] - size[0], center[1] - size[1], center[2] - size[2]],
            [center[0] + size[0], center[1] - size[1], center[2] - size[2]],
            [center[0] - size[0], center[1] + size[1], center[2] - size[2]],
            [center[0] - size[0], center[1] - size[1], center[2] + size[2]],
        ];
        for (slot, c) in corners.into_iter().enumerate() {
            self.bounding_corners[slot] = [c[0], c[1], c[2], self.bounding_corners[slot][3]];
        }
        self.bounding_sphere[3] = 0.0;
    }
}

impl std::fmt::Display for ObjectBounds {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.bounding_sphere[3] == -1.0 {
            return write!(f, "ObjectBounds(skipped)");
        }
        writeln!(f, "ObjectBounds(")?;
        for (i, corner) in self.bounding_corners.iter().enumerate() {
            writeln!(f, ".bounding_corners[{i}]{:?}", [corner[0], corner[1], corner[2]])?;
        }
        write!(
            f,
            ".sphere=(pos={:?}, rad={}\n)",
            [self.bounding_sphere[0], self.bounding_sphere[1], self.bounding_sphere[2]],
            self.bounding_sphere[3]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invert_and_scale() {
        let mut m = IDENTITY4;
        m[0][0] = 2.0;
        m[1][1] = 4.0;
        m[3] = [1.0, 2.0, 3.0, 1.0];
        let inv = invert(&m);
        assert_eq!(inv[0][0], 0.5);
        assert_eq!(inv[1][1], 0.25);
        assert_eq!(inv[3], [-0.5, -0.5, -3.0, 1.0]);
        assert_eq!(to_scale(&m), [2.0, 4.0, 1.0]);
    }

    #[test]
    fn infos_sync_flags_and_orco() {
        let object = ObjectRecord {
            base_flag: BASE_SELECTED | BASE_FROM_DUPLI,
            transflag: OB_NEG_SCALE,
            color: [1.0, 0.0, 0.0, 1.0],
            index: 7,
            data: ObjectData::Volume { bounds: Some(([-1.0, -2.0, -3.0], [3.0, 2.0, 1.0])) },
            ..Default::default()
        };
        let object_ref = ObjectRef {
            object,
            receiver_light_set: 3,
            blocker_shadow_set: 5,
            is_dupli: true,
            random: 0.25,
        };
        let mut infos = ObjectInfos::default();
        infos.sync(&object_ref, true, false);
        assert_eq!(infos.orco_add, [1.0, 0.0, -1.0]);
        assert_eq!(infos.orco_mul, [2.0, 2.0, 2.0]);
        assert_eq!(infos.light_and_shadow_set_membership, 3 | (5 << 8));
        assert_ne!(infos.flag & OBJECT_SELECTED, 0);
        assert_ne!(infos.flag & OBJECT_ACTIVE, 0);
        assert_ne!(infos.flag & OBJECT_NEGATIVE_SCALE, 0);
        assert_eq!(infos.flag & OBJECT_HOLDOUT, 0);
        infos.sync_empty();
        assert_eq!(infos.flag, OBJECT_NO_INFO);
        assert_eq!(infos.to_string(), "ObjectInfos(skipped)");
    }

    #[test]
    fn bounds_corners_and_inflate() {
        let object = ObjectRecord {
            boundbox: Some(([0.0, 0.0, 0.0], [2.0, 4.0, 6.0])),
            ..Default::default()
        };
        let mut bounds = ObjectBounds::default();
        bounds.sync_from_object(&object, 0.0);
        assert_eq!(bounds.bounding_corners[0][..3], [0.0, 0.0, 0.0]);
        assert_eq!(bounds.bounding_corners[1][..3], [2.0, 0.0, 0.0]);
        assert_eq!(bounds.bounding_corners[2][..3], [0.0, 4.0, 0.0]);
        assert_eq!(bounds.bounding_corners[3][..3], [0.0, 0.0, 6.0]);
        assert_eq!(bounds.bounding_sphere[3], 0.0);

        bounds.sync_from_object(&object, 1.0);
        assert_eq!(bounds.bounding_corners[0][..3], [-1.0, -1.0, -1.0]);
        assert_eq!(bounds.bounding_corners[1][..3], [3.0, -1.0, -1.0]);

        let no_box = ObjectRecord::default();
        bounds.sync_from_object(&no_box, 0.0);
        assert_eq!(bounds.bounding_sphere[3], -1.0);
        assert_eq!(bounds.to_string(), "ObjectBounds(skipped)");
    }

    #[test]
    fn shadow_offset_scaling() {
        let mut object = ObjectRecord::default();
        assert_eq!(shadow_terminator_normal_offset_get(&object, &IDENTITY4), 0.0);
        object.shadow_terminator_normal_offset = 0.5;
        let mut m = IDENTITY4;
        m[1][1] = 3.0;
        assert_eq!(shadow_terminator_normal_offset_get(&object, &m), 1.5);
    }
}
