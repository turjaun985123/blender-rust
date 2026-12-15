//! Rust equivalent of upstream OSL template `scripts/templates_osl/basic_shader.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/basic_shader.osl";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "basic_shader";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs { pub in_float: f32, pub in_color: [f32; 3] }
impl Default for Inputs {
    fn default() -> Self { Self { in_float: 1.0, in_color: [1.0, 1.0, 1.0] } }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs { pub out_float: f32, pub out_color: [f32; 3] }

pub fn evaluate(input: Inputs) -> Outputs {
    Outputs {
        out_float: input.in_float * 2.0,
        out_color: [input.in_color[0] * 2.0, input.in_color[1] * 2.0, input.in_color[2] * 2.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doubles_inputs() {
        let out = evaluate(Inputs::default());
        assert_eq!(out.out_float, 2.0);
        assert_eq!(out.out_color, [2.0, 2.0, 2.0]);
    }
}
