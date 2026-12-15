//! Pose-asset operators: create, modify and delete (mirrors
//! `anim_asset_ops.cc`, namespace `blender::ed::animrig`).
//!
//! A pose asset is an Action with one layer, one keyframe strip and one
//! slot per pose object, keyed on frame 1 from the selected bones. The
//! extraction, channel-selection and modify-mode logic runs here over
//! stand-ins; RNA resolution, preview generation, catalog persistence,
//! `.asset.blend` file IO, dialogs and notifiers are recorded as
//! [`Action`]s for the host to perform.
pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_asset_ops.cc";
pub const ORIGINAL_LINES: u32 = 878;
pub const STATUS: &str = "written-partial: RNA path resolution/value reads, asset preview \
    generation, catalog persistence, .asset.blend save/delete IO, shelf/dialog UI and \
    notifier dispatch recorded as actions over stand-ins";

/// `MAX_NAME`: operator string properties are capped at this length.
pub const MAX_NAME: usize = 64;
/// Frame on which every pose channel is keyed.
pub const POSE_FRAME: f32 = 1.0;
/// Notifier categories used by the three operators (`NC_ASSET | ND_ASSET_LIST`).
pub const NOTIFIER_ASSET_LIST: u32 = 0x0400_0000 | 0x0000_0800;
pub const NOTIFIER_ADDED: u32 = NOTIFIER_ASSET_LIST | 0x1;
pub const NOTIFIER_EDITED: u32 = NOTIFIER_ASSET_LIST | 0x2;
pub const NOTIFIER_REMOVED: u32 = NOTIFIER_ASSET_LIST | 0x3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportLevel {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Report { level: ReportLevel, message: String },
    MarkAsset { id_name: String },
    GeneratePreview { id_name: String },
    RenameId { from: String, to: String },
    EnsureCatalog { catalog_path: String },
    SetCatalogOnMetadata { catalog_path: String },
    EnsureAssetUiVisible,
    ShowCatalogInShelves { catalog_path: String },
    RefreshAssetLibrary,
    RefreshAssetLibraryFromAsset,
    Notify(u32),
    SaveAssetBlend { name: String },
    WriteCatalogToDisk,
    FreeId { id_name: String },
    ClearAsset { id_name: String },
    DeleteAssetBlend { id_name: String },
    SaveLinkedAsset,
    PushUndo,
    PopupPropsDialog { width: i32, confirm_label: &'static str },
    ConfirmDialog { title: &'static str, message: &'static str, confirm_label: &'static str },
}

// ---------------------------------------------------------------------------
// Stand-ins for pose bones / objects and the pose Action they produce.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotMode {
    Quat,
    AxisAngle,
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}

/// A keyable custom (ID) property on a bone.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomProperty {
    pub name: String,
    pub values: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseBone {
    pub name: String,
    pub selected: bool,
    pub rot_mode: RotMode,
    pub location: [f32; 3],
    pub scale: [f32; 3],
    /// Quaternion (4), axis-angle (4) or Euler (3) per `rot_mode`.
    pub rotation: Vec<f32>,
    /// B-bone values in `construct_pose_rna_paths` order (10 entries).
    pub bbone: [f32; 10],
    pub custom_properties: Vec<CustomProperty>,
}

impl PoseBone {
    fn values_for(&self, property: &str) -> Option<Vec<f32>> {
        let values: &[f32] = match property {
            "location" => &self.location,
            "scale" => &self.scale,
            "rotation_quaternion" | "rotation_axis_angle" | "rotation_euler" => &self.rotation,
            "bbone_curveinx" => &self.bbone[0..1],
            "bbone_curveoutx" => &self.bbone[1..2],
            "bbone_curveinz" => &self.bbone[2..3],
            "bbone_curveoutz" => &self.bbone[3..4],
            "bbone_rollin" => &self.bbone[4..5],
            "bbone_rollout" => &self.bbone[5..6],
            "bbone_scalein" => &self.bbone[6..7],
            "bbone_scaleout" => &self.bbone[7..8],
            "bbone_easein" => &self.bbone[8..9],
            "bbone_easeout" => &self.bbone[9..10],
            _ => {
                return self
                    .custom_properties
                    .iter()
                    .find(|prop| prop.name == property)
                    .map(|prop| prop.values.clone());
            }
        };
        Some(values.to_vec())
    }

    fn is_custom_property(&self, property: &str) -> bool {
        self.custom_properties.iter().any(|prop| prop.name == property)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseObject {
    pub name: String,
    pub has_pose: bool,
    pub bones: Vec<PoseBone>,
    /// `(rna_path, array_index)` channels animated by the object's current
    /// action slot; gates which custom properties enter a new pose asset.
    pub animated_channels: Vec<(String, i32)>,
}

/// One FCurve channel of a pose action: keys are `(frame, value)`.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseChannel {
    pub rna_path: String,
    pub array_index: i32,
    pub keys: Vec<(f32, f32)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PoseSlot {
    pub object_name: String,
    pub channels: Vec<PoseChannel>,
}

/// The extracted pose: layer "pose", one keyframe strip, slot per object.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseAction {
    pub name: String,
    pub layer_name: &'static str,
    pub slots: Vec<PoseSlot>,
    pub is_asset: bool,
    pub is_linked: bool,
}

impl PoseAction {
    pub fn channel_count(&self) -> usize {
        self.slots.iter().map(|slot| slot.channels.len()).sum()
    }
}

// ---------------------------------------------------------------------------
// Pose extraction (`construct_pose_rna_paths`, `extract_pose`).
// ---------------------------------------------------------------------------

pub const BBONE_PROPERTIES: [&str; 10] = [
    "bbone_curveinx",
    "bbone_curveoutx",
    "bbone_curveinz",
    "bbone_curveoutz",
    "bbone_rollin",
    "bbone_rollout",
    "bbone_scalein",
    "bbone_scaleout",
    "bbone_easein",
    "bbone_easeout",
];

/// Property paths keyed for one bone: location, scale, the rotation
/// property matching its rotation mode, the B-bone properties, then its
/// keyable custom properties.
pub fn construct_pose_rna_paths(bone: &PoseBone) -> Vec<String> {
    let mut paths = vec!["location".to_string(), "scale".to_string()];
    let rotation = match bone.rot_mode {
        RotMode::Quat => "rotation_quaternion",
        RotMode::AxisAngle => "rotation_axis_angle",
        RotMode::Xyz
        | RotMode::Xzy
        | RotMode::Yxz
        | RotMode::Yzx
        | RotMode::Zxy
        | RotMode::Zyx => "rotation_euler",
    };
    paths.push(rotation.to_string());
    paths.extend(BBONE_PROPERTIES.iter().map(|name| name.to_string()));
    paths.extend(bone.custom_properties.iter().map(|prop| prop.name.clone()));
    paths
}

/// Full RNA path from the object ID to a bone property, with the bone name
/// quoted/escaped the way RNA path construction does.
pub fn bone_rna_path(bone_name: &str, property: &str) -> String {
    let escaped = bone_name.replace('\\', "\\\\").replace('"', "\\\"");
    if property.starts_with('[') {
        format!("pose.bones[\"{escaped}\"]{property}")
    } else {
        format!("pose.bones[\"{escaped}\"].{property}")
    }
}

/// Custom properties are stored under `["name"]` in the full path.
fn full_path(bone: &PoseBone, property: &str) -> String {
    if bone.is_custom_property(property) {
        bone_rna_path(&bone.name, &format!("[\"{property}\"]"))
    } else {
        bone_rna_path(&bone.name, property)
    }
}

/// `extract_pose`: build the pose action from the selected bones of each
/// object. Custom properties without existing animation on that object are
/// skipped; every kept channel gets a single key on frame 1.
pub fn extract_pose(pose_objects: &[PoseObject]) -> PoseAction {
    let mut action = PoseAction {
        name: "pose_create".to_string(),
        layer_name: "pose",
        slots: Vec::new(),
        is_asset: false,
        is_linked: false,
    };
    for object in pose_objects {
        let mut slot = PoseSlot { object_name: object.name.clone(), channels: Vec::new() };
        for bone in object.bones.iter().filter(|bone| bone.selected) {
            for property in construct_pose_rna_paths(bone) {
                let Some(values) = bone.values_for(&property) else { continue };
                let path = full_path(bone, &property);
                for (index, value) in values.iter().enumerate() {
                    let index = index as i32;
                    if bone.is_custom_property(&property)
                        && !object.animated_channels.contains(&(path.clone(), index))
                    {
                        continue;
                    }
                    slot.channels.push(PoseChannel {
                        rna_path: path.clone(),
                        array_index: index,
                        keys: vec![(POSE_FRAME, *value)],
                    });
                }
            }
        }
        action.slots.push(slot);
    }
    action
}

/// `get_selected_pose_objects`: selected objects that have a pose, plus the
/// active object when it has a pose and is not already included.
pub fn get_selected_pose_objects<'a>(
    selected: &[&'a PoseObject],
    active: Option<&'a PoseObject>,
) -> Vec<&'a PoseObject> {
    let mut result: Vec<&PoseObject> =
        selected.iter().copied().filter(|object| object.has_pose).collect();
    if let Some(active) = active {
        if active.has_pose && !result.iter().any(|object| object.name == active.name) {
            result.push(active);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// Asset-shelf visibility (`ensure_asset_ui_visible`).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaKind {
    View3d,
    FileAssets,
    FileOther,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaState {
    pub kind: AreaKind,
    pub has_asset_shelf: bool,
    pub shelf_visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShelfDecision {
    /// Current area is not a 3D view: shelf cannot be opened from here.
    NotView3d,
    /// An asset browser or visible shelf already exists somewhere.
    AlreadyVisible,
    /// Nothing visible and the current area has no shelf region.
    NoShelfRegion,
    /// Unhide the current area's shelf and update region visibility.
    OpenShelf,
}

pub fn ensure_asset_ui_visible(current: Option<AreaState>, all_areas: &[AreaState]) -> ShelfDecision {
    let Some(current) = current else { return ShelfDecision::NotView3d };
    if current.kind != AreaKind::View3d {
        return ShelfDecision::NotView3d;
    }
    for area in all_areas {
        if area.kind == AreaKind::FileAssets {
            return ShelfDecision::AlreadyVisible;
        }
        if area.has_asset_shelf && area.shelf_visible {
            return ShelfDecision::AlreadyVisible;
        }
    }
    if !current.has_asset_shelf {
        return ShelfDecision::NoShelfRegion;
    }
    ShelfDecision::OpenShelf
}

// ---------------------------------------------------------------------------
// Create operator.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetLibraryType {
    Local,
    Custom,
    /// Exposed nowhere in the enum; reaching exec with it is an error path.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryReference {
    pub library_type: AssetLibraryType,
    pub custom_library_index: i32,
}

/// Flags for `rna_asset_library_reference_itemf`: readonly libraries and
/// remote/online-essentials libraries are excluded, current file included.
pub const LIBRARY_ENUM_INCLUDE_READONLY: bool = false;
pub const LIBRARY_ENUM_INCLUDE_CURRENT_FILE: bool = true;
pub const LIBRARY_ENUM_INCLUDE_REMOTE: bool = false;
pub const LIBRARY_ENUM_INCLUDE_ONLINE_ESSENTIALS: bool = false;

/// Normalise a user-typed catalog path: split on `/`, drop empty segments
/// (leading/trailing/double slashes), rejoin. Empty result means "no
/// catalog", matching the original's `catalog_path_c[0]` check after
/// `AssetCatalogPath::from_user_input`.
pub fn normalize_catalog_path(input: &str) -> String {
    input.split('/').filter(|segment| !segment.is_empty()).collect::<Vec<_>>().join("/")
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOutcome {
    pub status: OperatorStatus,
    pub action: Option<PoseAction>,
    pub actions: Vec<Action>,
}

fn cancelled(message: &str) -> CreateOutcome {
    CreateOutcome {
        status: OperatorStatus::Cancelled,
        action: None,
        actions: vec![Action::Report {
            level: ReportLevel::Error,
            message: message.to_string(),
        }],
    }
}

/// Shared tail of both create paths once the pose action exists and is
/// marked as an asset: catalog assignment (only for a non-empty path),
/// shelf visibility, library refresh and the added notifier.
fn catalog_and_visibility_actions(catalog_path: &str) -> Vec<Action> {
    let mut actions = Vec::new();
    if !catalog_path.is_empty() {
        actions.push(Action::EnsureCatalog { catalog_path: catalog_path.to_string() });
        actions.push(Action::SetCatalogOnMetadata { catalog_path: catalog_path.to_string() });
    }
    actions.push(Action::EnsureAssetUiVisible);
    actions.push(Action::ShowCatalogInShelves { catalog_path: catalog_path.to_string() });
    actions
}

/// `create_pose_asset_local`.
pub fn create_pose_asset_local(
    pose_objects: &[PoseObject],
    name: &str,
    catalog_path_input: &str,
    background: bool,
) -> CreateOutcome {
    if pose_objects.is_empty() {
        return CreateOutcome { status: OperatorStatus::Cancelled, action: None, actions: vec![] };
    }
    let mut action = extract_pose(pose_objects);
    action.is_asset = true;
    let mut actions = vec![Action::MarkAsset { id_name: action.name.clone() }];
    if !background {
        actions.push(Action::GeneratePreview { id_name: action.name.clone() });
    }
    actions.push(Action::RenameId { from: action.name.clone(), to: name.to_string() });
    action.name = name.to_string();
    let catalog_path = normalize_catalog_path(catalog_path_input);
    actions.extend(catalog_and_visibility_actions(&catalog_path));
    actions.push(Action::RefreshAssetLibrary);
    actions.push(Action::Notify(NOTIFIER_ADDED));
    CreateOutcome { status: OperatorStatus::Finished, action: Some(action), actions }
}

/// State of the target user library for `create_pose_asset_user_library`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserLibraryState {
    pub found: bool,
    pub is_remote_url: bool,
    pub loads: bool,
}

/// `create_pose_asset_user_library`: the pose action is temporary — saved
/// into the library as an `.asset.blend`, catalog written to disk, then the
/// local action freed. Note the original dereferences the saved filepath
/// unconditionally; a failed save is recorded here as a cancellation.
pub fn create_pose_asset_user_library(
    pose_objects: &[PoseObject],
    name: &str,
    catalog_path_input: &str,
    background: bool,
    library: UserLibraryState,
    save_succeeds: bool,
) -> CreateOutcome {
    if !library.found || library.is_remote_url {
        return CreateOutcome { status: OperatorStatus::Cancelled, action: None, actions: vec![] };
    }
    if !library.loads {
        return cancelled("Failed to load asset library");
    }
    if pose_objects.is_empty() {
        return CreateOutcome { status: OperatorStatus::Cancelled, action: None, actions: vec![] };
    }
    let mut action = extract_pose(pose_objects);
    action.is_asset = true;
    let mut actions = vec![Action::MarkAsset { id_name: action.name.clone() }];
    if !background {
        actions.push(Action::GeneratePreview { id_name: action.name.clone() });
    }
    let catalog_path = normalize_catalog_path(catalog_path_input);
    if !catalog_path.is_empty() {
        actions.push(Action::EnsureCatalog { catalog_path: catalog_path.clone() });
        actions.push(Action::SetCatalogOnMetadata { catalog_path: catalog_path.clone() });
    }
    if !save_succeeds {
        return CreateOutcome { status: OperatorStatus::Cancelled, action: None, actions };
    }
    actions.push(Action::SaveAssetBlend { name: name.to_string() });
    actions.push(Action::WriteCatalogToDisk);
    actions.push(Action::EnsureAssetUiVisible);
    actions.push(Action::ShowCatalogInShelves { catalog_path });
    actions.push(Action::FreeId { id_name: action.name.clone() });
    actions.push(Action::RefreshAssetLibrary);
    actions.push(Action::Notify(NOTIFIER_ADDED));
    // The surviving asset lives in the library file, not in this Main.
    CreateOutcome { status: OperatorStatus::Finished, action: None, actions }
}

/// `pose_asset_create_exec` dispatch.
pub fn pose_asset_create_exec(
    pose_objects: &[PoseObject],
    pose_name: Option<&str>,
    library: LibraryReference,
    catalog_path_input: &str,
    background: bool,
    user_library: UserLibraryState,
    save_succeeds: bool,
) -> CreateOutcome {
    let name = pose_name.unwrap_or("");
    if name.is_empty() {
        return cancelled("No name set");
    }
    match library.library_type {
        AssetLibraryType::Local => {
            create_pose_asset_local(pose_objects, name, catalog_path_input, background)
        }
        AssetLibraryType::Custom => create_pose_asset_user_library(
            pose_objects,
            name,
            catalog_path_input,
            background,
            user_library,
            save_succeeds,
        ),
        AssetLibraryType::Other => {
            // The original reports the error yet returns OPERATOR_FINISHED.
            let mut outcome =
                cancelled("Unexpected library type. Failed to create pose asset");
            outcome.status = OperatorStatus::Finished;
            outcome
        }
    }
}

/// `pose_asset_create_invoke`: default the library to the first editable
/// user library when unset, warn and cancel when there is none, else pop
/// the 400px props dialog.
pub fn pose_asset_create_invoke(
    library_already_set: bool,
    has_editable_library: bool,
) -> (OperatorStatus, Vec<Action>) {
    if !library_already_set && !has_editable_library {
        return (
            OperatorStatus::Cancelled,
            vec![Action::Report {
                level: ReportLevel::Warning,
                message: "No editable asset library to save into".to_string(),
            }],
        );
    }
    (
        OperatorStatus::Finished,
        vec![Action::PopupPropsDialog { width: 400, confirm_label: "Create" }],
    )
}

/// `pose_asset_create_poll`: pose-mode context only.
pub fn pose_asset_create_poll(in_pose_mode_context: bool) -> bool {
    in_pose_mode_context
}

// ---------------------------------------------------------------------------
// Modify operator.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetModifyMode {
    Adjust = 0,
    Replace = 1,
    Add = 2,
    Remove = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const PROP_ASSET_OVERWRITE_MODES: &[EnumItem] = &[
    EnumItem {
        value: 0,
        identifier: "ADJUST",
        name: "Adjust",
        description: "Update existing channels in the pose asset but don't remove or add any channels",
    },
    EnumItem {
        value: 1,
        identifier: "REPLACE",
        name: "Replace with Selection",
        description: "Completely replace all channels in the pose asset with the current selection",
    },
    EnumItem {
        value: 2,
        identifier: "ADD",
        name: "Add Selected Bones",
        description: "Add channels of the selection to the pose asset. Existing channels will be updated",
    },
    EnumItem {
        value: 3,
        identifier: "REMOVE",
        name: "Remove Selected Bones",
        description: "Remove channels of the selection from the pose asset",
    },
];

impl AssetModifyMode {
    pub fn from_value(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Adjust),
            1 => Some(Self::Replace),
            2 => Some(Self::Add),
            3 => Some(Self::Remove),
            _ => None,
        }
    }
}

/// `pose_asset_modify_description`: the mode item's description. The
/// original indexes the table unchecked; out-of-range yields empty here.
pub fn pose_asset_modify_description(mode_value: i32) -> &'static str {
    PROP_ASSET_OVERWRITE_MODES
        .iter()
        .find(|item| item.value == mode_value)
        .map(|item| item.description)
        .unwrap_or("")
}

/// One `(path, index, value)` sample from the current pose.
#[derive(Clone, Debug, PartialEq)]
pub struct PathValue {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}

/// `generate_path_values`: every channel of every selected bone, custom
/// properties included unconditionally (unlike extraction).
pub fn generate_path_values(object: &PoseObject) -> Vec<PathValue> {
    let mut path_values = Vec::new();
    for bone in object.bones.iter().filter(|bone| bone.selected) {
        for property in construct_pose_rna_paths(bone) {
            let Some(values) = bone.values_for(&property) else { continue };
            let path = full_path(bone, &property);
            for (index, value) in values.iter().enumerate() {
                path_values.push(PathValue {
                    rna_path: path.clone(),
                    array_index: index as i32,
                    value: *value,
                });
            }
        }
    }
    path_values
}

/// `replace_pose_key`: ensure the channel, clear all its keys, insert the
/// single pose key. Key settings are keyframe / auto handles / Bezier.
pub fn replace_pose_key(slot: &mut PoseSlot, path_value: &PathValue) {
    if let Some(channel) = slot
        .channels
        .iter_mut()
        .find(|c| c.rna_path == path_value.rna_path && c.array_index == path_value.array_index)
    {
        channel.keys.clear();
        channel.keys.push((POSE_FRAME, path_value.value));
    } else {
        slot.channels.push(PoseChannel {
            rna_path: path_value.rna_path.clone(),
            array_index: path_value.array_index,
            keys: vec![(POSE_FRAME, path_value.value)],
        });
    }
}

/// `update_pose_action_from_scene` against the slot matching the object
/// (falling back to the first slot). Returns false when the action has no
/// slots, which the original treats as unreachable.
pub fn update_pose_action_from_scene(
    action: &mut PoseAction,
    object: &PoseObject,
    mode: AssetModifyMode,
) -> bool {
    if action.slots.is_empty() {
        return false;
    }
    let slot_index = action
        .slots
        .iter()
        .position(|slot| slot.object_name == object.name)
        .unwrap_or(0);
    let path_values = generate_path_values(object);
    let existing: Vec<(String, i32)> = action.slots[slot_index]
        .channels
        .iter()
        .map(|channel| (channel.rna_path.clone(), channel.array_index))
        .collect();
    let slot = &mut action.slots[slot_index];
    match mode {
        AssetModifyMode::Adjust => {
            for path_value in &path_values {
                if existing.contains(&(path_value.rna_path.clone(), path_value.array_index)) {
                    replace_pose_key(slot, path_value);
                }
            }
        }
        AssetModifyMode::Add => {
            for path_value in &path_values {
                replace_pose_key(slot, path_value);
            }
        }
        AssetModifyMode::Replace => {
            slot.channels.clear();
            for path_value in &path_values {
                replace_pose_key(slot, path_value);
            }
        }
        AssetModifyMode::Remove => {
            slot.channels.retain(|channel| {
                !path_values.iter().any(|pv| {
                    pv.rna_path == channel.rna_path && pv.array_index == channel.array_index
                })
            });
        }
    }
    true
}

/// Selected-asset state shared by modify/delete polls and execs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedAsset {
    pub present: bool,
    pub is_action: bool,
    pub is_local_id: bool,
    pub potentially_editable_blend: bool,
    pub is_linked: bool,
    pub editable: bool,
    pub writable: bool,
}

