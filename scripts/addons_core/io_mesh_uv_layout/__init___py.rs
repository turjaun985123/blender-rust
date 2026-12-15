//! UV Layout exporter operator: registration/property tables as data and
//! the export-planning logic over plain scene descriptions.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_mesh_uv_layout/__init__.py";
pub const ORIGINAL_LINES: u32 = 302;
pub const STATUS: &str = "written-partial: bpy operator registration, file selector, evaluated-mesh/modifier access and menu append are data/caller responsibilities";

pub struct BlInfo {
    pub name: &'static str, pub author: &'static str,
    pub version: (u32, u32, u32), pub blender: (u32, u32, u32),
    pub location: &'static str, pub description: &'static str,
    pub warning: &'static str, pub doc_url: &'static str,
    pub support: &'static str, pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "UV Layout", author: "Blender Foundation",
    version: (1, 2, 0), blender: (3, 0, 0),
    location: "UV Editor > UV > Export UV Layout",
    description: "Export the UV layout as a 2D graphic",
    warning: "",
    doc_url: "{BLENDER_MANUAL_URL}/addons/import_export/mesh_uv_layout.html",
    support: "OFFICIAL", category: "Import-Export",
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportTiles { None, Udim, Uv }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Svg, Eps, Png }
impl Mode {
    pub fn ext(self) -> &'static str {
        match self { Mode::Svg => ".svg", Mode::Eps => ".eps", Mode::Png => ".png" }
    }
}

/// One operator property definition (name, UI name, description, default).
pub struct PropertyDef {
    pub identifier: &'static str, pub name: &'static str,
    pub description: &'static str, pub default: &'static str,
    pub items: &'static [(&'static str, &'static str, &'static str)],
    pub min_max: Option<(f64, f64)>,
}
pub const EXPORT_TILES_ITEMS: &[(&str, &str, &str)] = &[
    ("NONE", "None", "Export only UVs in the [0, 1] range"),
    ("UDIM", "UDIM", "Export tiles in the UDIM numbering scheme: 1001 + u_tile + 10*v_tile"),
    ("UV", "UVTILE", "Export tiles in the UVTILE numbering scheme: u(u_tile + 1)_v(v_tile + 1)"),
];
pub const MODE_ITEMS: &[(&str, &str, &str)] = &[
    ("SVG", "Scalable Vector Graphic (.svg)", "Export the UV layout to a vector SVG file"),
    ("EPS", "Encapsulated PostScript (.eps)", "Export the UV layout to a vector EPS file"),
    ("PNG", "PNG Image (.png)", "Export the UV layout to a bitmap image"),
];
pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "filepath", name: "", description: "FILE_PATH subtype",
                  default: "", items: &[], min_max: None },
    PropertyDef { identifier: "export_all", name: "All UVs",
                  description: "Export all UVs in this mesh (not just visible ones)",
                  default: "False", items: &[], min_max: None },
    PropertyDef { identifier: "export_tiles", name: "Export Tiles",
                  description: "Choose whether to export only the [0, 1] range, or all UV tiles",
                  default: "NONE", items: EXPORT_TILES_ITEMS, min_max: None },
    PropertyDef { identifier: "modified", name: "Modified",
                  description: "Exports UVs from the modified mesh",
                  default: "False", items: &[], min_max: None },
    PropertyDef { identifier: "mode", name: "Format",
                  description: "File format to export the UV layout to",
                  default: "PNG", items: MODE_ITEMS, min_max: None },
    PropertyDef { identifier: "size", name: "Size",
                  description: "Dimensions of the exported file",
                  default: "(1024, 1024)", items: &[], min_max: Some((8.0, 32768.0)) },
    PropertyDef { identifier: "opacity", name: "Fill Opacity",
                  description: "Set amount of opacity for exported UV layout",
                  default: "0.25", items: &[], min_max: Some((0.0, 1.0)) },
    PropertyDef { identifier: "check_existing", name: "",
                  description: "HIDDEN, for the file selector",
                  default: "True", items: &[], min_max: None },
];

pub const BL_IDNAME: &str = "uv.export_layout";
pub const BL_LABEL: &str = "Export UV Layout";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
pub const MENU: &str = "IMAGE_MT_uvs"; // menu_func appends operator here
pub const CLASSES: &[&str] = &["ExportUVLayout"];

