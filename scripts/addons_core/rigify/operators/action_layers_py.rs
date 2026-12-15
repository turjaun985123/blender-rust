//! Rigify action layers: action-slot property group, operators, UI
//! list and panel for driving generated-rig actions from control
//! bones (including corrective actions triggered by two others).
//!
//! Converted in full as a plain Rust model: the `ActionSlot`
//! property definitions and defaults, the get/set-transform
//! indirection that stores slot handles / setup unique-ids under
//! user-facing names, trigger polling, the two operators' execute
//! logic, the UI-list status classification, the panel draw
//! branching (as a row plan) and the registration table.
//!
//! Named omissions: bpy itself (`PropertyGroup`/`Operator`/`Panel`/
//! `UIList` registration, `UILayout` drawing, `bpy.data.actions.new`,
//! RNA update callbacks firing implicitly, translations) and the
//! full `utils.naming.split_name` machinery (`mirror_name` here is a
//! side-token swap). Where upstream relies on implicit callbacks
//! (action assignment firing `on_action_update`, frame setters firing
//! their update functions), the methods below perform the same steps
//! explicitly. Random unique-id generation is injected by the caller
//! instead of calling `random.randint`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/operators/action_layers.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 658;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy PropertyGroup/Operator/Panel/UILayout, bpy.data.actions.new and translations omitted; utils.naming split_name simplified to side-token mirror (full property/operator/UI logic modelled)";

// ---------------------------------------------------------------------
// Blender-side action data (the parts of bpy.types.Action /
// bpy.types.ActionSlot this module reads).

/// A slot inside a Blender action (`bpy.types.ActionSlot`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlenderActionSlot {
    /// Display name, without the datablock-type prefix.
    pub name_display: String,
    /// Unique, never-changing slot handle.
    pub handle: i32,
    /// e.g. `"OBJECT"`, `"UNSPECIFIED"`.
    pub target_id_type: String,
}

impl BlenderActionSlot {
    /// Slot identifier as stored in `action.slots`: the `OB` prefix
    /// (Object) plus the display name. Rigify slots are always for
    /// Objects, so upstream only ever looks up `"OB" + name`.
    pub fn identifier(&self) -> String {
        format!("OB{}", self.name_display)
    }
}

/// A Blender action (`bpy.types.Action`), reduced to what this module
/// uses. `id` stands in for datablock identity (upstream compares
/// action objects with `==`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub id: u64,
    pub name: String,
    pub slots: Vec<BlenderActionSlot>,
}

impl Action {
    /// `action.slots.get(identifier)`.
    pub fn slot_by_identifier(&self, identifier: &str) -> Option<&BlenderActionSlot> {
        self.slots.iter().find(|s| s.identifier() == identifier)
    }
}

/// First slot of `action` usable for `id_type`: target type either
/// unspecified or exactly `id_type`. Upstream
/// `get_first_compatible_action_slot`.
pub fn get_first_compatible_action_slot<'a>(
    action: &'a Action,
    id_type: &str,
) -> Option<&'a BlenderActionSlot> {
    action
        .slots
        .iter()
        .find(|slot| slot.target_id_type == "UNSPECIFIED" || slot.target_id_type == id_type)
}

// ---------------------------------------------------------------------
// Enum property items.

/// `transform_channel` enum items: (identifier, name, description).
pub const TRANSFORM_CHANNEL_ITEMS: &[(&str, &str, &str)] = &[
    ("LOCATION_X", "X Location", "X Location"),
    ("LOCATION_Y", "Y Location", "Y Location"),
    ("LOCATION_Z", "Z Location", "Z Location"),
    ("ROTATION_X", "X Rotation", "X Rotation"),
    ("ROTATION_Y", "Y Rotation", "Y Rotation"),
    ("ROTATION_Z", "Z Rotation", "Z Rotation"),
    ("SCALE_X", "X Scale", "X Scale"),
    ("SCALE_Y", "Y Scale", "Y Scale"),
    ("SCALE_Z", "Z Scale", "Z Scale"),
];

/// Which transform channel of the control bone drives the action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransformChannel {
    #[default]
    LocationX,
    LocationY,
    LocationZ,
    RotationX,
    RotationY,
    RotationZ,
    ScaleX,
    ScaleY,
    ScaleZ,
}

impl TransformChannel {
    pub const ALL: [TransformChannel; 9] = [
        TransformChannel::LocationX,
        TransformChannel::LocationY,
        TransformChannel::LocationZ,
        TransformChannel::RotationX,
        TransformChannel::RotationY,
        TransformChannel::RotationZ,
        TransformChannel::ScaleX,
        TransformChannel::ScaleY,
        TransformChannel::ScaleZ,
    ];

    pub fn as_str(&self) -> &'static str {
        TRANSFORM_CHANNEL_ITEMS[*self as usize].0
    }

    pub fn from_str(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| c.as_str() == s)
    }

    pub fn is_rotation(&self) -> bool {
        self.as_str().starts_with("ROTATION")
    }

    pub fn is_scale(&self) -> bool {
        self.as_str().starts_with("SCALE")
    }
}

/// `target_space` enum items: (identifier, name, description, value).
/// Upstream has POSE (1) and LOCAL_WITH_PARENT (2) commented out.
pub const TARGET_SPACE_ITEMS: &[(&str, &str, &str, i32)] = &[
    ("WORLD", "World Space", "World Space", 0),
    ("LOCAL", "Local Space", "Local Space", 3),
];

/// The commented-out `target_space` items, kept for reference.
pub const TARGET_SPACE_DISABLED_ITEMS: &[(&str, &str, &str, i32)] = &[
    ("POSE", "Pose Space", "Pose Space", 1),
    ("LOCAL_WITH_PARENT", "Local With Parent", "Local With Parent", 2),
];

/// Space the control bone's transform is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TargetSpace {
    World,
    #[default]
    Local,
}

