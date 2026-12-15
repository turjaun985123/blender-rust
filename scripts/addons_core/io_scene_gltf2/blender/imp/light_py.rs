//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! KHR_lights_punctual to Blender light conversion.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/light.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 145;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy light datablock creation omitted (energy/cone conversion and animated-cone bookkeeping modelled over plain data)";

use std::f64::consts::PI;

pub const HOOK_BEFORE: &str = "gather_import_light_before_hook";
/// Watts-to-lumens factor from blender/com/conversion.py.
pub const PBR_WATTS_TO_LUMENS: f64 = 683.0;
pub const DEFAULT_OUTER_CONE: f64 = PI / 4.0;
pub const DEFAULT_INNER_CONE: f64 = 0.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingMode { Spec, Compat, Raw }
impl LightingMode {
    pub fn from_identifier(s: &str) -> Result<Self, String> {
        match s {
            "SPEC" => Ok(Self::Spec),
            "COMPAT" => Ok(Self::Compat),
            "RAW" => Ok(Self::Raw),
            other => Err(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind { Directional, Point, Spot }
impl LightKind {
    pub fn from_gltf(s: &str) -> Option<Self> {
        match s {
            "directional" => Some(Self::Directional),
            "point" => Some(Self::Point),
            "spot" => Some(Self::Spot),
            _ => None,
        }
    }
    pub fn blender_type(self) -> &'static str {
        match self { Self::Directional => "SUN", Self::Point => "POINT", Self::Spot => "SPOT" }
    }
    pub fn default_name(self) -> &'static str {
        match self { Self::Directional => "Sun", Self::Point => "Point", Self::Spot => "Spot" }
    }
}

/// Directional intensity is illuminance (lux-like): SPEC divides by the
/// watts-to-lumens factor, COMPAT/RAW pass through.
pub fn calc_energy_directional(mode: LightingMode, intensity: f64) -> f64 {
    match mode {
        LightingMode::Spec => intensity / PBR_WATTS_TO_LUMENS,
        LightingMode::Compat | LightingMode::Raw => intensity,
    }
}

/// Point/spot intensity is candela-like: SPEC and COMPAT scale by 4*pi
/// (total flux over the sphere), RAW passes through.
pub fn calc_energy_pointlike(mode: LightingMode, intensity: f64) -> f64 {
    match mode {
        LightingMode::Spec => intensity / PBR_WATTS_TO_LUMENS * 4.0 * PI,
        LightingMode::Compat => intensity * 4.0 * PI,
        LightingMode::Raw => intensity,
    }
}

/// Blender spot_size is the full cone angle; glTF gives the half angle.
pub fn calc_spot_cone_outer(outer_cone: f64) -> f64 { outer_cone * 2.0 }
/// Blender spot_blend is the penumbra fraction.
pub fn calc_spot_cone_inner(outer_cone: f64, inner_cone: f64) -> f64 {
    1.0 - inner_cone / outer_cone
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderLightPlan {
    pub name: String,
    pub blender_type: &'static str,
    pub energy: Option<f64>,
    pub color: Option<[f64; 3]>,
    pub spot_size: Option<f64>,
    pub spot_blend: Option<f64>,
}

pub fn light_plan(kind: LightKind, name: Option<&str>, intensity: Option<f64>,
                  color: Option<[f64; 3]>, spot: Option<(Option<f64>, Option<f64>)>,
                  mode: LightingMode) -> BlenderLightPlan {
    let energy = intensity.map(|i| match kind {
        LightKind::Directional => calc_energy_directional(mode, i),
        _ => calc_energy_pointlike(mode, i),
    });
    let (spot_size, spot_blend) = match (kind, spot) {
        (LightKind::Spot, Some((outer, inner))) => {
            let outer = outer.unwrap_or(DEFAULT_OUTER_CONE);
            let inner = inner.unwrap_or(DEFAULT_INNER_CONE);
            (Some(calc_spot_cone_outer(outer)), Some(calc_spot_cone_inner(outer, inner)))
        }
        _ => (None, None),
    };
    BlenderLightPlan {
        name: name.unwrap_or_else(|| kind.default_name()).to_string(),
        blender_type: kind.blender_type(), energy, color, spot_size, spot_blend,
    }
}

/// Animated spot cone channels to remember (both angles combine into
/// spot_size/spot_blend): pointers
/// `/extensions/KHR_lights_punctual/lights/<i>/spot.innerConeAngle|spot.outerConeAngle`.
pub fn multiple_channels_spot(pointers: &[(usize, usize, &str)])
    -> Vec<(&'static str, usize, usize)> {
    let mut out = Vec::new();
    for &(anim_idx, channel_idx, pointer) in pointers {
        let tab: Vec<&str> = pointer.split('/').collect();
        if tab.len() == 6 && tab[1] == "extensions" && tab[2] == "KHR_lights_punctual"
            && tab[3] == "lights" {
            match tab[5] {
                "spot.innerConeAngle" => out.push(("spot.innerConeAngle", anim_idx, channel_idx)),
                "spot.outerConeAngle" => out.push(("spot.outerConeAngle", anim_idx, channel_idx)),
                _ => {}
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn energy_modes() {
        assert_eq!(calc_energy_directional(LightingMode::Spec, 683.0), 1.0);
        assert_eq!(calc_energy_pointlike(LightingMode::Raw, 2.0), 2.0);
        assert!((calc_energy_pointlike(LightingMode::Compat, 1.0) - 4.0 * PI).abs() < 1e-12);
    }
    #[test]
    fn spot_defaults() {
        let p = light_plan(LightKind::Spot, None, None, None,
                           Some((None, None)), LightingMode::Raw);
        assert_eq!(p.name, "Spot");
        assert!((p.spot_size.unwrap() - PI / 2.0).abs() < 1e-12);
        assert_eq!(p.spot_blend, Some(1.0));
    }
}
