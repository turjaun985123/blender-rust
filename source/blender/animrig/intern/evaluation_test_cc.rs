//! Rust equivalent of upstream `evaluation_test.cc`: layer evaluation,
//! strip boundaries, and result-map hashing. Stand-ins: cube/mesh property
//! maps, linear keyframe interpolation.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/evaluation_test.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PropIdentifier {
    pub rna_path: String,
    pub array_index: i32,
}

#[derive(Clone, Debug, Default)]
pub struct EvaluationResult {
    pub map: HashMap<PropIdentifier, f32>,
}
impl EvaluationResult {
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn store(&mut self, rna_path: &str, array_index: i32, value: f32) {
        self.map.insert(
            PropIdentifier { rna_path: rna_path.into(), array_index }, value);
    }
    pub fn lookup(&self, rna_path: &str, array_index: i32) -> Option<f32> {
        self.map.get(&PropIdentifier { rna_path: rna_path.into(), array_index }).copied()
    }
}

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<(f32, f32)>,
}
impl FCurve {
    fn evaluate(&self, frame: f32) -> f32 {
        if frame <= self.keys[0].0 { return self.keys[0].1; }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].0 {
                let t = (frame - pair[0].0) / (pair[1].0 - pair[0].0);
                return pair[0].1 + t * (pair[1].1 - pair[0].1);
            }
        }
        self.keys[self.keys.len() - 1].1
    }
}