impl TargetSpace {
    pub fn as_str(&self) -> &'static str {
        match self {
            TargetSpace::World => "WORLD",
            TargetSpace::Local => "LOCAL",
        }
    }

    /// The explicit enum value upstream assigns (WORLD=0, LOCAL=3).
    pub fn value(&self) -> i32 {
        match self {
            TargetSpace::World => 0,
            TargetSpace::Local => 3,
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "WORLD" => Some(TargetSpace::World),
            "LOCAL" => Some(TargetSpace::Local),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------
// Property definitions of the ActionSlot property group.

/// One RNA property definition from the upstream `ActionSlot` class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    /// bpy.props constructor used upstream.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Default value as written upstream (`""` = constructor default).
    pub default: &'static str,
}

/// All `ActionSlot` properties, in upstream declaration order.
pub const ACTION_SLOT_PROPERTIES: &[PropertyDef] = &[
    PropertyDef {
        name: "action",
        kind: "PointerProperty(type=Action)",
        label: "Action",
        description: "Action to apply to the rig via constraints",
        default: "",
    },
    PropertyDef {
        name: "action_slot_ui",
        kind: "StringProperty(get_transform/set_transform)",
        label: "Action Slot",
        description: "Slot of the Action to use for the Action Constraints",
        default: "",
    },
    PropertyDef {
        name: "unique_id",
        kind: "IntProperty",
        label: "",
        description: "",
        default: "0",
    },
    PropertyDef {
        name: "name",
        kind: "StringProperty(get=get_name_transform)",
        label: "",
        description: "",
        default: "",
    },
    PropertyDef {
        name: "enabled",
        kind: "BoolProperty",
        label: "Enabled",
        description: "Create constraints for this action on the generated rig",
        default: "True",
    },
    PropertyDef {
        name: "symmetrical",
        kind: "BoolProperty",
        label: "Symmetrical",
        description: "Apply the same setup but mirrored to the opposite side control, shown in parentheses. Bones will only be affected by the control with the same side (eg., .L bones will only be affected by the .L control). Bones without a side in their name (so no .L or .R) will be affected by both controls with 0.5 influence each",
        default: "True",
    },
    PropertyDef {
        name: "subtarget",
        kind: "StringProperty",
        label: "Control Bone",
        description: "Select a bone on the generated rig which will drive this action",
        default: "",
    },
    PropertyDef {
        name: "transform_channel",
        kind: "EnumProperty",
        label: "Transform Channel",
        description: "Transform channel",
        default: "LOCATION_X",
    },
    PropertyDef {
        name: "target_space",
        kind: "EnumProperty",
        label: "Transform Space",
        description: "",
        default: "LOCAL",
    },
    PropertyDef {
        name: "frame_start",
        kind: "IntProperty(update=update_frame_start)",
        label: "Start Frame",
        description: "First frame of the action's timeline",
        default: "0",
    },
    PropertyDef {
        name: "frame_end",
        kind: "IntProperty(update=update_frame_end)",
        label: "End Frame",
        description: "Last frame of the action's timeline",
        default: "2",
    },
    PropertyDef {
        name: "trans_min",
        kind: "FloatProperty",
        label: "Min",
        description: "Value that the transformation value must reach to put the action's timeline to the first frame. Rotations are in degrees",
        default: "-0.05",
    },
    PropertyDef {
        name: "trans_max",
        kind: "FloatProperty",
        label: "Max",
        description: "Value that the transformation value must reach to put the action's timeline to the last frame. Rotations are in degrees",
        default: "0.05",
    },
    PropertyDef {
        name: "is_corrective",
        kind: "BoolProperty",
        label: "Corrective",
        description: "Indicate that this is a corrective action. Corrective actions will activate based on the activation of two other actions (using End Frame if both inputs are at their End Frame, and Start Frame if either is at Start Frame)",
        default: "False",
    },
    PropertyDef {
        name: "trigger_select_a",
        kind: "StringProperty(get_transform/set_transform)",
        label: "Trigger A",
        description: "Action Set-up whose activation will trigger this set-up as a corrective",
        default: "",
    },
    PropertyDef {
        name: "trigger_select_b",
        kind: "StringProperty(get_transform/set_transform)",
        label: "Trigger B",
        description: "Action Set-up whose activation will trigger this set-up as a corrective",
        default: "",
    },
    PropertyDef {
        name: "show_action_a",
        kind: "BoolProperty",
        label: "Show Settings",
        description: "",
        default: "False",
    },
    PropertyDef {
        name: "show_action_b",
        kind: "BoolProperty",
        label: "Show Settings",
        description: "",
        default: "False",
    },
];

// ---------------------------------------------------------------------
// The ActionSlot property group itself.

/// One rigify action set-up (upstream `ActionSlot(PropertyGroup,
/// ActionSlotBase)`), stored on the armature.
///
/// Two fields are stored under the hood in a different form than the
/// UI shows, via upstream get/set-transform callbacks:
/// `action_slot_handle` holds the Blender slot's handle as a string
/// while `action_slot_ui` exposes its display name, and
/// `trigger_a_id`/`trigger_b_id` hold the trigger set-up's
/// `unique_id` as a string while `trigger_select_a/b` expose its
/// name. The accessor methods below reproduce those transforms.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionSlot {
    pub action: Option<Action>,
    /// Underlying stored value of `action_slot_ui`: slot handle as
    /// string, `""` when unset.
    pub action_slot_handle: String,
    /// Lazily initialised random id; 0 means "not yet assigned".
    pub unique_id: i32,
    pub enabled: bool,
    pub symmetrical: bool,
    /// Control bone name on the generated rig.
    pub subtarget: String,
    pub transform_channel: TransformChannel,
    pub target_space: TargetSpace,
    pub frame_start: i32,
    pub frame_end: i32,
    pub trans_min: f32,
    pub trans_max: f32,
    pub is_corrective: bool,
    /// Underlying stored value of `trigger_select_a`: the trigger
    /// set-up's unique_id as string, `""` when unset.
    pub trigger_a_id: String,
    /// Underlying stored value of `trigger_select_b`.
    pub trigger_b_id: String,
    pub show_action_a: bool,
    pub show_action_b: bool,
}

impl Default for ActionSlot {
    /// The RNA property defaults from [`ACTION_SLOT_PROPERTIES`].
    fn default() -> Self {
        ActionSlot {
            action: None,
            action_slot_handle: String::new(),
            unique_id: 0,
            enabled: true,
            symmetrical: true,
            subtarget: String::new(),
            transform_channel: TransformChannel::LocationX,
            target_space: TargetSpace::Local,
            frame_start: 0,
            frame_end: 2,
            trans_min: -0.05,
            trans_max: 0.05,
            is_corrective: false,
            trigger_a_id: String::new(),
            trigger_b_id: String::new(),
            show_action_a: false,
            show_action_b: false,
        }
    }
}

/// Upper bound of the unique-id pool: IDProperties only support
/// signed 32-bit integers, so upstream draws
/// `random.randint(0, 2**31 - 1)`.
pub const UNIQUE_ID_MAX: i32 = i32::MAX;

impl ActionSlot {
    pub fn new() -> Self {
        Self::default()
    }

    /// Assign a random unique id if none is set yet, and return it.
    /// `random_value` stands in for
    /// `random.randint(0, 2**31 - 1)`; it is only called when an id
    /// actually needs to be generated. (Upstream can in principle
    /// draw 0, leaving the id "unset" for the next call; preserved.)
    pub fn ensure_unique_id(&mut self, random_value: impl FnOnce() -> i32) -> i32 {
        if self.unique_id != 0 {
            return self.unique_id;
        }
        self.unique_id = random_value();
        self.unique_id
    }

    /// Upstream `on_action_update`, the update callback of both
    /// `action` and `action_slot_ui`. The unique id is
    /// lazy-initialised here so UI drawing never has to (drawing may
    /// not write data). If no action slot is selected yet, the first
    /// OBJECT-compatible slot is selected; writing only when a slot
    /// was found avoids the callback looping on itself.
    pub fn on_action_update(&mut self, random_value: impl FnOnce() -> i32) {
        if self.action.is_none() {
            return;
        }
        self.ensure_unique_id(random_value);
        if self.action_slot().is_some() {
            return;
        }
        let first = self
            .action
            .as_ref()
            .and_then(|action| get_first_compatible_action_slot(action, "OBJECT"))
            .cloned();
        if let Some(slot) = first {
            self.set_action_slot(Some(&slot));
        }
    }

    /// Assign the action and fire the update callback, as assigning
    /// the RNA `action` property does upstream.
    pub fn set_action(&mut self, action: Option<Action>, random_value: impl FnOnce() -> i32) {
        self.action = action;
        self.on_action_update(random_value);
    }

