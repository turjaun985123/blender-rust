//! RNA function definitions for F-Curves: conversion between keyframes and
//! sampled points, plus baking keys at a fixed interval.
//!
//! The local model stores keys and samples explicitly so the three
//! operations have observable behaviour without the animation runtime.
//! Evaluation between keys is linear in this stand-in; the real curve
//! evaluator (Bezier handles, extrapolation, modifiers) is the named
//! omission in `STATUS`.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_fcurve_api.cc";
pub const ORIGINAL_LINES: usize = 165;
pub const STATUS: &str =
    "written-partial: real Bezier/modifier curve evaluation, WM notifier dispatch";

/// Frame limits shared by the three function parameters (DNA scene types).
pub const MINAFRAME: i32 = -1_048_574;
pub const MAXFRAME: i32 = 1_048_574;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub sdna_flag: &'static str,
    pub struct_type: &'static str,
    pub hard_min: f64,
    pub hard_max: f64,
    pub soft_min: f64,
    pub soft_max: f64,
    pub step: f64,
    pub precision: i32,
    pub animatable: bool,
    pub editable: bool,
    pub update: &'static str,
    pub items: &'static str,
    pub default_value: &'static str,
}

#[allow(clippy::too_many_arguments)]
pub const fn p(
    identifier: &'static str,
    kind: &'static str,
    subtype: &'static str,
    label: &'static str,
    description: &'static str,
    sdna: &'static str,
    sdna_flag: &'static str,
    struct_type: &'static str,
    hard_min: f64,
    hard_max: f64,
    soft_min: f64,
    soft_max: f64,
    step: f64,
    precision: i32,
    animatable: bool,
    editable: bool,
    update: &'static str,
    items: &'static str,
    default_value: &'static str,
) -> PropDef {
    PropDef {
        identifier,
        kind,
        subtype,
        label,
        description,
        sdna,
        sdna_flag,
        struct_type,
        hard_min,
        hard_max,
        soft_min,
        soft_max,
        step,
        precision,
        animatable,
        editable,
        update,
        items,
        default_value,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

/// Which pre-existing keys a bake removes. Values match the animrig enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BakeCurveRemove {
    None = 0,
    InRange = 1,
    OutRange = 2,
    All = 3,
}

impl BakeCurveRemove {
    pub fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::None),
            1 => Some(Self::InRange),
            2 => Some(Self::OutRange),
            3 => Some(Self::All),
            _ => None,
        }
    }
}

pub const CHANNEL_BAKE_REMOVE_OPTIONS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "NONE", icon: 0, name: "None", description: "Keep all keys" },
    EnumItem {
        value: 1,
        identifier: "IN_RANGE",
        icon: 0,
        name: "In Range",
        description: "Remove all keys within the defined range",
    },
    EnumItem {
        value: 2,
        identifier: "OUT_RANGE",
        icon: 0,
        name: "Outside Range",
        description: "Remove all keys outside the defined range",
    },
    EnumItem {
        value: 3,
        identifier: "ALL",
        icon: 0,
        name: "All",
        description: "Remove all existing keys",
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub parameters: &'static [PropDef],
}

const FRAME_RANGE_PARAMS: &[PropDef] = &[
    p("start", "int", "PROP_NONE", "Start Frame", "", "", "", "", MINAFRAME as f64, MAXFRAME as f64, f64::NAN, f64::NAN, 0.0, 0, true, true, "", "", "required"),
    p("end", "int", "PROP_NONE", "End Frame", "", "", "", "", MINAFRAME as f64, MAXFRAME as f64, f64::NAN, f64::NAN, 0.0, 0, true, true, "", "", "required"),
];

const BAKE_PARAMS: &[PropDef] = &[
    p("start", "int", "PROP_NONE", "Start Frame", "Frame at which to start baking", "", "", "", MINAFRAME as f64, MAXFRAME as f64, f64::NAN, f64::NAN, 0.0, 0, true, true, "", "", "required"),
    p("end", "int", "PROP_NONE", "End Frame", "Frame at which to end baking (inclusive)", "", "", "", MINAFRAME as f64, MAXFRAME as f64, f64::NAN, f64::NAN, 0.0, 0, true, true, "", "", "required"),
    p("step", "float", "PROP_NONE", "Step", "At which interval to add keys", "", "", "", 0.01, f32::MAX as f64, 1.0, 16.0, 1.0, 0, true, true, "", "", "1"),
    p("remove", "enum", "PROP_NONE", "Remove Options", "Choose which keys should be automatically removed by the bake", "", "", "", f64::NAN, f64::NAN, f64::NAN, f64::NAN, 0.0, 0, true, true, "", "channel_bake_remove_options", "1"),
];

