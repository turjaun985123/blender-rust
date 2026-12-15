//! Mesh debug-info formatting: a Python-literal-shaped summary of counts,
//! runtime flags and custom-data layer names, for diffing evaluated meshes.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_debug.cc";
pub const ORIGINAL_LINES: usize = 85;
pub const STATUS: &str = "written";

/// One custom-data layer as reported in the debug dump.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerInfo {
    pub name: String,
    pub type_name: String,
}

impl LayerInfo {
    pub fn new(name: impl Into<String>, type_name: impl Into<String>) -> Self {
        Self { name: name.into(), type_name: type_name.into() }
    }
    fn render(&self, indent: &str) -> String {
        format!("{indent}('{}', '{}'),\n", escape(&self.name), escape(&self.type_name))
    }
}

/// The mesh facts the upstream dump reads. Layer lists mirror the five
/// CustomData domains: vert, edge, corner (loop), face (poly), tessface.
#[derive(Clone, Debug, Default)]
pub struct MeshDebugInfo {
    pub verts_num: i32,
    pub edges_num: i32,
    pub totface_legacy: i32,
    pub faces_num: i32,
    pub deformed_only: bool,
    pub is_original_bmesh: bool,
    pub vert_layers: Vec<LayerInfo>,
    pub edge_layers: Vec<LayerInfo>,
    pub loop_layers: Vec<LayerInfo>,
    pub poly_layers: Vec<LayerInfo>,
    pub tessface_layers: Vec<LayerInfo>,
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

fn render_layers(out: &mut String, key: &str, layers: &[LayerInfo]) {
    out.push_str(&format!("    '{key}': (\n"));
    for layer in layers {
        out.push_str(&layer.render("        "));
    }
    out.push_str("    ),\n");
}

/// Equivalent of `BKE_mesh_debug_info`. `ptr` is rendered as an opaque
/// identifier supplied by the caller (upstream prints the C pointer).
pub fn mesh_debug_info(mesh: &MeshDebugInfo, ptr: usize) -> String {
    let mut out = String::from("{\n");
    out.push_str(&format!("    'ptr': '{ptr:#x}',\n"));
    out.push_str(&format!("    'totvert': {},\n", mesh.verts_num));
    out.push_str(&format!("    'totedge': {},\n", mesh.edges_num));
    out.push_str(&format!("    'totface': {},\n", mesh.totface_legacy));
    out.push_str(&format!("    'faces_num': {},\n", mesh.faces_num));
    out.push_str(&format!(
        "    'runtime.deformed_only': {},\n",
        i32::from(mesh.deformed_only)
    ));
    out.push_str(&format!(
        "    'runtime->is_original_bmesh': {},\n",
        i32::from(mesh.is_original_bmesh)
    ));
    render_layers(&mut out, "vert_layers", &mesh.vert_layers);
    render_layers(&mut out, "edge_layers", &mesh.edge_layers);
    render_layers(&mut out, "loop_layers", &mesh.loop_layers);
    render_layers(&mut out, "poly_layers", &mesh.poly_layers);
    render_layers(&mut out, "tessface_layers", &mesh.tessface_layers);
    out.push_str("}\n");
    out
}

/// Equivalent of `BKE_mesh_debug_print` (debug builds upstream).
pub fn mesh_debug_print(mesh: &MeshDebugInfo, ptr: usize) {
    print!("{}", mesh_debug_info(mesh, ptr));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_mesh_dump() {
        let info = MeshDebugInfo::default();
        let text = mesh_debug_info(&info, 0);
        assert!(text.starts_with("{\n    'ptr': '0x0',\n    'totvert': 0,\n"));
        assert!(text.contains("'vert_layers': (\n    ),\n"));
        assert!(text.ends_with("}\n"));
    }

    #[test]
    fn counts_flags_and_layers() {
        let info = MeshDebugInfo {
            verts_num: 8,
            edges_num: 12,
            totface_legacy: 6,
            faces_num: 6,
            deformed_only: true,
            vert_layers: vec![LayerInfo::new("position", "float3")],
            ..Default::default()
        };
        let text = mesh_debug_info(&info, 0xabc);
        assert!(text.contains("'ptr': '0xabc'"));
        assert!(text.contains("'runtime.deformed_only': 1"));
        assert!(text.contains("        ('position', 'float3'),\n"));
    }
}