/// `is_pose_asset_blend_editable`: reports the first failing check.
pub fn is_pose_asset_blend_editable(asset: &SelectedAsset) -> (bool, Option<Action>) {
    if !asset.editable {
        return (
            false,
            Some(Action::Report {
                level: ReportLevel::Error,
                message: "Action is not editable".to_string(),
            }),
        );
    }
    if !asset.writable {
        return (
            false,
            Some(Action::Report {
                level: ReportLevel::Error,
                message: "Asset blend file is not editable".to_string(),
            }),
        );
    }
    (true, None)
}

/// `pose_asset_potentially_editable_poll`, with its poll message.
pub fn pose_asset_potentially_editable_poll(
    asset: Option<&SelectedAsset>,
) -> (bool, Option<&'static str>) {
    let Some(asset) = asset.filter(|asset| asset.present && asset.is_action) else {
        return (false, Some("No selected pose asset"));
    };
    if asset.is_local_id {
        return (true, None);
    }
    if !asset.potentially_editable_blend {
        return (false, Some("Asset blend file is not editable"));
    }
    (true, None)
}

/// `pose_asset_modify_poll`.
pub fn pose_asset_modify_poll(
    in_pose_mode_context: bool,
    asset: Option<&SelectedAsset>,
) -> (bool, Option<&'static str>) {
    if !in_pose_mode_context {
        return (false, Some("Pose assets can only be modified from Pose Mode"));
    }
    pose_asset_potentially_editable_poll(asset)
}

