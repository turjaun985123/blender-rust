//! Rust port of `source/blender/nodes/intern/geometry_nodes_closure_builtin.cc`
//! (upstream 7d892b4e). Multi-functions backing builtin closures (float /
//! vector / RGB curves, color ramp), each copying its curve/ramp data so
//! closure lifetime is decoupled from the source. Evaluation is over
//! stand-in piecewise-linear tables; signatures, zero defaults and the
//! RGB alpha pass-through mirror upstream.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_closure_builtin.cc";
pub const ORIGINAL_LINES: u32 = 237;
pub const STATUS: &str =
    "written-partial: real CurveMapping/ColorBand evaluation omitted (piecewise-linear stand-in curves)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClosureSocketValueType {
    None,
    FloatCurve,
    VectorCurves,
    RgbCurves,
    ColorRamp,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiFunctionSignature {
    pub name: &'static str,
    /// Index 0 is the single input, index 1 the single output.
    pub params: [(&'static str, &'static str); 2],
}

pub const FLOAT_CURVE_SIGNATURE: MultiFunctionSignature = MultiFunctionSignature {
    name: "Float Curve Closure",
    params: [("Input", "float"), ("Output", "float")],
};
pub const VECTOR_CURVES_SIGNATURE: MultiFunctionSignature = MultiFunctionSignature {
    name: "Vector Curves Closure",
    params: [("Input", "float3"), ("Output", "float3")],
};
pub const RGB_CURVES_SIGNATURE: MultiFunctionSignature = MultiFunctionSignature {
    name: "RGB Curves Closure",
    params: [("Input", "ColorGeometry4f"), ("Output", "ColorGeometry4f")],
};
pub const COLOR_RAMP_SIGNATURE: MultiFunctionSignature = MultiFunctionSignature {
    name: "Color Ramp Closure",
    params: [("Input", "float"), ("Output", "ColorGeometry4f")],
};

/// Stand-in curve: sorted (x, y) control points, clamped at the ends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveTable {
    pub points: Vec<(f32, f32)>,
}

impl CurveTable {
    pub fn identity() -> Self {
        Self { points: vec![(0.0, 0.0), (1.0, 1.0)] }
    }
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() {
            return x;
        }
        if x <= self.points[0].0 {
            return self.points[0].1;
        }
        for pair in self.points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if x <= x1 {
                if (x1 - x0).abs() < f32::EPSILON {
                    return y1;
                }
                return y0 + (x - x0) / (x1 - x0) * (y1 - y0);
            }
        }
        self.points[self.points.len() - 1].1
    }
}

/// Stand-in CurveMapping: one curve per channel.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMappingStandIn {
    pub channels: [CurveTable; 4],
}

impl Default for CurveMappingStandIn {
    fn default() -> Self {
        Self {
            channels: [
                CurveTable::identity(),
                CurveTable::identity(),
                CurveTable::identity(),
                CurveTable::identity(),
            ],
        }
    }
}

/// Stand-in ColorBand: sorted (position, RGBA) stops.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorRampStandIn {
    pub stops: Vec<(f32, [f32; 4])>,
}