#[derive(Clone, Debug)]
pub struct ExportUvLayout {
    pub filepath: String,
    pub export_all: bool,
    pub export_tiles: ExportTiles,
    pub modified: bool,
    pub mode: Mode,
    pub size: (i32, i32),
    pub opacity: f64,
    pub check_existing: bool,
}
impl Default for ExportUvLayout {
    fn default() -> Self {
        Self { filepath: String::new(), export_all: false, export_tiles: ExportTiles::None,
               modified: false, mode: Mode::Png, size: (1024, 1024), opacity: 0.25,
               check_existing: true }
    }
}

/// Minimal object description for poll/selection logic.
#[derive(Clone, Debug)]
pub struct ObjectInfo {
    pub name: String,
    pub object_type: String,
    pub has_uv_layers: bool,
    pub has_active_uv: bool,
    pub selected: bool,
    pub active: bool,
    pub mode: String,
}

pub fn poll(active: Option<&ObjectInfo>) -> bool {
    active.map_or(false, |o| o.object_type == "MESH" && o.has_uv_layers)
}

/// Selected + active objects that are meshes with an active UV layer.
pub fn iter_objects_to_export(objects: &[ObjectInfo]) -> Vec<&ObjectInfo> {
    objects.iter()
        .filter(|o| (o.selected || o.active) && o.object_type == "MESH" && o.has_active_uv)
        .collect()
}

impl ExportUvLayout {
    pub fn get_default_file_name(&self, objects: &[ObjectInfo]) -> String {
        const AMOUNT: usize = 3;
        let objs = iter_objects_to_export(objects);
        let mut names: Vec<&str> = objs.iter().take(AMOUNT).map(|o| o.name.as_str()).collect();
        names.sort_unstable();
        let mut name = names.join(" ");
        if objs.len() > AMOUNT {
            name += " and more";
        }
        name
    }
    /// invoke(): size from image editor, filepath from object names.
    pub fn invoke(&mut self, objects: &[ObjectInfo], image_size: Option<(i32, i32)>) -> &'static str {
        self.size = self.get_image_size(image_size);
        self.filepath = format!("{}{}", self.get_default_file_name(objects), self.mode.ext());
        "RUNNING_MODAL"
    }
    pub fn get_image_size(&self, image: Option<(i32, i32)>) -> (i32, i32) {
        match image {
            Some((w, h)) if w != 0 && h != 0 => (w, h),
            _ => self.size,
        }
    }
    /// check(): strip known extension, ensure the mode's extension.
    pub fn check(&mut self) -> bool {
        for ext in [".png", ".eps", ".svg"] {
            if self.filepath.ends_with(ext) {
                self.filepath.truncate(self.filepath.len() - 4);
                break;
            }
        }
        self.filepath = ensure_ext(&self.filepath, self.mode.ext());
        true
    }
    pub fn tiles_to_export(&self, polygon_data: &[(Vec<(f64, f64)>, (f64, f64, f64))]) -> BTreeSet<(i32, i32)> {
        if self.export_tiles == ExportTiles::None {
            return [(0, 0)].into_iter().collect();
        }
        let mut tiles = BTreeSet::new();
        for (uvs, _) in polygon_data {
            for uv in uvs {
                let (mut x, mut y) = (uv.0.floor() as i32, uv.1.floor() as i32);
                // Precisely touching right/upper edge must not pull neighbor.
                if x > 0 && uv.0 < x as f64 + 1e-6 { x -= 1; }
                if y > 0 && uv.1 < y as f64 + 1e-6 { y -= 1; }
                if x >= 0 && y >= 0 {
                    tiles.insert((x, y));
                }
            }
        }
        tiles
    }
    /// execute() filename planning: strip tile numbering + extension from
    /// the chosen name, then one output path per tile (sorted).
    pub fn output_filepaths(&self, polygon_data: &[(Vec<(f64, f64)>, (f64, f64, f64))]) -> Vec<((i32, i32), PathBuf)> {
        let path = Path::new(&self.filepath);
        let dirname = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let filename = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let base = strip_tile_suffix(&filename, self.export_tiles);
        self.tiles_to_export(polygon_data).into_iter().map(|tile| {
            let mut fp = dirname.join(&base).to_string_lossy().into_owned();
            match self.export_tiles {
                ExportTiles::Udim => fp += &format!(".{:04}", 1001 + tile.0 + tile.1 * 10),
                ExportTiles::Uv => fp += &format!(".u{}_v{}", tile.0 + 1, tile.1 + 1),
                ExportTiles::None => {}
            }
            (tile, PathBuf::from(ensure_ext(&fp, self.mode.ext())))
        }).collect()
    }
    pub fn exporter_name(&self) -> &'static str {
        match self.mode { Mode::Png => "export_uv_png", Mode::Eps => "export_uv_eps", Mode::Svg => "export_uv_svg" }
    }
}

