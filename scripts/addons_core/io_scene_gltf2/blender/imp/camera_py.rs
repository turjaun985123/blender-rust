//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF camera to Blender camera conversion.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/imp/camera.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 77;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy camera datablock creation omitted (projection conversion and animated-mag bookkeeping modelled over plain data)";

pub const HOOK_BEFORE: &str = "gather_import_camera_before_hook";
pub const DEFAULT_NAME: &str = "Camera";
/// Clip end used for infinite perspective projection.
pub const INFINITE_CLIP_END: f64 = 1e12;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraKind {
    Orthographic { xmag: f64, ymag: f64, znear: f64, zfar: f64 },
    Perspective { yfov: f64, znear: f64, zfar: Option<f64> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderCameraPlan {
    pub name: String,
    /// "ORTHO" or Blender's default perspective.
    pub camera_type: &'static str,
    pub ortho_scale: Option<f64>,
    pub angle_y: Option<f64>,
    pub lens_unit: Option<&'static str>,
    pub sensor_fit: Option<&'static str>,
    pub clip_start: f64,
    pub clip_end: f64,
}

pub fn camera_plan(name: Option<&str>, kind: CameraKind) -> BlenderCameraPlan {
    let name = name.filter(|n| !n.is_empty()).unwrap_or(DEFAULT_NAME).to_string();
    match kind {
        CameraKind::Orthographic { xmag, ymag, znear, zfar } => BlenderCameraPlan {
            name, camera_type: "ORTHO",
            ortho_scale: Some(xmag.max(ymag) * 2.0),
            angle_y: None, lens_unit: None, sensor_fit: None,
            clip_start: znear, clip_end: zfar,
        },
        CameraKind::Perspective { yfov, znear, zfar } => BlenderCameraPlan {
            name, camera_type: "PERSP",
            ortho_scale: None,
            angle_y: Some(yfov), lens_unit: Some("FOV"),
            sensor_fit: Some("VERTICAL"),
            clip_start: znear,
            clip_end: zfar.unwrap_or(INFINITE_CLIP_END),
        },
    }
}

/// Lens length from vertical FOV and sensor size.
pub fn calc_lens_from_fov(fov: f64, sensor: f64) -> f64 {
    (sensor / 2.0) / (fov * 0.5).tan()
}

/// For KHR_animation_pointer, orthographic xmag/ymag channels must be
/// remembered together because ortho_scale combines both. Returns
/// (property, anim_idx, channel_idx) for matching pointers:
/// `/cameras/<i>/orthographic/xmag|ymag` (5 segments).
pub fn multiple_channels_mag(pointers: &[(usize, usize, &str)])
    -> Vec<(&'static str, usize, usize)> {
    let mut out = Vec::new();
    for &(anim_idx, channel_idx, pointer) in pointers {
        let tab: Vec<&str> = pointer.split('/').collect();
        if tab.len() == 5 && tab[1] == "cameras" && tab[3] == "orthographic" {
            match tab[4] {
                "xmag" => out.push(("xmag", anim_idx, channel_idx)),
                "ymag" => out.push(("ymag", anim_idx, channel_idx)),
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
    fn ortho_scale_uses_max_mag() {
        let p = camera_plan(None, CameraKind::Orthographic {
            xmag: 1.0, ymag: 2.5, znear: 0.1, zfar: 100.0 });
        assert_eq!(p.name, "Camera");
        assert_eq!(p.ortho_scale, Some(5.0));
    }
    #[test]
    fn infinite_projection_clip() {
        let p = camera_plan(Some("c"), CameraKind::Perspective {
            yfov: 0.7, znear: 0.1, zfar: None });
        assert_eq!(p.clip_end, 1e12);
        assert_eq!(p.sensor_fit, Some("VERTICAL"));
    }
    #[test]
    fn lens_from_fov() {
        // 90 degree FOV, 36mm sensor -> 18mm lens.
        assert!((calc_lens_from_fov(std::f64::consts::FRAC_PI_2, 36.0) - 18.0).abs() < 1e-9);
    }
}
