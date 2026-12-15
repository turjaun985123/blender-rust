//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Add a texture setup for a Principled BSDF node.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/add_principled_setup.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 325;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator/node creation and preference tag tables omitted as inputs (operator descriptor, poll, socket/tag table, connection plan and layout modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_add_textures_for_principled";
pub const BL_LABEL: &str = "Add Principled Texture Setup";
pub const BL_DESCRIPTION: &str = "Add a texture node setup for Principled BSDF";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const ORDER: &[&str] = &["filepath", "files"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Property {
    pub name: &'static str,
    pub kind: &'static str,
    pub subtype: Option<&'static str>,
    pub label: Option<&'static str>,
    pub description: Option<&'static str>,
    pub default_bool: bool,
    pub options: &'static [&'static str],
}
pub const PROPERTIES: &[Property] = &[
    Property { name: "directory", kind: "StringProperty",
        subtype: Some("DIR_PATH"), label: Some("Directory"),
        description: Some("Folder to search in for image files"),
        default_bool: false, options: &[] },
    Property { name: "files", kind: "CollectionProperty",
        subtype: None, label: None, description: None,
        default_bool: false, options: &["HIDDEN", "SKIP_SAVE"] },
    Property { name: "relative_path", kind: "BoolProperty",
        subtype: None, label: Some("Relative Path"),
        description: Some("Set the file path relative to the blend file, when possible"),
        default_bool: true, options: &[] },
];

pub fn poll(nw_check: bool, has_active: bool, tree_type: &str,
            active_node_type: &str) -> bool {
    nw_check && has_active && tree_type == "ShaderNodeTree"
        && active_node_type == "BSDF_PRINCIPLED"
}

/// Socket table in match order: (socket name, preference tag key).
/// Roughness matches rough + gloss tags (gloss maps get inverted).
pub const SOCKET_TAGS: &[(&str, &str)] = &[
    ("Displacement", "displacement"),
    ("Base Color", "base_color"),
    ("Metallic", "metallic"),
    ("Specular IOR Level", "specular"),
    ("Roughness", "rough+gloss"),
    ("Bump", "bump"),
    ("Normal", "normal"),
    ("Transmission Weight", "transmission"),
    ("Emission Color", "emission"),
    ("Alpha", "alpha"),
    ("Ambient Occlusion", "ambient_occlusion"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionKind {
    /// Texture -> socket directly.
    Direct,
    /// Texture -> Displacement node -> material output displacement.
    Displacement,
    /// Texture -> Bump node (Height input 3) -> Normal socket.
    Bump,
    /// Texture -> Normal Map node -> Normal socket (or bump Normal
    /// input when a bump node already exists).
    Normal,
    /// Texture -> Invert node -> Roughness (gloss map).
    GlossInvert,
    /// Unconnected texture node, labelled, placed on top.
    AmbientOcclusion,
}

pub fn connection_kind(socket: &str, filename_components: &[&str],
                       bump_tags: &[&str], normal_tags: &[&str],
                       rough_tags: &[&str], gloss_tags: &[&str])
    -> Option<ConnectionKind> {
    let intersects = |tags: &[&str]| {
        tags.iter().any(|t| filename_components.contains(t))
    };
    match socket {
        "Displacement" => Some(ConnectionKind::Displacement),
        "Bump" => intersects(bump_tags).then_some(ConnectionKind::Bump),
        "Normal" => intersects(normal_tags).then_some(ConnectionKind::Normal),
        "Ambient Occlusion" => Some(ConnectionKind::AmbientOcclusion),
        "Roughness" => {
            if intersects(rough_tags) { Some(ConnectionKind::Direct) }
            else if intersects(gloss_tags) { Some(ConnectionKind::GlossInvert) }
            else { None }
        }
        _ => Some(ConnectionKind::Direct),
    }
}

/// Non-colour (data) colorspace for every socket except Base Color
/// and Emission Color; displacement/bump/normal/AO textures too.
pub fn is_data_texture(socket: &str) -> bool {
    !matches!(socket, "Base Color" | "Emission Color")
}

/// Texture node alignment: column left of the BSDF, 280px rows
/// starting 200px above its origin. AO is inserted at the top,
/// displacement/bump/normal textures appended at the end.
pub fn texture_location(active: (f64, f64), index: usize) -> (f64, f64) {
    (active.0 - 550.0, active.1 + (index as f64 * -280.0) + 200.0)
}
pub fn displacement_node_location(active: (f64, f64)) -> (f64, f64) {
    (active.0 + 100.0, active.1 - 700.0)
}
pub fn helper_node_location(texture: (f64, f64)) -> (f64, f64) {
    (texture.0 + 300.0, texture.1)
}
pub fn mapping_location(active: (f64, f64)) -> (f64, f64) {
    (active.0 - 1050.0, active.1)
}
pub fn texcoord_location(mapping: (f64, f64)) -> (f64, f64) {
    (mapping.0 - 200.0, mapping.1)
}
/// Reroute between mapping and textures when more than one texture:
/// at the first texture's x, mean y, offset (-50, -120).
pub fn reroute_location(texture_locations: &[(f64, f64)]) -> Option<(f64, f64)> {
    if texture_locations.len() <= 1 { return None; }
    let mean_y = texture_locations.iter().map(|l| l.1).sum::<f64>()
        / texture_locations.len() as f64;
    Some((texture_locations[0].0 - 50.0, mean_y - 120.0))
}

pub const FRAME_MAPPING: &str = "Mapping";
pub const FRAME_TEXTURES: &str = "Textures";
pub const ERR_NO_FOLDER: &str = "No folder selected";
pub const ERR_NO_FILES: &str = "No files selected";
pub const ERR_NO_MATCHES: &str = "No matching images found";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connection_plans() {
        assert_eq!(connection_kind("Roughness", &["wood", "gloss"],
                                   &[], &[], &["rough"], &["gloss"]),
                   Some(ConnectionKind::GlossInvert));
        assert_eq!(connection_kind("Normal", &["wood", "diffuse"],
                                   &[], &["normal"], &[], &[]), None);
        assert_eq!(connection_kind("Base Color", &["wood"],
                                   &[], &[], &[], &[]),
                   Some(ConnectionKind::Direct));
        assert!(!is_data_texture("Base Color"));
        assert!(is_data_texture("Metallic"));
    }
    #[test]
    fn layout_math() {
        assert_eq!(texture_location((0.0, 0.0), 1), (-550.0, -80.0));
        assert_eq!(reroute_location(&[(0.0, 0.0)]), None);
        assert_eq!(reroute_location(&[(0.0, 100.0), (0.0, -100.0)]),
                   Some((-50.0, -120.0)));
    }
}
