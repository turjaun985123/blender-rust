// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_debug.hh`
// (commit 7d892b4e). Write-only conversion: tests are written but not run.
//
// Upstream this header only declares two debug-only functions
// (`BM_mesh_debug_info` / `BM_mesh_debug_print`, both `#ifndef NDEBUG`).
// The mesh type they operate on lives in `bmesh_class.hh`; the minimal
// local copy below keeps this file self-contained, and the two functions
// are implemented here in miniature (full port: `bmesh_mesh_debug_cc.rs`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_debug.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One custom-data layer as reported by the debug dump: upstream prints
/// `dict(name=..., struct=..., type=..., ptr=..., elem=...)` per layer type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomDataLayerInfo {
    pub name: String,
    pub struct_name: String,
    pub type_id: i32,
    /// Address of the layer data, kept as an integer so the dump can show it.
    pub ptr: usize,
    pub elem_size: i32,
}

/// Minimal local stand-in for `BMesh`: element counts plus the custom-data
/// layer layout of each domain, which is all the debug dump reads.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub totvert: i32,
    pub totedge: i32,
    pub totface: i32,
    pub vert_layers: Vec<CustomDataLayerInfo>,
    pub edge_layers: Vec<CustomDataLayerInfo>,
    pub loop_layers: Vec<CustomDataLayerInfo>,
    pub poly_layers: Vec<CustomDataLayerInfo>,
}

fn layers_to_string(layers: &[CustomDataLayerInfo], indent: &str, out: &mut String) {
    for layer in layers {
        out.push_str(&format!(
            "{indent}dict(name='{}', struct='{}', type={}, ptr='{:p}', elem={}),\n",
            layer.name,
            layer.struct_name,
            layer.type_id,
            layer.ptr as *const (),
            layer.elem_size
        ));
    }
}

/// `BM_mesh_debug_info`: Python-literal-style description of `bm`.
/// Upstream returns a heap C string the caller frees; here ownership is
/// the returned `String`. Debug-only upstream; gated on
/// `debug_assertions` to mirror `#ifndef NDEBUG`.
#[cfg(any(debug_assertions, test))]
pub fn bm_mesh_debug_info(bm: &BMesh) -> String {
    let indent8 = "        ";
    let mut s = String::from("{\n");
    s.push_str(&format!("    'ptr': '{:p}',\n", bm));
    s.push_str(&format!("    'totvert': {},\n", bm.totvert));
    s.push_str(&format!("    'totedge': {},\n", bm.totedge));
    s.push_str(&format!("    'totface': {},\n", bm.totface));
    for (key, layers) in [
        ("vert_layers", &bm.vert_layers),
        ("edge_layers", &bm.edge_layers),
        ("loop_layers", &bm.loop_layers),
        ("poly_layers", &bm.poly_layers),
    ] {
        s.push_str(&format!("    '{key}': (\n"));
        layers_to_string(layers, indent8, &mut s);
        s.push_str("    ),\n");
    }
    s.push_str("}\n");
    s
}

/// `BM_mesh_debug_print`: print [`bm_mesh_debug_info`] to stdout.
#[cfg(any(debug_assertions, test))]
pub fn bm_mesh_debug_print(bm: &BMesh) {
    print!("{}", bm_mesh_debug_info(bm));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_info_contains_counts_and_layers() {
        let bm = BMesh {
            totvert: 4,
            totedge: 6,
            totface: 4,
            vert_layers: vec![CustomDataLayerInfo {
                name: "position".into(),
                struct_name: "float3".into(),
                type_id: 0,
                ptr: 0,
                elem_size: 12,
            }],
            ..Default::default()
        };
        let info = bm_mesh_debug_info(&bm);
        assert!(info.contains("'totvert': 4"));
        assert!(info.contains("'totface': 4"));
        assert!(info.contains("dict(name='position'"));
        assert!(info.starts_with("{\n") && info.ends_with("}\n"));
    }
}
