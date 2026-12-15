//! GPU builtin shaders: 3D points and 3D lines with a single color (two snippets).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.1.py";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const COORDS: &[[f64; 3]] = &[[1.0, 1.0, 1.0], [-2.0, 0.0, 0.0], [-2.0, -1.0, 3.0], [0.0, 1.0, 1.0]];
pub const COLOR: [f64; 4] = [1.0, 1.0, 0.0, 1.0];
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Snippet { pub title: &'static str,
    pub shader: &'static str, pub batch: BatchSpec }
pub const SNIPPETS: &[Snippet] = &[
    Snippet { title: "3D Points with Single Color", shader: "POINT_UNIFORM_COLOR",
        batch: BatchSpec { primitive: "POINTS", attributes: &["pos"], indexed: false } },
    Snippet { title: "3D Lines with Single Color", shader: "POLYLINE_UNIFORM_COLOR",
        batch: BatchSpec { primitive: "LINES", attributes: &["pos"], indexed: false } }];
pub const POINT_SIZE: f64 = 4.5; pub const LINE_WIDTH: f64 = 4.5;
pub fn draw_points() -> Vec<DrawCommand> { vec![uniform("color", &COLOR),
    DrawCommand::State("point_size_set", "4.5"), DrawCommand::DrawBatch] }
/// viewportSize is viewport_get()[2:] (width, height of the viewport).
pub fn draw_lines(viewport: [f64; 4]) -> Vec<DrawCommand> { vec![
    uniform("viewportSize", &viewport[2..]), uniform("lineWidth", &[LINE_WIDTH]),
    uniform("color", &COLOR), DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn snippets() { assert_eq!(SNIPPETS.len(), 2); assert_eq!(COORDS.len(), 4);
        assert_eq!(draw_lines([0.0, 0.0, 800.0, 600.0])[0],
            uniform("viewportSize", &[800.0, 600.0])); } }
