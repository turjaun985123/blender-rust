//! Rust port of `source/blender/editors/animation/anim_filter_collect.cc`.
//!
//! Channel collection: walking actions/slots/layers/strips/
//! channelbags, drivers, animated IDs, grease pencil layer trees,
//! materials, worlds, objects, scenes and global data, tagging each
//! data channel with its provenance; plus dope-sheet filter
//! translation (`get_filters`), selection-sync policy, the
//! arena-ownership wrapper and per-space summary-tree dispatch.
//!
//! DNA/RNA/context access is stand-in data; filtering, tag-stack
//! discipline, visited-ID deduplication and traversal order are the
//! original logic.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_collect.cc";
pub const ORIGINAL_LINES: u32 = 1269;
pub const STATUS: &str = "written-partial: DNA/RNA traversal, context queries and modifier ID iteration over stand-in scene data";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DataChannelType {
    FCurve,
    GreasePencil,
    Driver,
    Sentinel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelTagType {
    FCurveGroup,
    ActionStrip,
    ActionLayer,
    ActionSlot,
    Action,
    Bone,
    AnimatedId,
    ShapeKey,
    GreasePencilGroup,
    ActionChannelbag,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelTag {
    pub tag_type: ChannelTagType,
    pub label: String,
    pub source_id: u32,
    pub source_rna_path: String,
    pub priority: i32,
}

impl ChannelTag {
    pub fn new(tag_type: ChannelTagType, label: impl Into<String>, source_id: u32) -> Self {
        Self { tag_type, label: label.into(), source_id, source_rna_path: String::new(), priority: 0 }
    }
    pub fn with_path(mut self, path: impl Into<String>, priority: i32) -> Self {
        self.source_rna_path = path.into();
        self.priority = priority;
        self
    }
}

/// Tag stack with the debug scoped-count assertion of the original.
#[derive(Clone, Debug, Default)]
pub struct ChannelTagStack {
    tags: Vec<ChannelTag>,
}

impl ChannelTagStack {
    pub fn push(&mut self, tag: ChannelTag) {
        self.tags.push(tag);
    }
    pub fn pop(&mut self) -> Option<ChannelTag> {
        self.tags.pop()
    }
    pub fn size(&self) -> usize {
        self.tags.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }
    pub fn find_type(&self, t: ChannelTagType) -> Option<&ChannelTag> {
        self.tags.iter().find(|tag| tag.tag_type == t)
    }
    pub fn snapshot(&self) -> Vec<ChannelTag> {
        self.tags.clone()
    }
    /// `AssertScopedTagCount`: run `f`, assert the stack depth is
    /// restored afterwards (debug builds in the original).
    pub fn assert_scoped_count<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let initial = self.size();
        let result = f(self);
        debug_assert_eq!(self.size(), initial, "tag stack depth not restored");
        result
    }
}

/// Collection filters (`CollectionFilters`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionFilters {
    pub only_selected: bool,
    pub show_hidden: bool,
    pub only_errors: bool,
    pub ignore_modifier_ids: bool,
    pub use_filter_text_invert: bool,
    pub filter_text: String,
    pub only_shape_key_eval_time: bool,
    pub only_shape_keys: bool,
    pub channel_type_allowlist: HashSet<DataChannelType>,
    pub id_type_blocklist: HashSet<&'static str>,
}

impl Default for CollectionFilters {
    fn default() -> Self {
        Self {
            only_selected: true,
            show_hidden: false,
            only_errors: false,
            ignore_modifier_ids: false,
            use_filter_text_invert: false,
            filter_text: String::new(),
            only_shape_key_eval_time: false,
            only_shape_keys: false,
            channel_type_allowlist: HashSet::new(),
            id_type_blocklist: HashSet::new(),
        }
    }
}

impl CollectionFilters {
    /// Case-insensitive substring match, inverted on request. Empty
    /// filter text matches everything (or nothing when inverted).
    pub fn text_matches_filter(&self, text: &str) -> bool {
        if self.filter_text.is_empty() {
            return !self.use_filter_text_invert;
        }
        let is_match = text
            .to_lowercase()
            .contains(&self.filter_text.to_lowercase());
        is_match != self.use_filter_text_invert
    }

    pub fn is_data_channel_allowed(&self, channel_type: DataChannelType) -> bool {
        self.channel_type_allowlist.is_empty()
            || self.channel_type_allowlist.contains(&channel_type)
    }
}

/// One collected data channel.
#[derive(Clone, Debug, PartialEq)]
pub struct CollectedChannel {
    pub label: String,
    pub data_type: DataChannelType,
    pub tags: Vec<ChannelTag>,
    pub source_rna_path: String,
    pub time_mapping: (f32, f32),
}

/// Arena sink with filters, as `ChannelArena` presents to collectors.
#[derive(Clone, Debug, Default)]
pub struct ChannelArena {
    pub data_channels: Vec<CollectedChannel>,
    pub filters: CollectionFilters,
    pub grouping_tag_order: Vec<ChannelTagType>,
}