/// `pose_asset_modify_exec`: linked assets are saved back to their file,
/// local assets get an undo step instead.
pub fn pose_asset_modify_exec(
    action: Option<&mut PoseAction>,
    asset: &SelectedAsset,
    object: Option<&PoseObject>,
    mode: AssetModifyMode,
) -> (OperatorStatus, Vec<Action>) {
    let Some(action) = action else {
        return (
            OperatorStatus::Cancelled,
            vec![Action::Report {
                level: ReportLevel::Error,
                message: "Failed to load pose asset".to_string(),
            }],
        );
    };
    if asset.is_linked {
        let (editable, report) = is_pose_asset_blend_editable(asset);
        if !editable {
            return (OperatorStatus::Cancelled, report.into_iter().collect());
        }
    }
    let Some(object) = object.filter(|object| object.has_pose) else {
        return (OperatorStatus::Cancelled, vec![]);
    };
    update_pose_action_from_scene(action, object, mode);
    let mut actions = vec![if asset.is_linked {
        Action::SaveLinkedAsset
    } else {
        Action::PushUndo
    }];
    actions.push(Action::RefreshAssetLibraryFromAsset);
    actions.push(Action::Notify(NOTIFIER_EDITED));
    (OperatorStatus::Finished, actions)
}

// ---------------------------------------------------------------------------
// Delete operator.
// ---------------------------------------------------------------------------