    /// get_transform of `action_slot_ui`: stored handle string ->
    /// slot display name (`""` when unset or not found).
    pub fn slot_name_from_handle(&self, slot_handle_as_str: &str) -> String {
        if slot_handle_as_str.is_empty() {
            return String::new();
        }
        let Ok(slot_handle) = slot_handle_as_str.parse::<i32>() else {
            return String::new();
        };
        let Some(action) = &self.action else {
            return String::new();
        };
        action
            .slots
            .iter()
            .find(|s| s.handle == slot_handle)
            .map(|s| s.name_display.clone())
            .unwrap_or_default()
    }

    /// set_transform of `action_slot_ui`: display name -> stored
    /// handle string (`""` when no such slot).
    pub fn slot_name_to_handle(&self, new_name: &str) -> String {
        let Some(action) = &self.action else {
            return String::new();
        };
        action
            .slot_by_identifier(&format!("OB{new_name}"))
            .map(|s| s.handle.to_string())
            .unwrap_or_default()
    }

    /// The user-facing `action_slot_ui` value: the selected slot's
    /// display name.
    pub fn action_slot_ui(&self) -> String {
        self.slot_name_from_handle(&self.action_slot_handle.clone())
    }

    /// Set `action_slot_ui` by display name (stored as handle).
    pub fn set_action_slot_ui(&mut self, name: &str) {
        self.action_slot_handle = self.slot_name_to_handle(name);
    }

    /// The selected Blender action slot, looked up by `"OB" + ui
    /// name` exactly as upstream's `action_slot` property getter.
    pub fn action_slot(&self) -> Option<&BlenderActionSlot> {
        let ui_name = self.action_slot_ui();
        self.action
            .as_ref()
            .and_then(|action| action.slot_by_identifier(&format!("OB{ui_name}")))
    }

    /// Upstream `action_slot` setter: stores the slot's display name
    /// through `action_slot_ui` (which masks it to the handle), or
    /// clears it for `None`.
    pub fn set_action_slot(&mut self, slot: Option<&BlenderActionSlot>) {
        let name = slot.map(|s| s.name_display.clone()).unwrap_or_default();
        self.set_action_slot_ui(&name);
    }

    /// Upstream `get_name_transform`, backing the read-only `name`
    /// property: action name, plus ` ➔ slot` when the action has
    /// more than one slot (omitted for single-slot actions and legacy
    /// rigs). Without an action, the unique id as string.
    pub fn get_name_transform(&self) -> String {
        let Some(action) = &self.action else {
            return self.unique_id.to_string();
        };
        if let Some(slot) = self.action_slot() {
            if action.slots.len() > 1 {
                return format!("{} \u{2794} {}", action.name, slot.name_display);
            }
        }
        action.name.clone()
    }

    /// The `name` property value.
    pub fn name(&self) -> String {
        self.get_name_transform()
    }

    /// Set `frame_start`, firing `update_frame_start`: the end frame
    /// is pushed up if it would fall before the start.
    pub fn set_frame_start(&mut self, value: i32) {
        self.frame_start = value;
        if self.frame_start > self.frame_end {
            self.frame_end = self.frame_start;
        }
    }

    /// Set `frame_end`, firing `update_frame_end`: the start frame
    /// is pulled down if it would fall after the end.
    pub fn set_frame_end(&mut self, value: i32) {
        self.frame_end = value;
        if self.frame_end < self.frame_start {
            self.frame_start = self.frame_end;
        }
    }

    /// User-facing `trigger_select_a`: the trigger set-up's name,
    /// resolved against the armature's set-up list (`id_data` upstream).
    pub fn trigger_select_a(&self, setups: &[ActionSlot]) -> String {
        setup_id_to_str(setups, &self.trigger_a_id)
    }

    /// Set `trigger_select_a` by set-up name (stored as unique id).
    pub fn set_trigger_select_a(&mut self, setups: &[ActionSlot], name: &str) {
        self.trigger_a_id = setup_name_to_id(setups, name);
    }

    /// User-facing `trigger_select_b`. See [`Self::trigger_select_a`].
    pub fn trigger_select_b(&self, setups: &[ActionSlot]) -> String {
        setup_id_to_str(setups, &self.trigger_b_id)
    }

    /// Set `trigger_select_b` by set-up name (stored as unique id).
    pub fn set_trigger_select_b(&mut self, setups: &[ActionSlot], name: &str) {
        self.trigger_b_id = setup_name_to_id(setups, name);
    }

    /// The trigger-A set-up, looked up by exposed name as upstream's
    /// `trigger_a` property getter does.
    pub fn trigger_a<'a>(&self, setups: &'a [ActionSlot]) -> Option<&'a ActionSlot> {
        let name = self.trigger_select_a(setups);
        setups.iter().find(|setup| setup.name() == name)
    }

    /// The trigger-B set-up. See [`Self::trigger_a`].
    pub fn trigger_b<'a>(&self, setups: &'a [ActionSlot]) -> Option<&'a ActionSlot> {
        let name = self.trigger_select_b(setups);
        setups.iter().find(|setup| setup.name() == name)
    }

    /// Upstream `trigger_a` setter: stores the set-up's name through
    /// `trigger_select_a`, or clears it for `None`.
    pub fn set_trigger_a(&mut self, setups: &[ActionSlot], setup: Option<&ActionSlot>) {
        let name = setup.map(|s| s.name()).unwrap_or_default();
        self.set_trigger_select_a(setups, &name);
    }

    /// Upstream `trigger_b` setter. See [`Self::set_trigger_a`].
    pub fn set_trigger_b(&mut self, setups: &[ActionSlot], setup: Option<&ActionSlot>) {
        let name = setup.map(|s| s.name()).unwrap_or_default();
        self.set_trigger_select_b(setups, &name);
    }

    // -- Default-frame maths (ActionSlotBase, used by draw_status) --

    /// Default transform value: 1 for scale channels, 0 otherwise.
    pub fn get_default_channel_value(&self) -> f32 {
        if self.transform_channel.is_scale() {
            1.0
        } else {
            0.0
        }
    }

    /// Evaluation factor in the default pose, clamped to 0..=1. For a
    /// corrective set-up the caller passes the two triggers' default
    /// factors (`None`, or a missing trigger upstream, yields 0);
    /// the factor is their clamped product. Equal min/max yields 0
    /// instead of dividing by zero.
    pub fn get_default_factor(&self, trigger_factors: Option<[f32; 2]>) -> f32 {
        if self.is_corrective {
            return match trigger_factors {
                Some([a, b]) => (a * b).clamp(0.0, 1.0),
                None => 0.0,
            };
        }
        if self.trans_min == self.trans_max {
            return 0.0;
        }
        let factor =
            (self.get_default_channel_value() - self.trans_min) / (self.trans_max - self.trans_min);
        factor.clamp(0.0, 1.0)
    }

    /// Frame read at the default transform value, interpolating the
    /// frame range by [`Self::get_default_factor`].
    pub fn get_default_frame(&self, trigger_factors: Option<[f32; 2]>) -> f32 {
        let factor = self.get_default_factor(trigger_factors);
        self.frame_start as f32 * (1.0 - factor) + self.frame_end as f32 * factor
    }

    /// Whether the default frame is (nearly) a whole number.
    pub fn is_default_frame_integer(&self) -> bool {
        let default_frame = self.get_default_frame(None);
        (default_frame - default_frame.round()).abs() < 0.001
    }
}

