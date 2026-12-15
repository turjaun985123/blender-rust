//! Rust port of `source/blender/editors/animation/anim_filter_test.cc`.
//!
//! Tests for the legacy action filter (slot expansion/selection,
//! active F-Curves in layered actions) and for new-system channel
//! grouping. The gtest fixture (`BlenderGTestBase`, Main, layered
//! Action construction, keyframe insertion) is a stand-in model;
//! the scenarios, filter flags and expected entry counts/order are
//! the original's.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_test.cc";
pub const ORIGINAL_LINES: u32 = 360;
pub const STATUS: &str = "written-partial: BlenderGTestBase/Main/layered-action construction and keyframe insertion are stand-in fixture data";

pub mod filter_flag {
    pub const DATA_VISIBLE: u32 = 1 << 0;
    pub const LIST_VISIBLE: u32 = 1 << 1;
    pub const FOREDIT: u32 = 1 << 8;
    pub const SEL: u32 = 1 << 6;
    pub const NODUPLIS: u32 = 1 << 11;
    pub const LIST_CHANNELS: u32 = 1 << 3;
    pub const FCURVESONLY: u32 = 1 << 12;
    pub const ACTIVE: u32 = 1 << 4;
}

pub mod fcurve_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ACTIVE: u32 = 1 << 1;
}

#[derive(Clone, Debug)]
pub struct TestFCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: u32,
    pub group: Option<String>,
    pub keyframes: Vec<(f32, f32)>,
}

impl TestFCurve {
    pub fn is_selected(&self) -> bool {
        self.flag & fcurve_flag::SELECTED != 0
    }
    pub fn is_active(&self) -> bool {
        self.flag & fcurve_flag::ACTIVE != 0
    }
}

#[derive(Clone, Debug)]
pub struct TestSlot {
    pub handle: i32,
    pub identifier: String,
    pub expanded: bool,
    pub selected: bool,
    pub slot_flags: u32,
    /// Animated ID this slot is assigned to.
    pub assigned_id: u32,
    pub fcurves: Vec<TestFCurve>,
}

impl TestSlot {
    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
    }
    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }
    pub fn fcurve_find(&self, rna_path: &str, array_index: i32) -> Option<&TestFCurve> {
        self.fcurves
            .iter()
            .find(|f| f.rna_path == rna_path && f.array_index == array_index)
    }
    pub fn fcurve_find_mut(&mut self, rna_path: &str, array_index: i32) -> Option<&mut TestFCurve> {
        self.fcurves
            .iter_mut()
            .find(|f| f.rna_path == rna_path && f.array_index == array_index)
    }
}

#[derive(Clone, Debug)]
pub struct TestObject {
    pub id: u32,
    pub name: String,
    pub has_animdata: bool,
}

/// `ActionFilterTest` fixture stand-in: one layered action, two
/// empty objects with non-ASCII names (as in the original, to catch
/// encoding assumptions).
#[derive(Clone, Debug)]
pub struct ActionFilterTest {
    pub action_id: u32,
    pub action_name: String,
    pub layer_name: String,
    pub cube: TestObject,
    pub suzanne: TestObject,
    pub slots: Vec<TestSlot>,
}

impl ActionFilterTest {
    pub fn set_up() -> Self {
        Self {
            action_id: 100,
            action_name: "Änimåtië".into(),
            layer_name: "Kübus layer".into(),
            cube: TestObject { id: 1, name: "Küüübus".into(), has_animdata: true },
            suzanne: TestObject { id: 2, name: "Suzanne".into(), has_animdata: true },
            slots: Vec::new(),
        }
    }

    pub fn slot_add(&mut self) -> usize {
        let handle = self.slots.len() as i32 + 1;
        self.slots.push(TestSlot {
            handle,
            identifier: String::new(),
            expanded: true,
            selected: false,
            slot_flags: 0,
            assigned_id: 0,
            fcurves: Vec::new(),
        });
        self.slots.len() - 1
    }