/// `pose_asset_delete_exec`: linked assets delete their blend file, local
/// assets merely lose asset status (with an undo step).
pub fn pose_asset_delete_exec(
    action_name: Option<&str>,
    asset: &SelectedAsset,
) -> (OperatorStatus, Vec<Action>) {
    let Some(action_name) = action_name else {
        return (OperatorStatus::Cancelled, vec![]);
    };
    if asset.is_linked {
        let (editable, report) = is_pose_asset_blend_editable(asset);
        if !editable {
            return (OperatorStatus::Cancelled, report.into_iter().collect());
        }
    }
    let mut actions = vec![if asset.is_linked {
        Action::DeleteAssetBlend { id_name: action_name.to_string() }
    } else {
        Action::ClearAsset { id_name: action_name.to_string() }
    }];
    if !asset.is_linked {
        actions.push(Action::PushUndo);
    }
    actions.push(Action::RefreshAssetLibrary);
    actions.push(Action::Notify(NOTIFIER_REMOVED));
    (OperatorStatus::Finished, actions)
}

/// `pose_asset_delete_invoke`: pre-checks editability before asking, then
/// confirms with wording that depends on linked vs local.
pub fn pose_asset_delete_invoke(
    action_loaded: bool,
    asset: &SelectedAsset,
) -> (OperatorStatus, Vec<Action>) {
    if !action_loaded {
        return (
            OperatorStatus::Cancelled,
            vec![Action::Report {
                level: ReportLevel::Error,
                message: "Could not load Action for the active asset".to_string(),
            }],
        );
    }
    if asset.is_linked {
        let (editable, report) = is_pose_asset_blend_editable(asset);
        if !editable {
            return (OperatorStatus::Cancelled, report.into_iter().collect());
        }
    }
    let message = if asset.is_linked {
        "Permanently delete pose asset blend file? This cannot be undone."
    } else {
        "The asset is local to the file. Deleting it will just clear the asset status."
    };
    (
        OperatorStatus::Finished,
        vec![Action::ConfirmDialog {
            title: "Delete Pose Asset",
            message,
            confirm_label: "Delete",
        }],
    )
}

