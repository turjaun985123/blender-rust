//! GPU polyline cube: 8 corners, 12 indexed edges, red lines.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.3.py";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const COORDS: &[[f64; 3]] = &[[-1.0,-1.0,-1.0],[1.0,-1.0,-1.0],[-1.0,1.0,-1.0],[1.0,1.0,-1.0],
    [-1.0,-1.0,1.0],[1.0,-1.0,1.0],[-1.0,1.0,1.0],[1.0,1.0,1.0]];
pub const INDICES: &[(usize, usize)] = &[(0,1),(0,2),(1,3),(2,3),(4,5),(4,6),(5,7),(6,7),
    (0,4),(1,5),(2,6),(3,7)];
pub const SHADER: &str = "POLYLINE_UNIFORM_COLOR";
pub const BATCH: BatchSpec = BatchSpec { primitive: "LINES", attributes: &["pos"], indexed: true };
pub const LINE_WIDTH: f64 = 4.5; pub const COLOR: [f64; 4] = [1.0, 0.0, 0.0, 1.0];
pub fn edge_endpoints() -> Vec<([f64; 3], [f64; 3])> {
    INDICES.iter().map(|&(a, b)| (COORDS[a], COORDS[b])).collect() }
pub fn draw(viewport: [f64; 4]) -> Vec<DrawCommand> { vec![
    uniform("viewportSize", &viewport[2..]), uniform("lineWidth", &[LINE_WIDTH]),
    uniform("color", &COLOR), DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn cube() { assert_eq!(edge_endpoints().len(), 12);
        assert!(INDICES.iter().all(|&(a, b)| a < 8 && b < 8 && a != b)); } }
