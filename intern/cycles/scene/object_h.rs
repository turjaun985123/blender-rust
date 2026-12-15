//! Rust mirror of upstream `intern/cycles/scene/object.h`.
//!
//! Object node declaration: socket table, bounds, motion transforms,
//! light/shadow linking fields, and the object manager update flags.
//! Geometry/particle-system references are indices into scene lists.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/object.h";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "object";

/// Maximum motion steps (Embree limit upstream).
pub const MAX_MOTION_STEPS: u32 = 129;
pub const LIGHT_LINK_MASK_ALL: u64 = !0u64;
pub const LIGHT_LINK_SET_MAX: u32 = 64;

// Path ray visibility bits (kernel/types.h).
pub const VIS_CAMERA: u32 = 1 << 0;
pub const VIS_TRANSMIT: u32 = 1 << 1;
pub const VIS_DIFFUSE: u32 = 1 << 2;
pub const VIS_GLOSSY: u32 = 1 << 3;
pub const VIS_VOLUME_SCATTER: u32 = 1 << 4;
pub const VIS_SHADOW_OPAQUE: u32 = 1 << 5;
pub const VIS_SHADOW_TRANSPARENT: u32 = 1 << 6;
pub const VIS_SHADOW: u32 = VIS_SHADOW_OPAQUE | VIS_SHADOW_TRANSPARENT;
pub const VIS_ALL: u32 = (1 << 7) - 1;
pub const VIS_RAYCAST: u32 = 1 << 7;
pub const VIS_OBJECT_ALL: u32 = VIS_ALL | VIS_RAYCAST;

/// Shadow-catcher visibility packing: catcher objects also get their
/// visibility shifted into the high 16 bits.
pub fn shadow_catcher_object_visibility(is_shadow_catcher: bool, visibility: u32) -> u32 {
    let shifted = if is_shadow_catcher { visibility << 16 } else { 0 };
    shifted | visibility
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }

/// Row-major 3x4 affine transform.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
impl Transform {
    pub const IDENTITY: Self = Self { rows: [
        [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]] };
    pub const EMPTY: Self = Self { rows: [[0.0; 4]; 3] };
    pub fn translation(x: f32, y: f32, z: f32) -> Self {
        let mut t = Self::IDENTITY;
        t.rows[0][3] = x; t.rows[1][3] = y; t.rows[2][3] = z;
        t
    }
    pub fn point(&self, p: Float3) -> Float3 {
        Float3 {
            x: self.rows[0][0] * p.x + self.rows[0][1] * p.y
                + self.rows[0][2] * p.z + self.rows[0][3],
            y: self.rows[1][0] * p.x + self.rows[1][1] * p.y
                + self.rows[1][2] * p.z + self.rows[1][3],
            z: self.rows[2][0] * p.x + self.rows[2][1] * p.y
                + self.rows[2][2] * p.z + self.rows[2][3],
        }
    }
    pub fn direction(&self, d: Float3) -> Float3 {
        Float3 {
            x: self.rows[0][0] * d.x + self.rows[0][1] * d.y + self.rows[0][2] * d.z,
            y: self.rows[1][0] * d.x + self.rows[1][1] * d.y + self.rows[1][2] * d.z,
            z: self.rows[2][0] * d.x + self.rows[2][1] * d.y + self.rows[2][2] * d.z,
        }
    }
    pub fn determinant(&self) -> f32 {
        let r = &self.rows;
        r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
            - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
            + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0])
    }
    pub fn has_negative_scale(&self) -> bool { self.determinant() < 0.0 }
    pub fn translated(mut self, offset: Float3) -> Self {
        self.rows[0][3] += offset.x;
        self.rows[1][3] += offset.y;
        self.rows[2][3] += offset.z;
        self
    }
}
impl Default for Transform {
    fn default() -> Self { Self::IDENTITY }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl BoundBox {
    pub const EMPTY: Self = Self {
        min: Float3 { x: f32::INFINITY, y: f32::INFINITY, z: f32::INFINITY },
        max: Float3 { x: f32::NEG_INFINITY, y: f32::NEG_INFINITY, z: f32::NEG_INFINITY },
    };
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y
            && self.min.z <= self.max.z
            && self.min.x.is_finite() && self.max.x.is_finite()
    }
    pub fn size(&self) -> Float3 {
        Float3 { x: self.max.x - self.min.x, y: self.max.y - self.min.y,
                 z: self.max.z - self.min.z }
    }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3 { x: self.min.x.min(p.x), y: self.min.y.min(p.y),
                            z: self.min.z.min(p.z) };
        self.max = Float3 { x: self.max.x.max(p.x), y: self.max.y.max(p.y),
                            z: self.max.z.max(p.z) };
    }
    pub fn grow_box(&mut self, other: &BoundBox) {
        if other.valid() {
            self.grow_point(other.min);
            self.grow_point(other.max);
        }
    }
    pub fn transformed(&self, tfm: &Transform) -> BoundBox {
        let mut out = BoundBox::EMPTY;
        for i in 0..8 {
            let corner = Float3 {
                x: if i & 1 == 0 { self.min.x } else { self.max.x },
                y: if i & 2 == 0 { self.min.y } else { self.max.y },
                z: if i & 4 == 0 { self.min.z } else { self.max.z },
            };
            out.grow_point(tfm.point(corner));
        }
        out
    }
    pub fn intersects(&self, other: &BoundBox) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x
            && self.min.y <= other.max.y && self.max.y >= other.min.y
            && self.min.z <= other.max.z && self.max.z >= other.min.z
    }
}
impl Default for BoundBox {
    fn default() -> Self { Self::EMPTY }
}

