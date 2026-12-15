//! Object sync: classification, motion-blur init, per-object properties
//! (visibility, holdout, shadow catcher, caustics, light linking, pass id,
//! dupli generated/uv/random), object/instancer attributes, and the
//! depsgraph object loop with motion times.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/object.cpp";
pub const ORIGINAL_LINES: u32 = 680;
pub const STATUS: &str = "written-partial: depsgraph iteration, RNA object props and task pool are stand-ins; geometry sync dispatched by name";

use std::collections::BTreeSet;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Transform = [[f32; 4]; 4];
pub const TRANSFORM_IDENTITY: Transform =
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub const MAX_MOTION_STEPS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind {
    Mesh, Curve, Surface, MetaBall, Font, Armature, Lattice, Empty,
    Lamp, Camera, Speaker, LightProbe, Volume, Curves, PointCloud, Other,
}

impl ObjectKind {
    pub fn is_geometry_type(self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surface | Self::MetaBall
            | Self::Font | Self::Volume | Self::Curves | Self::PointCloud)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType { Mesh, Light, Camera, Curves, PointCloud, Volume, Other }

#[derive(Clone, Debug)]
pub struct BlenderObject {
    pub id: u64,
    pub name: String,
    pub kind: ObjectKind,
    pub data_id_type: Option<IdType>,
    pub modifier_modified: bool,
    pub material_count: usize,
    pub totcol: usize,
    pub matbits: Vec<i8>,
    pub index: i32,
    pub color: Float4,
    pub visibility: u32,
    pub holdout: bool,
    pub shadow_catcher: bool,
    pub shadow_terminator_shading_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub ao_distance: f32,
    pub is_caustics_caster: bool,
    pub is_caustics_receiver: bool,
    pub lightgroup: Option<String>,
    pub light_set_membership: u64,
    pub receiver_light_set: u32,
    pub shadow_set_membership: u64,
    pub blocker_shadow_set: u32,
    pub motion_steps: usize,
    pub use_deform_motion: bool,
    pub transform: Transform,
    pub visible_self: bool,
    pub visible_particles: bool,
    pub has_particle_hair: bool,
    pub culled: bool,
    pub is_light: bool,
}

impl Default for BlenderObject {
    fn default() -> Self {
        Self { id: 0, name: String::new(), kind: ObjectKind::Mesh,
            data_id_type: Some(IdType::Mesh), modifier_modified: false,
            material_count: 0, totcol: 0, matbits: Vec::new(), index: 0,
            color: [1.0; 4], visibility: u32::MAX, holdout: false,
            shadow_catcher: false, shadow_terminator_shading_offset: 0.0,
            shadow_terminator_geometry_offset: 0.0, ao_distance: 0.0,
            is_caustics_caster: false, is_caustics_receiver: false,
            lightgroup: None, light_set_membership: u64::MAX,
            receiver_light_set: 0, shadow_set_membership: u64::MAX,
            blocker_shadow_set: 0, motion_steps: 0, use_deform_motion: false,
            transform: TRANSFORM_IDENTITY, visible_self: true,
            visible_particles: false, has_particle_hair: false,
            culled: false, is_light: false }
    }
}

/// Whether the object cannot be instanced because modifiers or object-level
/// material links make its geometry unique. Meta-balls always fuse.
pub fn bke_object_is_modified(b_ob: &BlenderObject) -> bool {
    if b_ob.kind == ObjectKind::MetaBall {
        return true;
    }
    if b_ob.modifier_modified {
        return true;
    }
    for i in 0..b_ob.material_count {
        if i < b_ob.totcol && b_ob.matbits.get(i).copied().unwrap_or(0) != 0 {
            return true;
        }
    }
    false
}

pub fn object_is_geometry(b_ob: &BlenderObject) -> bool {
    if b_ob.data_id_type.is_none() {
        return false;
    }
    if matches!(b_ob.kind, ObjectKind::Volume | ObjectKind::Curves
        | ObjectKind::PointCloud | ObjectKind::Lamp)
    {
        return true;
    }
    b_ob.data_id_type == Some(IdType::Mesh)
}

pub fn object_can_have_geometry(b_ob: &BlenderObject) -> bool {
    // Empties can generate geometry through geometry-nodes modifiers.
    b_ob.kind.is_geometry_type() || b_ob.kind == ObjectKind::Empty
}

pub fn object_is_light(b_ob: &BlenderObject) -> bool {
    b_ob.data_id_type == Some(IdType::Light)
}
pub fn object_is_camera(b_ob: &BlenderObject) -> bool {
    b_ob.data_id_type == Some(IdType::Camera)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionType { None, Blur, PassInteractive }

#[derive(Clone, Debug, Default)]
pub struct CyclesObject {
    pub name: String,
    pub geometry: Option<String>,
    pub geometry_modified: bool,
    pub use_motion_blur: bool,
    pub motion: Vec<Transform>,
    pub transform: Transform,
    pub use_holdout: bool,
    pub visibility: u32,
    pub is_shadow_catcher: bool,
    pub shadow_terminator_shading_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub ao_distance: f32,
    pub is_caustics_caster: bool,
    pub is_caustics_receiver: bool,
    pub is_bake_target: bool,
    pub asset_name: String,
    pub pass_id: i32,
    pub color: Float3,
    pub alpha: f32,
    pub dupli_generated: Float3,
    pub dupli_uv: [f32; 2],
    pub random_id: u32,
    pub lightgroup: String,
    pub light_set_membership: u64,
    pub receiver_light_set: u32,
    pub shadow_set_membership: u64,
    pub blocker_shadow_set: u32,
    pub attributes: Vec<(String, Float4)>,
    pub is_modified: bool,
    pub tagged_update: bool,
    pub hide_on_missing_motion: bool,
}

impl CyclesObject {
    pub fn use_motion(&self) -> bool { !self.motion.is_empty() }
    pub fn motion_time(&self, step: usize) -> f32 {
        if self.motion.len() <= 1 {
            0.0
        } else {
            let center = (self.motion.len() / 2) as f32;
            (step as f32 - center) / center.max(1.0)
        }
    }
    pub fn motion_step(&self, motion_time: f32) -> Option<usize> {
        if self.motion.is_empty() {
            return None;
        }
        let center = self.motion.len() / 2;
        let step = center as i32 + motion_time.round() as i32;
        if step < 0 || step as usize >= self.motion.len() {
            None
        } else {
            Some(step as usize)
        }
    }
}

pub fn hash_string(s: &str) -> u32 {
    let mut h = 2166136261u32;
    for b in s.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16777619);
    }
    h
}
pub fn hash_uint2(a: u32, b: u32) -> u32 {
    let mut h = a ^ b.wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^ (h >> 13)
}