impl ColorRampStandIn {
    pub fn evaluate(&self, x: f32) -> [f32; 4] {
        if self.stops.is_empty() {
            return [0.0; 4];
        }
        if x <= self.stops[0].0 {
            return self.stops[0].1;
        }
        for pair in self.stops.windows(2) {
            let (x0, c0) = pair[0];
            let (x1, c1) = pair[1];
            if x <= x1 {
                let t = if (x1 - x0).abs() < f32::EPSILON {
                    1.0
                } else {
                    (x - x0) / (x1 - x0)
                };
                let mut out = [0.0; 4];
                for i in 0..4 {
                    out[i] = c0[i] + t * (c1[i] - c0[i]);
                }
                return out;
            }
        }
        self.stops[self.stops.len() - 1].1
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BuiltinClosureFunction {
    FloatCurve(CurveMappingStandIn),
    VectorCurves(CurveMappingStandIn),
    RgbCurves(CurveMappingStandIn),
    ColorRamp(ColorRampStandIn),
}

impl BuiltinClosureFunction {
    pub fn signature(&self) -> &'static MultiFunctionSignature {
        match self {
            Self::FloatCurve(_) => &FLOAT_CURVE_SIGNATURE,
            Self::VectorCurves(_) => &VECTOR_CURVES_SIGNATURE,
            Self::RgbCurves(_) => &RGB_CURVES_SIGNATURE,
            Self::ColorRamp(_) => &COLOR_RAMP_SIGNATURE,
        }
    }
    pub fn closure_type(&self) -> ClosureSocketValueType {
        match self {
            Self::FloatCurve(_) => ClosureSocketValueType::FloatCurve,
            Self::VectorCurves(_) => ClosureSocketValueType::VectorCurves,
            Self::RgbCurves(_) => ClosureSocketValueType::RgbCurves,
            Self::ColorRamp(_) => ClosureSocketValueType::ColorRamp,
        }
    }
    /// Upstream `hash_unique` adds a zero id byte plus the data pointer.
    pub fn hash_id(&self) -> i8 {
        0
    }
    pub fn call_float(&self, inputs: &[f32]) -> Vec<f32> {
        match self {
            Self::FloatCurve(m) => inputs.iter().map(|&x| m.channels[0].evaluate(x)).collect(),
            _ => inputs.to_vec(),
        }
    }
    pub fn call_vector(&self, inputs: &[[f32; 3]]) -> Vec<[f32; 3]> {
        match self {
            Self::VectorCurves(m) => inputs
                .iter()
                .map(|v| {
                    [
                        m.channels[0].evaluate(v[0]),
                        m.channels[1].evaluate(v[1]),
                        m.channels[2].evaluate(v[2]),
                    ]
                })
                .collect(),
            _ => inputs.to_vec(),
        }
    }
    pub fn call_rgb(&self, inputs: &[[f32; 4]]) -> Vec<[f32; 4]> {
        match self {
            Self::RgbCurves(m) => inputs
                .iter()
                .map(|c| {
                    [
                        m.channels[0].evaluate(c[0]),
                        m.channels[1].evaluate(c[1]),
                        m.channels[2].evaluate(c[2]),
                        c[3], // Alpha passes through unchanged upstream.
                    ]
                })
                .collect(),
            _ => inputs.to_vec(),
        }
    }
    pub fn call_ramp(&self, inputs: &[f32]) -> Vec<[f32; 4]> {
        match self {
            Self::ColorRamp(ramp) => inputs.iter().map(|&x| ramp.evaluate(x)).collect(),
            _ => inputs.iter().map(|_| [0.0; 4]).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultInput {
    Float(f32),
    Vector([f32; 3]),
    Color([f32; 4]),
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuiltinClosure {
    pub function: BuiltinClosureFunction,
    pub default_input: DefaultInput,
}

pub fn closure_from_float_curve_mapping(mapping: &CurveMappingStandIn) -> BuiltinClosure {
    BuiltinClosure {
        function: BuiltinClosureFunction::FloatCurve(mapping.clone()),
        default_input: DefaultInput::Float(0.0),
    }
}

pub fn closure_from_vector_curves_mapping(mapping: &CurveMappingStandIn) -> BuiltinClosure {
    BuiltinClosure {
        function: BuiltinClosureFunction::VectorCurves(mapping.clone()),
        default_input: DefaultInput::Vector([0.0; 3]),
    }
}

pub fn closure_from_rgb_curves_mapping(mapping: &CurveMappingStandIn) -> BuiltinClosure {
    BuiltinClosure {
        function: BuiltinClosureFunction::RgbCurves(mapping.clone()),
        default_input: DefaultInput::Color([0.0; 4]),
    }
}

pub fn closure_from_color_ramp(ramp: &ColorRampStandIn) -> BuiltinClosure {
    BuiltinClosure {
        function: BuiltinClosureFunction::ColorRamp(ramp.clone()),
        default_input: DefaultInput::Float(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_curve_evaluates_channel_zero() {
        let mut mapping = CurveMappingStandIn::default();
        mapping.channels[0] = CurveTable { points: vec![(0.0, 0.0), (1.0, 2.0)] };
        let closure = closure_from_float_curve_mapping(&mapping);
        assert_eq!(closure.function.signature().name, "Float Curve Closure");
        assert_eq!(closure.function.call_float(&[0.5]), vec![1.0]);
        assert_eq!(closure.default_input, DefaultInput::Float(0.0));
    }

    #[test]
    fn rgb_alpha_passes_through() {
        let closure = closure_from_rgb_curves_mapping(&CurveMappingStandIn::default());
        assert_eq!(closure.function.call_rgb(&[[0.25, 0.5, 0.75, 0.3]])[0][3], 0.3);
    }

    #[test]
    fn ramp_interpolates_stops() {
        let ramp = ColorRampStandIn {
            stops: vec![(0.0, [0.0, 0.0, 0.0, 1.0]), (1.0, [1.0, 1.0, 1.0, 1.0])],
        };
        let closure = closure_from_color_ramp(&ramp);
        assert_eq!(closure.function.call_ramp(&[0.5])[0], [0.5, 0.5, 0.5, 1.0]);
    }
}
