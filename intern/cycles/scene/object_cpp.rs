//! Rust mirror of upstream `intern/cycles/scene/object.cpp`.
//!
//! Object motion/bounds/visibility/volume-step logic and the object
//! manager's device packing (kernel object records, motion pass/blur
//! arrays, flags, primitive offsets, geom offsets, static-transform
//! eligibility, cryptomatte manifests) over stand-in scene records.
//! Device copies and parallel-for are returned as plans; hashing uses a
//! documented FNV-1a stand-in where upstream uses murmur3.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/object.cpp";
pub const ORIGINAL_LINES: u32 = 1421;
pub const STATUS: &str = "written-partial";
// Omissions: real device allocation/copy, TBB parallel_for (serial
// equivalent, OBJECTS_PER_TASK kept), murmur3/hash_string exact values
// (FNV-1a stand-in, manifest format preserved), decomposed-transform
// motion interpolation internals (linear matrix blend stand-in),
// volume voxel metadata fetch (supplied as records).

use std::collections::{BTreeMap, BTreeSet};

pub const NODE_TYPE_NAME: &str = "object";
pub const MAX_MOTION_STEPS: u32 = 129;
pub const OBJECTS_PER_TASK: usize = 32;
pub const OBJECT_MOTION_PASS_SIZE: usize = 2;
pub const LIGHT_LINK_MASK_ALL: u64 = !0u64;
pub const LIGHT_LINK_SET_MAX: u32 = 64;
pub const LIGHTGROUP_NONE: i32 = -1;
pub const ATTR_STD_NOT_FOUND: i32 = -0x7fff_ffff;

pub const VIS_CAMERA: u32 = 1 << 0;
pub const VIS_TRANSMIT: u32 = 1 << 1;
pub const VIS_DIFFUSE: u32 = 1 << 2;
pub const VIS_GLOSSY: u32 = 1 << 3;
pub const VIS_VOLUME_SCATTER: u32 = 1 << 4;
pub const VIS_SHADOW: u32 = (1 << 5) | (1 << 6);
pub const VIS_OBJECT_ALL: u32 = ((1 << 7) - 1) | (1 << 7);

