//! Rust port of upstream Blender test file `tests/python/eevee_render_tests.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/eevee_render_tests.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 559;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live EEVEE render subprocess and image comparison omitted; lit-material detection and arguments modelled";

//! EEVEE render-test harness, including detection of scenes that use lit
//! materials (which need the lit-material setup path).
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct ShaderNode { pub kind: &'static str, pub inputs: Vec<usize> }
#[derive(Clone, Debug, Default)]
pub struct NodeTree { pub nodes: Vec<ShaderNode>, pub output: Option<usize> }
const LIT_NODES: &[&str] = &["BSDF_PRINCIPLED","BSDF_DIFFUSE","BSDF_GLOSSY","BSDF_GLASS",
    "BSDF_REFRACTION","BSDF_TOON","BSDF_TRANSPARENT","BSDF_TRANSLUCENT","BSDF_VELVET","EEVEE_SPECULAR"];
pub fn node_tree_is_lit(tree: &NodeTree, visited: &mut BTreeSet<usize>) -> bool {
    fn walk(tree: &NodeTree, index: usize, visited: &mut BTreeSet<usize>) -> bool {
        if !visited.insert(index) { return false; }
        let Some(node) = tree.nodes.get(index) else { return false };
        LIT_NODES.contains(&node.kind) || node.inputs.iter().any(|&i| walk(tree, i, visited))
    }
    tree.output.is_some_and(|o| walk(tree, o, visited))
}
#[derive(Clone, Debug, Default)]
pub struct Material { pub use_nodes: bool, pub tree: NodeTree }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub materials: Vec<Material> }
pub fn uses_any_lit_material(scene: &Scene) -> bool {
    scene.materials.iter().any(|m| m.use_nodes && node_tree_is_lit(&m.tree, &mut BTreeSet::new()))
}
pub fn setup(scene: &Scene) -> Vec<&'static str> {
    if uses_any_lit_material(scene) { vec!["enable_lit_materials", "bake_lightprobe"] } else { vec![] }
}
#[derive(Clone, Debug)]
pub struct EeveeReport { pub batch: bool, pub gpu_backend: Option<String> }
impl EeveeReport {
    pub fn get_render_arguments(&self, filepath: &str, output: &str) -> Vec<String> {
        vec!["-b".into(), filepath.into(), "-E".into(), "BLENDER_EEVEE_NEXT".into(),
            "-o".into(), output.into(), "-f".into(), "1".into()]
    }
}
pub fn get_arguments(filepath: &str, output_filepath: &str) -> Vec<String> {
    EeveeReport{batch:false, gpu_backend:None}.get_render_arguments(filepath, output_filepath)
}
#[derive(Clone, Debug, Default)]
pub struct Args { pub blender: String, pub testdir: String, pub outdir: String,
    pub oiiotool: String, pub batch: bool, pub gpu_backend: Option<String> }
pub fn create_argparse(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default(); let mut i = 0;
    while i < argv.len() {
        let value = |i: &mut usize| { *i += 1; argv.get(*i).cloned().ok_or("missing value".to_string()) };
        match argv[i].as_str() {
            "--blender" => args.blender = value(&mut i)?,
            "--testdir" => args.testdir = value(&mut i)?,
            "--outdir" => args.outdir = value(&mut i)?,
            "--oiiotool" => args.oiiotool = value(&mut i)?,
            "--batch" => args.batch = true,
            "--gpu-backend" => args.gpu_backend = Some(value(&mut i)?),
            other => return Err(format!("unknown argument {other}")),
        }
        i += 1;
    }
    if args.blender.is_empty() || args.testdir.is_empty() { return Err("missing required argument".into()); }
    Ok(args)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lit_scene() -> Scene {
        Scene{materials:vec![Material{use_nodes:true, tree:NodeTree{
            nodes:vec![ShaderNode{kind:"BSDF_PRINCIPLED",inputs:vec![]},
                      ShaderNode{kind:"OUTPUT_MATERIAL",inputs:vec![0]}],
            output:Some(1)}}]}
    }
    #[test] fn lit_material_detected_through_output() {
        assert!(uses_any_lit_material(&lit_scene()));
        assert_eq!(setup(&lit_scene()).len(), 2);
    }
    #[test] fn unlit_and_nodeless_scenes_skip_setup() {
        let emission = Scene{materials:vec![Material{use_nodes:true, tree:NodeTree{
            nodes:vec![ShaderNode{kind:"EMISSION",inputs:vec![]},
                      ShaderNode{kind:"OUTPUT_MATERIAL",inputs:vec![0]}], output:Some(1)}}]};
        assert!(!uses_any_lit_material(&emission));
        assert!(setup(&Scene::default()).is_empty());
    }
    #[test] fn cyclic_node_graph_terminates() {
        let tree = NodeTree{nodes:vec![ShaderNode{kind:"MIX_SHADER",inputs:vec![0]}], output:Some(0)};
        assert!(!node_tree_is_lit(&tree, &mut BTreeSet::new()));
    }
    #[test] fn arguments_and_argparse() {
        assert!(get_arguments("eevee.blend", "/tmp/o/").contains(&"BLENDER_EEVEE_NEXT".to_string()));
        let argv: Vec<String> = ["--blender","b","--testdir","t","--outdir","o","--oiiotool","i"]
            .iter().map(|s| s.to_string()).collect();
        assert!(create_argparse(&argv).is_ok());
        assert!(create_argparse(&[]).is_err());
    }
}
