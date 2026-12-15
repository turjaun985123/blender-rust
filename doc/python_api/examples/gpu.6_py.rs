//! GPU image shader: textured quad in 2D pixel space and in 3D (two snippets).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.6.py";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const IMAGE_NAME: &str = "Untitled";
pub const SHADER: &str = "IMAGE_SCENE_LINEAR_TO_REC709_SRGB";
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Snippet { pub title: &'static str,
    pub batch: BatchSpec, pub handler: (&'static str, &'static str, &'static str), pub binds: bool }
pub const SNIPPETS: &[Snippet] = &[
    Snippet { title: "2D Image", binds: true, handler: DRAW_HANDLER_PIXEL,
        batch: BatchSpec { primitive: "TRI_STRIP", attributes: &["pos", "texCoord"], indexed: false } },
    Snippet { title: "3D Image", binds: false, handler: DRAW_HANDLER,
        batch: BatchSpec { primitive: "TRIS", attributes: &["pos", "texCoord"], indexed: false } }];
pub const POS_2D: &[[f64; 2]] = &[[100.0,100.0],[200.0,100.0],[100.0,200.0],[200.0,200.0]];
pub const POS_3D: &[[f64; 3]] = &[[0.0,0.0,0.0],[0.0,1.0,1.0],[1.0,1.0,1.0],
    [1.0,1.0,1.0],[1.0,0.0,0.0],[0.0,0.0,0.0]];
pub const TEXCOORDS: &[[f64; 2]] = &[[0.0,0.0],[1.0,0.0],[0.0,1.0],[1.0,1.0]];
pub const TEXCOORDS_3D: &[[f64; 2]] = &[[0.0,0.0],[0.0,1.0],[1.0,1.0],[1.0,1.0],[1.0,0.0],[0.0,0.0]];
pub fn setup_steps() -> Vec<&'static str> { vec!["image = bpy.data.images[Untitled]",
    "texture = gpu.texture.from_image(image)"] }
pub fn draw(snippet: &Snippet) -> Vec<DrawCommand> { let mut steps = Vec::new();
    if snippet.binds { steps.push(DrawCommand::BindShader); }
    steps.push(DrawCommand::UniformSampler("image", "texture"));
    steps.push(DrawCommand::DrawBatch); steps }
#[cfg(test)] mod tests { use super::*;
    #[test] fn snippets() { assert_eq!(draw(&SNIPPETS[0]).len(), 3);
        assert_eq!(draw(&SNIPPETS[1]).len(), 2); assert_eq!(POS_3D.len(), TEXCOORDS_3D.len()); } }
