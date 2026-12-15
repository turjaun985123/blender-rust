//! Blender-side exporter writing a mesh as Cycles XML (test files,
//! not end users). bpy types are stand-ins; XML generation is real.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/io_export_cycles_xml.py";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: bpy operator/panel registration and mesh tessface access are stand-ins";

#[derive(Clone, Debug, Default)]
pub struct XmlNode {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
    pub text: Option<String>,
    pub tail: Option<String>,
    pub children: Vec<XmlNode>,
}

/// Clear text/tail recursively before pretty-printing.
pub fn strip(root: &mut XmlNode) {
    root.text = None;
    root.tail = None;
    for child in &mut root.children { strip(child); }
}

fn escape_attr(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;")
        .replace('>', "&gt;").replace('"', "&quot;")
}

pub fn to_pretty_xml(node: &XmlNode) -> String {
    fn write(node: &XmlNode, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth);
        out.push_str(&indent);
        out.push('<'); out.push_str(&node.tag);
        for (name, value) in &node.attributes {
            out.push_str(&format!(" {name}=\"{}\"", escape_attr(value)));
        }
        if node.children.is_empty() {
            out.push_str("/>\n");
        } else {
            out.push_str(">\n");
            for child in &node.children { write(child, depth + 1, out); }
            out.push_str(&indent);
            out.push_str(&format!("</{}>\n", node.tag));
        }
    }
    let mut out = String::from("<?xml version=\"1.0\" ?>\n");
    write(node, 0, &mut out);
    out
}

/// `write(node, fname)`: strip, pretty-print, write to file.
pub fn write(node: &mut XmlNode, fname: &str) -> std::io::Result<()> {
    strip(node);
    std::fs::write(fname, to_pretty_xml(node))
}

// ---- Registration tables ----------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDecl {
    pub owner: &'static str,
    pub attr: &'static str,
    pub kind: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub maxlen: Option<u32>,
    pub default: &'static str,
    pub subtype: Option<&'static str>,
}

pub const SETTINGS_CLASS: &str = "CyclesXMLSettings";
pub const SETTINGS_POINTER: PropertyDecl = PropertyDecl {
    owner: "Scene", attr: "cycles_xml", kind: "PointerProperty",
    name: "Cycles XML export Settings",
    description: "Cycles XML export settings",
    maxlen: None, default: "", subtype: None,
};
pub const FILEPATH_PROPERTY: PropertyDecl = PropertyDecl {
    owner: SETTINGS_CLASS, attr: "filepath", kind: "StringProperty",
    name: "Filepath", description: "Filepath for the .xml file",
    maxlen: Some(256), default: "", subtype: Some("FILE_PATH"),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDecl {
    pub class_name: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_label: &'static str,
}
pub const PANEL: PanelDecl = PanelDecl {
    class_name: "PHYSICS_PT_fluid_export",
    bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
    bl_context: "render", bl_label: "Cycles XML Exporter",
};
/// Panel poll: only for the Cycles engine. Draw shows the operator
/// button (the filepath row is commented out upstream).
pub fn panel_poll(engine: &str) -> bool { engine == "CYCLES" }
pub const PANEL_OPERATOR: &str = "export_mesh.cycles_xml";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl {
    pub class_name: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub filename_ext: &'static str,
}
pub const OPERATOR: OperatorDecl = OperatorDecl {
    class_name: "ExportCyclesXML", bl_idname: "export_mesh.cycles_xml",
    bl_label: "Export Cycles XML", filename_ext: ".xml",
};
pub fn operator_poll(has_active_object: bool) -> bool { has_active_object }

pub const CLASSES: &[&str] = &[SETTINGS_CLASS, PANEL.class_name, OPERATOR.class_name];

// ---- Export ------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    /// Tessellated faces (3 or 4 vertex indices each).
    pub faces: Vec<Vec<usize>>,
    /// Per-face UVs, parallel to `faces`, one pair per corner.
    pub face_uvs: Vec<Vec<[f32; 2]>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecuteResult { Finished, Cancelled }

pub fn ensure_ext(filepath: &str, ext: &str) -> String {
    if filepath.to_ascii_lowercase().ends_with(ext) {
        filepath.to_string()
    } else { format!("{filepath}{ext}") }
}

/// Build the `<mesh>` node: nverts/verts/P/UV attribute strings.
pub fn mesh_node(mesh: &Mesh) -> XmlNode {
    let mut nverts = String::new();
    let mut verts = String::new();
    let mut uvs = String::new();
    let mut positions = String::new();
    for v in &mesh.vertices {
        positions.push_str(&format!("{:.6} {:.6} {:.6}  ", v[0], v[1], v[2]));
    }
    for (face, face_uv) in mesh.faces.iter().zip(&mesh.face_uvs) {
        nverts.push_str(&format!("{} ", face.len()));
        for v in face { verts.push_str(&format!("{v} ")); }
        for (i, uv) in face_uv.iter().enumerate() {
            // Upstream prefixes the 4th corner with an extra space.
            if i == 3 { uvs.push(' '); }
            uvs.push_str(&format!("{} {} ", uv[0], uv[1]));
        }
    }
    XmlNode {
        tag: "mesh".into(),
        attributes: vec![
            ("nverts".into(), nverts.trim().to_string()),
            ("verts".into(), verts.trim().to_string()),
            ("P".into(), positions),
            ("UV".into(), uvs.trim().to_string()),
        ],
        ..Default::default()
    }
}

pub fn execute(filepath: &str, active_object_mesh: Option<&Mesh>)
    -> Result<ExecuteResult, String> {
    let filepath = ensure_ext(filepath, ".xml");
    let mesh = active_object_mesh
        .ok_or_else(|| "No active object".to_string())?;
    let mut node = mesh_node(mesh);
    write(&mut node, &filepath).map_err(|e| e.to_string())?;
    Ok(ExecuteResult::Finished)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mesh_node_attributes() {
        let mesh = Mesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0],
                           [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            faces: vec![vec![0, 1, 2, 3]],
            face_uvs: vec![vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]],
        };
        let node = mesh_node(&mesh);
        let get = |name: &str| node.attributes.iter()
            .find(|(n, _)| n == name).unwrap().1.clone();
        assert_eq!(get("nverts"), "4");
        assert_eq!(get("verts"), "0 1 2 3");
        assert!(get("P").starts_with("0.000000 0.000000 0.000000  "));
        assert!(to_pretty_xml(&node).contains("<mesh"));
        assert!(panel_poll("CYCLES") && !panel_poll("BLENDER_EEVEE"));
        assert_eq!(ensure_ext("a", ".xml"), "a.xml");
    }
}