impl ChannelArena {
    pub fn allocate_data_channel(&mut self, channel: CollectedChannel) -> usize {
        self.data_channels.push(channel);
        self.data_channels.len() - 1
    }
    /// Remove the most recently allocated channel (text-filter miss).
    pub fn discard_last_data_channel(&mut self) {
        self.data_channels.pop();
    }
    pub fn num_channels(&self) -> usize {
        self.data_channels.len()
    }
}

/// Sourcing context: arena plus visited IDs.
#[derive(Debug, Default)]
pub struct ChannelSourcingContext {
    pub arena: ChannelArena,
    pub visited_ids: HashSet<u32>,
}

impl ChannelSourcingContext {
    pub fn new(arena: ChannelArena) -> Self {
        Self { arena, visited_ids: HashSet::new() }
    }
}

/* ------------------------------------------------------------------ */
/* Stand-in scene data.                                                */

#[derive(Clone, Debug, Default)]
pub struct FCurveData {
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: Option<String>,
    pub label: String,
}

impl FCurveData {
    pub fn new(rna_path: &str, label: &str) -> Self {
        Self { rna_path: rna_path.into(), label: label.into(), ..Default::default() }
    }
    /// Bone name from `pose.bones["Name"]...` paths.
    pub fn pose_bone_name(&self) -> Option<String> {
        quoted_after(&self.rna_path, "pose.bones[\"")
    }
    /// Shape-key name from `key_blocks["Name"]...` paths.
    pub fn shape_key_name(&self) -> Option<String> {
        quoted_after(&self.rna_path, "key_blocks[\"")
    }
    pub fn is_eval_time_path(&self) -> bool {
        self.rna_path == "eval_time" || self.rna_path.ends_with(".eval_time")
    }
}

fn quoted_after(path: &str, prefix: &str) -> Option<String> {
    let start = path.find(prefix)? + prefix.len();
    let end = path[start..].find('"')? + start;
    Some(path[start..end].to_string())
}

#[derive(Clone, Debug, Default)]
pub struct ChannelbagData {
    pub slot_handle: i32,
    pub fcurves: Vec<FCurveData>,
}

#[derive(Clone, Debug, Default)]
pub struct StripData {
    pub is_keyframe: bool,
    /// Channelbags by slot handle.
    pub channelbags: Vec<(i32, ChannelbagData)>,
}

impl StripData {
    pub fn channelbag_index_for_slot(&self, slot_handle: i32) -> Option<usize> {
        self.channelbags.iter().position(|(h, _)| *h == slot_handle)
    }
}

#[derive(Clone, Debug, Default)]
pub struct LayerData {
    pub name: String,
    pub strips: Vec<StripData>,
}