/// Socket table: (name, UI name, kind, default description).
pub const SOCKETS: &[(&str, &str, &str, &str)] = &[
    ("geometry", "Geometry", "node", "null"),
    ("tfm", "Transform", "transform", "identity"),
    ("visibility", "Visibility", "uint", "PATH_RAY_VISIBILITY_OBJECT_ALL"),
    ("color", "Color", "color", "(0,0,0)"),
    ("alpha", "Alpha", "float", "0"),
    ("random_id", "Random ID", "uint", "0"),
    ("pass_id", "Pass ID", "int", "0"),
    ("use_holdout", "Use Holdout", "bool", "false"),
    ("hide_on_missing_motion", "Hide on Missing Motion", "bool", "false"),
    ("dupli_generated", "Dupli Generated", "point", "(0,0,0)"),
    ("dupli_uv", "Dupli UV", "point2", "(0,0)"),
    ("motion", "Motion", "transform[]", "[]"),
    ("shadow_terminator_shading_offset", "Shadow Terminator Shading Offset", "float", "0"),
    ("shadow_terminator_geometry_offset", "Shadow Terminator Geometry Offset", "float", "0.1"),
    ("asset_name", "Asset Name", "string", ""),
    ("is_shadow_catcher", "Shadow Catcher", "bool", "false"),
    ("is_caustics_caster", "Cast Shadow Caustics", "bool", "false"),
    ("is_caustics_receiver", "Receive Shadow Caustics", "bool", "false"),
    ("is_bake_target", "Bake Target", "bool", "false"),
    ("particle_system", "Particle System", "node", "null"),
    ("particle_index", "Particle Index", "int", "0"),
    ("ao_distance", "AO Distance", "float", "0"),
    ("lightgroup", "Light Group", "string", ""),
    ("receiver_light_set", "Light Set Index", "uint", "0"),
    ("light_set_membership", "Light Set Membership", "uint64", "LIGHT_LINK_MASK_ALL"),
    ("blocker_shadow_set", "Shadow Set Index", "uint", "0"),
    ("shadow_set_membership", "Shadow Set Membership", "uint64", "LIGHT_LINK_MASK_ALL"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    pub geometry: Option<usize>,
    pub tfm: Transform,
    pub bounds: BoundBox,
    pub random_id: u32,
    pub pass_id: i32,
    pub color: Float3,
    pub alpha: f32,
    pub asset_name: String,
    pub attributes: Vec<(String, String)>,
    pub visibility: u32,
    pub motion: Vec<Transform>,
    pub hide_on_missing_motion: bool,
    pub use_holdout: bool,
    pub is_shadow_catcher: bool,
    pub shadow_terminator_shading_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub is_caustics_caster: bool,
    pub is_caustics_receiver: bool,
    pub is_bake_target: bool,
    pub dupli_generated: Float3,
    pub dupli_uv: Float2,
    pub particle_system: Option<usize>,
    pub particle_index: i32,
    pub ao_distance: f32,
    pub lightgroup: String,
    pub receiver_light_set: u32,
    pub light_set_membership: u64,
    pub blocker_shadow_set: u32,
    pub shadow_set_membership: u64,
    pub intersects_volume: bool,
    /// Position in scene objects / device vectors, set in device update.
    pub index: i32,
    pub attr_map_offset: usize,
}
impl Default for Object {
    fn default() -> Self {
        Self {
            name: String::new(), geometry: None, tfm: Transform::IDENTITY,
            bounds: BoundBox::EMPTY, random_id: 0, pass_id: 0,
            color: Float3::default(), alpha: 0.0, asset_name: String::new(),
            attributes: Vec::new(), visibility: VIS_OBJECT_ALL,
            motion: Vec::new(), hide_on_missing_motion: false,
            use_holdout: false, is_shadow_catcher: false,
            shadow_terminator_shading_offset: 0.0,
            shadow_terminator_geometry_offset: 0.1,
            is_caustics_caster: false, is_caustics_receiver: false,
            is_bake_target: false, dupli_generated: Float3::default(),
            dupli_uv: Float2::default(), particle_system: None,
            particle_index: 0, ao_distance: 0.0, lightgroup: String::new(),
            receiver_light_set: 0, light_set_membership: LIGHT_LINK_MASK_ALL,
            blocker_shadow_set: 0, shadow_set_membership: LIGHT_LINK_MASK_ALL,
            intersects_volume: false, index: -1, attr_map_offset: 0,
        }
    }
}
impl Object {
    pub fn new() -> Self { Self::default() }
    pub fn use_motion(&self) -> bool { self.motion.len() > 1 }
    pub fn motion_time(&self, step: i32) -> f32 {
        if self.use_motion() {
            2.0 * step as f32 / (self.motion.len() - 1) as f32 - 1.0
        } else { 0.0 }
    }
    pub fn motion_step(&self, time: f32) -> i32 {
        if self.use_motion() {
            for step in 0..self.motion.len() {
                if time == self.motion_time(step as i32) {
                    return step as i32;
                }
            }
        }
        -1
    }
    pub fn visibility_for_tracing(&self) -> u32 {
        debug_assert_eq!(self.visibility & !VIS_OBJECT_ALL, 0);
        shadow_catcher_object_visibility(self.is_shadow_catcher, self.visibility)
    }
    pub fn get_device_index(&self) -> i32 { self.index }
    pub fn has_light_linking(&self) -> bool {
        self.receiver_light_set != 0
            || self.light_set_membership != LIGHT_LINK_MASK_ALL
    }
    pub fn has_shadow_linking(&self) -> bool {
        self.blocker_shadow_set != 0
            || self.shadow_set_membership != LIGHT_LINK_MASK_ALL
    }
}

/// Object manager update flags.
pub mod update_flags {
    pub const PARTICLE_MODIFIED: u32 = 1 << 0;
    pub const GEOMETRY_MANAGER: u32 = 1 << 1;
    pub const MOTION_BLUR_MODIFIED: u32 = 1 << 2;
    pub const OBJECT_ADDED: u32 = 1 << 3;
    pub const OBJECT_REMOVED: u32 = 1 << 4;
    pub const OBJECT_MODIFIED: u32 = 1 << 5;
    pub const HOLDOUT_MODIFIED: u32 = 1 << 6;
    pub const TRANSFORM_MODIFIED: u32 = 1 << 7;
    pub const VISIBILITY_MODIFIED: u32 = 1 << 8;
    pub const UPDATE_ALL: u32 = !0u32;
    pub const UPDATE_NONE: u32 = 0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectManager {
    pub update_flags: u32,
    pub need_flags_update: bool,
}
impl Default for ObjectManager {
    fn default() -> Self {
        Self { update_flags: update_flags::UPDATE_ALL, need_flags_update: true }
    }
}
impl ObjectManager {
    pub fn new() -> Self { Self::default() }
    pub fn need_update(&self) -> bool {
        self.update_flags != update_flags::UPDATE_NONE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let ob = Object::new();
        assert_eq!(ob.visibility, VIS_OBJECT_ALL);
        assert_eq!(VIS_OBJECT_ALL, 255);
        assert_eq!(ob.shadow_terminator_geometry_offset, 0.1);
        assert_eq!(ob.light_set_membership, u64::MAX);
        assert!(!ob.use_motion());
        assert_eq!(SOCKETS.len(), 27);
        assert_eq!(MAX_MOTION_STEPS, 129);
    }
    #[test]
    fn motion_time_and_step() {
        let mut ob = Object::new();
        ob.motion = vec![Transform::IDENTITY; 3];
        assert!(ob.use_motion());
        assert_eq!(ob.motion_time(0), -1.0);
        assert_eq!(ob.motion_time(1), 0.0);
        assert_eq!(ob.motion_time(2), 1.0);
        assert_eq!(ob.motion_step(0.0), 1);
        assert_eq!(ob.motion_step(0.5), -1);
    }
    #[test]
    fn shadow_catcher_visibility_packing() {
        let mut ob = Object::new();
        assert_eq!(ob.visibility_for_tracing(), VIS_OBJECT_ALL);
        ob.is_shadow_catcher = true;
        assert_eq!(ob.visibility_for_tracing(),
                   VIS_OBJECT_ALL | (VIS_OBJECT_ALL << 16));
    }
    #[test]
    fn linking_and_manager() {
        let mut ob = Object::new();
        assert!(!ob.has_light_linking() && !ob.has_shadow_linking());
        ob.receiver_light_set = 1;
        assert!(ob.has_light_linking());
        ob.shadow_set_membership = 0;
        assert!(ob.has_shadow_linking());
        assert!(ObjectManager::new().need_update());
    }
}
