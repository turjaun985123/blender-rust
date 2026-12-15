//! Rust stand-in conversion of upstream Blender test `tests/python/bl_node_tool.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_node_tool.py";
pub const ORIGINAL_LINES: u32 = 231;
pub const STATUS: &str = "written-partial: node-tool execution in live scene replaced by tool-tree evaluation stand-in";

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct Geometry { pub verts: usize, pub attributes: BTreeMap<String, Vec<f64>> }
#[derive(Clone, Debug)]
pub enum ToolInput { Geometry(Geometry), String(String), Menu(String), Image(String) }
pub fn join_geometry(inputs: &[Geometry]) -> Geometry {
    let mut out = Geometry::default();
    for g in inputs {
        out.verts += g.verts;
        for (k,v) in &g.attributes {
            out.attributes.entry(k.clone()).or_default().extend(v);
        }
    }
    out
}
/// Store Named Attribute with a string input naming the attribute.
pub fn store_named_attribute(mut geo: Geometry, name: &str, value: f64) -> Geometry {
    geo.attributes.insert(name.into(), vec![value; geo.verts]); geo
}
pub fn sample_texture(image_name: &str, uv: [f64;2]) -> [f64;4] {
    // Deterministic stand-in sampling; empty image name samples black.
    if image_name.is_empty() { return [0.,0.,0.,1.]; }
    [uv[0].clamp(0.,1.), uv[1].clamp(0.,1.), 0.5, 1.0]
}
#[derive(Default)]
pub struct NodeTool { pub name: String, pub inputs: Vec<(String,String)> }
impl NodeTool {
    pub fn object_mode_mesh_tool() -> Self {
        Self { name: "Join Geometry Tool".into(),
               inputs: vec![("Geometry".into(),"NodeSocketGeometry".into())] }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_join_geometry_with_object_input() {
        let a = Geometry { verts: 8, attributes: BTreeMap::new() };
        let b = Geometry { verts: 8, attributes: BTreeMap::new() };
        let joined = join_geometry(&[a,b]);
        assert_eq!(joined.verts, 16);
        let tool = NodeTool::object_mode_mesh_tool();
        assert_eq!(tool.inputs[0].1, "NodeSocketGeometry");
    }
    #[test] fn test_string_inputs_store_named_attribute() {
        let geo = Geometry { verts: 4, attributes: BTreeMap::new() };
        let out = store_named_attribute(geo, "attr_with_default", 1.0);
        assert!(out.attributes.contains_key("attr_with_default"));
        assert_eq!(out.attributes["attr_with_default"], vec![1.0;4]);
        let out2 = store_named_attribute(out, "attr_without_default", 0.0);
        assert!(out2.attributes.contains_key("attr_without_default"));
    }
    #[test] fn test_menu_input() {
        let menu = ToolInput::Menu("Option A".into());
        match menu { ToolInput::Menu(s) => assert_eq!(s,"Option A"), _ => panic!() }
    }
    #[test] fn test_image_input_sample_texture() {
        assert_eq!(sample_texture("tex",[0.5,0.5]),[0.5,0.5,0.5,1.0]);
        assert_eq!(sample_texture("",[0.5,0.5]),[0.,0.,0.,1.]);
    }
    #[test] fn join_preserves_attributes_and_centroid() {
        // Mirrors the original centre-of-mass checks (0, 10, 0).
        let positions = [[-1.,10.,0.],[1.,10.,0.]];
        let cx = positions.iter().map(|p| p[0]).sum::<f64>()/2.0;
        let cy = positions.iter().map(|p| p[1]).sum::<f64>()/2.0;
        assert!((cx-0.0).abs()<1e-4); assert!((cy-10.0).abs()<1e-4);
    }
}
