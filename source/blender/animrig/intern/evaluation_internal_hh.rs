//! Rust equivalent of upstream `evaluation_internal.hh`: declaration of
//! per-layer animation evaluation. Stand-in types mirror `evaluation.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/evaluation_internal.hh";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

pub type SlotHandle = i32;

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationEvalContext { pub eval_time: f32 }

/// Identifies one animated channel: RNA path plus array index.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropIdentifier {
    pub rna_path: String,
    pub array_index: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimatedProperty { pub value: f32 }

/// Result of evaluating animation: channel -> value.
#[derive(Clone, Debug, Default)]
pub struct EvaluationResult {
    pub items: HashMap<PropIdentifier, AnimatedProperty>,
}
impl EvaluationResult {
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn store(&mut self, rna_path: &str, array_index: i32, value: f32) {
        self.items.insert(
            PropIdentifier { rna_path: rna_path.into(), array_index },
            AnimatedProperty { value });
    }
    pub fn get(&self, rna_path: &str, array_index: i32) -> Option<f32> {
        self.items.get(&PropIdentifier { rna_path: rna_path.into(), array_index })
            .map(|p| p.value)
    }
}

/// One keyframe: (frame, value), linear interpolation in this stand-in.
#[derive(Clone, Copy, Debug)]
pub struct Keyframe { pub frame: f32, pub value: f32 }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub muted: bool,
    pub keys: Vec<Keyframe>,
}
impl FCurve {
    pub fn evaluate(&self, time: f32) -> f32 {
        if self.keys.is_empty() { return 0.0; }
        if time <= self.keys[0].frame { return self.keys[0].value; }
        for pair in self.keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if time <= b.frame {
                if (b.frame - a.frame).abs() < f32::EPSILON { return b.value; }
                let t = (time - a.frame) / (b.frame - a.frame);
                return a.value + t * (b.value - a.value);
            }
        }
        self.keys[self.keys.len() - 1].value
    }
}

#[derive(Clone, Debug, Default)]
pub struct Channelbag { pub fcurves: Vec<FCurve> }

#[derive(Clone, Debug)]
pub struct Strip {
    pub frame_start: f32,
    pub frame_end: f32,
    pub frame_offset: f32,
    /// Channelbags by slot handle.
    pub channelbags: HashMap<SlotHandle, Channelbag>,
}
impl Strip {
    pub fn contains_frame(&self, frame: f32) -> bool {
        self.frame_start <= frame && frame <= self.frame_end
    }
    pub fn is_last_frame(&self, frame: f32) -> bool { frame == self.frame_end }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MixMode { Replace = 0, Offset = 1, Add = 2, Subtract = 3, Multiply = 4 }

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub influence: f32,
    pub mix_mode: MixMode,
    pub strips: Vec<Strip>,
}

#[derive(Clone, Debug, Default)]
pub struct Action { pub layers: Vec<Layer> }

/// Evaluate one layer for one slot, without blending/influence of other
/// layers. First strong strip result wins; a result from a strip's last
/// frame is weak and only used if no strong result follows.
pub fn evaluate_layer(
    layer: &Layer,
    slot_handle: SlotHandle,
    anim_eval_context: &AnimationEvalContext,
    rna_path_filter: Option<&HashSet<String>>,
) -> EvaluationResult {
    let mut last_weak = EvaluationResult::default();
    for strip in &layer.strips {
        if !strip.contains_frame(anim_eval_context.eval_time) { continue; }
        let Some(bag) = strip.channelbags.get(&slot_handle) else { continue };
        let eval_time = anim_eval_context.eval_time - strip.frame_offset;
        let mut result = EvaluationResult::default();
        for fcu in &bag.fcurves {
            if fcu.rna_path.is_empty() || fcu.muted || fcu.keys.is_empty() { continue; }
            if let Some(filter) = rna_path_filter {
                if !filter.contains(&fcu.rna_path) { continue; }
            }
            result.store(&fcu.rna_path, fcu.array_index, fcu.evaluate(eval_time));
        }
        if result.is_empty() { continue; }
        if strip.is_last_frame(anim_eval_context.eval_time) {
            last_weak = result;
            continue;
        }
        return result;
    }
    last_weak
}

#[cfg(test)]
mod tests {
    use super::*;
    fn layer_with_strip(start: f32, end: f32, value: f32) -> Layer {
        let mut bags = HashMap::new();
        bags.insert(1, Channelbag { fcurves: vec![FCurve {
            rna_path: "location".into(), array_index: 0, muted: false,
            keys: vec![Keyframe { frame: start, value }],
        }]});
        Layer { name: "L".into(), influence: 1.0, mix_mode: MixMode::Replace,
                strips: vec![Strip { frame_start: start, frame_end: end,
                                     frame_offset: 0.0, channelbags: bags }] }
    }
    #[test]
    fn evaluates_inside_strip_only() {
        let layer = layer_with_strip(1.0, 10.0, 5.0);
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        assert_eq!(evaluate_layer(&layer, 1, &ctx, None).get("location", 0), Some(5.0));
        let ctx = AnimationEvalContext { eval_time: 20.0 };
        assert!(evaluate_layer(&layer, 1, &ctx, None).is_empty());
        // Unknown slot: no channelbag.
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        assert!(evaluate_layer(&layer, 99, &ctx, None).is_empty());
    }
    #[test]
    fn filter_restricts_paths() {
        let layer = layer_with_strip(1.0, 10.0, 5.0);
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        let filter: HashSet<String> = ["scale".to_string()].into_iter().collect();
        assert!(evaluate_layer(&layer, 1, &ctx, Some(&filter)).is_empty());
    }
}
