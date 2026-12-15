//! Light sync: Blender lamp data to Cycles light nodes, plus the world
//! background light (sampling method, map resolution, MIS, caustics).

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/light.cpp";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: RNA cycles light/world props and scene node creation are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind { Point, Spot, Sun, Area, Background }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaShape { Square, Rectangle, Disk, Ellipse }

#[derive(Clone, Debug)]
pub struct BlenderLight {
    pub name: String,
    pub kind: LightKind,
    pub radius: f32,
    pub soft_falloff: bool,
    pub area_size: f32,
    pub area_sizey: f32,
    pub area_spread: f32,
    pub area_shape: AreaShape,
    pub sun_angle: f32,
    pub spot_size: f32,
    pub spot_blend: f32,
    pub color: [f32; 3],
    pub use_temperature: bool,
    pub temperature_color: [f32; 3],
    pub energy: f32,
    pub exposure: f32,
    pub unnormalized: bool,
    pub cast_shadow: bool,
    // Cycles RNA props.
    pub use_multiple_importance_sampling: bool,
    pub is_caustics_light: bool,
    pub max_bounces: i32,
    pub is_portal: bool,
}

impl Default for BlenderLight {
    fn default() -> Self {
        Self { name: String::new(), kind: LightKind::Point, radius: 0.0,
            soft_falloff: false, area_size: 1.0, area_sizey: 1.0, area_spread: 0.0,
            area_shape: AreaShape::Square, sun_angle: 0.0, spot_size: 0.0,
            spot_blend: 0.0, color: [1.0; 3], use_temperature: false,
            temperature_color: [1.0; 3], energy: 1.0, exposure: 0.0,
            unnormalized: false, cast_shadow: true,
            use_multiple_importance_sampling: true, is_caustics_light: false,
            max_bounces: 1024, is_portal: false }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CyclesLight {
    pub name: String,
    pub kind: Option<LightKind>,
    pub radius: f32,
    pub is_sphere: bool,
    pub sizeu: f32,
    pub sizev: f32,
    pub spread: f32,
    pub ellipse: bool,
    pub angle: f32,
    pub smooth: f32,
    pub strength: [f32; 3],
    pub normalize: bool,
    pub cast_shadow: bool,
    pub use_mis: bool,
    pub use_caustics: bool,
    pub max_bounces: i32,
    pub is_portal: bool,
    pub tagged_update: bool,
}

pub fn sync_light(b_light: &BlenderLight, light: &mut CyclesLight) {
    light.name = b_light.name.clone();
    light.kind = Some(b_light.kind);
    match b_light.kind {
        LightKind::Point | LightKind::Spot => {
            light.radius = b_light.radius;
            light.is_sphere = !b_light.soft_falloff;
        }
        LightKind::Area => {
            light.sizeu = b_light.area_size;
            light.spread = b_light.area_spread;
            light.sizev = match b_light.area_shape {
                AreaShape::Square | AreaShape::Disk => light.sizeu,
                _ => b_light.area_sizey,
            };
            light.ellipse = matches!(b_light.area_shape,
                AreaShape::Disk | AreaShape::Ellipse);
        }
        LightKind::Sun => light.angle = b_light.sun_angle,
        LightKind::Background => {}
    }
    if b_light.kind == LightKind::Spot {
        light.angle = b_light.spot_size;
        light.smooth = b_light.spot_blend;
    }
    let mut color = b_light.color;
    if b_light.use_temperature {
        for i in 0..3 {
            color[i] *= b_light.temperature_color[i];
        }
    }
    let scale = b_light.energy * b_light.exposure.exp2();
    light.strength = [color[0] * scale, color[1] * scale, color[2] * scale];
    light.normalize = !b_light.unnormalized;
    light.cast_shadow = b_light.cast_shadow;
    light.use_mis = b_light.use_multiple_importance_sampling;
    light.use_caustics = b_light.is_caustics_light;
    light.max_bounces = b_light.max_bounces;
    if b_light.kind == LightKind::Area {
        light.is_portal = b_light.is_portal;
    }
    light.tagged_update = true;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SamplingMethod { None = 0, Automatic = 1, Manual = 2 }

impl SamplingMethod {
    pub fn from_enum(v: i32) -> Self {
        match v { 0 => Self::None, 2 => Self::Manual, _ => Self::Automatic }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BlenderWorld {
    pub name: String,
    pub lightgroup: Option<String>,
    pub sampling_method: i32,
    pub sample_map_resolution: i32,
    pub max_bounces: i32,
    pub is_caustics_light: bool,
    pub use_shadows: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BackgroundLightState {
    pub object_created: bool,
    pub is_shadow_catcher: bool,
    pub lightgroup: String,
    pub asset_name: String,
    pub geometry_created: bool,
    pub used_default_background: bool,
    pub map_resolution: i32,
    pub use_mis: bool,
    pub max_bounces: i32,
    pub use_caustics: bool,
    pub cast_shadow: bool,
    pub tagged_update: bool,
    pub recalc_tagged: bool,
}

/// Sync the world background light. `object_update`/`geometry_exists`/
/// `world_recalc`/`world_changed` mirror the id-map outcomes upstream;
/// the light body only re-initializes when something actually changed.
pub fn sync_background_light(
    world: Option<&BlenderWorld>,
    object_update: bool,
    geometry_exists: bool,
    geometry_update: bool,
    world_recalc: bool,
    world_changed: bool,
    state: &mut BackgroundLightState,
) -> bool {
    let Some(world) = world else { return false };
    let method = SamplingMethod::from_enum(world.sampling_method);
    let sample_as_light = method != SamplingMethod::None;

    state.object_created = true;
    if object_update {
        // Lights are shadow catchers by default.
        state.is_shadow_catcher = true;
    }
    state.lightgroup = world.lightgroup.clone().unwrap_or_default();
    state.asset_name = world.name.clone();

    let mut update = object_update;
    if geometry_exists {
        update = update || geometry_update;
    } else {
        state.geometry_created = true;
        update = true;
    }

    if update || world_recalc || world_changed {
        state.used_default_background = true;
        state.map_resolution = if method == SamplingMethod::Manual {
            world.sample_map_resolution
        } else {
            0
        };
        state.use_mis = sample_as_light;
        state.max_bounces = world.max_bounces;
        state.use_caustics = world.is_caustics_light;
        state.cast_shadow = world.use_shadows;
        state.tagged_update = true;
        state.recalc_tagged = true;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn area_light_and_strength() {
        let b = BlenderLight { name: "Area".into(), kind: LightKind::Area,
            area_size: 2.0, area_sizey: 9.0, area_shape: AreaShape::Disk,
            energy: 10.0, exposure: 1.0, is_portal: true, ..Default::default() };
        let mut l = CyclesLight::default();
        sync_light(&b, &mut l);
        assert_eq!(l.sizev, 2.0); // disk: square footprint
        assert!(l.ellipse && l.is_portal && l.normalize);
        assert_eq!(l.strength, [20.0, 20.0, 20.0]);
    }
    #[test]
    fn background_manual_sampling() {
        let world = BlenderWorld { name: "World".into(), sampling_method: 2,
            sample_map_resolution: 512, max_bounces: 4, use_shadows: true,
            ..Default::default() };
        let mut state = BackgroundLightState::default();
        assert!(sync_background_light(Some(&world), true, false, false, false, false, &mut state));
        assert_eq!(state.map_resolution, 512);
        assert!(state.use_mis && state.is_shadow_catcher);
        assert!(!sync_background_light(None, false, false, false, false, false, &mut state));
    }
}
