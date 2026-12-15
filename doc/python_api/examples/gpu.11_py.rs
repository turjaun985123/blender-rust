//! GPU compute shader writing a 128x128 RGBA32F texture, drawn as a textured quad.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.11.py";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const SIZE: u32 = 128; pub const TEXTURE_FORMAT: &str = "RGBA32F";
pub const COMPUTE_IMAGE: (u32, &str, &str, &str, &str) = (0, "RGBA32F", "FLOAT_2D", "img_output", "WRITE");
pub const COMPUTE_PUSH_CONSTANT: (&str, &str) = ("FLOAT", "time");
pub const LOCAL_GROUP_SIZE: (u32, u32) = (1, 1);
pub const COMPUTE_SOURCE: &str = "void main() { vec4 pixel = vec4(sin(time / 1.0), gl_GlobalInvocationID.y/128.0, 0.0, 1.0); imageStore(img_output, ivec2(gl_GlobalInvocationID.xy), pixel); }";
pub const VERT_OUT: (&str, &str, &str) = ("smooth", "VEC2", "uvInterp");
pub const PUSH_CONSTANTS: &[(&str, &str)] = &[("MAT4", "viewProjectionMatrix"), ("MAT4", "modelMatrix")];
pub const SAMPLER: (u32, &str, &str) = (0, "FLOAT_2D", "img_input");
pub const VERTEX_IN: &[(u32, &str, &str)] = &[(0, "VEC2", "position"), (1, "VEC2", "uv")];
pub const FRAGMENT_OUT: (u32, &str, &str) = (0, "VEC4", "FragColor");
pub const VERTEX_SOURCE: &str = "void main(){ uvInterp = uv; gl_Position = viewProjectionMatrix * modelMatrix * vec4(position, 0.0, 1.0); }";
pub const FRAGMENT_SOURCE: &str = "void main(){ FragColor = texture(img_input, uvInterp); }";
pub const BATCH: BatchSpec = BatchSpec { primitive: "TRI_STRIP", attributes: &["position", "uv"], indexed: false };
pub const POSITIONS: &[[f64; 2]] = &[[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]];
pub const UVS: &[[f64; 2]] = &[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
pub const TIMER_INTERVAL: f64 = 1.0 / 60.0;
/// Compute-shader pixel for invocation (x, y) at `time` seconds since start.
pub fn compute_pixel(_x: u32, y: u32, time: f64) -> [f64; 4] {
    [(time / 1.0).sin(), y as f64 / 128.0, 0.0, 1.0] }
/// draw(): identity model matrix (Translation(0) @ Scale(1)), sampler,
/// batch, then bind compute image, set time, dispatch 128x128x1.
pub fn draw(elapsed: f64) -> Vec<DrawCommand> { vec![
    uniform("modelMatrix", &[1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0]),
    DrawCommand::UniformSampler("img_input", "texture"), DrawCommand::DrawBatch,
    DrawCommand::UniformSampler("img_output", "texture"), uniform("time", &[elapsed]),
    DrawCommand::DispatchCompute { x: SIZE, y: SIZE, z: 1 }] }
/// Timer: tag every VIEW_3D area for redraw, repeat at 60 Hz.
pub fn draw_timer(area_types: &[&str]) -> (usize, f64) {
    (area_types.iter().filter(|t| **t == "VIEW_3D").count(), TIMER_INTERVAL) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn pixel_and_timer() { assert_eq!(compute_pixel(0, 64, 0.0), [0.0, 0.5, 0.0, 1.0]);
        assert_eq!(draw_timer(&["VIEW_3D", "PROPERTIES"]).0, 1);
        assert!(matches!(draw(1.0).last(), Some(DrawCommand::DispatchCompute { x: 128, .. }))); } }
