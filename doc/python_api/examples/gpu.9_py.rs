//! GPU offscreen view3d: render scene from camera to 512x256, draw texture at (10,10).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.9.py";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const WIDTH: u32 = 512; pub const HEIGHT: u32 = 256;
pub const DRAW_POSITION: (i64, i64) = (10, 10);
pub const DO_COLOR_MANAGEMENT: bool = true;
/// draw(): view matrix is the inverted camera world matrix; projection from
/// calc_matrix_camera at WIDTH x HEIGHT; depth mask off before the blit.
pub fn draw_steps() -> Vec<&'static str> { vec![
    "view_matrix = camera.matrix_world.inverted()",
    "projection_matrix = camera.calc_matrix_camera(depsgraph, x=WIDTH, y=HEIGHT)",
    "offscreen.draw_view3d(scene, view_layer, space_data, region, view, projection, color_management=True)",
    "gpu.state.depth_mask_set(False)", "draw_texture_2d(offscreen.texture_color, (10, 10), WIDTH, HEIGHT)"] }
pub fn draw() -> Vec<DrawCommand> { vec![DrawCommand::State("depth_mask_set", "False"),
    DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn offscreen() { assert_eq!((WIDTH, HEIGHT), (512, 256));
        assert_eq!(DRAW_HANDLER_PIXEL.2, "POST_PIXEL"); assert_eq!(draw_steps().len(), 5); } }
