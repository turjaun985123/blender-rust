// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_debug.cc`
// (commit 7d892b4e). Write-only conversion: tests are written but not run.
//
// Evaluated-mesh info printing to help track down output differences.
// The output can be evaluated as Python literals; `mesh_debug.cc` is the
// equivalent for the plain `Mesh` type. Upstream the whole file is
// `#ifndef NDEBUG`; here the entry points are gated on
// `debug_assertions`, while the data types stay available always.
//
// Local stand-ins: elements are index-addressed entries in `Vec`s (the
// counts upstream reads from `bm->totvert` etc. are the vector lengths),
// and each custom-data domain is a list of layer descriptors carrying the
// fields upstream's `CustomData_debug_info_from_layers` prints.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_debug.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 76;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// One custom-data layer as reported by the debug dump.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomDataLayer {
    /// Layer type name (`CustomData_layertype_name`).
    pub name: String,
    /// File-write struct name for the type.
    pub struct_name: String,
    /// `eCustomDataType` value.
    pub type_id: i32,
    /// Address of the layer data (`CustomData_get_layer`), as an integer.
    pub ptr: usize,
    /// Element size in bytes (`CustomData_sizeof`).
    pub elem_size: i32,
}

/// A custom-data domain (`CustomData`): its layers in storage order.
/// Upstream iterates layer *types* and reports at most one entry per type
/// ("doesn't account for multiple layers"); [`CustomData::debug_info`]
/// reproduces that quirk.
#[derive(Clone, Debug, Default)]
pub struct CustomData {
    pub layers: Vec<CustomDataLayer>,
}

impl CustomData {
    /// `CustomData_debug_info_from_layers`: one
    /// `dict(name=..., struct=..., type=..., ptr=..., elem=...)` line per
    /// distinct layer type present, in ascending type-id order.
    pub fn debug_info(&self, indent: &str, out: &mut String) {
        let mut seen: Vec<i32> = Vec::new();
        let mut layers: Vec<&CustomDataLayer> = self.layers.iter().collect();
        layers.sort_by_key(|layer| layer.type_id);
        for layer in layers {
            if seen.contains(&layer.type_id) {
                continue;
            }
            seen.push(layer.type_id);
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
}

/// Minimal local `BMesh`: element storage (only lengths are read here)
/// plus the four custom-data domains `vdata`/`edata`/`ldata`/`pdata`.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    /// Vertex slots; length is `totvert`.
    pub verts: Vec<()>,
    /// Edge slots; length is `totedge`.
    pub edges: Vec<()>,
    /// Face slots; length is `totface`.
    pub faces: Vec<()>,
    pub vdata: CustomData,
    pub edata: CustomData,
    pub ldata: CustomData,
    pub pdata: CustomData,
}

impl BMesh {
    pub fn totvert(&self) -> i32 {
        self.verts.len() as i32
    }
    pub fn totedge(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn totface(&self) -> i32 {
        self.faces.len() as i32
    }
}

/// `BM_mesh_debug_info`: build the Python-literal-style dump. Upstream
/// returns a heap string freed by the caller with `MEM_delete`; here the
/// returned `String` owns it.
#[cfg(any(debug_assertions, test))]
pub fn bm_mesh_debug_info(bm: &BMesh) -> String {
    let indent8 = "        ";
    let mut s = String::from("{\n");
    s.push_str(&format!("    'ptr': '{:p}',\n", bm));
    s.push_str(&format!("    'totvert': {},\n", bm.totvert()));
    s.push_str(&format!("    'totedge': {},\n", bm.totedge()));
    s.push_str(&format!("    'totface': {},\n", bm.totface()));

    s.push_str("    'vert_layers': (\n");
    bm.vdata.debug_info(indent8, &mut s);
    s.push_str("    ),\n");

    s.push_str("    'edge_layers': (\n");
    bm.edata.debug_info(indent8, &mut s);
    s.push_str("    ),\n");

    s.push_str("    'loop_layers': (\n");
    bm.ldata.debug_info(indent8, &mut s);
    s.push_str("    ),\n");

    s.push_str("    'poly_layers': (\n");
    bm.pdata.debug_info(indent8, &mut s);
    s.push_str("    ),\n");

    s.push_str("}\n");
    s
}

/// `BM_mesh_debug_print`: print the dump and flush stdout.
#[cfg(any(debug_assertions, test))]
pub fn bm_mesh_debug_print(bm: &BMesh) {
    use std::io::Write;
    let info = bm_mesh_debug_info(bm);
    println!("{info}");
    let _ = std::io::stdout().flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(name: &str, type_id: i32) -> CustomDataLayer {
        CustomDataLayer {
            name: name.into(),
            struct_name: "float".into(),
            type_id,
            ptr: 0,
            elem_size: 4,
        }
    }

    #[test]
    fn dump_shape_and_counts() {
        let bm = BMesh {
            verts: vec![(); 3],
            edges: vec![(); 3],
            faces: vec![(); 1],
            ..Default::default()
        };
        let info = bm_mesh_debug_info(&bm);
        assert!(info.contains("'totvert': 3"));
        assert!(info.contains("'totedge': 3"));
        assert!(info.contains("'totface': 1"));
        assert!(info.contains("'vert_layers': (\n    ),"));
        assert!(info.ends_with("}\n"));
    }

    #[test]
    fn duplicate_layer_types_reported_once_sorted() {
        let mut bm = BMesh::default();
        bm.ldata.layers = vec![layer("uv", 5), layer("uv2", 5), layer("pin", 2)];
        let info = bm_mesh_debug_info(&bm);
        let pin = info.find("name='pin'").unwrap();
        let uv = info.find("name='uv'").unwrap();
        assert!(pin < uv, "ascending type order");
        assert!(!info.contains("uv2"), "one entry per type, as upstream");
    }
}
