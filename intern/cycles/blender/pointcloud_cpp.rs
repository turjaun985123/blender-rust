//! Point-cloud sync: positions/radius, generic point attributes, velocity
//! motion, and Gaussian-splat attributes (radiance, scale, rotation,
//! spherical-harmonics rest coefficients) including their motion steps.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/pointcloud.cpp";
pub const ORIGINAL_LINES: u32 = 495;
pub const STATUS: &str = "written-partial: BKE pointcloud attributes/implicit sharing are stand-ins; packed SH layout simplified";

use std::collections::BTreeMap;

pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];

#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Floats(Vec<f32>),
    Float2s(Vec<[f32; 2]>),
    Vectors(Vec<Float3>),
    Float4s(Vec<Float4>),
    Quaternions(Vec<Float4>),
    /// Packed SH rest coefficients, flattened per point.
    ShRest(Vec<Float3>),
}

impl AttributeData {
    pub fn len(&self) -> usize {
        match self {
            Self::Floats(v) => v.len(),
            Self::Float2s(v) => v.len(),
            Self::Vectors(v) => v.len(),
            Self::Float4s(v) => v.len(),
            Self::Quaternions(v) => v.len(),
            Self::ShRest(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[derive(Clone, Debug, Default)]
pub struct Attribute {
    pub data: Option<AttributeData>,
    pub motion: Vec<Option<AttributeData>>,
}
impl Attribute {
    pub fn has_motion(&self) -> bool { !self.motion.is_empty() }
    pub fn add_motion(&mut self, steps: usize) {
        if self.motion.is_empty() {
            self.motion = vec![None; steps];
        }
    }
    pub fn remove_motion(&mut self) { self.motion.clear(); }
    pub fn set_motion_step(&mut self, step: usize, data: AttributeData) {
        if self.motion.len() <= step {
            self.motion.resize_with(step + 1, || None);
        }
        self.motion[step] = Some(data);
    }
}

pub const ATTR_POSITION: &str = "position";
pub const ATTR_RADIUS: &str = "radius";
pub const ATTR_POINT_RANDOM: &str = "point_random";
pub const ATTR_GSPLAT_RADIANCE_BASE: &str = "gsplat_radiance_base";
pub const ATTR_GSPLAT_SCALE: &str = "gsplat_scale";
pub const ATTR_GSPLAT_ROTATION: &str = "gsplat_rotation";
pub const ATTR_GSPLAT_SH_REST: &str = "gsplat_sh_rest";
pub const SH_REST_MAX_COEFFICIENTS: usize = 15;
pub const DEFAULT_RADIUS: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderAs { Points, Gsplats }

#[derive(Clone, Debug, Default)]
pub struct PointCloud {
    pub attributes: BTreeMap<String, Attribute>,
    pub num_points: usize,
    pub shader: Vec<i32>,
    pub motion_steps: usize,
    pub render_as: Option<RenderAs>,
    pub position_modified: bool,
    pub radius_modified: bool,
    pub tagged_update: bool,
}

impl PointCloud {
    pub fn resize(&mut self, num_points: usize) {
        self.num_points = num_points;
        self.shader = vec![0; num_points];
    }
    pub fn set_motion_steps(&mut self, steps: usize) { self.motion_steps = steps; }
    pub fn positions(&self) -> Option<&Vec<Float3>> {
        match self.attributes.get(ATTR_POSITION).and_then(|a| a.data.as_ref()) {
            Some(AttributeData::Vectors(v)) => Some(v),
            _ => None,
        }
    }
    pub fn radii(&self) -> Option<&Vec<f32>> {
        match self.attributes.get(ATTR_RADIUS).and_then(|a| a.data.as_ref()) {
            Some(AttributeData::Floats(v)) => Some(v),
            _ => None,
        }
    }
    fn set_attr(&mut self, name: &str, data: AttributeData) {
        self.attributes.entry(name.to_string()).or_default().data = Some(data);
    }
    /// Fill any missing gsplat attributes with defaults upstream creates.
    pub fn create_missing_gsplat_attributes(&mut self) {
        let n = self.num_points;
        if !self.attributes.contains_key(ATTR_GSPLAT_RADIANCE_BASE) {
            self.set_attr(ATTR_GSPLAT_RADIANCE_BASE,
                AttributeData::Float4s(vec![[0.0, 0.0, 0.0, 1.0]; n]));
        }
        if !self.attributes.contains_key(ATTR_GSPLAT_SCALE) {
            self.set_attr(ATTR_GSPLAT_SCALE,
                AttributeData::Vectors(vec![[1.0, 1.0, 1.0]; n]));
        }
        if !self.attributes.contains_key(ATTR_GSPLAT_ROTATION) {
            self.set_attr(ATTR_GSPLAT_ROTATION,
                AttributeData::Quaternions(vec![[1.0, 0.0, 0.0, 0.0]; n]));
        }
    }
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        let names: Vec<String> = self.attributes.keys().cloned().collect();
        for name in names {
            let attr = self.attributes.get_mut(&name).unwrap();
            if attr.has_motion() {
                if let Some(center) = attr.data.clone() {
                    attr.set_motion_step(motion_step + 1, center);
                }
            }
        }
    }
}

/// Blender-side point attributes by name.
#[derive(Clone, Debug, Default)]
pub struct BlenderPointCloud {
    pub positions: Vec<Float3>,
    pub radius: Option<Vec<f32>>,
    pub is_gsplat: bool,
    pub attributes: BTreeMap<String, AttributeData>,
    pub velocity: Option<Vec<Float3>>,
}

fn hash_random(index: usize) -> f32 {
    let mut h = (index as u32).wrapping_mul(0x9e37_79b9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0x00ff_ffff) as f32 / 0x0100_0000 as f32
}

/// Velocity motion: 3 steps, center +/- velocity * motion scale.
pub fn attr_create_motion_from_velocity(
    pointcloud: &mut PointCloud,
    velocity: &[Float3],
    motion_scale: f32,
) {
    let num_points = pointcloud.num_points;
    pointcloud.set_motion_steps(3);
    let positions = pointcloud.positions().cloned().unwrap_or_default();
    let radii = pointcloud.radii().cloned().unwrap_or_default();
    for (step, relative_time) in [(0usize, -1.0f32), (2usize, 1.0f32)] {
        let mut mpos = Vec::with_capacity(num_points);
        for i in 0..num_points {
            let p = positions.get(i).copied().unwrap_or([0.0; 3]);
            let v = velocity.get(i).copied().unwrap_or([0.0; 3]);
            let s = relative_time * motion_scale;
            mpos.push([p[0] + v[0] * s, p[1] + v[1] * s, p[2] + v[2] * s]);
        }
        let attr = pointcloud.attributes.entry(ATTR_POSITION.into()).or_default();
        attr.add_motion(3);
        attr.set_motion_step(step, AttributeData::Vectors(mpos));
        let attr = pointcloud.attributes.entry(ATTR_RADIUS.into()).or_default();
        attr.add_motion(3);
        attr.set_motion_step(step, AttributeData::Floats(radii.clone()));
    }
}

/// Copy generic point attributes, skipping ones already present and
/// turning `velocity` into motion when needed. Single-value attributes
/// upstream become mesh-element constants; here a 1-element source is
/// kept as-is and marked by its length.
pub fn copy_attributes(
    pointcloud: &mut PointCloud,
    b_pointcloud: &BlenderPointCloud,
    need_motion: bool,
    motion_scale: f32,
) {
    if b_pointcloud.positions.is_empty() && b_pointcloud.attributes.is_empty() {
        return;
    }
    if need_motion {
        if let Some(velocity) = &b_pointcloud.velocity {
            attr_create_motion_from_velocity(pointcloud, velocity, motion_scale);
        }
    }
    for (name, data) in &b_pointcloud.attributes {
        if name == "velocity" || pointcloud.attributes.contains_key(name) {
            continue;
        }
        pointcloud.set_attr(name, data.clone());
    }
}

pub fn export_pointcloud_gsplat_attributes(
    pointcloud: &mut PointCloud,
    b_attributes: &BTreeMap<String, AttributeData>,
) {
    let num_points = pointcloud.num_points;
    if let Some(data) = b_attributes.get("radiance:base") {
        pointcloud.set_attr(ATTR_GSPLAT_RADIANCE_BASE, data.clone());
    }
    if let Some(data) = b_attributes.get("scale") {
        pointcloud.set_attr(ATTR_GSPLAT_SCALE, data.clone());
    }
    if let Some(data) = b_attributes.get("rotation") {
        pointcloud.set_attr(ATTR_GSPLAT_ROTATION, data.clone());
    }
    // Spherical-harmonics rest coefficients radiance:sh_0..sh_14.
    let mut readers: Vec<&Vec<Float3>> = Vec::new();
    for i in 0..SH_REST_MAX_COEFFICIENTS {
        match b_attributes.get(&format!("radiance:sh_{i}")) {
            Some(AttributeData::Vectors(v)) => readers.push(v),
            _ => break,
        }
    }
    if !readers.is_empty() {
        let mut packed = Vec::with_capacity(num_points * readers.len());
        for point in 0..num_points {
            for reader in &readers {
                packed.push(reader.get(point).copied().unwrap_or([0.0; 3]));
            }
        }
        pointcloud.set_attr(ATTR_GSPLAT_SH_REST, AttributeData::ShRest(packed));
    }
    pointcloud.create_missing_gsplat_attributes();
}

fn motion_gsplat_step(
    pointcloud: &mut PointCloud,
    attr_name: &str,
    b_name: &str,
    b_attributes: &BTreeMap<String, AttributeData>,
    attr_step: usize,
) {
    let data = b_attributes.get(b_name).cloned().or_else(|| {
        pointcloud.attributes.get(attr_name).and_then(|a| a.data.clone())
    });
    if let Some(data) = data {
        let attr = pointcloud.attributes.entry(attr_name.into()).or_default();
        attr.add_motion(attr_step + 1);
        attr.set_motion_step(attr_step, data);
    }
}

pub fn export_pointcloud_motion_gsplat_attributes(
    pointcloud: &mut PointCloud,
    b_attributes: &BTreeMap<String, AttributeData>,
    attr_step: usize,
) {
    motion_gsplat_step(pointcloud, ATTR_GSPLAT_RADIANCE_BASE, "radiance:base",
        b_attributes, attr_step);
    motion_gsplat_step(pointcloud, ATTR_GSPLAT_SCALE, "scale", b_attributes, attr_step);
    motion_gsplat_step(pointcloud, ATTR_GSPLAT_ROTATION, "rotation",
        b_attributes, attr_step);
}

pub fn export_pointcloud(
    pointcloud: &mut PointCloud,
    b_pointcloud: &BlenderPointCloud,
    need_point_random: bool,
    need_motion: bool,
    motion_scale: f32,
) {
    pointcloud.resize(b_pointcloud.positions.len());
    pointcloud.set_attr(ATTR_POSITION,
        AttributeData::Vectors(b_pointcloud.positions.clone()));
    pointcloud.position_modified = true;
    match &b_pointcloud.radius {
        Some(radius) => {
            pointcloud.set_attr(ATTR_RADIUS, AttributeData::Floats(radius.clone()));
            pointcloud.radius_modified = true;
        }
        None => {
            pointcloud.set_attr(ATTR_RADIUS,
                AttributeData::Floats(vec![DEFAULT_RADIUS; pointcloud.num_points]));
        }
    }
    if need_point_random {
        let data: Vec<f32> = (0..pointcloud.num_points).map(hash_random).collect();
        pointcloud.set_attr(ATTR_POINT_RANDOM, AttributeData::Floats(data));
    }
    if b_pointcloud.is_gsplat {
        export_pointcloud_gsplat_attributes(pointcloud, &b_pointcloud.attributes);
        pointcloud.render_as = Some(RenderAs::Gsplats);
    } else {
        pointcloud.render_as = Some(RenderAs::Points);
    }
    copy_attributes(pointcloud, b_pointcloud, need_motion, motion_scale);
}

/// Motion step export. Returns false when a newly created motion
/// attribute turned out to have no actual motion and was removed again.
pub fn export_pointcloud_motion(
    pointcloud: &mut PointCloud,
    b_pointcloud: &BlenderPointCloud,
    motion_step: usize,
) -> bool {
    let is_gsplat = pointcloud.render_as == Some(RenderAs::Gsplats);
    let has_gsplat = [ATTR_GSPLAT_RADIANCE_BASE, ATTR_GSPLAT_SCALE, ATTR_GSPLAT_ROTATION]
        .iter().all(|n| pointcloud.attributes.contains_key(*n));
    let new_attribute = !pointcloud.attributes.get(ATTR_POSITION)
        .map(|a| a.has_motion()).unwrap_or(false);
    let attr_step = motion_step + 1;

    let center_positions = pointcloud.positions().cloned().unwrap_or_default();
    let center_radii = pointcloud.radii().cloned().unwrap_or_default();

    {
        let attr = pointcloud.attributes.entry(ATTR_POSITION.into()).or_default();
        attr.add_motion(attr_step + 1);
        attr.set_motion_step(attr_step,
            AttributeData::Vectors(b_pointcloud.positions.clone()));
    }
    {
        let radii = b_pointcloud.radius.clone()
            .unwrap_or_else(|| center_radii.clone());
        let attr = pointcloud.attributes.entry(ATTR_RADIUS.into()).or_default();
        attr.add_motion(attr_step + 1);
        attr.set_motion_step(attr_step, AttributeData::Floats(radii));
    }
    if is_gsplat && has_gsplat {
        export_pointcloud_motion_gsplat_attributes(
            pointcloud, &b_pointcloud.attributes, attr_step);
    }

    if new_attribute {
        let moved = b_pointcloud.positions != center_positions
            || b_pointcloud.radius.as_ref()
                .map(|r| r != &center_radii).unwrap_or(false);
        if !moved {
            for name in [ATTR_POSITION, ATTR_RADIUS, ATTR_GSPLAT_RADIANCE_BASE,
                         ATTR_GSPLAT_SCALE, ATTR_GSPLAT_ROTATION] {
                if let Some(attr) = pointcloud.attributes.get_mut(name) {
                    attr.remove_motion();
                }
            }
            return false;
        }
    }
    true
}

pub fn sync_pointcloud(
    pointcloud: &mut PointCloud,
    b_pointcloud: &BlenderPointCloud,
    need_point_random: bool,
    need_motion: bool,
    motion_scale: f32,
) {
    export_pointcloud(pointcloud, b_pointcloud, need_point_random,
        need_motion, motion_scale);
    pointcloud.tagged_update = true;
}

pub fn sync_pointcloud_motion(
    pointcloud: &mut PointCloud,
    b_pointcloud: &BlenderPointCloud,
    motion_step: usize,
    deform_modified: bool,
) {
    if pointcloud.num_points == 0 {
        return;
    }
    if deform_modified {
        export_pointcloud_motion(pointcloud, b_pointcloud, motion_step);
    } else {
        pointcloud.copy_center_to_motion_step(motion_step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cloud() -> BlenderPointCloud {
        let mut attributes = BTreeMap::new();
        attributes.insert("radiance:base".to_string(),
            AttributeData::Float4s(vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]));
        attributes.insert("radiance:sh_0".to_string(),
            AttributeData::Vectors(vec![[0.1, 0.2, 0.3], [0.4, 0.5, 0.6]]));
        BlenderPointCloud { positions: vec![[0.0; 3], [1.0, 0.0, 0.0]],
            radius: None, is_gsplat: true, attributes,
            velocity: Some(vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]) }
    }
    #[test]
    fn gsplat_export() {
        let mut pc = PointCloud::default();
        sync_pointcloud(&mut pc, &cloud(), true, true, 0.5);
        assert_eq!(pc.render_as, Some(RenderAs::Gsplats));
        assert_eq!(pc.radii().unwrap(), &vec![DEFAULT_RADIUS; 2]);
        assert!(pc.attributes.contains_key(ATTR_GSPLAT_SH_REST));
        assert!(pc.attributes.contains_key(ATTR_GSPLAT_SCALE)); // created missing
        let pos = &pc.attributes[ATTR_POSITION];
        assert!(pos.has_motion());
        match &pos.motion[2] {
            Some(AttributeData::Vectors(v)) => assert_eq!(v[0], [0.5, 0.0, 0.0]),
            other => panic!("unexpected {other:?}"),
        }
    }
    #[test]
    fn motion_no_move_removed() {
        let mut pc = PointCloud::default();
        let b = cloud();
        export_pointcloud(&mut pc, &b, false, false, 0.0);
        assert!(!export_pointcloud_motion(&mut pc, &b, 0));
        assert!(!pc.attributes[ATTR_POSITION].has_motion());
        let mut moved = b.clone();
        moved.positions[0][0] = 2.0;
        assert!(export_pointcloud_motion(&mut pc, &moved, 0));
    }
}
