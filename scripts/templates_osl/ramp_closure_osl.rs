//! Rust equivalent of upstream OSL template `scripts/templates_osl/ramp_closure.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/ramp_closure.osl";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "node_ramp_bsdf";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub exponent: f32,
    pub colors: [[f32; 3]; 8],
    pub normal: [f32; 3],
}
impl Default for Inputs {
    fn default() -> Self {
        Self {
            exponent: 10.0,
            colors: [
                [0.8, 0.0, 0.0], [0.0, 0.8, 0.0], [0.0, 0.0, 0.8],
                [0.1; 3], [0.2; 3], [0.3; 3], [0.4; 3], [0.5; 3],
            ],
            normal: [0.0, 0.0, 1.0],
        }
    }
}

/// A ramp closure as data: kind plus the parameters the host evaluates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Closure {
    PhongRamp { normal: [f32; 3], exponent: f32, colors: [[f32; 3]; 8] },
    DiffuseRamp { normal: [f32; 3], colors: [[f32; 3]; 8] },
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs { pub phong: Closure, pub diffuse: Closure }

pub fn evaluate(input: Inputs) -> Outputs {
    Outputs {
        phong: Closure::PhongRamp { normal: input.normal, exponent: input.exponent, colors: input.colors },
        diffuse: Closure::DiffuseRamp { normal: input.normal, colors: input.colors },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_both_closures() {
        let out = evaluate(Inputs::default());
        assert!(matches!(out.phong, Closure::PhongRamp { exponent, .. } if exponent == 10.0));
        assert!(matches!(out.diffuse, Closure::DiffuseRamp { .. }));
    }
}