pub mod sd_object {
    pub const HOLDOUT_MASK: u32 = 1 << 0;
    pub const MOTION: u32 = 1 << 1;
    pub const TRANSFORM_APPLIED: u32 = 1 << 2;
    pub const NEGATIVE_SCALE: u32 = 1 << 3;
    pub const HAS_VOLUME: u32 = 1 << 4;
    pub const INTERSECTS_VOLUME: u32 = 1 << 5;
    pub const HAS_VERTEX_MOTION: u32 = 1 << 6;
    pub const SHADOW_CATCHER: u32 = 1 << 7;
    pub const HAS_VOLUME_ATTRIBUTES: u32 = 1 << 8;
    pub const CAUSTICS_CASTER: u32 = 1 << 9;
    pub const CAUSTICS_RECEIVER: u32 = 1 << 10;
    pub const HAS_VOLUME_MOTION: u32 = 1 << 11;
    pub const HAS_CORNER_NORMALS: u32 = 1 << 12;
}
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn average(self) -> f32 { (self.x + self.y + self.z) / 3.0 }
    pub fn min_component(self) -> f32 {
        self.x.abs().min(self.y.abs()).min(self.z.abs())
    }
}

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
    pub fn scale(x: f32, y: f32, z: f32) -> Self {
        Self { rows: [[x, 0.0, 0.0, 0.0], [0.0, y, 0.0, 0.0], [0.0, 0.0, z, 0.0]] }
    }
    pub fn point(&self, p: Float3) -> Float3 {
        Float3::new(
            self.rows[0][0] * p.x + self.rows[0][1] * p.y
                + self.rows[0][2] * p.z + self.rows[0][3],
            self.rows[1][0] * p.x + self.rows[1][1] * p.y
                + self.rows[1][2] * p.z + self.rows[1][3],
            self.rows[2][0] * p.x + self.rows[2][1] * p.y
                + self.rows[2][2] * p.z + self.rows[2][3])
    }
    pub fn direction(&self, d: Float3) -> Float3 {
        Float3::new(
            self.rows[0][0] * d.x + self.rows[0][1] * d.y + self.rows[0][2] * d.z,
            self.rows[1][0] * d.x + self.rows[1][1] * d.y + self.rows[1][2] * d.z,
            self.rows[2][0] * d.x + self.rows[2][1] * d.y + self.rows[2][2] * d.z)
    }
    pub fn determinant(&self) -> f32 {
        let r = &self.rows;
        r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
            - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
            + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0])
    }
    pub fn has_negative_scale(&self) -> bool { self.determinant() < 0.0 }
    /// Affine inverse; identity when singular (stand-in behaviour).
    pub fn inverse(&self) -> Self {
        let det = self.determinant();
        if det == 0.0 { return Self::IDENTITY; }
        let r = &self.rows;
        let inv = [
            [(r[1][1] * r[2][2] - r[1][2] * r[2][1]) / det,
             (r[0][2] * r[2][1] - r[0][1] * r[2][2]) / det,
             (r[0][1] * r[1][2] - r[0][2] * r[1][1]) / det],
            [(r[1][2] * r[2][0] - r[1][0] * r[2][2]) / det,
             (r[0][0] * r[2][2] - r[0][2] * r[2][0]) / det,
             (r[0][2] * r[1][0] - r[0][0] * r[1][2]) / det],
            [(r[1][0] * r[2][1] - r[1][1] * r[2][0]) / det,
             (r[0][1] * r[2][0] - r[0][0] * r[2][1]) / det,
             (r[0][0] * r[1][1] - r[0][1] * r[1][0]) / det],
        ];
        let t = Float3::new(r[0][3], r[1][3], r[2][3]);
        let it = Float3::new(
            -(inv[0][0] * t.x + inv[0][1] * t.y + inv[0][2] * t.z),
            -(inv[1][0] * t.x + inv[1][1] * t.y + inv[1][2] * t.z),
            -(inv[2][0] * t.x + inv[2][1] * t.y + inv[2][2] * t.z));
        Self { rows: [
            [inv[0][0], inv[0][1], inv[0][2], it.x],
            [inv[1][0], inv[1][1], inv[1][2], it.y],
            [inv[2][0], inv[2][1], inv[2][2], it.z]] }
    }
    pub fn mul(&self, o: &Transform) -> Self {
        let mut rows = [[0.0f32; 4]; 3];
        for i in 0..3 {
            for j in 0..3 {
                rows[i][j] = self.rows[i][0] * o.rows[0][j]
                    + self.rows[i][1] * o.rows[1][j]
                    + self.rows[i][2] * o.rows[2][j];
            }
            rows[i][3] = self.rows[i][0] * o.rows[0][3]
                + self.rows[i][1] * o.rows[1][3]
                + self.rows[i][2] * o.rows[2][3] + self.rows[i][3];
        }
        Self { rows }
    }
    pub fn translated(mut self, offset: Float3) -> Self {
        self.rows[0][3] += offset.x;
        self.rows[1][3] += offset.y;
        self.rows[2][3] += offset.z;
        self
    }
    pub fn blend(&self, o: &Transform, t: f32) -> Self {
        let mut rows = [[0.0f32; 4]; 3];
        for i in 0..3 {
            for j in 0..4 {
                rows[i][j] = (1.0 - t) * self.rows[i][j] + t * o.rows[i][j];
            }
        }
        Self { rows }
    }
    pub fn is_uniform_scale(&self) -> Option<f32> {
        let sx = Float3::new(self.rows[0][0], self.rows[1][0], self.rows[2][0]).length();
        let sy = Float3::new(self.rows[0][1], self.rows[1][1], self.rows[2][1]).length();
        let sz = Float3::new(self.rows[0][2], self.rows[1][2], self.rows[2][2]).length();
        if (sx - sy).abs() < 1e-6 && (sx - sz).abs() < 1e-6 {
            Some(sx)
        } else { None }
    }
}
impl Default for Transform { fn default() -> Self { Self::IDENTITY } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl BoundBox {
    pub const EMPTY: Self = Self {
        min: Float3 { x: f32::INFINITY, y: f32::INFINITY, z: f32::INFINITY },
        max: Float3 { x: f32::NEG_INFINITY, y: f32::NEG_INFINITY, z: f32::NEG_INFINITY },
    };
    pub fn new(min: Float3, max: Float3) -> Self { Self { min, max } }
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y
            && self.min.z <= self.max.z && self.min.x.is_finite()
    }
    pub fn size(&self) -> Float3 {
        Float3::new(self.max.x - self.min.x, self.max.y - self.min.y,
                    self.max.z - self.min.z)
    }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y),
                               self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y),
                               self.max.z.max(p.z));
    }
    pub fn grow_box(&mut self, o: &BoundBox) {
        if o.valid() { self.grow_point(o.min); self.grow_point(o.max); }
    }
    pub fn transformed(&self, tfm: &Transform) -> BoundBox {
        let mut out = BoundBox::EMPTY;
        for i in 0..8 {
            out.grow_point(tfm.point(Float3::new(
                if i & 1 == 0 { self.min.x } else { self.max.x },
                if i & 2 == 0 { self.min.y } else { self.max.y },
                if i & 4 == 0 { self.min.z } else { self.max.z })));
        }
        out
    }
    pub fn intersects(&self, o: &BoundBox) -> bool {
        self.min.x <= o.max.x && self.max.x >= o.min.x
            && self.min.y <= o.max.y && self.max.y >= o.min.y
            && self.min.z <= o.max.z && self.max.z >= o.min.z
    }
}
impl Default for BoundBox { fn default() -> Self { Self::EMPTY } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionType { None, Pass, Blur, PassInteractive }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryKind { Mesh, Hair, PointCloud, Volume, Light, Other }

/// Shader facts the object logic consults.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShaderFacts {
    pub emission_sampling_none: bool,
    pub has_volume: bool,
    pub volume_step_rate: f32,
    pub has_volume_spatial_varying: bool,
    pub has_volume_attribute_dependency: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Geometry {
    pub kind: GeometryKind,
    pub bounds: BoundBox,
    pub transform_applied: bool,
    pub transform_negative_scaled: bool,
    pub has_volume: bool,
    pub use_motion_blur: bool,
    pub motion_steps: i32,
    pub prim_offset: u32,
    pub curve_segment_offset: u32,
    pub num_verts: i32,
    pub num_keys: i32,
    pub num_points: i32,
    pub num_triangles: i32,
    pub primitive_type: u32,
    pub attr_map_offset: usize,
    pub has_vertex_motion: bool,
    pub has_corner_normals: bool,
    pub has_voxel_attributes: bool,
    pub is_background_light: bool,
    pub volume_velocity_scale: f32,
    pub has_volume_velocity: bool,
    pub volume_step_size: f32,
    pub volume_object_space: bool,
    pub has_surface_bssrdf: bool,
    pub has_true_displacement: bool,
    pub subdivision_none: bool,
    pub is_gsplat: bool,
    pub shaders: Vec<ShaderFacts>,
    pub apply_transform_calls: usize,
}
impl Default for Geometry {
    fn default() -> Self {
        Self {
            kind: GeometryKind::Mesh, bounds: BoundBox::EMPTY,
            transform_applied: false, transform_negative_scaled: false,
            has_volume: false, use_motion_blur: false, motion_steps: 1,
            prim_offset: 0, curve_segment_offset: 0, num_verts: 0,
            num_keys: 0, num_points: 0, num_triangles: 0, primitive_type: 0,
            attr_map_offset: 0, has_vertex_motion: false,
            has_corner_normals: false, has_voxel_attributes: false,
            is_background_light: false, volume_velocity_scale: 0.0,
            has_volume_velocity: false, volume_step_size: 0.0,
            volume_object_space: false, has_surface_bssrdf: false,
            has_true_displacement: false, subdivision_none: true,
            is_gsplat: false, shaders: Vec::new(), apply_transform_calls: 0,
        }
    }
}
impl Geometry {
    pub fn is_light(&self) -> bool { self.kind == GeometryKind::Light }
    pub fn is_mesh(&self) -> bool { self.kind == GeometryKind::Mesh }
    pub fn is_volume(&self) -> bool { self.kind == GeometryKind::Volume }
    pub fn is_hair(&self) -> bool { self.kind == GeometryKind::Hair }
    pub fn is_pointcloud(&self) -> bool { self.kind == GeometryKind::PointCloud }
}

/// Voxel grid facts for volume step-size computation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelGrid {
    pub nanovdb_byte_size: usize,
    pub use_transform_3d: bool,
    pub transform_3d: Transform,
}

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
    pub index: i32,
    pub attr_map_offset: usize,
    // Modified-socket tracking stand-ins.
    pub modified: bool,
    pub holdout_modified: bool,
    pub shadow_catcher_modified: bool,
    pub tfm_modified: bool,
    pub motion_modified: bool,
    pub visibility_modified: bool,
    pub asset_name_modified: bool,
}
impl Default for Object {
    fn default() -> Self {
        Self {
            name: String::new(), geometry: None, tfm: Transform::IDENTITY,
            bounds: BoundBox::EMPTY, random_id: 0, pass_id: 0,
            color: Float3::default(), alpha: 0.0, asset_name: String::new(),
            visibility: VIS_OBJECT_ALL, motion: Vec::new(),
            hide_on_missing_motion: false, use_holdout: false,
            is_shadow_catcher: false, shadow_terminator_shading_offset: 0.0,
            shadow_terminator_geometry_offset: 0.1, is_caustics_caster: false,
            is_caustics_receiver: false, is_bake_target: false,
            dupli_generated: Float3::default(), dupli_uv: Float2::default(),
            particle_system: None, particle_index: 0, ao_distance: 0.0,
            lightgroup: String::new(), receiver_light_set: 0,
            light_set_membership: LIGHT_LINK_MASK_ALL, blocker_shadow_set: 0,
            shadow_set_membership: LIGHT_LINK_MASK_ALL,
            intersects_volume: false, index: -1, attr_map_offset: 0,
            modified: false, holdout_modified: false,
            shadow_catcher_modified: false, tfm_modified: false,
            motion_modified: false, visibility_modified: false,
            asset_name_modified: false,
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

    /// Clean the motion array: hide on missing motion, drop an unset
    /// trailing step, copy center into gaps, clear if nothing moves.
    pub fn update_motion(&mut self, need_motion: MotionType) {
        if !self.use_motion() { return; }
        let mut have_motion = false;
        let mut i = 0;
        while i < self.motion.len() {
            if self.motion[i] == Transform::EMPTY {
                if self.hide_on_missing_motion
                    && need_motion != MotionType::PassInteractive {
                    self.tfm = Transform::EMPTY;
                    self.motion.clear();
                    return;
                }
                if have_motion && i == self.motion.len() - 1 {
                    self.motion.truncate(self.motion.len() - 1);
                    return;
                }
                self.motion[i] = self.tfm;
            }
            have_motion = have_motion || self.motion[i] != self.tfm;
            i += 1;
        }
        if !have_motion { self.motion.clear(); }
    }

    pub fn compute_bounds(&mut self, geom: &Geometry, motion_blur: bool) {
        if motion_blur && self.use_motion() {
            // Sample interpolated transforms at 1/128 steps upstream.
            let mut bounds = BoundBox::EMPTY;
            let steps = self.motion.len();
            let mut t = 0.0f32;
            while t < 1.0 {
                let scaled = t * (steps - 1) as f32;
                let idx = (scaled as usize).min(steps - 2);
                let frac = scaled - idx as f32;
                let tfm = self.motion[idx].blend(&self.motion[idx + 1], frac);
                bounds.grow_box(&geom.bounds.transformed(&tfm));
                t += 1.0 / 128.0;
            }
            self.bounds = bounds;
        } else if geom.transform_applied {
            self.bounds = geom.bounds;
        } else {
            self.bounds = geom.bounds.transformed(&self.tfm);
        }
    }

    /// Returns true when the transform was applied to the geometry.
    pub fn apply_transform(&mut self, geom: &mut Geometry,
                           apply_to_motion: bool) -> bool {
        let _ = apply_to_motion;
        if self.tfm == Transform::IDENTITY { return false; }
        geom.apply_transform_calls += 1;
        if self.tfm.has_negative_scale() {
            geom.transform_negative_scaled = true;
        }
        if self.bounds.valid() {
            // Geometry bounds recomputed, then object bounds (no motion).
            let geom_snapshot = geom.clone();
            self.compute_bounds(&geom_snapshot, false);
        }
        true
    }

    /// Update flags this object contributes; side-effect tags returned.
    pub fn tag_update_flags(&self, geom: Option<&Geometry>) -> TagUpdate {
        let mut out = TagUpdate::default();
        if self.modified {
            out.flags |= update_flags::OBJECT_MODIFIED;
            if self.holdout_modified {
                out.flags |= update_flags::HOLDOUT_MODIFIED;
            }
            if self.shadow_catcher_modified {
                out.tag_shadow_catcher_modified = true;
                out.flags |= update_flags::VISIBILITY_MODIFIED;
            }
        }
        if let Some(geom) = geom {
            if self.tfm_modified || self.motion_modified {
                out.flags |= update_flags::TRANSFORM_MODIFIED;
                if geom.has_volume { out.tag_volume_update = true; }
            }
            if self.visibility_modified {
                out.flags |= update_flags::VISIBILITY_MODIFIED;
            }
            if geom.shaders.iter().any(|s| !s.emission_sampling_none) {
                out.tag_light_emissive_mesh_modified = true;
            }
        }
        out.camera_need_flags_update = true;
        out
    }

    pub fn is_traceable(&self, geom: &Geometry) -> bool {
        if geom.is_light() { return false; }
        if !self.bounds.valid() || self.bounds.size() == Float3::default() {
            return false;
        }
        true
    }
    pub fn visibility_for_tracing(&self) -> u32 {
        debug_assert_eq!(self.visibility & !VIS_OBJECT_ALL, 0);
        let shifted = if self.is_shadow_catcher {
            self.visibility << 16
        } else { 0 };
        shifted | self.visibility
    }
    pub fn get_device_index(&self) -> i32 { self.index }

    pub fn compute_volume_step_size(&self, geom: &Geometry,
                                    voxel_grids: &[VoxelGrid]) -> f32 {
        if geom.is_light() {
            // World volume: first volume shader's step rate.
            for shader in &geom.shaders {
                if shader.has_volume { return shader.volume_step_rate; }
            }
            return f32::MAX;
        }
        if !geom.is_mesh() && !geom.is_volume() { return f32::MAX; }
        if !geom.has_volume { return f32::MAX; }
        let mut step_rate = f32::MAX;
        for shader in &geom.shaders {
            if shader.has_volume
                && (shader.has_volume_spatial_varying
                    || shader.has_volume_attribute_dependency) {
                step_rate = step_rate.min(shader.volume_step_rate);
            }
        }
        if step_rate == f32::MAX { return f32::MAX; }
        let mut step_size = f32::MAX;
        if geom.is_volume() {
            for grid in voxel_grids {
                if grid.nanovdb_byte_size == 0 { continue; }
                let mut voxel_step_size = geom.volume_step_size;
                if voxel_step_size == 0.0 {
                    let voxel_tfm = if grid.use_transform_3d {
                        self.tfm.mul(&grid.transform_3d.inverse())
                    } else { self.tfm };
                    voxel_step_size =
                        voxel_tfm.direction(Float3::new(1.0, 1.0, 1.0)).min_component();
                } else if geom.volume_object_space {
                    let size = Float3::new(voxel_step_size, voxel_step_size,
                                           voxel_step_size);
                    voxel_step_size = self.tfm.direction(size).min_component();
                }
                if voxel_step_size > 0.0 {
                    step_size = step_size.min(voxel_step_size);
                }
            }
        }
        if step_size == f32::MAX {
            step_size = 0.1 * self.bounds.size().average();
        }
        step_size * step_rate
    }

    pub fn usable_as_light(&self, geom: &Geometry) -> bool {
        if !geom.is_mesh() && !geom.is_volume() { return false; }
        if !self.is_traceable(geom) { return false; }
        if self.visibility
            & (VIS_DIFFUSE | VIS_GLOSSY | VIS_TRANSMIT | VIS_VOLUME_SCATTER) == 0 {
            return false;
        }
        geom.shaders.iter().any(|s| !s.emission_sampling_none)
    }
    pub fn has_light_linking(&self) -> bool {
        self.receiver_light_set != 0
            || self.light_set_membership != LIGHT_LINK_MASK_ALL
    }
    pub fn has_shadow_linking(&self) -> bool {
        self.blocker_shadow_set != 0
            || self.shadow_set_membership != LIGHT_LINK_MASK_ALL
    }

    /// Slight hash-based offset for volume transforms so overlapping
    /// volume faces do not coincide.
    pub fn adjust_volume_tfm(&self, geom: Option<&Geometry>,
                             tfm: Transform) -> Transform {
        match geom {
            Some(g) if g.is_volume() => {
                let hash = hash_string(&self.name);
                let offset = tfm.direction(Float3::new(
                    hash_uint2_to_float(hash, 0),
                    hash_uint2_to_float(hash, 1),
                    hash_uint2_to_float(hash, 2)))
                    .scaled(0.001);
                tfm.translated(offset)
            }
            _ => tfm,
        }
    }
    pub fn set_tfm(&mut self, geom: Option<&Geometry>, tfm: Transform) {
        self.tfm = self.adjust_volume_tfm(geom, tfm);
        self.tfm_modified = true;
        self.modified = true;
    }
    pub fn tfm_equals(&self, geom: Option<&Geometry>, tfm: Transform) -> bool {
        self.adjust_volume_tfm(geom, tfm) == self.tfm
    }
    pub fn set_motion_tfm(&mut self, geom: Option<&Geometry>, tfm: Transform,
                          step_index: usize) {
        let adjusted = self.adjust_volume_tfm(geom, tfm);
        if step_index < self.motion.len() {
            self.motion[step_index] = adjusted;
            self.motion_modified = true;
            self.modified = true;
        }
    }
}

impl Float3 {
    pub fn scaled(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagUpdate {
    pub flags: u32,
    pub tag_shadow_catcher_modified: bool,
    pub tag_volume_update: bool,
    pub tag_light_emissive_mesh_modified: bool,
    pub camera_need_flags_update: bool,
}

/// FNV-1a stand-in for upstream string hashing.
pub fn hash_string(s: &str) -> u32 {
    let mut hash = 0x811c_9dc5u32;
    for byte in s.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}
pub fn hash_uint2_to_float(hash: u32, seed: u32) -> f32 {
    let mut h = hash ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}
pub fn hash_to_float(hash: u32) -> f32 {
    // Cryptomatte float encoding stand-in: keep in [0, 1).
    (hash & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

pub fn object_volume_density(tfm: &Transform, geom: &Geometry) -> f32 {
    if geom.is_volume() && geom.volume_object_space {
        let unit = Float3::new(1.0, 1.0, 1.0).scaled(1.0 / 3.0f32.sqrt());
        return 1.0 / tfm.direction(unit).length();
    }
    1.0
}
pub fn object_num_motion_verts(geom: &Geometry) -> i32 {
    if geom.is_mesh() || geom.is_volume() {
        geom.num_verts
    } else if geom.is_hair() {
        geom.num_keys
    } else if geom.is_pointcloud() {
        geom.num_points
    } else {
        0
    }
}

/// Kernel object record (fields packed by device_update_object_transform).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KernelObject {
    pub tfm: Transform,
    pub itfm: Transform,
    pub color: [f32; 3],
    pub alpha: f32,
    pub pass_id: f32,
    pub random_number: f32,
    pub particle_index: i32,
    pub motion_offset: u32,
    pub position_offset: i32,
    pub ao_distance: f32,
    pub receiver_light_set: u32,
    pub light_set_membership: u64,
    pub blocker_shadow_set: u32,
    pub shadow_set_membership: u64,
    pub dupli_generated: [f32; 3],
    pub dupli_uv: [f32; 2],
    pub num_geom_steps: i32,
    pub num_tfm_steps: usize,
    pub numverts: i32,
    pub volume_density: f32,
    pub num_prims: i32,
    pub normal_offset: i32,
    pub volume_velocity_scale: f32,
    pub attribute_map_offset: usize,
    pub cryptomatte_object: f32,
    pub cryptomatte_asset: f32,
    pub shadow_terminator_shading_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub visibility: u32,
    pub primitive_type: u32,
    pub lightgroup: i32,
    pub gsplat_scale_offset_and_flag: i32,
    pub gsplat_rotation_offset_and_flag: i32,
    pub gsplat_radiance_base_offset_and_flag: i32,
    pub gsplat_sh_rest_offset: i32,
}
impl Default for KernelObject {
    fn default() -> Self {
        Self {
            tfm: Transform::IDENTITY, itfm: Transform::IDENTITY,
            color: [0.0; 3], alpha: 0.0, pass_id: 0.0, random_number: 0.0,
            particle_index: 0, motion_offset: 0,
            position_offset: ATTR_STD_NOT_FOUND, ao_distance: 0.0,
            receiver_light_set: 0, light_set_membership: LIGHT_LINK_MASK_ALL,
            blocker_shadow_set: 0, shadow_set_membership: LIGHT_LINK_MASK_ALL,
            dupli_generated: [0.0; 3], dupli_uv: [0.0; 2], num_geom_steps: 0,
            num_tfm_steps: 0, numverts: 0, volume_density: 1.0, num_prims: 0,
            normal_offset: ATTR_STD_NOT_FOUND, volume_velocity_scale: 0.0,
            attribute_map_offset: 0, cryptomatte_object: 0.0,
            cryptomatte_asset: 0.0, shadow_terminator_shading_offset: 1.0,
            shadow_terminator_geometry_offset: 0.1,
            visibility: VIS_OBJECT_ALL, primitive_type: 0,
            lightgroup: LIGHTGROUP_NONE,
            gsplat_scale_offset_and_flag: ATTR_STD_NOT_FOUND,
            gsplat_rotation_offset_and_flag: ATTR_STD_NOT_FOUND,
            gsplat_radiance_base_offset_and_flag: ATTR_STD_NOT_FOUND,
            gsplat_sh_rest_offset: ATTR_STD_NOT_FOUND,
        }
    }
}

/// Global state of the transform update (plan form).
#[derive(Clone, Debug, Default)]
pub struct UpdateObjectTransformState {
    pub need_motion: MotionType,
    pub particle_offset: BTreeMap<usize, i32>,
    pub motion_offset: Vec<u32>,
    pub object_flag: Vec<u32>,
    pub objects: Vec<KernelObject>,
    pub object_motion_pass: Vec<Transform>,
    pub object_motion: Vec<Transform>,
    pub have_motion: bool,
    pub have_curves: bool,
    pub have_points: bool,
    pub have_volumes: bool,
    pub queue_start_object: i32,
}
impl Default for MotionType {
    fn default() -> Self { Self::None }
}

/// Scene stand-in for manager updates.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub geometry: Vec<Geometry>,
    pub particle_system_sizes: Vec<usize>,
    pub lightgroups: BTreeMap<String, i32>,
    pub need_motion: MotionType,
    pub background_object_index: i32,
    pub bvh_have_motion: bool,
    pub bvh_have_curves: bool,
    pub bvh_have_points: bool,
    pub bvh_have_volumes: bool,
}
impl Scene {
    pub fn geometry_of(&self, ob: &Object) -> Option<&Geometry> {
        ob.geometry.and_then(|i| self.geometry.get(i))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevicePlan {
    pub realloc_objects: bool,
    pub realloc_motion_pass: bool,
    pub realloc_motion: bool,
    pub realloc_flags: bool,
    pub realloc_volume_step_size: bool,
    pub tag_flags_modified: bool,
    pub tag_objects_modified: bool,
    pub copy_objects: bool,
    pub copy_motion_pass: bool,
    pub copy_motion: bool,
    pub copy_flags: bool,
    pub tag_volume_indices: bool,
    pub freed: Vec<String>,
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

    /// Interactive motion: store current transform as previous step.
    pub fn update_interactive_motion(&mut self, scene: &mut Scene) {
        let mut update = false;
        for ob in &mut scene.objects {
            let use_motion = ob.use_motion();
            if ob.motion.is_empty() { ob.motion.resize(1, Transform::IDENTITY); }
            let changed = ob.motion[0] != ob.tfm;
            ob.motion[0] = ob.tfm;
            if changed { ob.motion_modified = true; }
            if use_motion && ob.motion_modified { update = true; }
        }
        if update {
            self.update_flags |= update_flags::TRANSFORM_MODIFIED;
        }
    }

    pub fn device_update_object_transform(
        &self, state: &mut UpdateObjectTransformState, ob: &mut Object,
        geom: &Geometry, update_all: bool,
        lightgroups: &BTreeMap<String, i32>) {
        let index = ob.index as usize;
        let mut flag = 0u32;
        let tfm = ob.tfm;
        let itfm = tfm.inverse();
        let particle_index = match ob.particle_system {
            Some(ps) => ob.particle_index
                + state.particle_offset.get(&ps).copied().unwrap_or(0),
            None => 0,
        };
        {
            let k = &mut state.objects[index];
            k.tfm = tfm;
            k.itfm = itfm;
            k.color = [ob.color.x, ob.color.y, ob.color.z];
            k.alpha = ob.alpha;
            k.pass_id = ob.pass_id as f32;
            k.random_number = ob.random_id as f32 * (1.0 / 0xffff_ffffu32 as f32);
            k.particle_index = particle_index;
            k.motion_offset = 0;
            k.position_offset = ATTR_STD_NOT_FOUND;
            k.ao_distance = ob.ao_distance;
            k.receiver_light_set = if ob.receiver_light_set >= LIGHT_LINK_SET_MAX {
                0
            } else { ob.receiver_light_set };
            k.light_set_membership = ob.light_set_membership;
            k.blocker_shadow_set = if ob.blocker_shadow_set >= LIGHT_LINK_SET_MAX {
                0
            } else { ob.blocker_shadow_set };
            k.shadow_set_membership = ob.shadow_set_membership;
        }
        if geom.use_motion_blur { state.have_motion = true; }
        if tfm.has_negative_scale() { flag |= sd_object::NEGATIVE_SCALE; }
        if geom.is_hair() || geom.is_pointcloud() {
            if geom.is_pointcloud() && geom.is_gsplat {
                let k = &mut state.objects[index];
                k.gsplat_scale_offset_and_flag = ATTR_STD_NOT_FOUND;
                k.gsplat_rotation_offset_and_flag = ATTR_STD_NOT_FOUND;
                k.gsplat_radiance_base_offset_and_flag = ATTR_STD_NOT_FOUND;
                k.gsplat_sh_rest_offset = ATTR_STD_NOT_FOUND;
            }
            if geom.has_vertex_motion { flag |= sd_object::HAS_VERTEX_MOTION; }
        } else if geom.is_volume() {
            if geom.has_volume_velocity && geom.volume_velocity_scale != 0.0 {
                flag |= sd_object::HAS_VOLUME_MOTION;
                state.objects[index].volume_velocity_scale =
                    geom.volume_velocity_scale;
            }
        } else if geom.is_mesh() {
            if geom.has_vertex_motion {
                flag |= sd_object::HAS_VERTEX_MOTION;
            } else if geom.has_corner_normals {
                flag |= sd_object::HAS_CORNER_NORMALS;
            }
        }

        match state.need_motion {
            MotionType::Pass | MotionType::PassInteractive => {
                ob.update_motion(state.need_motion);
                let (mut pre, mut post) = if ob.use_motion() {
                    (ob.motion[0], ob.motion[ob.motion.len() - 1])
                } else { (tfm, tfm) };
                if flag & sd_object::HAS_VERTEX_MOTION == 0 {
                    if ob.use_motion() {
                        pre = pre.mul(&itfm);
                        post = post.mul(&itfm);
                    } else {
                        pre = Transform::IDENTITY;
                        post = Transform::IDENTITY;
                    }
                }
                let offset = index * OBJECT_MOTION_PASS_SIZE;
                state.object_motion_pass[offset] = pre;
                state.object_motion_pass[offset + 1] = post;
            }
            MotionType::Blur => {
                if ob.use_motion() {
                    let motion_offset = state.motion_offset[index];
                    state.objects[index].motion_offset = motion_offset;
                    if ob.tfm_modified || ob.motion_modified || update_all {
                        for (i, step) in ob.motion.iter().enumerate() {
                            state.object_motion[motion_offset as usize + i] = *step;
                        }
                    }
                    flag |= sd_object::MOTION;
                    state.have_motion = true;
                }
            }
            MotionType::None => {}
        }

        let k = &mut state.objects[index];
        k.dupli_generated = [ob.dupli_generated.x, ob.dupli_generated.y,
                             ob.dupli_generated.z];
        k.dupli_uv = [ob.dupli_uv.x, ob.dupli_uv.y];
        k.num_geom_steps = geom.motion_steps;
        k.num_tfm_steps = ob.motion.len();
        k.numverts = object_num_motion_verts(geom);
        if geom.is_mesh() || geom.is_volume() {
            k.volume_density = object_volume_density(&tfm, geom);
            k.num_prims = geom.num_triangles;
            k.normal_offset = ATTR_STD_NOT_FOUND;
        }
        k.attribute_map_offset = 0;
        if ob.asset_name_modified || update_all {
            k.cryptomatte_object = hash_to_float(hash_string(&ob.name));
            k.cryptomatte_asset = hash_to_float(hash_string(&ob.asset_name));
        }
        k.shadow_terminator_shading_offset =
            1.0 / (1.0 - 0.5 * ob.shadow_terminator_shading_offset);
        k.shadow_terminator_geometry_offset =
            ob.shadow_terminator_geometry_offset;
        k.visibility = ob.visibility_for_tracing();
        k.primitive_type = geom.primitive_type;
        if ob.is_caustics_caster { flag |= sd_object::CAUSTICS_CASTER; }
        if ob.is_caustics_receiver { flag |= sd_object::CAUSTICS_RECEIVER; }
        if ob.use_holdout { flag |= sd_object::HOLDOUT_MASK; }
        state.object_flag[index] = flag;
        if geom.is_hair() { state.have_curves = true; }
        if geom.is_pointcloud() { state.have_points = true; }
        if geom.is_volume() { state.have_volumes = true; }
        state.objects[index].lightgroup = lightgroups
            .get(&ob.lightgroup).copied().unwrap_or(LIGHTGROUP_NONE);
    }

    pub fn device_update_prim_offsets(&self, scene: &Scene) -> Vec<u32> {
        let mut offsets = vec![0u32; scene.objects.len()];
        for ob in &scene.objects {
            let mut prim_offset = 0u32;
            if let Some(geom) = scene.geometry_of(ob) {
                prim_offset = if geom.is_hair() {
                    geom.curve_segment_offset
                } else {
                    geom.prim_offset
                };
            }
            offsets[ob.get_device_index() as usize] = prim_offset;
        }
        offsets
    }

    pub fn device_update_transforms(&self, scene: &mut Scene,
                                    update_all: bool)
        -> UpdateObjectTransformState {
        let mut state = UpdateObjectTransformState {
            need_motion: scene.need_motion,
            objects: vec![KernelObject::default(); scene.objects.len()],
            object_flag: vec![0; scene.objects.len()],
            ..Default::default()
        };
        match scene.need_motion {
            MotionType::Pass | MotionType::PassInteractive => {
                state.object_motion_pass = vec![
                    Transform::IDENTITY;
                    OBJECT_MOTION_PASS_SIZE * scene.objects.len()];
            }
            MotionType::Blur => {
                let mut offset = 0u32;
                for ob in &mut scene.objects {
                    state.motion_offset.push(offset);
                    ob.update_motion(MotionType::Blur);
                    offset += ob.motion.len() as u32;
                }
                state.object_motion = vec![Transform::IDENTITY; offset as usize];
            }
            MotionType::None => {}
        }
        let mut numparticles = 1i32;
        for (i, size) in scene.particle_system_sizes.iter().enumerate() {
            state.particle_offset.insert(i, numparticles);
            numparticles += *size as i32;
        }
        // Serial equivalent of the parallel_for with OBJECTS_PER_TASK grain.
        let lightgroups = scene.lightgroups.clone();
        for i in 0..scene.objects.len() {
            let geom = scene.geometry_of(&scene.objects[i])
                .cloned().unwrap_or_default();
            let mut ob = scene.objects[i].clone();
            self.device_update_object_transform(
                &mut state, &mut ob, &geom, update_all, &lightgroups);
            scene.objects[i] = ob;
        }
        scene.bvh_have_motion = state.have_motion;
        scene.bvh_have_curves = state.have_curves;
        scene.bvh_have_points = state.have_points;
        scene.bvh_have_volumes = state.have_volumes;
        state
    }

    pub fn device_update(&mut self, scene: &mut Scene) -> DevicePlan {
        let mut plan = DevicePlan::default();
        if !self.need_update() { return plan; }
        if self.update_flags
            & (update_flags::OBJECT_ADDED | update_flags::OBJECT_REMOVED) != 0 {
            plan.realloc_objects = true;
            plan.realloc_motion_pass = true;
            plan.realloc_motion = true;
            plan.realloc_flags = true;
            plan.realloc_volume_step_size = true;
            plan.tag_volume_indices = true;
        }
        if self.update_flags & update_flags::HOLDOUT_MODIFIED != 0 {
            plan.tag_flags_modified = true;
        }
        if self.update_flags & update_flags::PARTICLE_MODIFIED != 0 {
            plan.tag_objects_modified = true;
        }
        if scene.objects.is_empty() { return plan; }
        for (i, ob) in scene.objects.iter_mut().enumerate() {
            ob.index = i as i32;
            if ob.modified {
                plan.tag_objects_modified = true;
                plan.tag_flags_modified = true;
            }
        }
        for ob in &scene.objects {
            if let Some(geom) = scene.geometry_of(ob) {
                if geom.is_light() && geom.is_background_light {
                    scene.background_object_index = ob.index;
                }
            }
        }
        plan.copy_objects = true;
        for ob in &mut scene.objects { ob.modified = false; }
        plan
    }

    /// Flag pass; returns updated flags (also stored into `object_flag`).
    pub fn device_update_flags(&mut self, scene: &mut Scene,
                               object_flag: &mut [u32], bounds_valid: bool) {
        if !self.need_update() && !self.need_flags_update { return; }
        if bounds_valid {
            self.update_flags = update_flags::UPDATE_NONE;
            self.need_flags_update = false;
        }
        if scene.objects.is_empty() { return; }
        let volume_objects: Vec<usize> = if bounds_valid {
            scene.objects.iter().enumerate()
                .filter(|(_, ob)| scene.geometry_of(ob)
                    .map(|g| g.has_volume).unwrap_or(false))
                .map(|(i, _)| i).collect()
        } else { Vec::new() };
        let has_volume_objects = scene.objects.iter()
            .any(|ob| scene.geometry_of(ob).map(|g| g.has_volume).unwrap_or(false));
        for i in 0..scene.objects.len() {
            let (has_volume, has_voxel, has_corner) = scene
                .geometry_of(&scene.objects[i])
                .map(|g| (g.has_volume, g.has_voxel_attributes,
                          g.has_corner_normals))
                .unwrap_or((false, false, false));
            let idx = scene.objects[i].index as usize;
            if has_volume {
                object_flag[idx] |= sd_object::HAS_VOLUME;
                object_flag[idx] &= !sd_object::HAS_VOLUME_ATTRIBUTES;
                if has_voxel {
                    object_flag[idx] |= sd_object::HAS_VOLUME_ATTRIBUTES;
                }
            } else {
                object_flag[idx] &=
                    !(sd_object::HAS_VOLUME | sd_object::HAS_VOLUME_ATTRIBUTES);
            }
            if scene.objects[i].is_shadow_catcher {
                object_flag[idx] |= sd_object::SHADOW_CATCHER;
            } else {
                object_flag[idx] &= !sd_object::SHADOW_CATCHER;
            }
            if has_corner {
                object_flag[idx] |= sd_object::HAS_CORNER_NORMALS;
            } else {
                object_flag[idx] &= !sd_object::HAS_CORNER_NORMALS;
            }
            if bounds_valid {
                scene.objects[i].intersects_volume = false;
                for &v in &volume_objects {
                    if v == i { continue; }
                    if scene.objects[i].bounds.intersects(&scene.objects[v].bounds) {
                        object_flag[idx] |= sd_object::INTERSECTS_VOLUME;
                        scene.objects[i].intersects_volume = true;
                        break;
                    }
                }
            } else if has_volume_objects {
                object_flag[idx] |= sd_object::INTERSECTS_VOLUME;
            }
        }
    }

    pub fn device_free(&self, force_free: bool) -> DevicePlan {
        let _ = force_free;
        DevicePlan {
            freed: ["objects", "object_motion_pass", "object_motion",
                    "object_flag", "object_prim_offset"]
                .iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    /// Which objects get static transforms applied (single-user geometry
    /// without bssrdf/true displacement/subdivision; uniform scale for
    /// hair/pointcloud; never gsplats; not under object motion blur).
    pub fn apply_static_transforms(&self, scene: &mut Scene,
                                   object_flag: &mut [u32]) -> Vec<bool> {
        let need_motion = scene.need_motion;
        let motion_blur = need_motion == MotionType::Blur;
        let apply_to_motion = need_motion != MotionType::Pass
            && need_motion != MotionType::PassInteractive;
        let mut users: BTreeMap<usize, usize> = BTreeMap::new();
        for ob in &scene.objects {
            if let Some(g) = ob.geometry { *users.entry(g).or_insert(0) += 1; }
        }
        let mut applied = Vec::with_capacity(scene.objects.len());
        for i in 0..scene.objects.len() {
            let geom_idx = scene.objects[i].geometry;
            let geom = geom_idx.and_then(|g| scene.geometry.get(g).cloned())
                .unwrap_or_default();
            let mut apply = geom_idx.map(|g| users.get(&g).copied().unwrap_or(0) == 1)
                .unwrap_or(false)
                && !geom.has_surface_bssrdf && !geom.has_true_displacement;
            if geom.is_mesh() {
                apply = apply && geom.subdivision_none;
            } else if geom.is_hair() || geom.is_pointcloud() {
                apply = apply && scene.objects[i].tfm.is_uniform_scale().is_some();
            }
            if geom.is_pointcloud() {
                apply = apply && !geom.is_gsplat;
            }
            let mut did = false;
            if apply && !(motion_blur && scene.objects[i].use_motion()) {
                if !geom.transform_applied {
                    if let Some(g) = geom_idx {
                        let mut ob = scene.objects[i].clone();
                        let mut geometry = scene.geometry[g].clone();
                        ob.apply_transform(&mut geometry, apply_to_motion);
                        geometry.transform_applied = true;
                        scene.objects[i] = ob;
                        scene.geometry[g] = geometry;
                    }
                }
                object_flag[i] |= sd_object::TRANSFORM_APPLIED;
                did = true;
            }
            applied.push(did);
        }
        applied
    }

    /// Tagging returns cross-manager notifications.
    pub fn tag_update(&mut self, flag: u32) -> TagNotifications {
        self.update_flags |= flag;
        let mut notes = TagNotifications {
            light_manager_object_manager: true,
            ..Default::default()
        };
        if flag & update_flags::GEOMETRY_MANAGER == 0 {
            notes.geometry_manager = true;
            if flag & (update_flags::OBJECT_ADDED
                | update_flags::OBJECT_REMOVED) != 0 {
                notes.geometry_added_removed = true;
            }
            if flag & update_flags::TRANSFORM_MODIFIED != 0 {
                notes.geometry_transform_modified = true;
            }
            if flag & update_flags::VISIBILITY_MODIFIED != 0 {
                notes.geometry_visibility_modified = true;
            }
        }
        if flag & (update_flags::OBJECT_ADDED | update_flags::OBJECT_REMOVED
            | update_flags::OBJECT_MODIFIED) != 0 {
            notes.integrator_object_manager = true;
        }
        if flag & update_flags::OBJECT_REMOVED != 0 {
            notes.camera_need_flags_update = true;
        }
        notes
    }

    pub fn get_cryptomatte_objects(&self, scene: &Scene) -> String {
        cryptomatte_manifest(scene.objects.iter().map(|o| o.name.as_str()))
    }
    pub fn get_cryptomatte_assets(&self, scene: &Scene) -> String {
        cryptomatte_manifest(scene.objects.iter().map(|o| o.asset_name.as_str()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagNotifications {
    pub geometry_manager: bool,
    pub geometry_added_removed: bool,
    pub geometry_transform_modified: bool,
    pub geometry_visibility_modified: bool,
    pub light_manager_object_manager: bool,
    pub integrator_object_manager: bool,
    pub camera_need_flags_update: bool,
}

pub fn cryptomatte_manifest<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut seen = BTreeSet::new();
    let mut manifest = String::from("{");
    for name in names {
        if !seen.insert(name.to_string()) { continue; }
        manifest.push_str(&format!("\"{}\":\"{:08x}\",", name, hash_string(name)));
    }
    // Upstream replaces the trailing comma (or the '{' when empty).
    manifest.pop();
    manifest.push('}');
    manifest
}

/// Encode gsplat attribute offset + motion flag; returns true on change.
pub fn update_gsplat_offset_and_flag(offset: i32, has_motion: bool,
                                     slot: &mut i32) -> bool {
    debug_assert!(offset != ATTR_STD_NOT_FOUND);
    debug_assert!(offset > -(1 << 30) && offset < (1 << 30));
    let encoded = (offset << 1) | i32::from(has_motion);
    if *slot == encoded { return false; }
    *slot = encoded;
    true
}
pub fn update_gsplat_offset(offset: i32, slot: &mut i32) -> bool {
    if *slot == offset { return false; }
    *slot = offset;
    true
}

/// Geom-offset refresh plan per object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeomOffsets {
    pub attribute_map_offset: usize,
    pub position_offset: i32,
    pub normal_offset: i32,
    pub numverts: i32,
}
pub fn device_update_geom_offsets(scene: &Scene,
                                  found_offsets: &BTreeMap<(usize, &str), i32>)
    -> Vec<GeomOffsets> {
    scene.objects.iter().map(|ob| {
        let geom = scene.geometry_of(ob).cloned().unwrap_or_default();
        let attr_map_offset = if ob.attr_map_offset == 0 {
            geom.attr_map_offset
        } else {
            ob.attr_map_offset
        };
        let lookup = |name: &'static str| found_offsets
            .get(&(attr_map_offset, name)).copied()
            .unwrap_or(ATTR_STD_NOT_FOUND);
        let mut out = GeomOffsets {
            attribute_map_offset: attr_map_offset,
            position_offset: ATTR_STD_NOT_FOUND,
            normal_offset: ATTR_STD_NOT_FOUND,
            numverts: object_num_motion_verts(&geom),
        };
        if geom.is_mesh() || geom.is_volume() {
            out.position_offset = lookup("position");
            out.normal_offset = lookup("corner_normal");
            if out.normal_offset == ATTR_STD_NOT_FOUND {
                out.normal_offset = lookup("vertex_normal");
            }
        } else if geom.is_hair() || geom.is_pointcloud() {
            out.position_offset = lookup("position");
        }
        out
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene_with_object() -> Scene {
        let mut geom = Geometry::default();
        geom.bounds = BoundBox::new(Float3::new(-1.0, -1.0, -1.0),
                                    Float3::new(1.0, 1.0, 1.0));
        geom.num_verts = 8;
        geom.num_triangles = 12;
        let mut ob = Object::new();
        ob.name = "Cube".into();
        ob.geometry = Some(0);
        ob.index = 0;
        Scene { objects: vec![ob], geometry: vec![geom], ..Default::default() }
    }
    #[test]
    fn update_motion_rules() {
        let mut ob = Object::new();
        ob.tfm = Transform::translation(1.0, 0.0, 0.0);
        ob.motion = vec![Transform::EMPTY, ob.tfm, Transform::translation(2.0, 0.0, 0.0)];
        ob.update_motion(MotionType::Blur);
        assert_eq!(ob.motion[0], ob.tfm);
        // No actual motion clears the array.
        ob.motion = vec![ob.tfm, ob.tfm];
        ob.update_motion(MotionType::Blur);
        assert!(ob.motion.is_empty());
        // Hide on missing motion, except interactive pass.
        ob.hide_on_missing_motion = true;
        ob.motion = vec![Transform::EMPTY, ob.tfm];
        ob.update_motion(MotionType::PassInteractive);
        assert_eq!(ob.motion.len(), 2);
        ob.motion = vec![Transform::EMPTY, ob.tfm];
        ob.update_motion(MotionType::Blur);
        assert_eq!(ob.tfm, Transform::EMPTY);
        assert!(ob.motion.is_empty());
    }
    #[test]
    fn bounds_traceable_and_light() {
        let mut scene = scene_with_object();
        let geom = scene.geometry[0].clone();
        scene.objects[0].tfm = Transform::translation(10.0, 0.0, 0.0);
        scene.objects[0].compute_bounds(&geom, false);
        assert_eq!(scene.objects[0].bounds.min.x, 9.0);
        assert!(scene.objects[0].is_traceable(&geom));
        assert!(!scene.objects[0].usable_as_light(&geom));
        let mut emissive = geom.clone();
        emissive.shaders.push(ShaderFacts {
            emission_sampling_none: false, ..Default::default() });
        assert!(scene.objects[0].usable_as_light(&emissive));
    }
    #[test]
    fn volume_step_size() {
        let mut scene = scene_with_object();
        scene.objects[0].bounds = BoundBox::new(
            Float3::default(), Float3::new(10.0, 10.0, 10.0));
        let mut geom = scene.geometry[0].clone();
        assert_eq!(scene.objects[0].compute_volume_step_size(&geom, &[]), f32::MAX);
        geom.has_volume = true;
        geom.shaders.push(ShaderFacts {
            has_volume: true, volume_step_rate: 0.5,
            has_volume_spatial_varying: true, ..Default::default() });
        // Fallback: 0.1 * average size (10) * rate 0.5 = 0.5.
        assert_eq!(scene.objects[0].compute_volume_step_size(&geom, &[]), 0.5);
    }
    #[test]
    fn packing_and_flags() {
        let mut scene = scene_with_object();
        scene.objects[0].random_id = 0xffff_ffff;
        scene.objects[0].receiver_light_set = 100;
        scene.objects[0].use_holdout = true;
        scene.lightgroups.insert(String::new(), 3);
        let mgr = ObjectManager::new();
        let state = mgr.device_update_transforms(&mut scene, true);
        let k = state.objects[0];
        assert_eq!(k.random_number, 1.0);
        assert_eq!(k.receiver_light_set, 0);
        assert_eq!(k.num_prims, 12);
        assert_eq!(k.lightgroup, 3);
        assert!(state.object_flag[0] & sd_object::HOLDOUT_MASK != 0);
        assert_eq!(k.shadow_terminator_shading_offset, 1.0);
    }
    #[test]
    fn motion_pass_identity_without_motion() {
        let mut scene = scene_with_object();
        scene.need_motion = MotionType::Pass;
        scene.objects[0].tfm = Transform::translation(5.0, 0.0, 0.0);
        let mgr = ObjectManager::new();
        let state = mgr.device_update_transforms(&mut scene, false);
        assert_eq!(state.object_motion_pass[0], Transform::IDENTITY);
        assert_eq!(state.object_motion_pass[1], Transform::IDENTITY);
    }
    #[test]
    fn cryptomatte_manifest_format() {
        let mut scene = scene_with_object();
        scene.objects.push(scene.objects[0].clone());
        let mgr = ObjectManager::new();
        let manifest = mgr.get_cryptomatte_objects(&scene);
        assert!(manifest.starts_with("{\"Cube\":\""));
        assert!(manifest.ends_with("\"}"));
        assert_eq!(manifest.matches("Cube").count(), 1);
    }
    #[test]
    fn gsplat_offset_encoding() {
        let mut slot = 0;
        assert!(update_gsplat_offset_and_flag(10, true, &mut slot));
        assert_eq!(slot, 21);
        assert!(!update_gsplat_offset_and_flag(10, true, &mut slot));
    }
    #[test]
    fn tag_notifications() {
        let mut mgr = ObjectManager::new();
        let notes = mgr.tag_update(update_flags::OBJECT_REMOVED);
        assert!(notes.geometry_added_removed);
        assert!(notes.integrator_object_manager);
        assert!(notes.camera_need_flags_update);
        let notes2 = mgr.tag_update(update_flags::GEOMETRY_MANAGER);
        assert!(!notes2.geometry_manager);
    }
}