/// get_transform of `trigger_select_a/b`: stored unique-id string ->
/// set-up name (`""` when unset or not found).
pub fn setup_id_to_str(setups: &[ActionSlot], unique_id_as_str: &str) -> String {
    if unique_id_as_str.is_empty() {
        return String::new();
    }
    let Ok(unique_id) = unique_id_as_str.parse::<i32>() else {
        return String::new();
    };
    setups
        .iter()
        .find(|setup| setup.unique_id == unique_id)
        .map(|setup| setup.name())
        .unwrap_or_default()
}

/// set_transform of `trigger_select_a/b`: set-up name -> stored
/// unique-id string (`""` when no such set-up).
pub fn setup_name_to_id(setups: &[ActionSlot], name: &str) -> String {
    setups
        .iter()
        .find(|setup| setup.name() == name)
        .map(|setup| setup.unique_id.to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------
// Armature storage and trigger polling.

/// The armature datablock fields this module registers:
/// `rigify_action_slots` and `rigify_active_action_slot`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Armature {
    pub rigify_action_slots: Vec<ActionSlot>,
    pub rigify_active_action_slot: usize,
}

/// Upstream `get_action_slots`.
pub fn get_action_slots(arm: &Armature) -> &[ActionSlot] {
    &arm.rigify_action_slots
}

/// Upstream `get_action_slots_active`.
pub fn get_action_slots_active(arm: &Armature) -> (&[ActionSlot], usize) {
    (&arm.rigify_action_slots, arm.rigify_active_action_slot)
}

/// Whether `action_id` may be used as a corrective action's trigger
/// (upstream `poll_trigger_action`, which reads the armature from
/// `bpy.context.object.data`; here it is explicit). The active
/// set-up's own action is hidden; an action used by any
/// non-corrective set-up is shown; anything else is hidden.
pub fn poll_trigger_action(arm: &Armature, action_id: u64) -> bool {
    let (slots, idx) = get_action_slots_active(arm);
    let active_slot = slots.get(idx);
    if let Some(active) = active_slot {
        if active.action.as_ref().map(|a| a.id) == Some(action_id) {
            return false;
        }
    }
    slots.iter().any(|slot| {
        slot.action.as_ref().map(|a| a.id) == Some(action_id) && !slot.is_corrective
    })
}

/// Mirror a bone name's side token (`.L`<->`.R`, also `_L`, `-r`,
/// ...), preserving separator and case; names without a side token
/// are returned unchanged. Simplified stand-in for
/// `utils.naming.mirror_name` (see module docs).
pub fn mirror_name(name: &str) -> String {
    let bytes = name.as_bytes();
    for i in 0..bytes.len().saturating_sub(1) {
        let sep = bytes[i] as char;
        let side = bytes[i + 1] as char;
        if !matches!(sep, '.' | '_' | '-') || !matches!(side, 'L' | 'R' | 'l' | 'r') {
            continue;
        }
        // The side letter must be a whole token: followed by a
        // separator, a digit (duplicate suffix) or end of name.
        let after_ok = match bytes.get(i + 2) {
            None => true,
            Some(b) => matches!(*b as char, '.' | '_' | '-') || b.is_ascii_digit(),
        };
        if !after_ok {
            continue;
        }
        let mirrored = match side {
            'L' => 'R',
            'R' => 'L',
            'l' => 'r',
            _ => 'l',
        };
        let mut out = name.to_string();
        out.replace_range(i + 1..i + 2, &mirrored.to_string());
        return out;
    }
    name.to_string()
}

// ---------------------------------------------------------------------
// Operators.

/// Operator class metadata (`bl_idname`/`bl_label`/`bl_options`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub class_name: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_options: &'static [&'static str],
    pub description: &'static str,
}

/// `RIGIFY_OT_action_create`. Exists because `bpy.ops.action.new()`
/// has a poll that blocks it outside animation UI panels.
pub const RIGIFY_OT_ACTION_CREATE: OperatorDef = OperatorDef {
    class_name: "RIGIFY_OT_action_create",
    bl_idname: "object.rigify_action_create",
    bl_label: "New",
    bl_options: &["REGISTER", "UNDO", "INTERNAL"],
    description: "Create a new action",
};

/// `RIGIFY_OT_jump_to_action_slot` (takes a `to_unique_id`
/// IntProperty).
pub const RIGIFY_OT_JUMP_TO_ACTION_SLOT: OperatorDef = OperatorDef {
    class_name: "RIGIFY_OT_jump_to_action_slot",
    bl_idname: "object.rigify_jump_to_action_slot",
    bl_label: "Jump to Action Slot",
    bl_options: &["REGISTER", "UNDO", "INTERNAL"],
    description: "Set Active Action Slot Index",
};

/// Operator return value (`{'FINISHED'}` / `{'CANCELLED'}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorResult {
    Finished,
    Cancelled,
}

/// `self.report` severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportLevel {
    Info,
    Error,
}

/// Execute of `RIGIFY_OT_action_create`: create a new action named
/// "Action" (`bpy.data.actions.new`, supplied by the caller here as
/// `new_action`) and assign it to the active set-up, firing its
/// update callback. Upstream indexes the active slot directly; an
/// out-of-range index cancels instead of raising.
pub fn action_create_execute(
    arm: &mut Armature,
    new_action: Action,
    random_value: impl FnOnce() -> i32,
) -> OperatorResult {
    let idx = arm.rigify_active_action_slot;
    let Some(slot) = arm.rigify_action_slots.get_mut(idx) else {
        return OperatorResult::Cancelled;
    };
    slot.set_action(Some(new_action), random_value);
    OperatorResult::Finished
}

/// Execute of `RIGIFY_OT_jump_to_action_slot`: make the set-up with
/// `to_unique_id` the active one, reporting the outcome.
pub fn jump_to_action_slot_execute(
    arm: &mut Armature,
    to_unique_id: i32,
) -> (OperatorResult, Vec<(ReportLevel, String)>) {
    for (i, setup) in arm.rigify_action_slots.iter().enumerate() {
        if setup.unique_id == to_unique_id {
            arm.rigify_active_action_slot = i;
            return (
                OperatorResult::Finished,
                vec![(
                    ReportLevel::Info,
                    format!("Set active action set-up index to {i}."),
                )],
            );
        }
    }
    (
        OperatorResult::Cancelled,
        vec![(ReportLevel::Error, "Failed to find Action Slot.".to_string())],
    )
}

// ---------------------------------------------------------------------
// UI list (`RIGIFY_UL_action_slots.draw_item`).

/// What one UI-list row shows, as decided by upstream `draw_item`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItemDraw {
    /// Main label text (the set-up name, or `""` without an action).
    pub label: String,
    /// Icon next to the main label.
    pub icon: &'static str,
    /// Whether the row is drawn in alert state.
    pub alert: bool,
    /// Second label (status text) and its icon, when present.
    pub status: Option<(String, &'static str)>,
    /// Enabled-checkbox icon, when the row has an action.
    pub enabled_icon: Option<&'static str>,
    /// Row enabled state follows the set-up's `enabled` flag.
    pub row_enabled: bool,
}