    /// `slot_add_for_id`: identifier derived from the ID.
    pub fn slot_add_for_id(&mut self, object: &TestObject) -> usize {
        let index = self.slot_add();
        self.slots[index].identifier = format!("OB{}", object.name);
        self.slots[index].assigned_id = object.id;
        index
    }

    pub fn assign_action(&self, object: &TestObject) -> bool {
        object.has_animdata
    }

    /// `assign_action_slot` -> OK when the object can take the slot.
    pub fn assign_action_slot(&mut self, slot_index: usize, object: &TestObject) -> bool {
        if !object.has_animdata {
            return false;
        }
        self.slots[slot_index].assigned_id = object.id;
        if self.slots[slot_index].identifier.is_empty() {
            self.slots[slot_index].identifier = format!("OB{}", object.name);
        }
        true
    }

    /// `StripKeyframeData::keyframe_insert` stand-in: creates the
    /// F-Curve on first use (first curve of a slot becomes active,
    /// matching the original's note), appends the key.
    pub fn keyframe_insert(
        &mut self,
        slot_index: usize,
        rna_path: &str,
        array_index: i32,
        group: Option<&str>,
        frame_value: (f32, f32),
    ) -> bool {
        let slot = &mut self.slots[slot_index];
        if slot.fcurve_find(rna_path, array_index).is_none() {
            let flag = if slot.fcurves.is_empty() { fcurve_flag::ACTIVE } else { 0 };
            slot.fcurves.push(TestFCurve {
                rna_path: rna_path.into(),
                array_index,
                flag,
                group: group.map(|g| g.to_string()),
                keyframes: Vec::new(),
            });
        }
        slot.fcurve_find_mut(rna_path, array_index)
            .unwrap()
            .keyframes
            .push(frame_value);
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AleType {
    ActionSlot,
    FCurve,
}

/// `bAnimListElem` stand-in with the fields the tests assert on.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimListElem {
    pub ale_type: AleType,
    /// Animated ID.
    pub id: u32,
    /// F-Curve owner ID (the Action).
    pub fcurve_owner_id: u32,
    pub key_data_id: u32,
    pub slot_handle: i32,
    pub flag: u32,
    pub rna_path: String,
    pub array_index: i32,
}

/// Legacy action-editor filter over all slots of the action, as
/// `ANIM_animdata_filter(ANIMCONT_ACTION)` behaves in the tests:
/// slot entries when listing channels, F-Curves only from expanded
/// slots (LIST_VISIBLE), SEL keeps selected slots/curves only,
/// ACTIVE + FCURVESONLY keeps just active curves.
pub fn animdata_filter_action(
    fixture: &ActionFilterTest,
    filter: u32,
) -> Vec<AnimListElem> {
    use filter_flag as f;
    let mut out = Vec::new();
    for slot in &fixture.slots {
        let list_slot = filter & f::LIST_CHANNELS != 0 && filter & f::FCURVESONLY == 0;
        if list_slot {
            let slot_ok = filter & f::SEL == 0 || slot.selected;
            if slot_ok {
                out.push(AnimListElem {
                    ale_type: AleType::ActionSlot,
                    id: slot.assigned_id,
                    fcurve_owner_id: fixture.action_id,
                    key_data_id: fixture.action_id,
                    slot_handle: slot.handle,
                    flag: slot.slot_flags,
                    rna_path: String::new(),
                    array_index: 0,
                });
            }
        }
        let show_curves = slot.expanded || filter & f::LIST_VISIBLE == 0;
        if !show_curves {
            continue;
        }
        for fcurve in &slot.fcurves {
            if filter & f::ACTIVE != 0 && !fcurve.is_active() {
                continue;
            }
            if filter & f::SEL != 0 && !fcurve.is_selected() {
                continue;
            }
            out.push(AnimListElem {
                ale_type: AleType::FCurve,
                id: slot.assigned_id,
                fcurve_owner_id: fixture.action_id,
                key_data_id: fixture.action_id,
                slot_handle: slot.handle,
                flag: fcurve.flag,
                rna_path: fcurve.rna_path.clone(),
                array_index: fcurve.array_index,
            });
        }
    }
    if filter & f::NODUPLIS != 0 {
        let mut seen = std::collections::HashSet::new();
        out.retain(|ale| {
            seen.insert((ale.ale_type as u8, ale.slot_handle, ale.rna_path.clone(), ale.array_index))
        });
    }
    out
}

/* Grouping scenario (AnimChannelTest::group_channels). */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelTagType {
    Action,
    ActionLayer,
    ActionSlot,
    FCurveGroup,
    Bone,
    AnimatedId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub tag_type: ChannelTagType,
    pub label: String,
    pub source_id: u32,
}

#[derive(Clone, Debug)]
pub struct GroupedChannel {
    pub label: String,
    pub is_summary: bool,
    pub tags: Vec<Tag>,
    pub children: Vec<GroupedChannel>,
}

/// Collect data channels for both objects and group them by
/// ACTION > ACTION_LAYER > ACTION_SLOT > FCURVE_GROUP > BONE
/// (minimal grouping off), returning the root summary. Tag
/// intersections bubble up to summaries.
pub fn collect_and_group(fixture: &ActionFilterTest) -> GroupedChannel {
    // Data channels with provenance tags.
    #[derive(Clone)]
    struct Leaf {
        label: String,
        tags: Vec<Tag>,
    }
    let mut leaves: Vec<Leaf> = Vec::new();
    for slot in &fixture.slots {
        for fcurve in &slot.fcurves {
            let mut tags = vec![
                Tag { tag_type: ChannelTagType::Action, label: fixture.action_name.clone(), source_id: fixture.action_id },
                Tag { tag_type: ChannelTagType::ActionLayer, label: fixture.layer_name.clone(), source_id: fixture.action_id },
                Tag { tag_type: ChannelTagType::ActionSlot, label: slot.identifier.clone(), source_id: slot.handle as u32 },
            ];
            if let Some(group) = &fcurve.group {
                tags.push(Tag {
                    tag_type: ChannelTagType::FCurveGroup,
                    label: group.clone(),
                    source_id: 0,
                });
            }
            leaves.push(Leaf {
                label: format!("{}[{}]", fcurve.rna_path, fcurve.array_index),
                tags,
            });
        }
    }

    fn group_by(
        leaves: Vec<(String, Vec<Tag>)>,
        tag_order: &[ChannelTagType],
    ) -> Vec<GroupedChannel> {
        if tag_order.is_empty() || leaves.is_empty() {
            return leaves
                .into_iter()
                .map(|(label, tags)| GroupedChannel {
                    label,
                    is_summary: false,
                    tags,
                    children: Vec::new(),
                })
                .collect();
        }
        let tag_type = tag_order[0];
        // Partition by this tag, preserving first-seen order;
        // untagged leaves stay ungrouped at this level.
        let mut groups: Vec<(Option<Tag>, Vec<(String, Vec<Tag>)>)> = Vec::new();
        for leaf in leaves {
            let tag = leaf.1.iter().find(|t| t.tag_type == tag_type).cloned();
            match groups.iter_mut().find(|(t, _)| *t == tag) {
                Some((_, members)) => members.push(leaf),
                None => groups.push((tag, vec![leaf])),
            }
        }
        let mut out = Vec::new();
        for (tag, members) in groups {
            match tag {
                None => out.extend(group_by(members, &tag_order[1..])),
                Some(tag) => {
                    let children = group_by(members, &tag_order[1..]);
                    out.push(GroupedChannel {
                        label: tag.label.clone(),
                        is_summary: true,
                        tags: Vec::new(), // filled by intersection below
                        children,
                    });
                }
            }
        }
        out
    }

    let tag_order = [
        ChannelTagType::Action,
        ChannelTagType::ActionLayer,
        ChannelTagType::ActionSlot,
        ChannelTagType::FCurveGroup,
        ChannelTagType::Bone,
    ];
    let children = group_by(
        leaves.into_iter().map(|l| (l.label, l.tags)).collect(),
        &tag_order,
    );
    let mut root = GroupedChannel {
        label: "Summary".into(),
        is_summary: true,
        tags: Vec::new(),
        children,
    };
    gather_tag_intersections(&mut root);
    root
}

fn gather_tag_intersections(channel: &mut GroupedChannel) {
    if !channel.is_summary {
        return;
    }
    for child in &mut channel.children {
        gather_tag_intersections(child);
    }
    let mut intersection: Option<Vec<Tag>> = None;
    for child in &channel.children {
        match &mut intersection {
            None => intersection = Some(child.tags.clone()),
            Some(tags) => tags.retain(|t| child.tags.contains(t)),
        }
    }
    channel.tags = intersection.unwrap_or_default();
}

pub fn count_channels(channel: &GroupedChannel) -> usize {
    1 + channel.children.iter().map(count_channels).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::filter_flag as f;
    use super::*;

    fn fixture_with_slots() -> (ActionFilterTest, usize, usize) {
        let mut fixture = ActionFilterTest::set_up();
        let slot_cube = fixture.slot_add();
        let slot_suzanne = fixture.slot_add();
        assert!(fixture.assign_action(&fixture.cube.clone()));
        assert!(fixture.assign_action(&fixture.suzanne.clone()));
        let cube = fixture.cube.clone();
        let suzanne = fixture.suzanne.clone();
        assert!(fixture.assign_action_slot(slot_cube, &cube));
        assert!(fixture.assign_action_slot(slot_suzanne, &suzanne));
        for slot in [slot_cube, slot_suzanne] {
            assert!(fixture.keyframe_insert(slot, "location", 0, None, (1.0, 0.25)));
            assert!(fixture.keyframe_insert(slot, "location", 1, None, (1.0, 0.25)));
        }
        assert!(fixture.slots[slot_cube].fcurve_find("location", 0).is_some());
        assert!(fixture.slots[slot_cube].fcurve_find("location", 1).is_some());
        (fixture, slot_cube, slot_suzanne)
    }

    const LIST_FILTER: u32 =
        f::DATA_VISIBLE | f::LIST_VISIBLE | f::FOREDIT | f::NODUPLIS | f::LIST_CHANNELS;

    #[test]
    fn slots_expanded_or_not() {
        let (mut fixture, slot_cube, slot_suzanne) = fixture_with_slots();

        // Collapsed slots: 2 slots, no F-Curves.
        fixture.slots[slot_cube].set_expanded(false);
        fixture.slots[slot_suzanne].set_expanded(false);
        let anim_data = animdata_filter_action(&fixture, LIST_FILTER);
        assert_eq!(anim_data.len(), 2);
        let first = &anim_data[0];
        assert_eq!(first.ale_type, AleType::ActionSlot);
        assert_eq!(first.id, fixture.cube.id, "id is the animated ID");
        assert_eq!(first.fcurve_owner_id, fixture.action_id);
        assert_eq!(first.key_data_id, fixture.action_id);
        assert_eq!(first.slot_handle, fixture.slots[slot_cube].handle);
        assert_eq!(first.flag, fixture.slots[slot_cube].slot_flags);
        assert_eq!(anim_data[1].ale_type, AleType::ActionSlot);
        assert_eq!(anim_data[1].slot_handle, fixture.slots[slot_suzanne].handle);

        // One expanded, one collapsed: 2 slots + 2 F-Curves.
        fixture.slots[slot_cube].set_expanded(true);
        fixture.slots[slot_suzanne].set_expanded(false);
        let anim_data = animdata_filter_action(&fixture, LIST_FILTER);
        assert_eq!(anim_data.len(), 4);
        assert_eq!(anim_data[0].ale_type, AleType::ActionSlot);
        assert_eq!(anim_data[0].slot_handle, fixture.slots[slot_cube].handle);
        assert_eq!(anim_data[1].ale_type, AleType::FCurve);
        assert_eq!(anim_data[1].array_index, 0);
        assert_eq!(anim_data[1].slot_handle, fixture.slots[slot_cube].handle);
        assert_eq!(anim_data[2].ale_type, AleType::FCurve);
        assert_eq!(anim_data[2].array_index, 1);
        assert_eq!(anim_data[3].ale_type, AleType::ActionSlot);
        assert_eq!(anim_data[3].slot_handle, fixture.slots[slot_suzanne].handle);

        // SEL: one selected slot, one selected F-Curve.
        fixture.slots[slot_cube].set_expanded(true);
        fixture.slots[slot_cube].set_selected(false);
        fixture.slots[slot_suzanne].set_expanded(false);
        fixture.slots[slot_suzanne].set_selected(true);
        fixture.slots[slot_cube]
            .fcurve_find_mut("location", 0)
            .unwrap()
            .flag &= !fcurve_flag::SELECTED;
        fixture.slots[slot_cube]
            .fcurve_find_mut("location", 1)
            .unwrap()
            .flag |= fcurve_flag::SELECTED;
        let anim_data = animdata_filter_action(&fixture, LIST_FILTER | f::SEL);
        assert_eq!(anim_data.len(), 2);
        assert_eq!(anim_data[0].ale_type, AleType::FCurve);
        assert_eq!(anim_data[0].array_index, 1);
        assert_eq!(anim_data[1].ale_type, AleType::ActionSlot);
        assert_eq!(anim_data[1].slot_handle, fixture.slots[slot_suzanne].handle);
    }

    #[test]
    fn layered_action_active_fcurves() {
        let mut fixture = ActionFilterTest::set_up();
        let cube = fixture.cube.clone();
        let slot_cube = fixture.slot_add_for_id(&cube);
        assert!(fixture.assign_action_slot(slot_cube, &cube));
        assert!(fixture.keyframe_insert(slot_cube, "location", 0, None, (1.0, 0.25)));
        assert!(fixture.keyframe_insert(slot_cube, "location", 1, None, (1.0, 0.25)));
        // Active is location[1], not the automatically-active first.
        fixture.slots[slot_cube]
            .fcurve_find_mut("location", 1)
            .unwrap()
            .flag |= fcurve_flag::ACTIVE;
        fixture.slots[slot_cube]
            .fcurve_find_mut("location", 0)
            .unwrap()
            .flag &= !fcurve_flag::ACTIVE;

        let anim_data = animdata_filter_action(
            &fixture,
            f::DATA_VISIBLE | f::LIST_VISIBLE | f::FCURVESONLY | f::ACTIVE,
        );
        assert_eq!(anim_data.len(), 1);
        assert_eq!(anim_data[0].ale_type, AleType::FCurve);
        assert_eq!(anim_data[0].array_index, 1);
    }

    #[test]
    fn group_channels() {
        let mut fixture = ActionFilterTest::set_up();
        let cube = fixture.cube.clone();
        let suzanne = fixture.suzanne.clone();
        let slot_cube = fixture.slot_add_for_id(&cube);
        let slot_suzanne = fixture.slot_add_for_id(&suzanne);
        assert!(fixture.assign_action(&cube));
        assert!(fixture.assign_action(&suzanne));
        for slot in [slot_cube, slot_suzanne] {
            for index in [0, 1] {
                assert!(fixture.keyframe_insert(
                    slot,
                    "location",
                    index,
                    Some("Object Transforms"),
                    (1.0, 0.25),
                ));
            }
        }

        let root = collect_and_group(&fixture);
        // (2 F-Curves, 1 group, 1 slot) * 2 objects, 1 layer,
        // 1 action, 1 root summary = 11.
        assert_eq!(count_channels(&root), 11);

        // Action and layer tags bubble to the root.
        let action_tag = root
            .tags
            .iter()
            .find(|t| t.tag_type == ChannelTagType::Action)
            .expect("root has ACTION tag");
        assert_eq!(action_tag.source_id, fixture.action_id);
        assert!(root
            .tags
            .iter()
            .any(|t| t.tag_type == ChannelTagType::ActionLayer
                && t.label == fixture.layer_name));
    }
}
