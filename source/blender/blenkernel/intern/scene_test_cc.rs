//! Scene unit tests: second-based frame snapping and ID remapping on a
//! linked scene copy.
//!
//! The snapping arithmetic is implemented directly. The copy test is
//! modelled with a small ID store: duplicating a scene duplicates the
//! action its animation data points at, and every ID-valued custom
//! property that referenced a duplicated block is rewritten to the copy,
//! while properties on the source blocks keep pointing at the sources.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/scene_test.cc";
pub const ORIGINAL_LINES: usize = 151;
pub const STATUS: &str = "written-partial: gtest fixture/Main/AnimData/IDProperty runtime modelled with a local ID store instead of the real ID duplication machinery";

/// Frame-rate fields of a scene's render data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderData {
    pub frs_sec: i32,
    pub frs_sec_base: f32,
}

impl RenderData {
    pub fn frames_per_second(&self) -> f64 {
        f64::from(self.frs_sec) / f64::from(self.frs_sec_base)
    }
}

/// Snap `frame` to the nearest multiple of `interval_in_seconds` worth of
/// frames. The interval in frames is not rounded for the lower candidate,
/// but the upper candidate steps by the ceiling, matching upstream so
/// sub-frame intervals still move forward.
pub fn scene_frame_snap_by_seconds(r: &RenderData, interval_in_seconds: f64, frame: f32) -> f32 {
    debug_assert!(interval_in_seconds > 0.0);
    debug_assert!(r.frames_per_second() > 0.0);
    let interval_frames = r.frames_per_second() * interval_in_seconds;
    let prev = interval_frames * (f64::from(frame) / interval_frames).floor();
    let next = prev + interval_frames.ceil();
    let frame = f64::from(frame);
    if frame - prev < next - frame {
        prev as f32
    } else {
        next as f32
    }
}

/// Opaque ID-block handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdKind {
    Scene,
    Action,
}

/// One ID block: an optional animation action plus ID-valued properties.
#[derive(Debug, Clone)]
pub struct IdBlock {
    pub kind: IdKind,
    pub name: String,
    pub action: Option<Id>,
    pub id_properties: Vec<(String, Option<Id>)>,
}

impl IdBlock {
    pub fn property(&self, name: &str) -> Option<Id> {
        self.id_properties
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| *v)
    }
}

/// Stand-in for `Main`: owns every ID block.
#[derive(Debug, Default)]
pub struct Main {
    blocks: HashMap<Id, IdBlock>,
    next_id: u32,
}

