//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Point-cloud / Gaussian-splat primitive export: attribute
//! selection, Z-up to Y-up conversion, KHR_gaussian_splatting
//! extension data. bpy attribute buffers supplied as slices; that
//! access (and numpy) is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "scripts/addons_core/io_scene_gltf2/blender/exp/pointcloud.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 161;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: bpy/numpy attribute buffers omitted (attribute selection, axis conversion and splat extension data modelled over plain slices)";

/// Primitive mode for points.
pub const MODE_POINTS: u32 = 0;

/// KHR_gaussian_splatting extension payload, exactly as emitted.
pub const GAUSSIAN_SPLATTING_EXTENSION: &[(&str, &str)] = &[
    ("kernel", "ellipse"),
    ("color_space", "srgb_rec709_display"),
    ("projection", "perspective"),
    ("sortingMethod", "cameraDistance"),
];

/// Z-up (Blender) to Y-up (glTF) in place: (x, y, z) -> (x, z, -y).
pub fn zup2yup(points: &mut [[f32; 3]]) {
    for p in points.iter_mut() {
        *p = [p[0], p[2], -p[1]];
    }
}

/// One point-cloud attribute descriptor.
#[derive(Debug, Clone, PartialEq)]
pub struct PcAttribute {
    pub name: String,
    pub domain: String,
    pub data_type: String,
}

/// Custom attributes exported: POINT domain, underscore-prefixed,
/// excluding position/radius, only when attributes are enabled.
pub fn custom_attribute_names(
    attributes: &[PcAttribute],
    gltf_attributes: bool,
) -> Vec<String> {
    if !gltf_attributes {
        return Vec::new();
    }
    attributes
        .iter()
        .filter(|a| a.domain == "POINT")
        .filter(|a| a.name != "position" && a.name != "radius")
        .filter(|a| a.name.starts_with('_'))
        .map(|a| a.name.clone())
        .collect()
}

/// Attribute set of the emitted primitive, in insertion order:
/// custom attributes, POSITION, optional _RADIUS, then COLOR_0
/// (regular cloud) or SH attributes (splat).
#[derive(Debug, Clone, PartialEq)]
pub struct PointCloudPrimitive {
    pub attribute_names: Vec<String>,
    pub mode: u32,
    pub material: usize,
    pub gaussian_splatting: bool,
}

pub fn gather_point_cloud_plan(
    gltf_pointclouds: bool,
    has_radius: bool,
    custom_names: Vec<String>,
    sh_order: Option<u32>,
    sh_attribute_names: Vec<String>,
    has_vertex_color: bool,
) -> Vec<PointCloudPrimitive> {
    if !gltf_pointclouds {
        return Vec::new();
    }
    let mut names = custom_names;
    names.push("POSITION".to_string());
    if has_radius {
        names.push("_RADIUS".to_string());
    }
    let gaussian = sh_order.is_some();
    if gaussian {
        names.extend(sh_attribute_names);
    } else if has_vertex_color {
        names.push("COLOR_0".to_string());
    }
    vec![PointCloudPrimitive {
        attribute_names: names,
        mode: MODE_POINTS,
        material: 0,
        gaussian_splatting: gaussian,
    }]
}

/// Colour attribute data reshaped to RGBA rows (`__get_color_attribute_data`).
pub fn color_rows(flat: &[f32]) -> Vec<[f32; 4]> {
    flat.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_and_selection() {
        let mut pts = [[1.0, 2.0, 3.0]];
        zup2yup(&mut pts);
        assert_eq!(pts[0], [1.0, 3.0, -2.0]);
        let attrs = vec![
            PcAttribute { name: "_id".into(), domain: "POINT".into(), data_type: "INT".into() },
            PcAttribute { name: "position".into(), domain: "POINT".into(), data_type: "FLOAT_VECTOR".into() },
            PcAttribute { name: "_face".into(), domain: "FACE".into(), data_type: "INT".into() },
        ];
        assert_eq!(custom_attribute_names(&attrs, true), vec!["_id".to_string()]);
        assert!(custom_attribute_names(&attrs, false).is_empty());
    }

    #[test]
    fn splat_vs_regular() {
        let p = gather_point_cloud_plan(true, true, vec![], Some(2), vec!["SH".into()], true);
        assert!(p[0].gaussian_splatting);
        assert_eq!(p[0].attribute_names, vec!["POSITION", "_RADIUS", "SH"]);
        assert!(gather_point_cloud_plan(false, false, vec![], None, vec![], false).is_empty());
    }
}
