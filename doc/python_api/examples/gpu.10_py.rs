//! GPU custom shader: dashed line strip via arc-length varying and step/discard.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/gpu.10.py";
pub const ORIGINAL_LINES: u32 = 67;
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
pub const VERT_OUT: (&str, &str, &str) = ("smooth", "FLOAT", "v_ArcLength");
pub const PUSH_CONSTANTS: &[(&str, &str)] = &[("MAT4", "u_ViewProjectionMatrix"), ("FLOAT", "u_Scale")];
pub const VERTEX_IN: &[(u32, &str, &str)] = &[(0, "VEC3", "position"), (1, "FLOAT", "arcLength")];
pub const FRAGMENT_OUT: (u32, &str, &str) = (0, "VEC4", "FragColor");
pub const VERTEX_SOURCE: &str = "void main(){ v_ArcLength = arcLength; gl_Position = u_ViewProjectionMatrix * vec4(position, 1.0f); }";
pub const FRAGMENT_SOURCE: &str = "void main(){ if (step(sin(v_ArcLength * u_Scale), 0.5) == 1) discard; FragColor = vec4(1.0); }";
pub const POINT_COUNT: usize = 5; pub const COORD_SCALE: f64 = 5.0; pub const U_SCALE: f64 = 10.0;
pub const BATCH: BatchSpec = BatchSpec { primitive: "LINE_STRIP",
    attributes: &["position", "arcLength"], indexed: false };
/// Cumulative arc lengths starting at 0 (random coords scaled by 5 in the example).
pub fn arc_lengths(coords: &[[f64; 3]]) -> Vec<f64> { let mut lengths = vec![0.0];
    for pair in coords.windows(2) { let d = ((pair[0][0]-pair[1][0]).powi(2)
        + (pair[0][1]-pair[1][1]).powi(2) + (pair[0][2]-pair[1][2]).powi(2)).sqrt();
        lengths.push(lengths.last().unwrap() + d); } lengths }
/// Fragment discard test: step(sin(arc * scale), 0.5) == 1.
pub fn fragment_discarded(arc_length: f64, scale: f64) -> bool {
    (arc_length * scale).sin() >= 0.5 }
pub fn draw(perspective_matrix: &[f64; 16]) -> Vec<DrawCommand> { vec![
    uniform("u_ViewProjectionMatrix", perspective_matrix), uniform("u_Scale", &[U_SCALE]),
    DrawCommand::DrawBatch] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn arc() { assert_eq!(arc_lengths(&[[0.0; 3], [3.0, 4.0, 0.0]]), vec![0.0, 5.0]);
        assert!(fragment_discarded(std::f64::consts::FRAC_PI_2, 1.0)); } }