impl Main {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, kind: IdKind, name: &str) -> Id {
        self.next_id += 1;
        let id = Id(self.next_id);
        self.blocks.insert(
            id,
            IdBlock {
                kind,
                name: name.to_string(),
                action: None,
                id_properties: Vec::new(),
            },
        );
        id
    }

    pub fn get(&self, id: Id) -> Option<&IdBlock> {
        self.blocks.get(&id)
    }

    pub fn get_mut(&mut self, id: Id) -> Option<&mut IdBlock> {
        self.blocks.get_mut(&id)
    }

    /// Duplicate a scene the "linked copy" way: the scene and the action
    /// referenced by its animation data are copied, then ID references
    /// inside the copies that pointed at either original are remapped to
    /// the corresponding copy. References to anything else are kept.
    pub fn duplicate_scene_linked(&mut self, scene_src: Id) -> Option<Id> {
        let src = self.blocks.get(&scene_src)?.clone();
        if src.kind != IdKind::Scene {
            return None;
        }
        let mut remap: HashMap<Id, Id> = HashMap::new();

        let scene_copy = self.add(IdKind::Scene, &format!("{}.001", src.name));
        remap.insert(scene_src, scene_copy);

        if let Some(action_src) = src.action {
            if let Some(action) = self.blocks.get(&action_src).cloned() {
                let action_copy = self.add(IdKind::Action, &format!("{}.001", action.name));
                remap.insert(action_src, action_copy);
                let copied = self.blocks.get_mut(&action_copy).expect("just added");
                copied.action = action.action;
                copied.id_properties = action.id_properties;
            }
        }

        let dst = self.blocks.get_mut(&scene_copy).expect("just added");
        dst.action = src.action;
        dst.id_properties = src.id_properties;

        // Rewrite references inside every copy through the remap table.
        for copy_id in remap.values().copied().collect::<Vec<_>>() {
            let block = self.blocks.get_mut(&copy_id).expect("copy exists");
            if let Some(action) = block.action {
                if let Some(new) = remap.get(&action) {
                    block.action = Some(*new);
                }
            }
            for (_, value) in &mut block.id_properties {
                if let Some(target) = *value {
                    if let Some(new) = remap.get(&target) {
                        *value = Some(*new);
                    }
                }
            }
        }
        Some(scene_copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(frs_sec: i32, base: f32, interval: f64, frame: f32) -> f32 {
        scene_frame_snap_by_seconds(
            &RenderData {
                frs_sec,
                frs_sec_base: base,
            },
            interval,
            frame,
        )
    }

    #[test]
    fn frame_snap_by_seconds() {
        // 24 fps, one-second grid.
        assert_eq!(snap(24, 1.0, 1.0, 47.0), 48.0);
        assert_eq!(snap(24, 1.0, 1.0, 49.0), 48.0);
        assert_eq!(snap(24, 1.0, 1.0, 59.0), 48.0);
        assert_eq!(snap(24, 1.0, 1.0, 60.0), 72.0);
        assert_eq!(snap(24, 1.0, 2.0, 10000.0), 9984.0);

        // Halving the effective rate via the base gives a 12 fps grid.
        assert_eq!(snap(24, 2.0, 1.0, 47.0), 48.0);
        assert_eq!(snap(24, 2.0, 1.0, 49.0), 48.0);
        assert_eq!(snap(24, 2.0, 1.0, 53.0), 48.0);
        assert_eq!(snap(24, 2.0, 1.0, 54.0), 60.0);
        assert_eq!(snap(24, 2.0, 1.0, 10000.0), 9996.0);

        // 0.1 fps snapped to two-second intervals: fractional frames.
        assert_eq!(snap(1, 10.0, 2.0, 48.0), 48.0);
        assert_eq!(snap(1, 10.0, 2.0, 48.1), 48.0);
        assert!((snap(1, 10.0, 2.0, 48.2) - 48.2).abs() < 1e-6);
        assert_eq!(snap(1, 10.0, 2.0, 10000.0), 10000.0);
    }

    #[test]
    fn linked_copy_id_remapping() {
        let mut main = Main::new();
        let scene_src = main.add(IdKind::Scene, "Scene_source");
        let action_src = main.add(IdKind::Action, "Scene_source_action");
        main.get_mut(scene_src).unwrap().action = Some(action_src);
        main.get_mut(scene_src).unwrap().id_properties = vec![
            ("scene2scene".into(), Some(scene_src)),
            ("scene2action".into(), Some(action_src)),
        ];
        main.get_mut(action_src).unwrap().id_properties = vec![
            ("action2scene".into(), Some(scene_src)),
            ("action2action".into(), Some(action_src)),
        ];

        let scene_copy = main.duplicate_scene_linked(scene_src).expect("copy");

        // Sources are untouched.
        let src = main.get(scene_src).unwrap();
        assert_eq!(src.property("scene2scene"), Some(scene_src));
        assert_eq!(src.property("scene2action"), Some(action_src));
        let action = main.get(action_src).unwrap();
        assert_eq!(action.property("action2scene"), Some(scene_src));
        assert_eq!(action.property("action2action"), Some(action_src));

        // The copy got its own action, and all references follow.
        assert_ne!(scene_copy, scene_src);
        let copy = main.get(scene_copy).unwrap();
        let action_copy = copy.action.expect("copied action");
        assert_ne!(action_copy, action_src);
        assert_eq!(copy.property("scene2scene"), Some(scene_copy));
        assert_eq!(copy.property("scene2action"), Some(action_copy));
        let copied_action = main.get(action_copy).unwrap();
        assert_eq!(copied_action.property("action2scene"), Some(scene_copy));
        assert_eq!(copied_action.property("action2action"), Some(action_copy));
    }
}
