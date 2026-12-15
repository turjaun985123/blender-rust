//! Rust equivalent of upstream `evaluation.cc`: layered action evaluation.
//! Stand-ins: animated ID is a property map (plus optional original map for
//! flush-to-original); FCurves interpolate linearly between keys.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/evaluation.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial: RNA resolution/writing and FCurve bezier/modifier evaluation are stand-ins (property map, linear keys); no parallel evaluation";

use std::collections::{HashMap, HashSet};

pub type SlotHandle = i32;
// eFCurve_Flags (DNA_anim_types.h).
pub const FCURVE_MUTED: i16 = 1 << 4;

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationEvalContext { pub eval_time: f32 }

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropIdentifier { pub rna_path: String, pub array_index: i32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimatedProperty { pub value: f32 }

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

/// Animated data-block stand-in: resolvable (path, index) -> value, plus an
/// optional original data-block receiving flushed values.
#[derive(Clone, Debug, Default)]
pub struct AnimatedId {
    pub values: HashMap<(String, i32), f32>,
    pub original: Option<Box<AnimatedId>>,
}
impl AnimatedId {
    pub fn resolves(&self, rna_path: &str, array_index: i32) -> bool {
        self.values.contains_key(&(rna_path.to_string(), array_index))
    }
    pub fn write(&mut self, rna_path: &str, array_index: i32, value: f32) {
        self.values.insert((rna_path.to_string(), array_index), value);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Keyframe { pub frame: f32, pub value: f32 }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i16,
    pub has_driver: bool,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StripType { Keyframe }

#[derive(Clone, Debug)]
pub struct Strip {
    pub strip_type: StripType,
    pub frame_start: f32,
    pub frame_end: f32,
    pub frame_offset: f32,
    pub channelbags: HashMap<SlotHandle, Channelbag>,
}
impl Strip {
    pub fn contains_frame(&self, frame: f32) -> bool {
        self.frame_start <= frame && frame <= self.frame_end
    }
    pub fn is_last_frame(&self, frame: f32) -> bool { frame == self.frame_end }
}

// Layer::MixMode (DNA_action_types.h), verified against header.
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

fn is_fcurve_evaluatable(fcu: &FCurve) -> bool {
    !fcu.rna_path.is_empty() && fcu.flag & FCURVE_MUTED == 0 && !fcu.keys.is_empty()
}

fn evaluate_keyframe_data(
    animated_id: &AnimatedId,
    strip: &Strip,
    slot_handle: SlotHandle,
    eval_time: f32,
    rna_path_filter: Option<&HashSet<String>>,
) -> EvaluationResult {
    let mut result = EvaluationResult::default();
    let Some(bag) = strip.channelbags.get(&slot_handle) else { return result };
    for fcu in &bag.fcurves {
        if !is_fcurve_evaluatable(fcu) { continue; }
        if let Some(filter) = rna_path_filter {
            if !filter.contains(&fcu.rna_path) { continue; }
        }
        if !animated_id.resolves(&fcu.rna_path, fcu.array_index) { continue; }
        debug_assert!(!fcu.has_driver, "channelbag FCurves are not drivers");
        result.store(&fcu.rna_path, fcu.array_index, fcu.evaluate(eval_time));
    }
    result
}

fn evaluate_strip(
    animated_id: &AnimatedId,
    strip: &Strip,
    slot_handle: SlotHandle,
    anim_eval_context: &AnimationEvalContext,
    rna_path_filter: Option<&HashSet<String>>,
) -> EvaluationResult {
    // Positive offset pushes the strip right; evaluate further left.
    let eval_time = anim_eval_context.eval_time - strip.frame_offset;
    match strip.strip_type {
        StripType::Keyframe => {
            evaluate_keyframe_data(animated_id, strip, slot_handle, eval_time, rna_path_filter)
        }
    }
}

/// First strong strip result wins; last-frame (weak) results are fallback.
pub fn evaluate_layer(
    animated_id: &AnimatedId,
    layer: &Layer,
    slot_handle: SlotHandle,
    anim_eval_context: &AnimationEvalContext,
    rna_path_filter: Option<&HashSet<String>>,
) -> EvaluationResult {
    let mut last_weak = EvaluationResult::default();
    for strip in &layer.strips {
        if !strip.contains_frame(anim_eval_context.eval_time) { continue; }
        let result = evaluate_strip(
            animated_id, strip, slot_handle, anim_eval_context, rna_path_filter);
        if result.is_empty() { continue; }
        if strip.is_last_frame(anim_eval_context.eval_time) {
            last_weak = result;
            continue;
        }
        return result;
    }
    last_weak
}

pub fn blend_layer_results(
    final_result: &mut EvaluationResult,
    intermediate_result: &EvaluationResult,
    current_layer: &Layer,
) {
    for (ident, prop) in &intermediate_result.items {
        match final_result.items.get_mut(ident) {
            None => {
                final_result.items.insert(ident.clone(), AnimatedProperty {
                    value: prop.value * current_layer.influence,
                });
            }
            Some(last) => {
                last.value = match current_layer.mix_mode {
                    MixMode::Replace => prop.value * current_layer.influence,
                    MixMode::Offset => {
                        last.value + current_layer.influence * (prop.value - last.value)
                    }
                    MixMode::Add => last.value + prop.value * current_layer.influence,
                    MixMode::Subtract => last.value - prop.value * current_layer.influence,
                    MixMode::Multiply => last.value * (prop.value * current_layer.influence),
                };
            }
        }
    }
}

pub fn evaluate_action(
    animated_id: &AnimatedId,
    action: &Action,
    slot_handle: SlotHandle,
    anim_eval_context: &AnimationEvalContext,
    rna_path_filter: Option<&HashSet<String>>,
) -> EvaluationResult {
    let mut result = EvaluationResult::default();
    for layer in &action.layers {
        if layer.influence <= 0.0 { continue; }
        let layer_result = evaluate_layer(
            animated_id, layer, slot_handle, anim_eval_context, rna_path_filter);
        if layer_result.is_empty() { continue; }
        if result.is_empty() {
            // Nothing to blend with: use as-is, ignoring influence/mix.
            result = layer_result;
            continue;
        }
        blend_layer_results(&mut result, &layer_result, layer);
    }
    result
}

pub fn apply_evaluation_result(
    evaluation_result: &EvaluationResult,
    animated_id: &mut AnimatedId,
    flush_to_original: bool,
) {
    for (ident, prop) in &evaluation_result.items {
        animated_id.write(&ident.rna_path, ident.array_index, prop.value);
        if flush_to_original {
            if let Some(original) = &mut animated_id.original {
                if original.resolves(&ident.rna_path, ident.array_index) {
                    original.write(&ident.rna_path, ident.array_index, prop.value);
                }
            }
        }
    }
}

pub fn evaluate_and_apply_action(
    animated_id: &mut AnimatedId,
    action: &Action,
    slot_handle: SlotHandle,
    anim_eval_context: &AnimationEvalContext,
    flush_to_original: bool,
    rna_path_filter: Option<&HashSet<String>>,
) {
    let result = evaluate_action(
        animated_id, action, slot_handle, anim_eval_context, rna_path_filter);
    if result.is_empty() { return; }
    apply_evaluation_result(&result, animated_id, flush_to_original);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fcurve(path: &str, keys: &[(f32, f32)]) -> FCurve {
        FCurve {
            rna_path: path.into(), array_index: 0, flag: 0, has_driver: false,
            keys: keys.iter().map(|&(frame, value)| Keyframe { frame, value }).collect(),
        }
    }
    fn layer(name: &str, influence: f32, mix: MixMode, fcu: FCurve) -> Layer {
        let mut bags = HashMap::new();
        bags.insert(1, Channelbag { fcurves: vec![fcu] });
        Layer {
            name: name.into(), influence, mix_mode: mix,
            strips: vec![Strip {
                strip_type: StripType::Keyframe, frame_start: 1.0, frame_end: 10.0,
                frame_offset: 0.0, channelbags: bags,
            }],
        }
    }
    fn id_with_location() -> AnimatedId {
        let mut id = AnimatedId::default();
        id.write("location", 0, 0.0);
        id
    }

    #[test]
    fn first_layer_ignores_influence_second_blends() {
        let action = Action { layers: vec![
            layer("base", 0.5, MixMode::Replace, fcurve("location", &[(1.0, 10.0)])),
            layer("add", 0.5, MixMode::Add, fcurve("location", &[(1.0, 4.0)])),
        ]};
        let id = id_with_location();
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        let result = evaluate_action(&id, &action, 1, &ctx, None);
        assert_eq!(result.get("location", 0), Some(12.0));
    }

    #[test]
    fn mix_modes() {
        for (mix, expected) in [
            (MixMode::Replace, 2.0),   // 4 * 0.5
            (MixMode::Offset, 7.0),    // lerp(10, 4, 0.5)
            (MixMode::Subtract, 8.0),  // 10 - 4*0.5
            (MixMode::Multiply, 20.0), // 10 * (4*0.5)
        ] {
            let action = Action { layers: vec![
                layer("base", 1.0, MixMode::Replace, fcurve("location", &[(1.0, 10.0)])),
                layer("top", 0.5, mix, fcurve("location", &[(1.0, 4.0)])),
            ]};
            let ctx = AnimationEvalContext { eval_time: 5.0 };
            let result = evaluate_action(&id_with_location(), &action, 1, &ctx, None);
            assert_eq!(result.get("location", 0), Some(expected), "{mix:?}");
        }
    }

    #[test]
    fn muted_unresolved_and_zero_influence_skipped() {
        let mut muted = fcurve("location", &[(1.0, 10.0)]);
        muted.flag = FCURVE_MUTED;
        let action = Action { layers: vec![
            layer("muted", 1.0, MixMode::Replace, muted),
            layer("ghost", 0.0, MixMode::Replace, fcurve("location", &[(1.0, 99.0)])),
            layer("unresolved", 1.0, MixMode::Replace, fcurve("scale", &[(1.0, 3.0)])),
        ]};
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        assert!(evaluate_action(&id_with_location(), &action, 1, &ctx, None).is_empty());
    }

    #[test]
    fn apply_and_flush_to_original() {
        let action = Action { layers: vec![
            layer("base", 1.0, MixMode::Replace, fcurve("location", &[(1.0, 7.0)])),
        ]};
        let mut id = id_with_location();
        id.original = Some(Box::new(id_with_location()));
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        evaluate_and_apply_action(&mut id, &action, 1, &ctx, true, None);
        assert_eq!(id.values[&("location".to_string(), 0)], 7.0);
        assert_eq!(id.original.unwrap().values[&("location".to_string(), 0)], 7.0);
    }

    #[test]
    fn weak_last_frame_result_is_fallback() {
        // Strip A ends at frame 5 (weak), strip B covers it strongly.
        let mut weak = layer("w", 1.0, MixMode::Replace, fcurve("location", &[(1.0, 1.0)]));
        weak.strips[0].frame_end = 5.0;
        let mut strong = layer("s", 1.0, MixMode::Replace, fcurve("location", &[(1.0, 2.0)]));
        weak.strips.append(&mut strong.strips);
        let ctx = AnimationEvalContext { eval_time: 5.0 };
        let result = evaluate_layer(&id_with_location(), &weak, 1, &ctx, None);
        assert_eq!(result.get("location", 0), Some(2.0));
    }
}
