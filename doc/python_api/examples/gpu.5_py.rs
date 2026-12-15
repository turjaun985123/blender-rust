//! GPU 2D uniform-color quad in pixel space (POST_PIXEL).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.5.py";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const VERTICES: &[[f64; 2]] = &[[100.0, 100.0], [300.0, 100.0], [100.0, 200.0], [300.0, 200.0]];
pub const INDICES: &[(usize, usize, usize)] = &[(0, 1, 2), (2, 1, 3)];
pub const SHADER: &str = "UNIFORM_COLOR";
pub const BATCH: BatchSpec = BatchSpec { primitive: "TRIS", attributes: &["pos"], indexed: true };
pub const COLOR: [f64; 4] = [0.0, 0.5, 0.5, 1.0];
pub fn triangles() -> Vec<[[f64; 2]; 3]> { INDICES.iter()
    .map(|&(a, b, c)| [VERTICES[a], VERTICES[b], VERTICES[c]]).collect() }
pub fn draw() -> Vec<DrawCommand> { vec![uniform("color", &COLOR), DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn quad() { assert_eq!(triangles().len(), 2);
        assert_eq!(DRAW_HANDLER_PIXEL.2, "POST_PIXEL"); } }