// ---------------------------------------------------------------------------
// Operator definitions.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorProperty {
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub kind: &'static str,
    pub max_length: Option<usize>,
    pub is_main_property: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDefinition {
    pub name: &'static str,
    pub description: &'static str,
    pub idname: &'static str,
    pub register: bool,
    pub undo: bool,
    pub has_exec: bool,
    pub has_invoke: bool,
    pub has_poll: bool,
    pub has_get_description: bool,
    pub properties: &'static [OperatorProperty],
}

pub const CREATE_POSE_ASSET_PROPERTIES: &[OperatorProperty] = &[
    OperatorProperty {
        identifier: "pose_name",
        label: "Pose Name",
        description: "Name for the new pose asset",
        kind: "string",
        max_length: Some(MAX_NAME),
        is_main_property: true,
    },
    OperatorProperty {
        identifier: "asset_library_reference",
        label: "Library",
        description: "Asset library used to store the new pose",
        kind: "enum",
        max_length: None,
        is_main_property: false,
    },
    OperatorProperty {
        identifier: "catalog_path",
        label: "Catalog",
        description: "Catalog to use for the new asset",
        kind: "string_search_suggestion",
        max_length: Some(MAX_NAME),
        is_main_property: false,
    },
];

pub const ASSET_MODIFY_PROPERTIES: &[OperatorProperty] = &[OperatorProperty {
    identifier: "mode",
    label: "Overwrite Mode",
    description: "Specify which parts of the pose asset are overwritten",
    kind: "enum",
    max_length: None,
    is_main_property: false,
}];