#[derive(Clone, Debug, Default)]
pub struct SlotData {
    pub handle: i32,
    pub identifier: String,
    pub selected: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ActionData {
    pub id: u32,
    pub name: String,
    pub slots: Vec<SlotData>,
    pub layers: Vec<LayerData>,
}

impl ActionData {
    pub fn slot_for_handle(&self, handle: i32) -> Option<&SlotData> {
        self.slots.iter().find(|s| s.handle == handle)
    }
}

/// Bone visibility/selection lookup for pose-bone F-Curves.
#[derive(Clone, Debug, Default)]
pub struct PoseInfo {
    pub bones: HashMap<String, (bool, bool)>, // name -> (visible, selected)
    pub shape_keys: Vec<String>,
}

/// Collect one channelbag's F-Curves with group/bone/shape-key tags.
pub fn collect_channels_for_channelbag(
    channelbag: &ChannelbagData,
    channelbag_index: usize,
    tags: &mut ChannelTagStack,
    rna_path: &mut Vec<String>,
    time_mapping: (f32, f32),
    pose: &PoseInfo,
    arena: &mut ChannelArena,
) {
    debug_assert_ne!(channelbag.slot_handle, 0, "slot must be assigned");
    tags.assert_scoped_count(|tags| {
        tags.push(
            ChannelTag::new(ChannelTagType::ActionChannelbag, "cbag", 0)
                .with_path(rna_path.join("."), channelbag_index as i32),
        );
        for (fcurve_index, fcu) in channelbag.fcurves.iter().enumerate() {
            if let Some(group) = &fcu.group_name {
                tags.push(ChannelTag::new(ChannelTagType::FCurveGroup, group.clone(), 0)
                    .with_path(format!("groups[\"{group}\"]"), 0));
            }
            rna_path.push("fcurves".into());
            rna_path.push(format!("[{fcurve_index}]"));

            let bone_name = fcu.pose_bone_name().filter(|_| {
                tags.find_type(ChannelTagType::AnimatedId).is_some()
            });
            let shape_key_name = fcu.shape_key_name().filter(|name| {
                pose.shape_keys.iter().any(|k| k == name)
            });

            let mut skip_fcurve = false;
            let mut pushed_tag = false;
            if let Some(bone) = &bone_name {
                let (visible, selected) =
                    pose.bones.get(bone).copied().unwrap_or((true, false));
                if !arena.filters.show_hidden && !visible {
                    skip_fcurve = true;
                }
                if arena.filters.only_selected && !selected {
                    skip_fcurve = true;
                }
                tags.push(ChannelTag::new(ChannelTagType::Bone, bone.clone(), 0));
                pushed_tag = true;
            } else if let Some(shape_key) = &shape_key_name {
                tags.push(ChannelTag::new(ChannelTagType::ShapeKey, shape_key.clone(), 0));
                pushed_tag = true;
            }

            if arena.filters.only_shape_key_eval_time {
                skip_fcurve = !fcu.is_eval_time_path();
            }
            if arena.filters.only_shape_keys && shape_key_name.is_none() {
                skip_fcurve = true;
            }

            if !skip_fcurve {
                let label = if fcu.label.is_empty() { fcu.rna_path.clone() } else { fcu.label.clone() };
                arena.allocate_data_channel(CollectedChannel {
                    label: label.clone(),
                    data_type: DataChannelType::FCurve,
                    tags: tags.snapshot(),
                    source_rna_path: rna_path.join("."),
                    time_mapping,
                });
                if !arena.filters.text_matches_filter(&label) {
                    arena.discard_last_data_channel();
                }
            }

            rna_path.pop();
            rna_path.pop();
            if pushed_tag {
                tags.pop();
            }
            if fcu.group_name.is_some() {
                tags.pop();
            }
        }
        tags.pop();
    });
}

/// Collect all layers/strips/channelbags of one action slot.
pub fn collect_channels_for_action_slot(
    action: &ActionData,
    slot: &SlotData,
    tags: &mut ChannelTagStack,
    time_mapping: (f32, f32),
    pose: &PoseInfo,
    arena: &mut ChannelArena,
) {
    if !arena.filters.is_data_channel_allowed(DataChannelType::FCurve) {
        return;
    }
    tags.assert_scoped_count(|tags| {
        tags.push(ChannelTag::new(
            ChannelTagType::Action,
            strip_id_prefix(&action.name),
            action.id,
        ));
        tags.push(
            ChannelTag::new(
                ChannelTagType::ActionSlot,
                strip_id_prefix(&slot.identifier),
                action.id,
            )
            .with_path(format!("slots[\"{}\"]", slot.identifier), 0),
        );
        for (layer_index, layer) in action.layers.iter().enumerate() {
            tags.push(
                ChannelTag::new(ChannelTagType::ActionLayer, layer.name.clone(), action.id)
                    .with_path(format!("layers[\"{}\"]", layer.name), layer_index as i32),
            );
            for (strip_index, strip) in layer.strips.iter().enumerate() {
                if !strip.is_keyframe {
                    continue;
                }
                let Some(channelbag_index) = strip.channelbag_index_for_slot(slot.handle)
                else {
                    continue;
                };
                tags.push(ChannelTag::new(
                    ChannelTagType::ActionStrip,
                    "strip_name_placeholder",
                    action.id,
                )
                .with_path(format!("strips[{strip_index}]"), 0));
                let mut rna_path = vec![
                    format!("layers[\"{}\"]", layer.name),
                    format!("strips[{strip_index}]"),
                    "channelbags".into(),
                    format!("[{channelbag_index}]"),
                ];
                collect_channels_for_channelbag(
                    &strip.channelbags[channelbag_index].1,
                    channelbag_index,
                    tags,
                    &mut rna_path,
                    time_mapping,
                    pose,
                    arena,
                );
                tags.pop();
            }
            tags.pop();
        }
        tags.pop();
        tags.pop();
    });
}

pub fn channels_for_action_slot(
    action: &ActionData,
    slot_handle: i32,
    tags: &mut ChannelTagStack,
    time_mapping: (f32, f32),
    pose: &PoseInfo,
    arena: &mut ChannelArena,
) {
    if let Some(slot) = action.slot_for_handle(slot_handle) {
        collect_channels_for_action_slot(action, slot, tags, time_mapping, pose, arena);
    }
}

/// ID names carry a two-character type prefix (`OBCube`).
pub fn strip_id_prefix(name: &str) -> &str {
    if name.len() > 2 { &name[2..] } else { name }
}

pub fn collect_drivers(
    drivers: &[FCurveData],
    tags: &mut ChannelTagStack,
    arena: &mut ChannelArena,
) {
    if !arena.filters.is_data_channel_allowed(DataChannelType::Driver) {
        return;
    }
    for (i, driver) in drivers.iter().enumerate() {
        let label = if driver.label.is_empty() {
            driver.rna_path.clone()
        } else {
            driver.label.clone()
        };
        arena.allocate_data_channel(CollectedChannel {
            label: label.clone(),
            data_type: DataChannelType::Driver,
            tags: tags.snapshot(),
            source_rna_path: format!("drivers[{i}]"),
            time_mapping: (0.0, 1.0),
        });
        if !arena.filters.text_matches_filter(&label) {
            arena.discard_last_data_channel();
        }
    }
}

/// Animated ID stand-in with its AnimData.
#[derive(Clone, Debug, Default)]
pub struct AnimatedId {
    pub id: u32,
    pub id_type: &'static str,
    pub name: String,
    pub missing: bool,
    pub drivers: Vec<FCurveData>,
    pub action: Option<ActionData>,
    pub slot_handle: i32,
    /// NLA edit mode: active strip time mapping when present.
    pub nla_edit_mapping: Option<(f32, f32)>,
    pub pose: PoseInfo,
}

/// `collect_channels_for_id`: visited/blocklist checks, drivers, then
/// the action slot (with NLA time mapping in edit mode). An owner ID
/// tag is pushed when the animated ID differs from its owner.
pub fn collect_channels_for_id(
    animated: &AnimatedId,
    owner: Option<&AnimatedId>,
    ctx: &mut ChannelSourcingContext,
) {
    if animated.missing {
        return;
    }
    if !ctx.visited_ids.insert(animated.id) {
        return;
    }
    if ctx.arena.filters.id_type_blocklist.contains(animated.id_type) {
        return;
    }
    let mut tags = ChannelTagStack::default();
    if let Some(owner) = owner {
        if owner.id != animated.id {
            tags.push(ChannelTag::new(
                ChannelTagType::AnimatedId,
                strip_id_prefix(&owner.name),
                owner.id,
            ));
        }
    }
    tags.push(ChannelTag::new(
        ChannelTagType::AnimatedId,
        strip_id_prefix(&animated.name),
        animated.id,
    ));
    if !animated.drivers.is_empty() {
        collect_drivers(&animated.drivers, &mut tags, &mut ctx.arena);
    }
    let Some(action) = &animated.action else {
        return;
    };
    let mapping = animated.nla_edit_mapping.unwrap_or((0.0, 1.0));
    channels_for_action_slot(
        action,
        animated.slot_handle,
        &mut tags,
        mapping,
        &animated.pose,
        &mut ctx.arena,
    );
}

/* Grease pencil layer tree. */

#[derive(Clone, Debug)]
pub enum GpNode {
    Layer { name: String, sorting_priority: i32 },
    Group { name: String, children: Vec<GpNode> },
}

impl GpNode {
    pub fn name(&self) -> &str {
        match self {
            GpNode::Layer { name, .. } | GpNode::Group { name, .. } => name,
        }
    }
}

/// Recursive GP collector; children are visited in reverse order, as
/// the layer tree stores them top-first.
pub fn collect_grease_pencil_node(
    node: &GpNode,
    tags: &mut ChannelTagStack,
    arena: &mut ChannelArena,
) {
    match node {
        GpNode::Layer { name, .. } => {
            if !arena.filters.text_matches_filter(name) {
                return;
            }
            arena.allocate_data_channel(CollectedChannel {
                label: name.clone(),
                data_type: DataChannelType::GreasePencil,
                tags: tags.snapshot(),
                source_rna_path: format!("layers[\"{name}\"]"),
                time_mapping: (0.0, 1.0),
            });
        }
        GpNode::Group { name, children } => {
            tags.push(ChannelTag::new(ChannelTagType::GreasePencilGroup, name.clone(), 0));
            for child in children.iter().rev() {
                collect_grease_pencil_node(child, tags, arena);
            }
            tags.pop();
        }
    }
}

pub fn collect_channels_for_grease_pencil(
    gp_id: u32,
    gp_name: &str,
    root_children: &[GpNode],
    arena: &mut ChannelArena,
) {
    if !arena.filters.is_data_channel_allowed(DataChannelType::GreasePencil) {
        return;
    }
    let mut tags = ChannelTagStack::default();
    tags.push(ChannelTag::new(
        ChannelTagType::AnimatedId,
        strip_id_prefix(gp_name),
        gp_id,
    ));
    for child in root_children.iter().rev() {
        collect_grease_pencil_node(child, &mut tags, arena);
    }
}

/* Materials, worlds, objects, scenes, globals. */

pub fn collect_channels_for_material(mat: &AnimatedId, ctx: &mut ChannelSourcingContext) {
    if ctx.arena.filters.id_type_blocklist.contains("MA") {
        return;
    }
    collect_channels_for_id(mat, None, ctx);
}

pub fn collect_channels_for_world(world: &AnimatedId, ctx: &mut ChannelSourcingContext) {
    if ctx.arena.filters.id_type_blocklist.contains("WO") {
        return;
    }
    collect_channels_for_id(world, None, ctx);
}

#[derive(Clone, Debug, Default)]
pub struct ObjectData {
    pub object: AnimatedId,
    pub materials: Vec<AnimatedId>,
    pub data: Option<Box<AnimatedId>>,
    pub grease_pencil: Option<(u32, String, Vec<GpNode>)>,
    pub shape_key: Option<Box<AnimatedId>>,
    pub modifier_ids: Vec<AnimatedId>,
}

/// `collect_channels_for_object`: object, materials, object data
/// (incl. grease pencil layers and shape keys), modifier IDs unless
/// ignored.
pub fn collect_channels_for_object(obj: &ObjectData, ctx: &mut ChannelSourcingContext) {
    collect_channels_for_id(&obj.object, None, ctx);
    for mat in &obj.materials {
        collect_channels_for_material(mat, ctx);
    }
    if let Some(data) = &obj.data {
        collect_channels_for_id(data, Some(&obj.object), ctx);
    }
    if let Some((gp_id, gp_name, children)) = &obj.grease_pencil {
        if !ctx.arena.filters.id_type_blocklist.contains("GP")
            && ctx.arena.filters.is_data_channel_allowed(DataChannelType::GreasePencil)
        {
            collect_channels_for_grease_pencil(*gp_id, gp_name, children, &mut ctx.arena);
        }
    }
    if let Some(key) = &obj.shape_key {
        collect_channels_for_id(key, Some(&obj.object), ctx);
    }
    if !ctx.arena.filters.ignore_modifier_ids {
        for modifier_id in &obj.modifier_ids {
            collect_channels_for_id(modifier_id, Some(&obj.object), ctx);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SceneData {
    pub scene: AnimatedId,
    pub world: Option<AnimatedId>,
    pub node_trees: Vec<AnimatedId>,
    pub sequencer_ids: Vec<AnimatedId>,
}

pub fn collect_channels_for_scene(scene: &SceneData, ctx: &mut ChannelSourcingContext) {
    collect_channels_for_id(&scene.scene, None, ctx);
    if let Some(world) = &scene.world {
        collect_channels_for_world(world, ctx);
    }
    if !ctx.arena.filters.id_type_blocklist.contains("NT") {
        for tree in &scene.node_trees {
            collect_channels_for_id(tree, Some(&scene.scene), ctx);
        }
    }
    for id in &scene.sequencer_ids {
        collect_channels_for_id(id, Some(&scene.scene), ctx);
    }
}

/// Global data from Main: cache files, annotation GP, movie clips.
pub fn collect_global_channels(globals: &[AnimatedId], ctx: &mut ChannelSourcingContext) {
    for id in globals {
        collect_channels_for_id(id, None, ctx);
    }
}

/* Action editor / shape key editor collection. */

/// All slots of an action (action editor without a single animated
/// ID), tagging slot users when known.
pub fn collect_action_channels(
    action: &ActionData,
    slot_users: &HashMap<i32, Vec<(u32, String)>>,
    active_object_id: Option<u32>,
    arena: &mut ChannelArena,
) {
    let pose = PoseInfo::default();
    for slot in &action.slots {
        let mut tags = ChannelTagStack::default();
        let users = slot_users.get(&slot.handle);
        let mut pushed_user = false;
        if let Some(users) = users {
            if !users.is_empty() {
                // Prefer the active object among slot users.
                let chosen = users
                    .iter()
                    .find(|(id, _)| Some(*id) == active_object_id)
                    .unwrap_or(&users[0]);
                tags.push(ChannelTag::new(
                    ChannelTagType::AnimatedId,
                    strip_id_prefix(&chosen.1),
                    chosen.0,
                ));
                pushed_user = true;
            }
        }
        collect_channels_for_action_slot(action, slot, &mut tags, (0.0, 1.0), &pose, arena);
        if pushed_user {
            tags.pop();
        }
    }
}

/// Action editor: channels of the active object's action slot.
pub fn collect_action_editor_channels(
    active_object: Option<&AnimatedId>,
    arena: &mut ChannelArena,
) {
    let Some(object) = active_object else { return };
    let Some(action) = &object.action else { return };
    let mut tags = ChannelTagStack::default();
    tags.push(ChannelTag::new(
        ChannelTagType::AnimatedId,
        strip_id_prefix(&object.name),
        object.id,
    ));
    channels_for_action_slot(
        action,
        object.slot_handle,
        &mut tags,
        (0.0, 1.0),
        &object.pose,
        arena,
    );
}

/// Shape-key editor: sentinel channels for shape keys without
/// F-Curves, so they still appear (reference key excluded), plus
/// the key's animated channels. Text filter applies to sentinels.
pub fn collect_shape_key_channels(
    key: &AnimatedId,
    shape_key_names: &[String],
    reference_key: Option<&str>,
    arena: &mut ChannelArena,
) {
    // Which shape keys already have channels?
    let mut with_channels: HashSet<String> = HashSet::new();
    for channel in &arena.data_channels {
        for tag in &channel.tags {
            if tag.tag_type == ChannelTagType::ShapeKey {
                with_channels.insert(tag.label.clone());
            }
        }
    }
    let mut tags = ChannelTagStack::default();
    tags.push(ChannelTag::new(
        ChannelTagType::AnimatedId,
        strip_id_prefix(&key.name),
        key.id,
    ));
    for name in shape_key_names {
        if Some(name.as_str()) == reference_key {
            continue;
        }
        if with_channels.contains(name) {
            continue;
        }
        if !arena.filters.text_matches_filter(name) {
            continue;
        }
        let mut channel_tags = tags.snapshot();
        channel_tags.push(ChannelTag::new(ChannelTagType::ShapeKey, name.clone(), key.id));
        arena.allocate_data_channel(CollectedChannel {
            label: name.clone(),
            data_type: DataChannelType::Sentinel,
            tags: channel_tags,
            source_rna_path: format!("key_blocks[\"{name}\"]"),
            time_mapping: (0.0, 1.0),
        });
    }
}

/// Shape-key editor entry: relative keys show shape-key F-Curves,
/// absolute keys only the eval-time curve.
pub fn collect_shape_key_editor_channels(
    active_object: Option<&ObjectData>,
    key_is_relative: bool,
    shape_key_names: &[String],
    reference_key: Option<&str>,
    arena: &mut ChannelArena,
) {
    let Some(object) = active_object else { return };
    let Some(key) = &object.shape_key else { return };
    if key_is_relative {
        arena.filters.only_shape_keys = true;
    } else {
        arena.filters.only_shape_key_eval_time = true;
    }
    let mut ctx = ChannelSourcingContext::new(std::mem::take(arena));
    collect_channels_for_id(key, Some(&object.object), &mut ctx);
    *arena = ctx.arena;
    collect_shape_key_channels(key, shape_key_names, reference_key, arena);
}

/* Top-level animation collection. */

#[derive(Clone, Debug, Default)]
pub struct CollectContext {
    pub selected_objects: Vec<ObjectData>,
    pub visible_objects: Vec<ObjectData>,
    pub all_objects: Vec<ObjectData>,
    pub scene: Option<SceneData>,
    pub globals: Vec<AnimatedId>,
    pub is_sequencer: bool,
}

/// `collect_animation_channels`: objects per selection/visibility
/// filters; scene and globals only when not only-selected.
pub fn collect_animation_channels(ctx_data: &CollectContext, arena: &mut ChannelArena) {
    let mut ctx = ChannelSourcingContext::new(std::mem::take(arena));
    let objects = if ctx.arena.filters.only_selected {
        &ctx_data.selected_objects
    } else if ctx.arena.filters.show_hidden {
        &ctx_data.all_objects
    } else {
        &ctx_data.visible_objects
    };
    for object in objects {
        collect_channels_for_object(object, &mut ctx);
    }
    if ctx.arena.filters.only_selected {
        *arena = ctx.arena;
        return;
    }
    if let Some(scene) = &ctx_data.scene {
        collect_channels_for_scene(scene, &mut ctx);
    }
    collect_global_channels(&ctx_data.globals, &mut ctx);
    *arena = ctx.arena;
}

/* Dope-sheet filter translation. */

pub mod ads_filter {
    pub const ONLYSEL: u32 = 1 << 0;
    pub const INCL_HIDDEN: u32 = 1 << 1;
    pub const ONLY_ERRORS: u32 = 1 << 2;
    pub const NOMODIFIERS: u32 = 1 << 3;
    pub const NOSHAPEKEYS: u32 = 1 << 4;
    pub const NOMESH: u32 = 1 << 5;
    pub const NOOBJ: u32 = 1 << 6;
    pub const NOLAT: u32 = 1 << 7;
    pub const NOCAM: u32 = 1 << 8;
    pub const NOMAT: u32 = 1 << 9;
    pub const NOLAM: u32 = 1 << 10;
    pub const NOCUR: u32 = 1 << 11;
    pub const NOWOR: u32 = 1 << 12;
    pub const NOSCE: u32 = 1 << 13;
    pub const NOPART: u32 = 1 << 14;
    pub const NOMBA: u32 = 1 << 15;
    pub const NOARM: u32 = 1 << 16;
    pub const NONTREE: u32 = 1 << 17;
    pub const NOTEX: u32 = 1 << 18;
    pub const NOSPK: u32 = 1 << 19;
    pub const NOLINESTYLE: u32 = 1 << 20;
    pub const NOGPENCIL: u32 = 1 << 21;
    pub const NLA_NOACT: u32 = 1 << 22;
}

pub mod ads_filter2 {
    pub const NOCACHEFILES: u32 = 1 << 0;
    pub const NOMOVIECLIPS: u32 = 1 << 1;
    pub const NOHAIR: u32 = 1 << 2;
    pub const NOPOINTCLOUD: u32 = 1 << 3;
    pub const NOVOLUME: u32 = 1 << 4;
    pub const DRIVER_FALLBACK_AS_ERROR: u32 = 1 << 5;
    pub const NOLIGHTPROBE: u32 = 1 << 6;
}

pub const ADS_FLAG_INVERT_FILTER: u32 = 1 << 0;

/// Dope-sheet settings stand-in (`bDopeSheet` fields read here).
#[derive(Clone, Debug, Default)]
pub struct DopeSheet {
    pub filterflag: u32,
    pub filterflag2: u32,
    pub flag: u32,
    pub searchstr: String,
}

/// `get_filters`: translate legacy dope-sheet flags. `NLA_NOACT`,
/// hair and driver-fallback-as-error have no counterpart and are
/// ignored, as in the original.
pub fn get_filters(ads: &DopeSheet) -> CollectionFilters {
    use ads_filter as f;
    let mut filters = CollectionFilters {
        only_selected: ads.filterflag & f::ONLYSEL != 0,
        show_hidden: ads.filterflag & f::INCL_HIDDEN != 0,
        only_errors: ads.filterflag & f::ONLY_ERRORS != 0,
        ignore_modifier_ids: ads.filterflag & f::NOMODIFIERS != 0,
        use_filter_text_invert: ads.flag & ADS_FLAG_INVERT_FILTER != 0,
        filter_text: ads.searchstr.clone(),
        ..Default::default()
    };
    let table: [(u32, &'static str); 18] = [
        (f::NOSHAPEKEYS, "KE"),
        (f::NOMESH, "ME"),
        (f::NOOBJ, "OB"),
        (f::NOLAT, "LT"),
        (f::NOCAM, "CA"),
        (f::NOMAT, "MA"),
        (f::NOLAM, "LA"),
        (f::NOCUR, "CV"),
        (f::NOWOR, "WO"),
        (f::NOSCE, "SCE"),
        (f::NOPART, "PA"),
        (f::NOMBA, "MB"),
        (f::NOARM, "AR"),
        (f::NONTREE, "NT"),
        (f::NOTEX, "TE"),
        (f::NOSPK, "SPK"),
        (f::NOLINESTYLE, "LS"),
        (f::NOGPENCIL, "GP"),
    ];
    for (bit, id_type) in table {
        if ads.filterflag & bit != 0 {
            filters.id_type_blocklist.insert(id_type);
        }
    }
    let table2: [(u32, &'static str); 5] = [
        (ads_filter2::NOCACHEFILES, "CF"),
        (ads_filter2::NOMOVIECLIPS, "MC"),
        (ads_filter2::NOPOINTCLOUD, "PT"),
        (ads_filter2::NOVOLUME, "VO"),
        (ads_filter2::NOLIGHTPROBE, "LP"),
    ];
    for (bit, id_type) in table2 {
        if ads.filterflag2 & bit != 0 {
            filters.id_type_blocklist.insert(id_type);
        }
    }
    filters
}

/// Selection syncing only when the channel list does not depend on
/// bone/object selection.
pub fn do_sync_channel_selection_to_secondary(filters: &CollectionFilters) -> bool {
    !filters.only_selected
}

/* Arena ownership wrapper and space dispatch. */

/// `ChannelArenaMaybeOwner`: borrowed (cached in a space) or owned
/// (temporary) arena, or empty.
pub enum ChannelArenaMaybeOwner<'a> {
    Empty,
    Borrowed(&'a mut ChannelArena),
    Owned(ChannelArena),
}

impl<'a> ChannelArenaMaybeOwner<'a> {
    pub fn from_cached(arena: &'a mut ChannelArena) -> Self {
        Self::Borrowed(arena)
    }
    pub fn from_temporary(arena: ChannelArena) -> Self {
        Self::Owned(arena)
    }
    pub fn has_value(&self) -> bool {
        !matches!(self, Self::Empty)
    }
    pub fn is_borrowed(&self) -> bool {
        matches!(self, Self::Borrowed(_))
    }
    pub fn get_mut(&mut self) -> Option<&mut ChannelArena> {
        match self {
            Self::Empty => None,
            Self::Borrowed(arena) => Some(arena),
            Self::Owned(arena) => Some(arena),
        }
    }
}

/// Space types and whether they provide a cached summary tree.
/// Action/graph editors do; NLA and everything else fall back to a
/// temporary empty arena (assert-unreachable in the original).
pub fn get_summary_tree_for_context<'a>(
    space_type: Option<&str>,
    action_arena: Option<&'a mut ChannelArena>,
    graph_arena: Option<&'a mut ChannelArena>,
) -> ChannelArenaMaybeOwner<'a> {
    match space_type {
        Some("SPACE_ACTION") => match action_arena {
            Some(arena) => ChannelArenaMaybeOwner::from_cached(arena),
            None => ChannelArenaMaybeOwner::from_temporary(ChannelArena::default()),
        },
        Some("SPACE_GRAPH") => match graph_arena {
            Some(arena) => ChannelArenaMaybeOwner::from_cached(arena),
            None => ChannelArenaMaybeOwner::from_temporary(ChannelArena::default()),
        },
        _ => ChannelArenaMaybeOwner::from_temporary(ChannelArena::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action_with_curves() -> ActionData {
        ActionData {
            id: 50,
            name: "ACWalk".into(),
            slots: vec![SlotData { handle: 1, identifier: "OBCube".into(), selected: false }],
            layers: vec![LayerData {
                name: "Layer".into(),
                strips: vec![StripData {
                    is_keyframe: true,
                    channelbags: vec![(1, ChannelbagData {
                        slot_handle: 1,
                        fcurves: vec![
                            FCurveData::new("location", "Location"),
                            FCurveData::new("pose.bones[\"Arm\"].rotation_euler", "Arm Rot"),
                        ],
                    })],
                }],
            }],
        }
    }

    #[test]
    fn text_filter_and_allowlist() {
        let mut filters = CollectionFilters::default();
        assert!(filters.text_matches_filter("anything"));
        filters.filter_text = "loc".into();
        assert!(filters.text_matches_filter("Location X"));
        assert!(!filters.text_matches_filter("Rotation"));
        filters.use_filter_text_invert = true;
        assert!(!filters.text_matches_filter("Location X"));
        assert!(filters.is_data_channel_allowed(DataChannelType::Driver));
        filters.channel_type_allowlist.insert(DataChannelType::FCurve);
        assert!(!filters.is_data_channel_allowed(DataChannelType::Driver));
    }

    #[test]
    fn collect_action_slot_tags_and_bone_filtering() {
        let action = action_with_curves();
        let mut arena = ChannelArena::default();
        arena.filters.only_selected = true;
        let mut pose = PoseInfo::default();
        pose.bones.insert("Arm".into(), (true, false)); // visible, unselected
        let mut tags = ChannelTagStack::default();
        tags.push(ChannelTag::new(ChannelTagType::AnimatedId, "Cube", 10));
        channels_for_action_slot(&action, 1, &mut tags, (0.0, 1.0), &pose, &mut arena);
        // Bone curve skipped: only-selected and bone not selected.
        assert_eq!(arena.data_channels.len(), 1);
        let channel = &arena.data_channels[0];
        assert_eq!(channel.label, "Location");
        let types: Vec<ChannelTagType> = channel.tags.iter().map(|t| t.tag_type).collect();
        assert_eq!(
            types,
            vec![
                ChannelTagType::AnimatedId,
                ChannelTagType::Action,
                ChannelTagType::ActionSlot,
                ChannelTagType::ActionLayer,
                ChannelTagType::ActionStrip,
                ChannelTagType::ActionChannelbag,
            ]
        );
        assert_eq!(tags.size(), 1, "tag stack restored");
    }

    #[test]
    fn visited_and_blocklist_deduplicate() {
        let mat = AnimatedId {
            id: 20, id_type: "MA", name: "MAMat".into(),
            drivers: vec![FCurveData::new("diffuse_color", "Diffuse")],
            ..Default::default()
        };
        let obj = ObjectData {
            object: AnimatedId { id: 10, id_type: "OB", name: "OBCube".into(), ..Default::default() },
            materials: vec![mat.clone(), mat],
            ..Default::default()
        };
        let mut ctx = ChannelSourcingContext::default();
        collect_channels_for_object(&obj, &mut ctx);
        assert_eq!(ctx.arena.data_channels.len(), 1, "shared material once");

        let mut ctx = ChannelSourcingContext::default();
        ctx.arena.filters.id_type_blocklist.insert("MA");
        collect_channels_for_object(&obj, &mut ctx);
        assert!(ctx.arena.data_channels.is_empty());
    }

    #[test]
    fn grease_pencil_reverse_order_and_groups() {
        let children = vec![
            GpNode::Layer { name: "Bottom".into(), sorting_priority: 0 },
            GpNode::Group {
                name: "Group".into(),
                children: vec![GpNode::Layer { name: "Top".into(), sorting_priority: 0 }],
            },
        ];
        let mut arena = ChannelArena::default();
        collect_channels_for_grease_pencil(30, "GPDraw", &children, &mut arena);
        let labels: Vec<&str> =
            arena.data_channels.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(labels, vec!["Top", "Bottom"]);
        assert!(arena.data_channels[0]
            .tags
            .iter()
            .any(|t| t.tag_type == ChannelTagType::GreasePencilGroup));
    }

    #[test]
    fn get_filters_translation() {
        let ads = DopeSheet {
            filterflag: ads_filter::ONLYSEL | ads_filter::NOMESH | ads_filter::NOGPENCIL,
            filterflag2: ads_filter2::NOMOVIECLIPS,
            flag: ADS_FLAG_INVERT_FILTER,
            searchstr: "arm".into(),
        };
        let filters = get_filters(&ads);
        assert!(filters.only_selected);
        assert!(filters.use_filter_text_invert);
        assert_eq!(filters.filter_text, "arm");
        assert!(filters.id_type_blocklist.contains("ME"));
        assert!(filters.id_type_blocklist.contains("GP"));
        assert!(filters.id_type_blocklist.contains("MC"));
        assert!(!do_sync_channel_selection_to_secondary(&filters));
    }

    #[test]
    fn shape_key_sentinels_skip_reference() {
        let key = AnimatedId { id: 40, id_type: "KE", name: "KEKey".into(), ..Default::default() };
        let mut arena = ChannelArena::default();
        collect_shape_key_channels(
            &key,
            &["Basis".into(), "Smile".into(), "Frown".into()],
            Some("Basis"),
            &mut arena,
        );
        assert_eq!(arena.data_channels.len(), 2);
        assert!(arena.data_channels.iter().all(|c| c.data_type == DataChannelType::Sentinel));
    }

    #[test]
    fn maybe_owner_dispatch() {
        let mut cached = ChannelArena::default();
        let mut owner = get_summary_tree_for_context(Some("SPACE_ACTION"), Some(&mut cached), None);
        assert!(owner.is_borrowed() && owner.has_value());
        let temporary = get_summary_tree_for_context(Some("SPACE_NLA"), None, None);
        assert!(!temporary.is_borrowed() && temporary.has_value());
        let none = get_summary_tree_for_context(None, None, None);
        assert!(none.has_value());
    }
}
