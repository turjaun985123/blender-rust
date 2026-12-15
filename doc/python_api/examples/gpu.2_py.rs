//! GPU custom shader: triangle colored by position times brightness.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.2.py";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const INTERFACE_NAME: &str = "my_interface";
pub const VERT_OUT: (&str, &str, &str) = ("smooth", "VEC3", "pos");
pub const PUSH_CONSTANTS: &[(&str, &str)] = &[("MAT4", "viewProjectionMatrix"), ("FLOAT", "brightness")];
pub const VERTEX_IN: &[(u32, &str, &str)] = &[(0, "VEC3", "position")];
pub const FRAGMENT_OUT: (u32, &str, &str) = (0, "VEC4", "FragColor");
pub const VERTEX_SOURCE: &str = "void main(){ pos = position; gl_Position = viewProjectionMatrix * vec4(position, 1.0f); }";
pub const FRAGMENT_SOURCE: &str = "void main(){ FragColor = vec4(pos * brightness, 1.0); }";
pub const COORDS: &[[f64; 3]] = &[[1.0, 1.0, 1.0], [2.0, 0.0, 0.0], [-2.0, -1.0, 3.0]];
pub const BRIGHTNESS: f64 = 0.5;
pub const BATCH: BatchSpec = BatchSpec { primitive: "TRIS", attributes: &["position"], indexed: false };
pub fn fragment_color(pos: [f64; 3], brightness: f64) -> [f64; 4] {
    [pos[0] * brightness, pos[1] * brightness, pos[2] * brightness, 1.0] }
pub fn draw(perspective_matrix: &[f64; 16]) -> Vec<DrawCommand> { vec![
    uniform("viewProjectionMatrix", perspective_matrix), uniform("brightness", &[BRIGHTNESS]),
    DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn color() { assert_eq!(fragment_color(COORDS[2], BRIGHTNESS), [-1.0, -0.5, 1.5, 1.0]); } }