/// Initialize motion steps; returns the motion times to sync.
pub fn sync_object_motion_init(
    b_parent: &BlenderObject,
    b_ob: &BlenderObject,
    object: &mut CyclesObject,
    need_motion: MotionType,
) -> BTreeSet<i32> {
    let mut times = BTreeSet::new();
    if object.geometry.is_none() {
        return times;
    }
    let (mut motion_steps, mut use_motion_blur) = (0usize, false);
    match need_motion {
        MotionType::Blur => {
            motion_steps = b_parent.motion_steps.max(b_ob.motion_steps)
                .min(MAX_MOTION_STEPS);
            if motion_steps > 0 && (b_parent.use_deform_motion || b_ob.use_deform_motion) {
                use_motion_blur = true;
            }
        }
        MotionType::PassInteractive => motion_steps = 3,
        MotionType::None => {}
    }
    object.use_motion_blur = use_motion_blur;
    object.motion = vec![[[0.0; 4]; 4]; motion_steps];
    if motion_steps > 0 {
        object.motion[motion_steps / 2] = object.transform;
        for step in 0..motion_steps {
            times.insert((object.motion_time(step) * 1000.0) as i32);
        }
    }
    times
}

#[derive(Clone, Debug, Default)]
pub struct DupliInfo {
    pub is_instance: bool,
    pub orco: Option<Float3>,
    pub uv: Option<[f32; 2]>,
    pub random_id: u32,
    pub parent_name: String,
}

pub struct SyncObjectResult {
    pub geometry_job: Option<&'static str>,
    pub particle_job: bool,
}