/// Classify one action-slot list row. `setups`/`active_idx` identify
/// the active set-up (for trigger highlighting); `target_rig_bones`
/// is the generated rig's pose-bone names, or `None` when there is
/// no generated rig to check the control bone against.
pub fn draw_item(
    slot: &ActionSlot,
    setups: &[ActionSlot],
    active_idx: usize,
    target_rig_bones: Option<&[String]>,
) -> ListItemDraw {
    let Some(_action) = &slot.action else {
        return ListItemDraw {
            label: String::new(),
            icon: "ACTION",
            alert: false,
            status: None,
            enabled_icon: None,
            row_enabled: true,
        };
    };

    let active = setups.get(active_idx);
    let is_trigger = |owner: &ActionSlot, candidate: &ActionSlot| {
        candidate.unique_id != 0
            && [owner.trigger_a(setups), owner.trigger_b(setups)]
                .into_iter()
                .flatten()
                .any(|trigger| trigger.unique_id == candidate.unique_id)
    };

    let mut icon = "ACTION";
    if let Some(active) = active {
        // This action is a trigger for the active corrective action,
        // or the active action is a trigger for this corrective one.
        if (active.is_corrective && is_trigger(active, slot))
            || (slot.is_corrective && is_trigger(slot, active))
        {
            icon = "RESTRICT_INSTANCED_OFF";
        }
    }

    let mut alert = false;
    let status = if slot.is_corrective {
        let mut text = "Corrective".to_string();
        let mut status_icon = "RESTRICT_INSTANCED_OFF";
        for trigger in [slot.trigger_a(setups), slot.trigger_b(setups)] {
            if trigger.is_none() || trigger.map(|t| t.is_corrective).unwrap_or(false) {
                alert = true;
                text = "No Trigger Action".to_string();
                status_icon = "ERROR";
                break;
            }
        }
        (text, status_icon)
    } else if slot.subtarget.is_empty() {
        alert = true;
        ("No Control Bone".to_string(), "ERROR")
    } else if let Some(bones) = target_rig_bones {
        let bad = !bones.iter().any(|b| b == &slot.subtarget)
            || (slot.symmetrical
                && !bones.iter().any(|b| b == &mirror_name(&slot.subtarget)));
        if bad {
            alert = true;
            ("Bad Control Bone".to_string(), "ERROR")
        } else {
            (slot.subtarget.clone(), "BONE_DATA")
        }
    } else {
        (slot.subtarget.clone(), "BONE_DATA")
    };

    ListItemDraw {
        label: slot.name(),
        icon,
        alert,
        status: Some(status),
        enabled_icon: Some(if slot.enabled {
            "CHECKBOX_HLT"
        } else {
            "CHECKBOX_DEHLT"
        }),
        row_enabled: slot.enabled,
    }
}

// ---------------------------------------------------------------------
// Panel (`DATA_PT_rigify_actions`).

/// Panel class metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelDef {
    pub class_name: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_label: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_options: &'static [&'static str],
}

/// `DATA_PT_rigify_actions`.
pub const DATA_PT_RIGIFY_ACTIONS: PanelDef = PanelDef {
    class_name: "DATA_PT_rigify_actions",
    bl_space_type: "PROPERTIES",
    bl_region_type: "WINDOW",
    bl_context: "data",
    bl_label: "Actions",
    bl_parent_id: "DATA_PT_rigify",
    bl_options: &["DEFAULT_CLOSED"],
};

/// Panel poll: pose or object mode on a valid metarig
/// (`is_valid_metarig(context)` is evaluated by the caller).
pub fn panel_poll(object_mode: &str, is_valid_metarig: bool) -> bool {
    matches!(object_mode, "POSE" | "OBJECT") && is_valid_metarig
}

/// One row of the panel draw plan, in draw order. Property rows name
/// the RNA property drawn; `alert`/`enabled` mirror the layout state
/// upstream sets around them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelRow {
    /// The generic UI list of action slots (`draw_ui_list`).
    ActionSlotList,
    /// `template_ID(active, 'action', new=...)`.
    ActionTemplateId { new_operator: &'static str },
    /// `prop_search` row.
    PropSearch {
        property: String,
        icon: Option<String>,
        alert: bool,
        enabled: bool,
    },
    /// `prop` row.
    Prop {
        property: String,
        text: Option<String>,
        icon: Option<String>,
        alert: bool,
        enabled: bool,
    },
    /// `label` row.
    Label {
        text: String,
        icon: Option<String>,
        alert: bool,
    },
    Separator,
    /// Operator button row.
    Operator {
        bl_idname: &'static str,
        text: String,
        icon: String,
        to_unique_id: Option<i32>,
    },
    /// The "Status:" block from `draw_status`.
    Status(Vec<StatusLine>),
}

/// One line of the status block; `alert` lines are drawn with
/// `layout.alert` set upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLine {
    pub text: String,
    pub alert: bool,
}

/// Upstream `draw_status`: warn about the misconfigurations that
/// would stick the action constraint, and report the default frame.
pub fn draw_status(slot: &ActionSlot) -> Vec<StatusLine> {
    let mut lines = Vec::new();
    if slot.trans_min == slot.trans_max {
        lines.push(StatusLine {
            text: "Min and max values are the same!".to_string(),
            alert: true,
        });
        lines.push(StatusLine {
            text: format!("Will be stuck reading frame {}!", slot.frame_start),
            alert: true,
        });
        return lines;
    }
    if slot.frame_start == slot.frame_end {
        lines.push(StatusLine {
            text: "Start and end frame cannot be the same!".to_string(),
            alert: true,
        });
    }
    let default_frame = slot.get_default_frame(None);
    if slot.is_default_frame_integer() {
        lines.push(StatusLine {
            text: format!("Default Frame: {default_frame:.0}"),
            alert: false,
        });
    } else {
        lines.push(StatusLine {
            text: format!("Default Frame: {default_frame:.2} (Should be a whole number!)"),
            alert: true,
        });
    }
    lines
}

fn prop_row(property: &str, text: Option<&str>) -> PanelRow {
    PanelRow::Prop {
        property: property.to_string(),
        text: text.map(str::to_string),
        icon: None,
        alert: false,
        enabled: true,
    }
}