pub fn ensure_ext(filepath: &str, ext: &str) -> String {
    if filepath.to_ascii_lowercase().ends_with(&ext.to_ascii_lowercase()) {
        filepath.to_string()
    } else {
        format!("{filepath}{ext}")
    }
}

fn strip_tile_suffix(filename: &str, tiles: ExportTiles) -> String {
    let mut name = filename;
    for ext in [".png", ".eps", ".svg"] {
        if let Some(stripped) = name.strip_suffix(ext) {
            name = stripped;
            break;
        }
    }
    match tiles {
        ExportTiles::Udim => {
            // .NNNN (4 digits)
            if name.len() > 5 {
                let (head, tail) = name.split_at(name.len() - 5);
                if tail.starts_with('.') && tail[1..].chars().all(|c| c.is_ascii_digit()) {
                    return head.to_string();
                }
            }
            name.to_string()
        }
        ExportTiles::Uv => {
            // .u<digits>_v<digits>
            if let Some(dot) = name.rfind(".u") {
                let rest = &name[dot + 2..];
                if let Some((u, v)) = rest.split_once("_v") {
                    if !u.is_empty() && u.chars().all(|c| c.is_ascii_digit())
                        && !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) {
                        return name[..dot].to_string();
                    }
                }
            }
            name.to_string()
        }
        ExportTiles::None => name.to_string(),
    }
}

/// Polygon description for iter_polygon_data_to_draw / get_polygon_color.
pub struct PolygonInfo {
    pub select: bool,
    pub material_index: usize,
    pub uvs: Vec<(f64, f64)>,
}
pub fn get_polygon_color(materials: &[Option<(f64, f64, f64, f64)>], polygon: &PolygonInfo) -> (f64, f64, f64) {
    if polygon.material_index < materials.len() {
        if let Some(c) = materials[polygon.material_index] {
            return (c.0, c.1, c.2);
        }
    }
    (0.8, 0.8, 0.8)
}
pub fn iter_polygon_data_to_draw(
    export_all: bool,
    meshes: &[(Vec<PolygonInfo>, Vec<Option<(f64, f64, f64, f64)>>)],
) -> Vec<(Vec<(f64, f64)>, (f64, f64, f64))> {
    let mut out = Vec::new();
    for (polygons, materials) in meshes {
        for polygon in polygons {
            if export_all || polygon.select {
                out.push((polygon.uvs.clone(), get_polygon_color(materials, polygon)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn obj(name: &str) -> ObjectInfo {
        ObjectInfo { name: name.into(), object_type: "MESH".into(), has_uv_layers: true,
                     has_active_uv: true, selected: true, active: false, mode: "OBJECT".into() }
    }
    #[test]
    fn planning() {
        let mut op = ExportUvLayout::default();
        assert!(poll(Some(&obj("Cube"))));
        let objs: Vec<_> = ["b", "a", "c", "d"].iter().map(|n| obj(n)).collect();
        assert_eq!(op.get_default_file_name(&objs), "a b c and more");
        op.filepath = "/tmp/uv.1002.png".into();
        op.export_tiles = ExportTiles::Udim;
        let data = vec![(vec![(0.5, 0.5), (1.0, 2.5)], (0.8, 0.8, 0.8))];
        let outs = op.output_filepaths(&data);
        assert_eq!(outs.len(), 2); // (0,0) and (0,2); u=1.0 edge -> tile 0
        assert!(outs[1].1.to_string_lossy().ends_with("uv.1021.png"));
        op.mode = Mode::Svg;
        op.filepath = "x.png".into();
        assert!(op.check());
        assert_eq!(op.filepath, "x.svg");
    }
}
