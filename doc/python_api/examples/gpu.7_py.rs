//! GPU offscreen: render 21 circles to a 512x512 target, draw it transformed.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.7.py";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const OFFSCREEN_SIZE: (u32, u32) = (512, 512);
pub const CLEAR_COLOR: [f64; 4] = [0.0, 0.0, 0.0, 0.0];
pub const CIRCLE_AMOUNT: i64 = 10; pub const CIRCLE_RADIUS: f64 = 0.5;
pub const CIRCLE_SEGMENTS: u32 = 200; pub const CIRCLE_COLOR: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
/// Circle centers: x = i/amount for i in -amount..=amount, y = 0.
pub fn circle_centers() -> Vec<[f64; 2]> { (-CIRCLE_AMOUNT..=CIRCLE_AMOUNT)
    .map(|i| [i as f64 / CIRCLE_AMOUNT as f64, 0.0]).collect() }
pub const VERT_OUT: (&str, &str, &str) = ("smooth", "VEC2", "uvInterp");
pub const PUSH_CONSTANTS: &[(&str, &str)] = &[("MAT4", "viewProjectionMatrix"), ("MAT4", "modelMatrix")];
pub const SAMPLER: (u32, &str, &str) = (0, "FLOAT_2D", "image");
pub const VERTEX_IN: &[(u32, &str, &str)] = &[(0, "VEC2", "position"), (1, "VEC2", "uv")];
pub const FRAGMENT_OUT: (u32, &str, &str) = (0, "VEC4", "FragColor");
pub const VERTEX_SOURCE: &str = "void main(){ uvInterp = uv; gl_Position = viewProjectionMatrix * modelMatrix * vec4(position, 0.0, 1.0); }";
pub const FRAGMENT_SOURCE: &str = "void main(){ FragColor = texture(image, uvInterp); }";
pub const BATCH: BatchSpec = BatchSpec { primitive: "TRI_STRIP", attributes: &["position", "uv"], indexed: false };
/// Model matrix Translation(1,2,3) @ Scale(3), row-major.
pub const MODEL_MATRIX: [f64; 16] = [3.0,0.0,0.0,1.0, 0.0,3.0,0.0,2.0,
    0.0,0.0,3.0,3.0, 0.0,0.0,0.0,1.0];
pub fn offscreen_steps() -> Vec<&'static str> { vec!["GPUOffScreen(512, 512)", "offscreen.bind()",
    "fb.clear(color=(0,0,0,0))", "matrix.push_pop()", "load_matrix(Identity)",
    "load_projection_matrix(Identity)", "draw_circle_2d x21"] }
pub fn draw() -> Vec<DrawCommand> { vec![uniform("modelMatrix", &MODEL_MATRIX),
    DrawCommand::UniformSampler("image", "offscreen.texture_color"), DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn circles() { let centers = circle_centers(); assert_eq!(centers.len(), 21);
        assert_eq!(centers[0], [-1.0, 0.0]); assert_eq!(centers[20], [1.0, 0.0]); } }