/// Upstream `draw_slot_ui`: control-bone picker (with existence
/// checks against the generated rig), symmetrical toggle when the
/// bone name has a mirror, frame range, transform space/channel and
/// min/max. `enabled=false` is the greyed-out trigger preview.
pub fn draw_slot_ui(
    slot: &ActionSlot,
    target_rig_bones: Option<&[String]>,
    enabled: bool,
) -> Vec<PanelRow> {
    let mut rows = Vec::new();
    let mut push = |row: PanelRow| {
        let row = match row {
            PanelRow::Prop {
                property,
                text,
                icon,
                alert,
                ..
            } => PanelRow::Prop {
                property,
                text,
                icon,
                alert,
                enabled,
            },
            other => other,
        };
        rows.push(row);
    };

    if target_rig_bones.is_none() {
        push(PanelRow::Label {
            text: "Cannot verify bone name without a generated rig".to_string(),
            icon: Some("STATUS_ERROR".to_string()),
            alert: false,
        });
    }

    let bone_icon = if slot.subtarget.is_empty() {
        "ERROR"
    } else {
        "BONE_DATA"
    };
    if let Some(bones) = target_rig_bones {
        let exists = bones.iter().any(|b| b == &slot.subtarget);
        push(PanelRow::PropSearch {
            property: "subtarget".to_string(),
            icon: Some(bone_icon.to_string()),
            alert: !exists,
            enabled,
        });
        if !slot.subtarget.is_empty() && !exists {
            push(PanelRow::Label {
                text: format!("Bone not found: {}", slot.subtarget),
                icon: Some("STATUS_ERROR".to_string()),
                alert: true,
            });
        }
    } else {
        push(PanelRow::Prop {
            property: "subtarget".to_string(),
            text: None,
            icon: Some(bone_icon.to_string()),
            alert: false,
            enabled,
        });
    }

    let flipped = mirror_name(&slot.subtarget);
    if flipped != slot.subtarget {
        let flipped_exists = target_rig_bones
            .map(|bones| bones.iter().any(|b| b == &flipped))
            .unwrap_or(true);
        push(PanelRow::Prop {
            property: "symmetrical".to_string(),
            text: Some(format!("Symmetrical ({flipped})")),
            icon: None,
            alert: slot.symmetrical && !flipped_exists,
            enabled,
        });
        if slot.symmetrical && !flipped_exists {
            push(PanelRow::Label {
                text: format!("Bone not found: {flipped}"),
                icon: Some("STATUS_ERROR".to_string()),
                alert: true,
            });
        }
    }

    push(prop_row("frame_start", Some("Frame Start")));
    push(prop_row("frame_end", Some("End")));
    push(prop_row("target_space", Some("Target Space")));
    push(prop_row("transform_channel", Some("Transform Channel")));
    push(prop_row("trans_min", None));
    push(prop_row("trans_max", None));
    rows
}

/// Upstream `draw_ui_trigger`: one trigger picker of a corrective
/// set-up, with show/hide toggle, jump-to operator, and the greyed
/// preview of the trigger's own settings when shown. `trigger_prop`
/// is `"trigger_select_a"` or `"trigger_select_b"`.
pub fn draw_ui_trigger(
    arm: &Armature,
    slot: &ActionSlot,
    trigger_prop: &str,
    target_rig_bones: Option<&[String]>,
) -> Vec<PanelRow> {
    let setups = &arm.rigify_action_slots;
    let trigger = if trigger_prop == "trigger_select_a" {
        slot.trigger_a(setups)
    } else {
        slot.trigger_b(setups)
    };
    let icon = if trigger.is_some() { "ACTION" } else { "ERROR" };
    let mut rows = vec![PanelRow::PropSearch {
        property: trigger_prop.to_string(),
        icon: Some(icon.to_string()),
        alert: false,
        enabled: true,
    }];

    let Some(trigger) = trigger else {
        rows.push(PanelRow::Label {
            text: "Action not in list".to_string(),
            icon: Some("STATUS_ERROR".to_string()),
            alert: true,
        });
        return rows;
    };

    // 'show_action_' + last letter of the trigger property name.
    let show_prop = format!("show_action_{}", &trigger_prop[trigger_prop.len() - 1..]);
    let show = if show_prop == "show_action_a" {
        slot.show_action_a
    } else {
        slot.show_action_b
    };
    rows.push(PanelRow::Prop {
        property: show_prop,
        text: Some(String::new()),
        icon: Some(if show { "HIDE_OFF" } else { "HIDE_ON" }.to_string()),
        alert: false,
        enabled: true,
    });
    rows.push(PanelRow::Operator {
        bl_idname: RIGIFY_OT_JUMP_TO_ACTION_SLOT.bl_idname,
        text: String::new(),
        icon: "LOOP_FORWARDS".to_string(),
        to_unique_id: Some(trigger.unique_id),
    });

    if show {
        rows.extend(draw_slot_ui(trigger, target_rig_bones, false));
        rows.push(PanelRow::Separator);
    }
    rows
}

/// Upstream `draw_ui_corrective`: frame range plus both triggers.
pub fn draw_ui_corrective(
    arm: &Armature,
    slot: &ActionSlot,
    target_rig_bones: Option<&[String]>,
) -> Vec<PanelRow> {
    let mut rows = vec![
        prop_row("frame_start", Some("Frame Start")),
        prop_row("frame_end", Some("End")),
        PanelRow::Separator,
    ];
    for trigger_prop in ["trigger_select_a", "trigger_select_b"] {
        rows.extend(draw_ui_trigger(arm, slot, trigger_prop, target_rig_bones));
    }
    rows
}

/// Upstream panel `draw`: UI list, action picker, then either the
/// corrective UI or the slot UI plus status, with the early-outs for
/// no set-ups / no action / action without slots.
/// (`use_property_split`/`use_property_decorate` layout flags are
/// drawing state and not represented in the row plan.)
pub fn draw_panel(arm: &Armature, target_rig_bones: Option<&[String]>) -> Vec<PanelRow> {
    let (slots, active_idx) = get_action_slots_active(arm);
    let mut rows = vec![PanelRow::ActionSlotList];
    if slots.is_empty() {
        return rows;
    }
    let Some(active) = slots.get(active_idx) else {
        return rows;
    };
    rows.push(PanelRow::ActionTemplateId {
        new_operator: RIGIFY_OT_ACTION_CREATE.bl_idname,
    });
    let Some(action) = &active.action else {
        return rows;
    };
    if action.slots.is_empty() {
        rows.push(PanelRow::Label {
            text: "No slots in this Action.".to_string(),
            icon: None,
            alert: true,
        });
        return rows;
    }
    rows.push(PanelRow::PropSearch {
        property: "action_slot_ui".to_string(),
        icon: None,
        alert: false,
        enabled: true,
    });
    rows.push(prop_row("is_corrective", None));
    if active.is_corrective {
        rows.extend(draw_ui_corrective(arm, active, target_rig_bones));
    } else {
        rows.extend(draw_slot_ui(active, target_rig_bones, true));
        rows.push(PanelRow::Status(draw_status(active)));
    }
    rows
}

// ---------------------------------------------------------------------
// Registration.

/// Classes registered upstream, in order.
pub const CLASSES: &[&str] = &[
    "ActionSlot",
    "RIGIFY_OT_action_create",
    "RIGIFY_OT_jump_to_action_slot",
    "RIGIFY_UL_action_slots",
    "DATA_PT_rigify_actions",
];

/// Armature properties added by `register()` and deleted by
/// `unregister()`.
pub const ARMATURE_PROPERTIES: &[PropertyDef] = &[
    PropertyDef {
        name: "rigify_action_slots",
        kind: "CollectionProperty(type=ActionSlot)",
        label: "",
        description: "",
        default: "",
    },
    PropertyDef {
        name: "rigify_active_action_slot",
        kind: "IntProperty(min=0)",
        label: "",
        description: "",
        default: "0",
    },
];