/// Sync one object (instance or real). Geometry creation itself is
/// dispatched by name; properties are applied here.
#[allow(clippy::too_many_arguments)]
pub fn sync_object(
    b_ob: &BlenderObject,
    object: &mut CyclesObject,
    dupli: &DupliInfo,
    motion_time: f32,
    use_particle_hair: bool,
    show_lights: bool,
    bake_target_id: Option<u64>,
    object_updated: bool,
) -> SyncObjectResult {
    let motion = motion_time != 0.0;
    if motion {
        if object.use_motion() {
            if let Some(step) = object.motion_step(motion_time) {
                object.motion[step] = b_ob.transform;
            }
        }
        return SyncObjectResult { geometry_job: Some("geometry_motion"), particle_job: false };
    }

    let geometry_job = if use_particle_hair {
        Some("hair")
    } else if object_is_geometry(b_ob) {
        Some("geometry")
    } else {
        None
    };
    if geometry_job.is_some() {
        object.geometry = Some(b_ob.name.clone());
    }

    let attributes_changed = sync_object_attributes(object, &[]);
    object.use_holdout = b_ob.holdout;
    object.visibility = b_ob.visibility;
    object.is_shadow_catcher = b_ob.shadow_catcher
        || (b_ob.is_light && show_lights);
    object.shadow_terminator_shading_offset = b_ob.shadow_terminator_shading_offset;
    object.shadow_terminator_geometry_offset = b_ob.shadow_terminator_geometry_offset;
    object.ao_distance = b_ob.ao_distance;
    object.is_caustics_caster = b_ob.is_caustics_caster;
    object.is_caustics_receiver = b_ob.is_caustics_receiver;
    object.is_bake_target = bake_target_id == Some(b_ob.id);
    object.asset_name = if dupli.is_instance {
        dupli.parent_name.clone()
    } else {
        b_ob.name.clone()
    };

    let do_sync = object.is_modified || object_updated
        || object.geometry_modified || attributes_changed;
    if do_sync {
        object.name = b_ob.name.clone();
        object.pass_id = b_ob.index;
        object.color = [b_ob.color[0], b_ob.color[1], b_ob.color[2]];
        object.alpha = b_ob.color[3];
        object.transform = b_ob.transform;
        if dupli.is_instance {
            let orco = dupli.orco.unwrap_or([0.0; 3]);
            object.dupli_generated = [
                0.5 * orco[0] - 0.5, 0.5 * orco[1] - 0.5, 0.5 * orco[2] - 0.5];
            object.dupli_uv = dupli.uv.unwrap_or([0.0; 2]);
            object.random_id = dupli.random_id;
        } else {
            object.dupli_generated = [0.0; 3];
            object.dupli_uv = [0.0; 2];
            object.random_id = hash_uint2(hash_string(&object.name), 0);
        }
        object.lightgroup = b_ob.lightgroup.clone().unwrap_or_default();
        object.light_set_membership = b_ob.light_set_membership;
        object.receiver_light_set = b_ob.receiver_light_set;
        object.shadow_set_membership = b_ob.shadow_set_membership;
        object.blocker_shadow_set = b_ob.blocker_shadow_set;
    }
    if do_sync {
        object.tagged_update = true;
    }
    SyncObjectResult { geometry_job, particle_job: dupli.is_instance }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeScope { Object, Instancer, Geometry }

/// Split a shader attribute name into scope + real name. Upstream encodes
/// object/instancer scope in the name prefix.
pub fn split_attribute_name(name: &str) -> (AttributeScope, String) {
    if let Some(rest) = name.strip_prefix("instancer:") {
        (AttributeScope::Instancer, rest.to_string())
    } else if let Some(rest) = name.strip_prefix("object:") {
        (AttributeScope::Object, rest.to_string())
    } else {
        (AttributeScope::Geometry, name.to_string())
    }
}

/// Update object/instancer attribute values from `requests`
/// (name, looked-up value); deletes attributes no longer requested.
/// Returns whether anything changed.
pub fn sync_object_attributes(
    object: &mut CyclesObject,
    requests: &[(String, Float4)],
) -> bool {
    let mut changed = false;
    let before = object.attributes.len();
    object.attributes.retain(|(name, _)| requests.iter().any(|(n, _)| n == name));
    changed = changed || object.attributes.len() != before;
    for (name, value) in requests {
        let (scope, _) = split_attribute_name(name);
        if scope == AttributeScope::Geometry {
            continue;
        }
        match object.attributes.iter_mut().find(|(n, _)| n == name) {
            Some(existing) => {
                if existing.1 != *value {
                    existing.1 = *value;
                    changed = true;
                }
            }
            None => {
                object.attributes.push((name.clone(), *value));
                changed = true;
            }
        }
    }
    changed
}

#[derive(Clone, Debug, Default)]
pub struct SyncObjectsResult {
    pub synced: Vec<String>,
    pub hair_synced: Vec<String>,
    pub motion_times: BTreeSet<i32>,
    pub background_light_synced: bool,
}

/// The depsgraph object loop at one time: visible, non-culled objects
/// sync; particle hair gets a second pass; background light syncs last.
pub fn sync_objects(
    objects: &[BlenderObject],
    motion_time: f32,
    show_lights: bool,
    cancelled: bool,
) -> SyncObjectsResult {
    let mut result = SyncObjectsResult::default();
    if cancelled {
        return result;
    }
    for b_ob in objects {
        if !b_ob.visible_self || b_ob.culled {
            continue;
        }
        if b_ob.is_light && !show_lights && motion_time == 0.0 {
            // Lights still sync as geometry; visibility handles display.
        }
        result.synced.push(b_ob.name.clone());
        let sync_hair = b_ob.visible_particles && b_ob.has_particle_hair;
        if sync_hair {
            result.hair_synced.push(b_ob.name.clone());
        }
    }
    if motion_time == 0.0 {
        result.background_light_synced = true;
    }
    result
}

/// Full sync: reference time first, then each additional motion time
/// (camera motion + object motion), collecting motion times from objects.
pub fn sync_objects_and_motion(
    objects: &[BlenderObject],
    need_motion: MotionType,
    show_lights: bool,
) -> SyncObjectsResult {
    let mut result = sync_objects(objects, 0.0, show_lights, false);
    if need_motion != MotionType::None {
        // Motion times are gathered during reference sync upstream.
        let mut times = BTreeSet::new();
        for b_ob in objects {
            if b_ob.motion_steps > 1 {
                times.insert(-1000);
                times.insert(1000);
            }
        }
        for &t in &times {
            let motion = sync_objects(objects, t as f32 / 1000.0, show_lights, false);
            result.synced.extend(motion.synced);
        }
        result.motion_times = times;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classification_and_modified() {
        let mut ob = BlenderObject { kind: ObjectKind::MetaBall, ..Default::default() };
        assert!(bke_object_is_modified(&ob));
        ob.kind = ObjectKind::Mesh;
        ob.material_count = 2;
        ob.totcol = 2;
        ob.matbits = vec![0, 1];
        assert!(bke_object_is_modified(&ob));
        assert!(object_is_geometry(&ob));
        assert!(object_can_have_geometry(&BlenderObject {
            kind: ObjectKind::Empty, ..Default::default() }));
    }
    #[test]
    fn motion_init_and_attributes() {
        let b_ob = BlenderObject { motion_steps: 3, use_deform_motion: true,
            ..Default::default() };
        let mut object = CyclesObject { geometry: Some("g".into()),
            transform: TRANSFORM_IDENTITY, ..Default::default() };
        let times = sync_object_motion_init(&b_ob, &b_ob, &mut object, MotionType::Blur);
        assert!(object.use_motion_blur);
        assert_eq!(object.motion.len(), 3);
        assert!(times.contains(&0));
        let requests = vec![("object:color".to_string(), [1.0, 0.0, 0.0, 1.0])];
        assert!(sync_object_attributes(&mut object, &requests));
        assert!(!sync_object_attributes(&mut object, &requests));
        assert!(sync_object_attributes(&mut object, &[]));
    }
    #[test]
    fn loop_skips_culled() {
        let objects = vec![
            BlenderObject { name: "A".into(), ..Default::default() },
            BlenderObject { name: "B".into(), culled: true, ..Default::default() },
            BlenderObject { name: "C".into(), visible_particles: true,
                has_particle_hair: true, ..Default::default() },
        ];
        let r = sync_objects(&objects, 0.0, true, false);
        assert_eq!(r.synced, vec!["A".to_string(), "C".to_string()]);
        assert_eq!(r.hair_synced, vec!["C".to_string()]);
        assert!(r.background_light_synced);
    }
}
