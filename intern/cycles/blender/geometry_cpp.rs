//! Geometry sync dispatch: pick the Cycles geometry type for a Blender
//! object, resolve used shaders (material override / defaults), reuse
//! instanced geometry, and route motion sync per type.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/geometry.cpp";
pub const ORIGINAL_LINES: u32 = 328;
pub const STATUS: &str = "written-partial: BlenderSync scene/id-map/task-pool are stand-ins; per-type sync bodies live in their own modules";

use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GeometryType {
    Mesh, Hair, Volume, PointCloud,
    PointLight, SpotLight, SunLight, AreaLight, BackgroundLight,
}

impl GeometryType {
    pub fn is_light(self) -> bool {
        matches!(self, Self::PointLight | Self::SpotLight | Self::SunLight
            | Self::AreaLight | Self::BackgroundLight)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType { Light, Curves, PointCloud, Volume, Mesh, Camera, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind { Local, Spot, Sun, Area, Other }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { Mesh, Volume, PointCloud, Lamp, Curves, Empty, Other }

#[derive(Clone, Debug)]
pub struct ObjectInfo {
    pub data_id: u64,
    pub real_object_id: u64,
    pub id_type: IdType,
    pub light_kind: Option<LightKind>,
    pub object_kind: ObjectKind,
    pub is_gsplat_pointcloud: bool,
    pub has_fluid_gas_domain: bool,
    pub data_is_real_object_data: bool,
    pub real_object_modified: bool,
    pub name: String,
}

pub fn determine_geom_type(info: &ObjectInfo, use_particle_hair: bool) -> GeometryType {
    if info.id_type == IdType::Light {
        return match info.light_kind {
            Some(LightKind::Local) => GeometryType::PointLight,
            Some(LightKind::Spot) => GeometryType::SpotLight,
            Some(LightKind::Sun) => GeometryType::SunLight,
            Some(LightKind::Area) => GeometryType::AreaLight,
            // Handled by background-light sync upstream.
            _ => GeometryType::BackgroundLight,
        };
    }
    if info.id_type == IdType::Curves || use_particle_hair {
        return GeometryType::Hair;
    }
    if info.id_type == IdType::PointCloud {
        return GeometryType::PointCloud;
    }
    if info.id_type == IdType::Volume
        || (info.data_is_real_object_data && info.has_fluid_gas_domain)
    {
        return GeometryType::Volume;
    }
    GeometryType::Mesh
}

#[derive(Clone, Debug, Default)]
pub struct DefaultShaders {
    pub surface: String,
    pub volume: String,
    pub gsplat: String,
    pub light: String,
}

pub fn get_default_shader(defaults: &DefaultShaders, info: &ObjectInfo) -> String {
    if info.object_kind == ObjectKind::Volume {
        return defaults.volume.clone();
    }
    if info.object_kind == ObjectKind::PointCloud && info.is_gsplat_pointcloud {
        return defaults.gsplat.clone();
    }
    defaults.surface.clone()
}

/// `material_shaders` holds the resolved shader per material slot (`None`
/// for an empty slot); `find_shader` upstream falls back to the default.
pub fn find_used_shaders(
    info: &ObjectInfo,
    defaults: &DefaultShaders,
    material_override: Option<&str>,
    material_shaders: &[Option<String>],
    light_shader: Option<&str>,
) -> Vec<String> {
    if info.object_kind == ObjectKind::Lamp {
        return vec![light_shader.unwrap_or(&defaults.light).to_string()];
    }
    let default_shader = get_default_shader(defaults, info);
    let mut used = Vec::new();
    for slot in material_shaders {
        if let Some(over) = material_override {
            used.push(over.to_string());
        } else {
            used.push(slot.clone().unwrap_or_else(|| default_shader.clone()));
        }
    }
    if used.is_empty() {
        used.push(material_override
            .map(|s| s.to_string())
            .unwrap_or(default_shader));
    }
    used
}

#[derive(Clone, Debug)]
pub struct Geometry {
    pub geom_type: GeometryType,
    pub name: String,
    pub used_shaders: Vec<String>,
    pub transform_applied: bool,
    pub has_motion_blur: bool,
    pub motion_steps: usize,
    pub shader_needs_geometry_update: bool,
}

impl Geometry {
    pub fn new(geom_type: GeometryType) -> Self {
        Self { geom_type, name: String::new(), used_shaders: Vec::new(),
            transform_applied: false, has_motion_blur: false,
            motion_steps: 0, shader_needs_geometry_update: false }
    }
    pub fn motion_step(&self, motion_time: f32) -> Option<usize> {
        if self.motion_steps == 0 {
            return None;
        }
        let center = self.motion_steps / 2;
        let step = center as i32 + motion_time.round() as i32;
        if step < 0 || step as usize >= self.motion_steps {
            None
        } else {
            Some(step as usize)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GeometryKey {
    pub id: u64,
    pub geom_type: GeometryType,
}

#[derive(Clone, Debug, Default)]
pub struct GeometrySync {
    pub geometries: BTreeMap<GeometryKey, Geometry>,
    pub synced: HashSet<GeometryKey>,
    pub motion_synced: HashSet<GeometryKey>,
    pub motion_attribute_synced: HashSet<GeometryKey>,
    pub recalc_ids: HashSet<u64>,
    pub cancelled: bool,
    pub sync_status: String,
    /// Record of dispatched sync jobs: (key, job kind).
    pub dispatched: Vec<(GeometryKey, &'static str)>,
}

impl GeometrySync {
    pub fn key_for(info: &ObjectInfo, geom_type: GeometryType) -> GeometryKey {
        // Modified real objects key on the object, so instances with
        // different modifiers do not share geometry.
        let id = if info.data_is_real_object_data && info.real_object_modified {
            info.real_object_id
        } else {
            info.data_id
        };
        GeometryKey { id, geom_type }
    }

    /// Sync (or reuse) geometry. Returns the key; dispatch is recorded in
    /// `dispatched` instead of a task pool.
    pub fn sync_geometry(
        &mut self,
        info: &ObjectInfo,
        object_updated: bool,
        use_particle_hair: bool,
        used_shaders: Vec<String>,
    ) -> GeometryKey {
        let geom_type = determine_geom_type(info, use_particle_hair);
        let key = Self::key_for(info, geom_type);

        if self.geometries.contains_key(&key) && self.synced.contains(&key) {
            return key; // instanced geometry syncs once
        }

        let existed = self.geometries.contains_key(&key);
        if !existed {
            self.geometries.insert(key, Geometry::new(geom_type));
        }
        let sync = if existed {
            self.recalc_ids.contains(&key.id)
        } else {
            true
        };

        if !sync {
            let geom = &self.geometries[&key];
            let needs = (object_updated && geom.transform_applied)
                || geom.used_shaders != used_shaders
                || geom.shader_needs_geometry_update;
            if !needs {
                return key;
            }
        }

        self.synced.insert(key);
        {
            let geom = self.geometries.get_mut(&key).unwrap();
            geom.name = info.name.clone();
            geom.used_shaders = used_shaders;
        }
        if !self.cancelled {
            self.sync_status = format!("Synchronizing object {}", info.name);
            let job = if geom_type.is_light() {
                "light"
            } else {
                match geom_type {
                    GeometryType::Hair => "hair",
                    GeometryType::Volume => "volume",
                    GeometryType::PointCloud => "pointcloud",
                    _ => "mesh",
                }
            };
            self.dispatched.push((key, job));
        }
        key
    }

    /// Motion sync for one geometry at `motion_time`; returns the motion
    /// step dispatched, if any. Volumes have no motion support upstream.
    pub fn sync_geometry_motion(
        &mut self,
        info: &ObjectInfo,
        key: GeometryKey,
        object_motion_steps: usize,
        motion_time: f32,
        use_particle_hair: bool,
    ) -> Option<usize> {
        if self.motion_synced.contains(&key)
            || self.motion_attribute_synced.contains(&key)
        {
            return None;
        }
        self.motion_synced.insert(key);
        if !self.synced.contains(&key) {
            return None;
        }
        let geom = self.geometries.get_mut(&key)?;
        if geom.geom_type.is_light() {
            return None;
        }
        if !geom.has_motion_blur {
            geom.motion_steps = object_motion_steps;
        }
        let step = geom.motion_step(motion_time)?;
        if self.cancelled {
            return None;
        }
        let job = if info.id_type == IdType::Curves || use_particle_hair {
            "hair_motion"
        } else if info.id_type == IdType::Volume || info.has_fluid_gas_domain {
            return None;
        } else if info.id_type == IdType::PointCloud {
            "pointcloud_motion"
        } else {
            "mesh_motion"
        };
        self.dispatched.push((key, job));
        Some(step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn info(id_type: IdType) -> ObjectInfo {
        ObjectInfo { data_id: 10, real_object_id: 20, id_type, light_kind: None,
            object_kind: ObjectKind::Mesh, is_gsplat_pointcloud: false,
            has_fluid_gas_domain: false, data_is_real_object_data: true,
            real_object_modified: false, name: "Cube".into() }
    }
    #[test]
    fn type_dispatch() {
        assert_eq!(determine_geom_type(&info(IdType::Mesh), true), GeometryType::Hair);
        assert_eq!(determine_geom_type(&info(IdType::PointCloud), false), GeometryType::PointCloud);
        let mut gas = info(IdType::Mesh);
        gas.has_fluid_gas_domain = true;
        assert_eq!(determine_geom_type(&gas, false), GeometryType::Volume);
        let mut spot = info(IdType::Light);
        spot.light_kind = Some(LightKind::Spot);
        assert_eq!(determine_geom_type(&spot, false), GeometryType::SpotLight);
    }
    #[test]
    fn reuse_and_motion() {
        let defaults = DefaultShaders { surface: "surf".into(), volume: "vol".into(),
            gsplat: "gs".into(), light: "light".into() };
        let shaders = find_used_shaders(&info(IdType::Mesh), &defaults, None,
            &[None, Some("mat".into())], None);
        assert_eq!(shaders, vec!["surf".to_string(), "mat".to_string()]);
        let mut sync = GeometrySync::default();
        let key = sync.sync_geometry(&info(IdType::Mesh), false, false, shaders.clone());
        // Second instance reuses without dispatching again.
        sync.sync_geometry(&info(IdType::Mesh), false, false, shaders);
        assert_eq!(sync.dispatched.len(), 1);
        assert_eq!(sync.sync_geometry_motion(&info(IdType::Mesh), key, 3, 1.0, false), Some(2));
        assert_eq!(sync.sync_geometry_motion(&info(IdType::Mesh), key, 3, 1.0, false), None);
    }
}