/// `POSELIB_OT_create_pose_asset` (`OPTYPE_REGISTER | OPTYPE_UNDO`).
pub const POSELIB_OT_CREATE_POSE_ASSET: OperatorDefinition = OperatorDefinition {
    name: "Create Pose Asset...",
    description: "Create a new asset from the selected bones in the scene",
    idname: "POSELIB_OT_create_pose_asset",
    register: true,
    undo: true,
    has_exec: true,
    has_invoke: true,
    has_poll: true,
    has_get_description: false,
    properties: CREATE_POSE_ASSET_PROPERTIES,
};

/// `POSELIB_OT_asset_modify` (no register/undo flags in the original).
pub const POSELIB_OT_ASSET_MODIFY: OperatorDefinition = OperatorDefinition {
    name: "Modify Pose Asset",
    description: "Update the selected pose asset in the asset library from the currently \
                  selected bones. The mode defines how the asset is updated",
    idname: "POSELIB_OT_asset_modify",
    register: false,
    undo: false,
    has_exec: true,
    has_invoke: false,
    has_poll: true,
    has_get_description: true,
    properties: ASSET_MODIFY_PROPERTIES,
};

/// `POSELIB_OT_asset_delete`.
pub const POSELIB_OT_ASSET_DELETE: OperatorDefinition = OperatorDefinition {
    name: "Delete Pose Asset",
    description: "Delete the selected Pose Asset",
    idname: "POSELIB_OT_asset_delete",
    register: false,
    undo: false,
    has_exec: true,
    has_invoke: true,
    has_poll: true,
    has_get_description: false,
    properties: &[],
};

