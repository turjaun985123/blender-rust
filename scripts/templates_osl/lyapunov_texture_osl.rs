//! Rust equivalent of upstream OSL template `scripts/templates_osl/lyapunov_texture.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/lyapunov_texture.osl";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written";


pub const SHADER_NAME: &str = "node_lyapunov";

/// Lyapunov exponent of the logistic-style sine iteration over the three
/// coordinates of `p`, with fractional pre/main iteration blending.
pub fn lyapunov(p: [f32; 3], iteration_pre: f32, iteration_main: f32, p1: f32, p2: f32) -> f32 {
    let step = |x: f32, c: f32| p1 * (x + c).sin() * (x + c).sin() + p2;
    let iter_pre = iteration_pre.floor() as i32;
    let iter_main = iteration_main.floor() as i32;
    let nabla_pre = iteration_pre - iter_pre as f32;
    let nabla_main = iteration_main - iter_main as f32;
    let mut x = 0.0f32;
    let mut index = 0.0f32;
    let mut iter = 0i32;
    let advance = |x: &mut f32, index: &mut f32, iter: &mut i32, c: f32| {
        *x = step(*x, c);
        let derivation = 2.0 * p1 * (*x + c).sin() * (*x + c).cos();
        if derivation != 0.0 {
            *index += derivation.abs().ln();
            *iter += 1;
        }
    };
    for _ in 0..iter_pre.max(0) {
        for c in p { x = step(x, c); }
    }
    if nabla_pre != 0.0 {
        let x_pre = x;
        for c in p { x = step(x, c); }
        x = x * nabla_pre + x_pre * (1.0 - nabla_pre);
    }
    for _ in 0..iter_main.max(0) {
        for c in p { advance(&mut x, &mut index, &mut iter, c); }
    }
    if nabla_main == 0.0 {
        if iter != 0 { index / iter as f32 } else { 0.0 }
    } else {
        let index_pre = if iter != 0 { index / iter as f32 } else { 0.0 };
        for c in p { advance(&mut x, &mut index, &mut iter, c); }
        let index = if iter != 0 { index / iter as f32 } else { 0.0 };
        index * nabla_main + index_pre * (1.0 - nabla_main)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    pub pos_color: [f32; 3],
    pub mid_color: [f32; 3],
    pub neg_color: [f32; 3],
    pub pre_iteration: f32,
    pub main_iteration: f32,
    pub pos_scale: f32,
    pub neg_scale: f32,
    pub param1: f32,
    pub param2: f32,
    pub fac_type: i32,
    pub render_type: i32,
    pub scale: f32,
    pub pos: [f32; 3],
}
impl Default for Inputs {
    fn default() -> Self {
        Self {
            pos_color: [1.0, 0.0, 0.0], mid_color: [0.0; 3], neg_color: [0.0, 0.0, 1.0],
            pre_iteration: 0.0, main_iteration: 1.0, pos_scale: 0.5, neg_scale: 0.5,
            param1: 2.0, param2: 2.0, fac_type: 0, render_type: 2, scale: 0.25,
            pos: [0.0; 3],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outputs { pub fac: f32, pub color: [f32; 3] }

pub fn evaluate(input: Inputs) -> Outputs {
    let scaled = [input.pos[0] * input.scale, input.pos[1] * input.scale, input.pos[2] * input.scale];
    let mut index = lyapunov(scaled, input.pre_iteration, input.main_iteration, input.param1, input.param2);
    let color;
    if index > 0.0 && input.render_type != 0 {
        index *= input.pos_scale;
        if index > 1.0 { index = 1.0; }
        color = [
            (input.pos_color[0] - input.mid_color[0]) * index + input.mid_color[0],
            (input.pos_color[1] - input.mid_color[1]) * index + input.mid_color[1],
            (input.pos_color[2] - input.mid_color[2]) * index + input.mid_color[2],
        ];
    } else if index < 0.0 && input.render_type != 1 {
        index *= input.neg_scale;
        if index < -1.0 { index = -1.0; }
        color = [
            (input.mid_color[0] - input.neg_color[0]) * index + input.mid_color[0],
            (input.mid_color[1] - input.neg_color[1]) * index + input.mid_color[1],
            (input.mid_color[2] - input.neg_color[2]) * index + input.mid_color[2],
        ];
    } else {
        color = input.mid_color;
    }
    let fac = match input.fac_type {
        0 => 0.5 + index * 0.5,
        1 => index.abs(),
        2 => (color[0] + color[1] + color[2]) * (1.0 / 3.0),
        _ => index,
    };
    Outputs { fac, color }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_iterations_give_mid() {
        let input = Inputs { main_iteration: 0.0, ..Inputs::default() };
        let out = evaluate(input);
        assert_eq!(out.color, [0.0, 0.0, 0.0]);
        assert_eq!(out.fac, 0.5);
    }
    #[test]
    fn exponent_is_finite() {
        assert!(lyapunov([0.1, 0.2, 0.3], 2.0, 8.0, 2.0, 2.0).is_finite());
    }
}