#[derive(Clone, Debug)]
pub struct Strip {
    pub frame_start: f32,
    pub frame_end: f32,
    pub frame_offset: f32,
    pub fcurves: Vec<FCurve>,
}
impl Strip {
    fn new() -> Self {
        // Infinite strip by default, as upstream strip_add creates.
        Self {
            frame_start: f32::NEG_INFINITY, frame_end: f32::INFINITY,
            frame_offset: 0.0, fcurves: Vec::new(),
        }
    }
    fn resize(&mut self, start: f32, end: f32) {
        self.frame_start = start;
        self.frame_end = end;
    }
    fn contains_frame(&self, frame: f32) -> bool {
        self.frame_start <= frame && frame <= self.frame_end
    }
    fn keyframe_insert(&mut self, rna_path: &str, array_index: i32, frame: f32, value: f32) {
        match self.fcurves.iter_mut()
            .find(|f| f.rna_path == rna_path && f.array_index == array_index) {
            Some(fcu) => {
                let pos = fcu.keys.iter().position(|(f, _)| *f > frame)
                    .unwrap_or(fcu.keys.len());
                fcu.keys.insert(pos, (frame, value));
            }
            None => self.fcurves.push(FCurve {
                rna_path: rna_path.into(), array_index, keys: vec![(frame, value)],
            }),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Layer {
    pub name: String,
    pub strips: Vec<Strip>,
}

pub fn evaluate_layer(
    resolvable_paths: &HashSet<String>, layer: &Layer, eval_time: f32,
) -> EvaluationResult {
    let mut last_weak = EvaluationResult::default();
    for strip in &layer.strips {
        if !strip.contains_frame(eval_time) { continue; }
        let mut result = EvaluationResult::default();
        for fcu in &strip.fcurves {
            if !resolvable_paths.contains(&fcu.rna_path) { continue; }
            result.store(&fcu.rna_path, fcu.array_index,
                         fcu.evaluate(eval_time - strip.frame_offset));
        }
        if result.is_empty() { continue; }
        if eval_time == strip.frame_end {
            last_weak = result;
            continue;
        }
        return result;
    }
    last_weak
}

pub struct Fixture {
    pub layer: Layer,
    pub cube_loc: [f32; 3],
    pub cube_rot: [f32; 3],
    pub resolvable: HashSet<String>,
}
impl Fixture {
    fn new() -> Self {
        Self {
            layer: Layer { name: "Kubus layer".into(), strips: Vec::new() },
            cube_loc: [0.0; 3],
            cube_rot: [0.0; 3],
            resolvable: ["location".to_string(), "rotation_euler".to_string()]
                .into_iter().collect(),
        }
    }
    fn add_strip(&mut self) -> usize {
        self.layer.strips.push(Strip::new());
        self.layer.strips.len() - 1
    }
    fn evaluate_single_property(
        &self, rna_path: &str, array_index: i32, eval_time: f32,
    ) -> Option<f32> {
        evaluate_layer(&self.resolvable, &self.layer, eval_time)
            .lookup(rna_path, array_index)
    }
    fn assert_evaluates(&self, rna_path: &str, array_index: i32, time: f32, expected: f32) {
        let value = self.evaluate_single_property(rna_path, array_index, time)
            .unwrap_or_else(|| panic!("{rna_path}[{array_index}] should have been animated"));
        assert!((value - expected).abs() < 1e-4,
                "{rna_path}[{array_index}] at {time}: got {value}, expected {expected}");
    }
    fn assert_no_result(&self, rna_path: &str, array_index: i32, time: f32) {
        assert!(self.evaluate_single_property(rna_path, array_index, time).is_none(),
                "{rna_path}[{array_index}] at {time} should not produce a value");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boundary_strip(f: &mut Fixture, start: f32, end: f32, offset: f32) {
        let strip = f.add_strip();
        f.layer.strips[strip].resize(start, end);
        f.layer.strips[strip].frame_offset = offset;
        for (frame, value) in [(1.0, 47.0), (5.0, 327.0), (10.0, 48.0)] {
            f.layer.strips[strip].keyframe_insert("location", 0, frame, value);
        }
    }

    #[test]
    fn evaluate_layer_keyframes() {
        let mut f = Fixture::new();
        let strip = f.add_strip();
        f.layer.strips[strip].keyframe_insert("location", 0, 1.0, 47.1);
        f.layer.strips[strip].keyframe_insert("location", 0, 5.0, 47.5);
        f.layer.strips[strip].keyframe_insert("rotation_euler", 1, 1.0, 0.0);
        f.layer.strips[strip].keyframe_insert("rotation_euler", 1, 5.0, 3.14);
        f.cube_loc = [3.0, 2.0, 7.0];
        f.cube_rot = [3.0, 2.0, 7.0];
        let result = evaluate_layer(&f.resolvable, &f.layer, 3.0);
        assert!(!result.is_empty());
        assert_eq!(result.lookup("location", 0), Some(47.3));
        // Evaluation must not modify the animated ID.
        assert_eq!(f.cube_loc, [3.0, 2.0, 7.0]);
        assert_eq!(f.cube_rot, [3.0, 2.0, 7.0]);
    }

    #[test]
    fn evaluate_layer_mesh_vertices() {
        let vertex_count = 200;
        let mut f = Fixture::new();
        f.resolvable.clear();
        let strip = f.add_strip();
        for vertex_index in 0..vertex_count {
            let path = format!("vertices[{vertex_index}].co");
            f.resolvable.insert(path.clone());
            for component in 0..3 {
                f.layer.strips[strip].keyframe_insert(
                    &path, component, 1.0, vertex_index as f32);
            }
        }
        let result = evaluate_layer(&f.resolvable, &f.layer, 1.0);
        assert!(!result.is_empty());
        for vertex_index in 0..vertex_count {
            let path = format!("vertices[{vertex_index}].co");
            for component in 0..3 {
                assert_eq!(result.lookup(&path, component), Some(vertex_index as f32));
            }
        }
    }

    #[test]
    fn strip_boundaries_single_strip() {
        let mut f = Fixture::new();
        boundary_strip(&mut f, 1.0, 10.0, 0.0);
        f.assert_evaluates("location", 0, 1.0, 47.0);
        f.assert_evaluates("location", 0, 3.0, 187.0);
        f.assert_evaluates("location", 0, 10.0, 48.0);
        f.assert_no_result("location", 0, 10.001);
    }

    #[test]
    fn strip_boundaries_nonoverlapping() {
        let mut f = Fixture::new();
        boundary_strip(&mut f, 1.0, 10.0, 0.0);
        boundary_strip(&mut f, 11.0, 20.0, 10.0);
        f.assert_evaluates("location", 0, 1.0, 47.0);
        f.assert_evaluates("location", 0, 3.0, 187.0);
        f.assert_evaluates("location", 0, 10.0, 48.0);
        f.assert_evaluates("location", 0, 11.0, 47.0);
        f.assert_evaluates("location", 0, 13.0, 187.0);
        f.assert_evaluates("location", 0, 20.0, 48.0);
        f.assert_no_result("location", 0, 0.999);
        f.assert_no_result("location", 0, 10.001);
        f.assert_no_result("location", 0, 10.999);
        f.assert_no_result("location", 0, 20.001);
    }

    #[test]
    fn strip_boundaries_overlapping_edge() {
        let mut f = Fixture::new();
        boundary_strip(&mut f, 1.0, 10.0, 0.0);
        boundary_strip(&mut f, 10.0, 19.0, 9.0);
        f.assert_evaluates("location", 0, 1.0, 47.0);
        f.assert_evaluates("location", 0, 3.0, 187.0);
        // On the overlapping frame only strip 2 (strong) is evaluated.
        f.assert_evaluates("location", 0, 10.0, 47.0);
        f.assert_evaluates("location", 0, 12.0, 187.0);
        f.assert_evaluates("location", 0, 19.0, 48.0);
        f.assert_no_result("location", 0, 0.999);
        f.assert_no_result("location", 0, 19.001);
    }

    #[test]
    fn prop_identifier_hashing() {
        let mut result = EvaluationResult::default();
        // Same path text from different allocations must hash/compare equal.
        let path1 = "pose.bones[\"Root\"].location".to_string();
        let path2 = path1.clone();
        result.store(&path1, 0, 1.0);
        result.store(&path2, 0, 2.0);
        assert_eq!(result.map.len(), 1,
                   "storing the same property twice overwrites");
        assert_eq!(result.lookup(&path1, 0), Some(2.0));
        assert_eq!(result.lookup(&path2, 0), Some(2.0));
    }
}