pub const OPERATORS: &[OperatorDefinition] = &[
    POSELIB_OT_CREATE_POSE_ASSET,
    POSELIB_OT_ASSET_MODIFY,
    POSELIB_OT_ASSET_DELETE,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn bone(name: &str, selected: bool, rot_mode: RotMode) -> PoseBone {
        PoseBone {
            name: name.to_string(),
            selected,
            rot_mode,
            location: [1.0, 2.0, 3.0],
            scale: [1.0, 1.0, 1.0],
            rotation: vec![1.0, 0.0, 0.0, 0.0],
            bbone: [0.0; 10],
            custom_properties: vec![CustomProperty {
                name: "ik_switch".to_string(),
                values: vec![0.5],
            }],
        }
    }

    fn object() -> PoseObject {
        PoseObject {
            name: "Rig".to_string(),
            has_pose: true,
            bones: vec![
                bone("spine", true, RotMode::Quat),
                bone("arm", false, RotMode::Xyz),
            ],
            animated_channels: vec![],
        }
    }

    #[test]
    fn paths_follow_rotation_mode() {
        let quat = construct_pose_rna_paths(&bone("a", true, RotMode::Quat));
        assert_eq!(quat[2], "rotation_quaternion");
        assert_eq!(quat.len(), 2 + 1 + 10 + 1);
        let euler = construct_pose_rna_paths(&bone("a", true, RotMode::Zyx));
        assert_eq!(euler[2], "rotation_euler");
        let axis = construct_pose_rna_paths(&bone("a", true, RotMode::AxisAngle));
        assert_eq!(axis[2], "rotation_axis_angle");
    }

    #[test]
    fn extract_skips_unselected_and_unanimated_custom() {
        let action = extract_pose(&[object()]);
        assert_eq!(action.name, "pose_create");
        assert_eq!(action.slots.len(), 1);
        // spine: 3 loc + 3 scale + 4 quat + 10 bbone; custom skipped.
        assert_eq!(action.channel_count(), 20);
        assert!(action.slots[0].channels.iter().all(|c| c.keys == vec![(1.0, c.keys[0].1)]));
        assert!(action.slots[0]
            .channels
            .iter()
            .any(|c| c.rna_path == "pose.bones[\"spine\"].location" && c.array_index == 2));
    }

    #[test]
    fn extract_keeps_animated_custom_property() {
        let mut object = object();
        object.animated_channels =
            vec![("pose.bones[\"spine\"][\"ik_switch\"]".to_string(), 0)];
        let action = extract_pose(&[object]);
        assert_eq!(action.channel_count(), 21);
    }

    #[test]
    fn modify_modes() {
        let object = object();
        let mut action = extract_pose(std::slice::from_ref(&object));
        // Adjust with a moved spine updates in place, adds nothing.
        let mut moved = object.clone();
        moved.bones[0].location = [9.0, 9.0, 9.0];
        assert!(update_pose_action_from_scene(&mut action, &moved, AssetModifyMode::Adjust));
        assert_eq!(action.channel_count(), 20);
        let loc = action.slots[0]
            .channels
            .iter()
            .find(|c| c.rna_path.ends_with(".location") && c.array_index == 0)
            .unwrap();
        assert_eq!(loc.keys, vec![(1.0, 9.0)]);
        // Add brings in the custom property channel.
        assert!(update_pose_action_from_scene(&mut action, &moved, AssetModifyMode::Add));
        assert_eq!(action.channel_count(), 21);
        // Remove drops every selected-bone channel.
        assert!(update_pose_action_from_scene(&mut action, &moved, AssetModifyMode::Remove));
        assert_eq!(action.channel_count(), 0);
        // Replace rebuilds from the selection (custom included).
        assert!(update_pose_action_from_scene(&mut action, &moved, AssetModifyMode::Replace));
        assert_eq!(action.channel_count(), 21);
    }

    #[test]
    fn create_exec_dispatch_and_errors() {
        let local = LibraryReference { library_type: AssetLibraryType::Local, custom_library_index: 0 };
        let library = UserLibraryState { found: true, is_remote_url: false, loads: true };
        let no_name = pose_asset_create_exec(&[object()], None, local, "", false, library, true);
        assert_eq!(no_name.status, OperatorStatus::Cancelled);
        let created =
            pose_asset_create_exec(&[object()], Some("Wave"), local, "/Poses/Arms/", false, library, true);
        assert_eq!(created.status, OperatorStatus::Finished);
        assert_eq!(created.action.as_ref().unwrap().name, "Wave");
        assert!(created.actions.contains(&Action::EnsureCatalog {
            catalog_path: "Poses/Arms".to_string()
        }));
        assert_eq!(created.actions.last(), Some(&Action::Notify(NOTIFIER_ADDED)));
        // Background mode skips the preview.
        let bg = create_pose_asset_local(&[object()], "Wave", "", true);
        assert!(!bg.actions.iter().any(|a| matches!(a, Action::GeneratePreview { .. })));
        // Remote user libraries are refused silently.
        let remote = create_pose_asset_user_library(
            &[object()],
            "Wave",
            "",
            false,
            UserLibraryState { found: true, is_remote_url: true, loads: true },
            true,
        );
        assert_eq!(remote.status, OperatorStatus::Cancelled);
        assert!(remote.actions.is_empty());
    }

    #[test]
    fn polls_and_shelf_decision() {
        assert!(pose_asset_create_poll(true));
        assert!(!pose_asset_create_poll(false));
        let asset = SelectedAsset {
            present: true,
            is_action: true,
            is_local_id: false,
            potentially_editable_blend: false,
            is_linked: true,
            editable: true,
            writable: true,
        };
        assert_eq!(
            pose_asset_modify_poll(false, Some(&asset)),
            (false, Some("Pose assets can only be modified from Pose Mode"))
        );
        assert_eq!(
            pose_asset_potentially_editable_poll(Some(&asset)),
            (false, Some("Asset blend file is not editable"))
        );
        let view = AreaState { kind: AreaKind::View3d, has_asset_shelf: true, shelf_visible: false };
        assert_eq!(ensure_asset_ui_visible(Some(view), &[view]), ShelfDecision::OpenShelf);
        let browser =
            AreaState { kind: AreaKind::FileAssets, has_asset_shelf: false, shelf_visible: false };
        assert_eq!(
            ensure_asset_ui_visible(Some(view), &[view, browser]),
            ShelfDecision::AlreadyVisible
        );
        assert_eq!(ensure_asset_ui_visible(None, &[]), ShelfDecision::NotView3d);
    }

    #[test]
    fn delete_wording_and_operator_table() {
        let local_asset = SelectedAsset {
            present: true,
            is_action: true,
            is_local_id: true,
            potentially_editable_blend: false,
            is_linked: false,
            editable: true,
            writable: true,
        };
        let (status, actions) = pose_asset_delete_invoke(true, &local_asset);
        assert_eq!(status, OperatorStatus::Finished);
        assert!(matches!(&actions[0], Action::ConfirmDialog { message, .. }
            if message.contains("clear the asset status")));
        let (_, actions) = pose_asset_delete_exec(Some("Wave"), &local_asset);
        assert!(actions.contains(&Action::PushUndo));
        assert_eq!(OPERATORS.len(), 3);
        assert!(POSELIB_OT_CREATE_POSE_ASSET.register && POSELIB_OT_CREATE_POSE_ASSET.undo);
        assert_eq!(pose_asset_modify_description(1), PROP_ASSET_OVERWRITE_MODES[1].description);
        assert_eq!(pose_asset_modify_description(99), "");
        assert_eq!(normalize_catalog_path("//a//b/"), "a/b");
    }
}
