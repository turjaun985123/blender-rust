//! GPU smooth-color mesh: foreach_get vertices/triangles, random vertex colors, depth test.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.4.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const SHADER: &str = "SMOOTH_COLOR";
pub const BATCH: BatchSpec = BatchSpec { primitive: "TRIS", attributes: &["pos", "color"], indexed: true };
/// Flattened foreach_get buffers: vertices (n*3 floats), loop-triangle
/// indices (m*3 ints). `calc_loop_triangles` precedes the reads.
pub fn flatten_vertices(vertices: &[[f64; 3]]) -> Vec<f64> {
    vertices.iter().flat_map(|v| v.iter().copied()).collect() }
pub fn flatten_indices(triangles: &[[usize; 3]]) -> Vec<usize> {
    triangles.iter().flat_map(|t| t.iter().copied()).collect() }
/// Random RGBA per vertex with alpha 1, from supplied random samples.
pub fn vertex_colors(samples: &[[f64; 3]]) -> Vec<[f64; 4]> {
    samples.iter().map(|s| [s[0], s[1], s[2], 1.0]).collect() }
pub fn draw() -> Vec<DrawCommand> { vec![
    DrawCommand::State("depth_test_set", "LESS_EQUAL"),
    DrawCommand::State("depth_mask_set", "True"), DrawCommand::DrawBatch,
    DrawCommand::State("depth_mask_set", "False")] }
pub fn setup_steps() -> Vec<&'static str> { vec!["mesh.calc_loop_triangles()",
    "vertices.foreach_get(co)", "loop_triangles.foreach_get(vertices)",
    "batch_for_shader(SMOOTH_COLOR, TRIS, pos+color, indices)"] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn buffers() { assert_eq!(flatten_vertices(&[[1.0, 2.0, 3.0]]), vec![1.0, 2.0, 3.0]);
        assert_eq!(vertex_colors(&[[0.1, 0.2, 0.3]])[0][3], 1.0); assert_eq!(draw().len(), 4); } }