/// The function surface registered on the FCurve struct.
pub fn rna_api_fcurves() -> Vec<FunctionDef> {
    vec![
        FunctionDef {
            identifier: "convert_to_samples",
            callback: "rna_FCurve_convert_to_samples",
            description: "Convert current FCurve from keyframes to sample points, if necessary",
            use_reports: true,
            parameters: FRAME_RANGE_PARAMS,
        },
        FunctionDef {
            identifier: "convert_to_keyframes",
            callback: "rna_FCurve_convert_to_keyframes",
            description:
                "Convert current FCurve from sample points to keyframes (linear interpolation), if necessary",
            use_reports: true,
            parameters: FRAME_RANGE_PARAMS,
        },
        FunctionDef {
            identifier: "bake",
            callback: "rna_FCurve_bake",
            description: "Place keys at even intervals on the existing curve.",
            use_reports: true,
            parameters: BAKE_PARAMS,
        },
    ]
}

/// The driver API registers nothing in the original; kept as an explicit
/// no-op returning the (empty) function list so callers can assert parity.
pub fn rna_api_drivers() -> Vec<FunctionDef> {
    Vec::new()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    pub frame: f32,
    pub value: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SamplePoint {
    pub frame: f32,
    pub value: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub keyframes: Vec<Keyframe>,
    pub samples: Vec<SamplePoint>,
    /// Set when an edit notifier would have been broadcast.
    pub edited_notifications: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Report {
    Error(String),
    Warning(String),
}

impl FCurve {
    pub fn new(keyframes: Vec<Keyframe>) -> Self {
        let mut curve = Self { keyframes, samples: Vec::new(), edited_notifications: 0 };
        curve.sort_keys();
        curve
    }

    fn sort_keys(&mut self) {
        self.keyframes.sort_by(|a, b| a.frame.total_cmp(&b.frame));
        self.samples.sort_by(|a, b| a.frame.total_cmp(&b.frame));
    }

    /// Linear evaluation; outside the keyed range the end values hold.
    pub fn evaluate(&self, frame: f32) -> Option<f32> {
        if let Some(v) = eval_points(frame, self.keyframes.iter().map(|k| (k.frame, k.value))) {
            return Some(v);
        }
        eval_points(frame, self.samples.iter().map(|s| (s.frame, s.value)))
    }

    /// Keyframes become one sample per integer frame. The public end frame
    /// is exclusive, matching the original wrapper's adjustment.
    pub fn convert_to_samples(&mut self, start: i32, end: i32) -> Result<(), Report> {
        let last = end - 1;
        if start > last {
            return Err(Report::Error(format!("Invalid frame range ({start} - {end})")));
        }
        if !self.samples.is_empty() {
            return Err(Report::Warning("F-Curve already has sample points".into()));
        }
        if self.keyframes.is_empty() {
            return Err(Report::Warning("F-Curve has no keyframes".into()));
        }
        let mut samples = Vec::new();
        let mut frame = start;
        while frame <= last {
            let value = self.evaluate(frame as f32).unwrap_or(0.0);
            samples.push(SamplePoint { frame: frame as f32, value });
            frame += 1;
        }
        self.samples = samples;
        self.keyframes.clear();
        self.edited_notifications += 1;
        Ok(())
    }

    /// Sample points inside `[start, end]` become linearly interpolated
    /// keys; samples outside the range are retained as samples in this
    /// model only if no conversion happened, otherwise they are dropped
    /// with the rest of the sampled representation.
    pub fn convert_to_keyframes(&mut self, start: i32, end: i32) -> Result<(), Report> {
        if start >= end {
            return Err(Report::Error(format!("Invalid frame range ({start} - {end})")));
        }
        if !self.keyframes.is_empty() {
            return Err(Report::Warning("F-Curve already has keyframes".into()));
        }
        if self.samples.is_empty() {
            return Err(Report::Warning("F-Curve has no sample points".into()));
        }
        self.keyframes = self
            .samples
            .iter()
            .filter(|s| s.frame >= start as f32 && s.frame <= end as f32)
            .map(|s| Keyframe { frame: s.frame, value: s.value })
            .collect();
        self.samples.clear();
        self.sort_keys();
        self.edited_notifications += 1;
        Ok(())
    }

    /// Place keys every `step` frames from `start` to `end` inclusive,
    /// first removing existing keys according to `remove`.
    pub fn bake(
        &mut self,
        start_frame: i32,
        end_frame: i32,
        step: f32,
        remove: BakeCurveRemove,
    ) -> Result<(), Report> {
        if start_frame >= end_frame {
            return Err(Report::Error(format!(
                "Invalid frame range ({start_frame} - {end_frame}). Start Frame is larger than End Frame"
            )));
        }
        let step = if step.is_finite() && step > 0.0 { step } else { 1.0 };
        // Snapshot values before removal so baked keys follow the old curve.
        let mut baked = Vec::new();
        let mut frame = start_frame as f32;
        while frame <= end_frame as f32 + f32::EPSILON {
            baked.push(Keyframe { frame, value: self.evaluate(frame).unwrap_or(0.0) });
            frame += step;
        }
        let (lo, hi) = (start_frame as f32, end_frame as f32);
        self.keyframes.retain(|k| match remove {
            BakeCurveRemove::None => true,
            BakeCurveRemove::InRange => k.frame < lo || k.frame > hi,
            BakeCurveRemove::OutRange => k.frame >= lo && k.frame <= hi,
            BakeCurveRemove::All => false,
        });
        // A baked key replaces an existing key on the same frame.
        for key in baked {
            self.keyframes.retain(|k| (k.frame - key.frame).abs() > f32::EPSILON);
            self.keyframes.push(key);
        }
        self.sort_keys();
        self.edited_notifications += 1;
        Ok(())
    }
}

fn eval_points(frame: f32, points: impl Iterator<Item = (f32, f32)>) -> Option<f32> {
    let pts: Vec<(f32, f32)> = points.collect();
    let first = *pts.first()?;
    if frame <= first.0 {
        return Some(first.1);
    }
    for pair in pts.windows(2) {
        let (f0, v0) = pair[0];
        let (f1, v1) = pair[1];
        if frame <= f1 {
            if (f1 - f0).abs() < f32::EPSILON {
                return Some(v1);
            }
            let t = (frame - f0) / (f1 - f0);
            return Some(v0 + (v1 - v0) * t);
        }
    }
    pts.last().map(|p| p.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> FCurve {
        FCurve::new(vec![
            Keyframe { frame: 1.0, value: 0.0 },
            Keyframe { frame: 11.0, value: 10.0 },
        ])
    }

    #[test]
    fn api_surface_and_enum_values() {
        let funcs = rna_api_fcurves();
        assert_eq!(funcs.len(), 3);
        assert_eq!(funcs[2].parameters[3].default_value, "1");
        assert_eq!(CHANNEL_BAKE_REMOVE_OPTIONS[3].value, BakeCurveRemove::All as i32);
        assert!(rna_api_drivers().is_empty());
    }

    #[test]
    fn convert_round_trip() {
        let mut c = curve();
        c.convert_to_samples(1, 12).unwrap();
        assert_eq!(c.samples.len(), 11);
        assert_eq!(c.samples[5].value, 5.0);
        assert!(c.keyframes.is_empty());
        c.convert_to_keyframes(1, 11).unwrap();
        assert_eq!(c.keyframes.len(), 11);
        assert_eq!(c.edited_notifications, 2);
    }

    #[test]
    fn convert_rejections() {
        let mut c = curve();
        assert!(matches!(c.convert_to_samples(5, 5), Err(Report::Error(_))));
        let mut empty = FCurve::default();
        assert!(matches!(empty.convert_to_samples(1, 4), Err(Report::Warning(_))));
        assert!(matches!(empty.convert_to_keyframes(1, 4), Err(Report::Warning(_))));
        assert!(matches!(c.convert_to_keyframes(1, 4), Err(Report::Warning(_))));
    }

    #[test]
    fn bake_remove_modes() {
        let mut c = curve();
        c.bake(1, 11, 5.0, BakeCurveRemove::InRange).unwrap();
        let frames: Vec<f32> = c.keyframes.iter().map(|k| k.frame).collect();
        assert_eq!(frames, vec![1.0, 6.0, 11.0]);
        assert_eq!(c.keyframes[1].value, 5.0);

        let mut c = curve();
        c.keyframes.push(Keyframe { frame: 20.0, value: 3.0 });
        c.bake(1, 11, 10.0, BakeCurveRemove::OutRange).unwrap();
        assert!(c.keyframes.iter().all(|k| k.frame <= 11.0));

        let mut c = curve();
        assert!(c.bake(11, 1, 1.0, BakeCurveRemove::All).is_err());
    }
}