/// One registration step for a future bpy-equivalent backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationStep {
    RegisterClass(&'static str),
    UnregisterClass(&'static str),
    AddArmatureProperty(&'static str),
    DeleteArmatureProperty(&'static str),
}

/// Upstream `register()`: register every class, then attach the two
/// armature properties.
pub fn register_plan() -> Vec<RegistrationStep> {
    let mut steps: Vec<RegistrationStep> =
        CLASSES.iter().map(|c| RegistrationStep::RegisterClass(c)).collect();
    steps.extend(
        ARMATURE_PROPERTIES
            .iter()
            .map(|p| RegistrationStep::AddArmatureProperty(p.name)),
    );
    steps
}

/// Upstream `unregister()`: unregister every class (same order as
/// registration, not reversed), then delete the armature properties.
pub fn unregister_plan() -> Vec<RegistrationStep> {
    let mut steps: Vec<RegistrationStep> = CLASSES
        .iter()
        .map(|c| RegistrationStep::UnregisterClass(c))
        .collect();
    steps.extend(
        ARMATURE_PROPERTIES
            .iter()
            .map(|p| RegistrationStep::DeleteArmatureProperty(p.name)),
    );
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(id: u64, name: &str, slots: &[(&str, i32, &str)]) -> Action {
        Action {
            id,
            name: name.to_string(),
            slots: slots
                .iter()
                .map(|(n, h, t)| BlenderActionSlot {
                    name_display: n.to_string(),
                    handle: *h,
                    target_id_type: t.to_string(),
                })
                .collect(),
        }
    }

    fn setup_with_action(id: u64, unique_id: i32, corrective: bool) -> ActionSlot {
        let mut slot = ActionSlot::new();
        slot.unique_id = unique_id;
        slot.is_corrective = corrective;
        slot.action = Some(action(id, &format!("Action{id}"), &[("Slot", 1, "OBJECT")]));
        slot
    }

    #[test]
    fn property_table_and_defaults() {
        assert_eq!(ACTION_SLOT_PROPERTIES.len(), 18);
        assert_eq!(ACTION_SLOT_PROPERTIES[0].name, "action");
        assert_eq!(ACTION_SLOT_PROPERTIES[17].name, "show_action_b");
        let slot = ActionSlot::new();
        assert!(slot.enabled && slot.symmetrical);
        assert_eq!(slot.transform_channel, TransformChannel::LocationX);
        assert_eq!(slot.target_space, TargetSpace::Local);
        assert_eq!((slot.frame_start, slot.frame_end), (0, 2));
        assert_eq!((slot.trans_min, slot.trans_max), (-0.05, 0.05));
        assert!(!slot.is_corrective);
        assert_eq!(TRANSFORM_CHANNEL_ITEMS.len(), 9);
        assert_eq!(TargetSpace::Local.value(), 3);
        for channel in TransformChannel::ALL {
            assert_eq!(TransformChannel::from_str(channel.as_str()), Some(channel));
        }
    }

    #[test]
    fn first_compatible_slot_and_action_update() {
        let act = action(
            1,
            "Walk",
            &[("Cam", 10, "CAMERA"), ("Any", 11, "UNSPECIFIED"), ("Obj", 12, "OBJECT")],
        );
        assert_eq!(
            get_first_compatible_action_slot(&act, "OBJECT").map(|s| s.handle),
            Some(11)
        );
        assert!(get_first_compatible_action_slot(&act, "LIGHT").is_some());
        let mut slot = ActionSlot::new();
        slot.set_action(Some(act), || 4242);
        assert_eq!(slot.unique_id, 4242);
        assert_eq!(slot.action_slot_ui(), "Any");
        assert_eq!(slot.action_slot_handle, "11");
        // Second update keeps id and selection.
        slot.on_action_update(|| 9999);
        assert_eq!(slot.unique_id, 4242);
        assert_eq!(slot.action_slot_ui(), "Any");
        // No action: update is a no-op, id stays unassigned.
        let mut empty = ActionSlot::new();
        empty.on_action_update(|| 7);
        assert_eq!(empty.unique_id, 0);
    }

    #[test]
    fn handle_transforms_and_name() {
        let mut slot = ActionSlot::new();
        slot.unique_id = 55;
        assert_eq!(slot.name(), "55");
        slot.action = Some(action(2, "Run", &[("Hero", 3, "OBJECT"), ("Villain", 4, "OBJECT")]));
        assert_eq!(slot.slot_name_to_handle("Villain"), "4");
        assert_eq!(slot.slot_name_to_handle("Missing"), "");
        assert_eq!(slot.slot_name_from_handle("3"), "Hero");
        assert_eq!(slot.slot_name_from_handle(""), "");
        assert_eq!(slot.slot_name_from_handle("99"), "");
        slot.set_action_slot_ui("Hero");
        assert_eq!(slot.name(), "Run \u{2794} Hero");
        slot.set_action_slot(None);
        assert_eq!(slot.action_slot_ui(), "");
        // Single-slot action: no arrow suffix.
        slot.action = Some(action(3, "Solo", &[("Legacy Slot", 1, "OBJECT")]));
        slot.set_action_slot_ui("Legacy Slot");
        assert_eq!(slot.name(), "Solo");
    }

    #[test]
    fn frame_range_clamping() {
        let mut slot = ActionSlot::new();
        slot.set_frame_start(5);
        assert_eq!((slot.frame_start, slot.frame_end), (5, 5));
        slot.set_frame_end(3);
        assert_eq!((slot.frame_start, slot.frame_end), (3, 3));
        slot.set_frame_end(10);
        slot.set_frame_start(4);
        assert_eq!((slot.frame_start, slot.frame_end), (4, 10));
    }

    #[test]
    fn trigger_id_name_roundtrip() {
        let a = setup_with_action(1, 101, false);
        let b = setup_with_action(2, 202, false);
        let mut corrective = setup_with_action(3, 303, true);
        let setups = vec![a, b, corrective.clone()];
        corrective.set_trigger_a(&setups, setups.first());
        corrective.set_trigger_select_b(&setups, "Action2");
        assert_eq!(corrective.trigger_a_id, "101");
        assert_eq!(corrective.trigger_b_id, "202");
        assert_eq!(corrective.trigger_select_a(&setups), "Action1");
        assert_eq!(
            corrective.trigger_b(&setups).map(|s| s.unique_id),
            Some(202)
        );
        corrective.set_trigger_a(&setups, None);
        assert_eq!(corrective.trigger_a_id, "");
        assert_eq!(setup_name_to_id(&setups, "Nope"), "");
        assert_eq!(setup_id_to_str(&setups, ""), "");
    }

    #[test]
    fn poll_trigger_action_rules() {
        let mut arm = Armature {
            rigify_action_slots: vec![
                setup_with_action(1, 101, false),
                setup_with_action(2, 202, true),
                setup_with_action(3, 303, false),
            ],
            rigify_active_action_slot: 1,
        };
        // Active set-up's own action is hidden.
        assert!(!poll_trigger_action(&arm, 2));
        // Actions of non-corrective set-ups are shown.
        assert!(poll_trigger_action(&arm, 1));
        assert!(poll_trigger_action(&arm, 3));
        // Unused action is hidden.
        assert!(!poll_trigger_action(&arm, 99));
        // Out-of-range active index: no active exclusion.
        arm.rigify_active_action_slot = 9;
        assert!(poll_trigger_action(&arm, 1));
        assert!(!poll_trigger_action(&arm, 2));
    }

    #[test]
    fn default_frame_maths() {
        let mut slot = ActionSlot::new();
        // Location, range -0.05..0.05, frames 0..2: default 0 is the
        // midpoint, frame 1, a whole number.
        assert_eq!(slot.get_default_factor(None), 0.5);
        assert_eq!(slot.get_default_frame(None), 1.0);
        assert!(slot.is_default_frame_integer());
        assert_eq!(draw_status(&slot)[0].text, "Default Frame: 1");
        // Scale default is 1, outside 0.9..1.0 range end.
        slot.transform_channel = TransformChannel::ScaleX;
        slot.trans_min = 0.9;
        slot.trans_max = 1.0;
        assert_eq!(slot.get_default_factor(None), 1.0);
        // Equal min/max: factor 0 and the stuck-frame warning.
        slot.trans_max = slot.trans_min;
        assert_eq!(slot.get_default_factor(None), 0.0);
        let status = draw_status(&slot);
        assert_eq!(status.len(), 2);
        assert!(status.iter().all(|l| l.alert));
        assert_eq!(status[1].text, "Will be stuck reading frame 0!");
        // Corrective: product of trigger factors, 0 without triggers.
        slot.is_corrective = true;
        assert_eq!(slot.get_default_factor(None), 0.0);
        assert_eq!(slot.get_default_factor(Some([0.5, 0.5])), 0.25);
    }

    #[test]
    fn operators_execute() {
        let mut arm = Armature {
            rigify_action_slots: vec![ActionSlot::new(), setup_with_action(5, 505, false)],
            rigify_active_action_slot: 0,
        };
        let new_action = action(6, "Action", &[("Slot", 1, "OBJECT")]);
        assert_eq!(
            action_create_execute(&mut arm, new_action, || 606),
            OperatorResult::Finished
        );
        assert_eq!(arm.rigify_action_slots[0].unique_id, 606);
        assert_eq!(arm.rigify_action_slots[0].name(), "Action");
        let (result, reports) = jump_to_action_slot_execute(&mut arm, 505);
        assert_eq!(result, OperatorResult::Finished);
        assert_eq!(arm.rigify_active_action_slot, 1);
        assert_eq!(reports[0].1, "Set active action set-up index to 1.");
        let (result, reports) = jump_to_action_slot_execute(&mut arm, 12345);
        assert_eq!(result, OperatorResult::Cancelled);
        assert_eq!(reports[0].0, ReportLevel::Error);
        assert_eq!(RIGIFY_OT_ACTION_CREATE.bl_idname, "object.rigify_action_create");
    }

    #[test]
    fn draw_item_statuses() {
        let bones: Vec<String> = ["hand.L", "hand.R"].iter().map(|s| s.to_string()).collect();
        let mut slot = setup_with_action(1, 101, false);
        let setups = vec![slot.clone()];
        // No control bone.
        let item = draw_item(&slot, &setups, 0, Some(&bones));
        assert_eq!(item.status, Some(("No Control Bone".to_string(), "ERROR")));
        assert!(item.alert);
        // Good symmetrical control bone.
        slot.subtarget = "hand.L".to_string();
        let item = draw_item(&slot, &setups, 0, Some(&bones));
        assert_eq!(item.status, Some(("hand.L".to_string(), "BONE_DATA")));
        assert!(!item.alert);
        assert_eq!(item.enabled_icon, Some("CHECKBOX_HLT"));
        // Mirror missing from the rig.
        let one_bone: Vec<String> = vec!["hand.L".to_string()];
        let item = draw_item(&slot, &setups, 0, Some(&one_bone));
        assert_eq!(item.status, Some(("Bad Control Bone".to_string(), "ERROR")));
        // No action: blank row.
        let item = draw_item(&ActionSlot::new(), &setups, 0, None);
        assert_eq!(item.label, "");
        assert_eq!(item.enabled_icon, None);
        // Corrective without triggers.
        let corrective = setup_with_action(2, 202, true);
        let setups = vec![corrective.clone()];
        let item = draw_item(&corrective, &setups, 0, None);
        assert_eq!(
            item.status,
            Some(("No Trigger Action".to_string(), "ERROR"))
        );
    }

    #[test]
    fn panel_branches() {
        assert!(panel_poll("POSE", true));
        assert!(panel_poll("OBJECT", true));
        assert!(!panel_poll("EDIT", true));
        assert!(!panel_poll("POSE", false));
        // No set-ups: just the list.
        let arm = Armature::default();
        assert_eq!(draw_panel(&arm, None), vec![PanelRow::ActionSlotList]);
        // Set-up without action: list + template, then stop.
        let arm = Armature {
            rigify_action_slots: vec![ActionSlot::new()],
            rigify_active_action_slot: 0,
        };
        assert_eq!(draw_panel(&arm, None).len(), 2);
        // Action without slots: alert label.
        let mut slot = ActionSlot::new();
        slot.action = Some(action(1, "Empty", &[]));
        let arm = Armature {
            rigify_action_slots: vec![slot],
            rigify_active_action_slot: 0,
        };
        let rows = draw_panel(&arm, None);
        assert!(matches!(
            rows.last(),
            Some(PanelRow::Label { text, alert: true, .. }) if text == "No slots in this Action."
        ));
        // Normal set-up: slot UI plus status block at the end.
        let mut slot = setup_with_action(1, 101, false);
        slot.subtarget = "hand.L".to_string();
        let bones: Vec<String> = ["hand.L", "hand.R"].iter().map(|s| s.to_string()).collect();
        let arm = Armature {
            rigify_action_slots: vec![slot],
            rigify_active_action_slot: 0,
        };
        let rows = draw_panel(&arm, Some(&bones));
        assert!(matches!(rows.last(), Some(PanelRow::Status(_))));
        assert!(rows.iter().any(|r| matches!(
            r,
            PanelRow::Prop { property, text: Some(t), .. }
                if property == "symmetrical" && t == "Symmetrical (hand.R)"
        )));
        // Corrective set-up: trigger pickers, no status block.
        let trigger = setup_with_action(2, 202, false);
        let mut corrective = setup_with_action(3, 303, true);
        let setups = vec![trigger, corrective.clone()];
        corrective.set_trigger_a(&setups, setups.first());
        let arm = Armature {
            rigify_action_slots: vec![setups[0].clone(), corrective],
            rigify_active_action_slot: 1,
        };
        let rows = draw_panel(&arm, None);
        assert!(!rows.iter().any(|r| matches!(r, PanelRow::Status(_))));
        assert!(rows.iter().any(|r| matches!(
            r,
            PanelRow::Operator { to_unique_id: Some(202), .. }
        )));
        assert!(rows.iter().any(|r| matches!(
            r,
            PanelRow::Label { text, .. } if text == "Action not in list"
        )));
    }

    #[test]
    fn mirror_and_registration() {
        assert_eq!(mirror_name("hand.L"), "hand.R");
        assert_eq!(mirror_name("hand.R.001"), "hand.L.001");
        assert_eq!(mirror_name("foot_l"), "foot_r");
        assert_eq!(mirror_name("spine"), "spine");
        assert_eq!(mirror_name("leg.Left"), "leg.Left");
        assert_eq!(CLASSES.len(), 5);
        let register = register_plan();
        assert_eq!(register.len(), 7);
        assert_eq!(
            register[0],
            RegistrationStep::RegisterClass("ActionSlot")
        );
        assert_eq!(
            register[6],
            RegistrationStep::AddArmatureProperty("rigify_active_action_slot")
        );
        let unregister = unregister_plan();
        assert_eq!(
            unregister[0],
            RegistrationStep::UnregisterClass("ActionSlot")
        );
        assert_eq!(
            unregister[6],
            RegistrationStep::DeleteArmatureProperty("rigify_active_action_slot")
        );
    }
}
