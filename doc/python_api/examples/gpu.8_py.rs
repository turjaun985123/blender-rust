//! GPU offscreen readback: 10 random rings rendered, pixels copied into an image.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.8.py";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written-partial: bpy/gpu shader, batch and draw-handler execution (shader/batch/draw data and math written)";
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchSpec { pub primitive: &'static str, pub attributes: &'static [&'static str], pub indexed: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand { UniformFloat(&'static str, Vec<f64>), UniformSampler(&'static str, &'static str),
    State(&'static str, &'static str), BindShader, DrawBatch, DispatchCompute { x: u32, y: u32, z: u32 } }
pub const DRAW_HANDLER: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_VIEW");
pub const DRAW_HANDLER_PIXEL: (&str, &str, &str) = ("SpaceView3D", "WINDOW", "POST_PIXEL");
pub fn uniform(name: &'static str, values: &[f64]) -> DrawCommand { DrawCommand::UniformFloat(name, values.to_vec()) }

pub const IMAGE_NAME: &str = "Generated Image";
pub const WIDTH: u32 = 512; pub const HEIGHT: u32 = 512; pub const RING_AMOUNT: u32 = 10;
pub const CLEAR_COLOR: [f64; 4] = [0.0, 0.0, 0.0, 0.0];
pub const RING_SEGMENTS: u32 = 20; pub const RING_COLOR: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
/// Random ring parameters from supplied samples: center in [-1,1]^2,
/// radius in [0.1, 1] (uniform ranges in the original).
pub fn rings(samples: &[[f64; 3]]) -> Vec<([f64; 2], f64)> { samples.iter().take(RING_AMOUNT as usize)
    .map(|s| ([-1.0 + 2.0 * s[0], -1.0 + 2.0 * s[1]], 0.1 + 0.9 * s[2])).collect() }
pub const BUFFER_LEN: usize = (WIDTH * HEIGHT * 4) as usize;
/// Readback -> image: create if missing, scale, assign flattened pixels.
pub fn image_steps(image_exists: bool) -> Vec<&'static str> { let mut steps =
    vec!["fb.read_color(0, 0, WIDTH, HEIGHT, 4, 0, FLOAT)", "offscreen.free()"];
    if !image_exists { steps.push("bpy.data.images.new(Generated Image, WIDTH, HEIGHT)"); }
    steps.extend(["image.scale(WIDTH, HEIGHT)", "buffer.dimensions = WIDTH*HEIGHT*4",
        "image.pixels[:] = buffer"]); steps }
#[cfg(test)] mod tests { use super::*;
    #[test] fn readback() { assert_eq!(BUFFER_LEN, 512 * 512 * 4);
        assert_eq!(image_steps(false).len(), 6); assert_eq!(image_steps(true).len(), 5); } }
