//! Annotation data-block and layer operators (legacy Grease Pencil):
//! add / unlink data, add / remove / move layer. The data-block is a
//! stand-in layer list with user count and flags; depsgraph tags,
//! notifiers, ruler-gizmo removal and ID deletion are recorded as
//! actions. Poll/exec logic follows upstream, including its quirks:
//! removing the last layer frees the whole data-block, and the move
//! direction is negated before the list move.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/gpencil_data.cc";
pub const ORIGINAL_LINES: u32 = 353;
pub const STATUS: &str = "written";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const GP_DATA_ANNOTATIONS: u32 = 1 << 0;
pub const GP_LAYER_LOCKED: u32 = 1 << 0;
pub const GP_LAYER_IS_RULER: u32 = 1 << 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub exec: &'static str,
    pub poll: &'static str,
}

const fn op(
    name: &'static str,
    idname: &'static str,
    description: &'static str,
    exec: &'static str,
    poll: &'static str,
) -> OperatorDef {
    OperatorDef {
        name,
        idname,
        description,
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        exec,
        poll,
    }
}

pub const OPERATORS: &[OperatorDef] = &[
    op(
        "Annotation Add New",
        "GPENCIL_OT_annotation_add",
        "Add new Annotation data-block",
        "gpencil_data_add_exec",
        "gpencil_data_add_poll",
    ),
    op(
        "Annotation Unlink",
        "GPENCIL_OT_data_unlink",
        "Unlink active Annotation data-block",
        "gpencil_data_unlink_exec",
        "gpencil_data_unlink_poll",
    ),
    op(
        "Add New Annotation Layer",
        "GPENCIL_OT_layer_annotation_add",
        "Add new Annotation layer or note for the active data-block",
        "gpencil_layer_add_exec",
        "gpencil_add_annotation_poll",
    ),
    op(
        "Remove Annotation Layer",
        "GPENCIL_OT_layer_annotation_remove",
        "Remove active Annotation layer",
        "gpencil_layer_remove_exec",
        "gpencil_active_layer_annotation_poll",
    ),
    op(
        "Move Annotation Layer",
        "GPENCIL_OT_layer_annotation_move",
        "Move the active Annotation layer up/down in the list",
        "gpencil_layer_move_exec",
        "gpencil_active_layer_annotation_poll",
    ),
];

/// `slot_move` enum items for the move operator's `type` property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub name: &'static str,
}
pub const GP_LAYER_MOVE_UP: i32 = -1;
pub const GP_LAYER_MOVE_DOWN: i32 = 1;
pub const SLOT_MOVE_ITEMS: &[EnumItem] = &[
    EnumItem { value: GP_LAYER_MOVE_UP, identifier: "UP", name: "Up" },
    EnumItem { value: GP_LAYER_MOVE_DOWN, identifier: "DOWN", name: "Down" },
];
/// RNA property of the move operator: enum `type`, label "Type".
pub const MOVE_PROPERTY: (&str, &str) = ("type", "Type");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ReportError(&'static str),
    DecrementUserCount,
    CreateData { name: &'static str },
    AddLayer { name: &'static str, set_active: bool },
    UnlinkData,
    DeleteLayer { index: usize },
    RemoveRulerGizmo { index: usize },
    DeleteDataBlock,
    TagDepsgraph { recalc: &'static str },
    Notify { category: &'static str },
}

const NOTIFY_EDITED: Action = Action::Notify {
    category: "NC_GPENCIL | ND_DATA | NA_EDITED",
};
const NOTIFY_SELECTED: Action = Action::Notify {
    category: "NC_GPENCIL | ND_DATA | NA_SELECTED",
};
const TAG_TG: Action = Action::TagDepsgraph {
    recalc: "ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub flag: u32,
}

/// Stand-in `bGPdata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationData {
    pub name: String,
    pub flag: u32,
    pub users: i32,
    pub layers: Vec<Layer>,
    pub active_layer: Option<usize>,
}

impl AnnotationData {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            flag: 0,
            users: 1,
            layers: Vec::new(),
            active_layer: None,
        }
    }
    /// `BKE_annotations_layer_addnew(..., set_active, false)`.
    pub fn add_layer(&mut self, name: &str, set_active: bool) {
        self.layers.push(Layer {
            name: name.to_string(),
            flag: 0,
        });
        if set_active {
            self.active_layer = Some(self.layers.len() - 1);
        }
    }
    pub fn is_annotations(&self) -> bool {
        self.flag & GP_DATA_ANNOTATIONS != 0
    }
}

/// The slot annotations live in: `None` slot = nowhere to put data
/// (poll fails), `Some(None)` = slot exists but empty.
pub type DataSlot = Option<Option<AnnotationData>>;

fn nowhere() -> (OperatorStatus, Vec<Action>) {
    (
        OperatorStatus::Cancelled,
        vec![Action::ReportError("Nowhere for Grease Pencil data to go")],
    )
}

/// Add-new-data poll: somewhere for the data to go.
pub fn data_add_poll(slot: &DataSlot) -> bool {
    slot.is_some()
}

/// Add-new-data exec: drop the old block's user, create a fresh
/// "Annotations" block flagged as annotations with one "Note" layer.
pub fn data_add_exec(slot: &mut DataSlot) -> (OperatorStatus, Vec<Action>) {
    let Some(inner) = slot else { return nowhere() };
    let mut actions = Vec::new();
    if let Some(old) = inner.as_mut() {
        old.users -= 1;
        actions.push(Action::DecrementUserCount);
    }
    let mut data = AnnotationData::new("Annotations");
    data.flag |= GP_DATA_ANNOTATIONS;
    data.add_layer("Note", true);
    *inner = Some(data);
    actions.push(Action::CreateData { name: "Annotations" });
    actions.push(Action::AddLayer { name: "Note", set_active: true });
    actions.push(NOTIFY_EDITED);
    (OperatorStatus::Finished, actions)
}

/// Unlink poll: slot holds a block and it is an annotation block.
pub fn data_unlink_poll(slot: &DataSlot) -> bool {
    match slot {
        Some(Some(data)) => data.is_annotations(),
        _ => false,
    }
}

/// Unlink exec: decrement user count, clear the slot, notify.
pub fn data_unlink_exec(slot: &mut DataSlot) -> (OperatorStatus, Vec<Action>) {
    let Some(inner) = slot else { return nowhere() };
    let mut actions = Vec::new();
    if let Some(data) = inner.as_mut() {
        data.users -= 1;
        actions.push(Action::DecrementUserCount);
    }
    *inner = None;
    actions.push(Action::UnlinkData);
    actions.push(NOTIFY_EDITED);
    (OperatorStatus::Finished, actions)
}

/// Add-layer poll: same slot-exists check as add-data.
pub fn layer_add_poll(slot: &DataSlot) -> bool {
    slot.is_some()
}

/// Add-layer exec: create the block first if the slot is empty, flag
/// it as annotations, append an active "Note" layer, tag + notify
/// (edited and selected).
pub fn layer_add_exec(slot: &mut DataSlot) -> (OperatorStatus, Vec<Action>) {
    let Some(inner) = slot else { return nowhere() };
    let mut actions = Vec::new();
    if inner.is_none() {
        *inner = Some(AnnotationData::new("Annotations"));
        actions.push(Action::CreateData { name: "Annotations" });
    }
    let data = inner.as_mut().expect("just ensured");
    data.flag |= GP_DATA_ANNOTATIONS;
    data.add_layer("Note", true);
    actions.push(Action::AddLayer { name: "Note", set_active: true });
    actions.push(Action::TagDepsgraph {
        recalc: "ID_RECALC_TRANSFORM | ID_RECALC_GEOMETRY | ID_RECALC_SYNC_TO_EVAL",
    });
    actions.push(NOTIFY_EDITED);
    actions.push(NOTIFY_SELECTED);
    (OperatorStatus::Finished, actions)
}

/// Remove/move poll: an active layer exists.
pub fn active_layer_poll(data: Option<&AnnotationData>) -> bool {
    matches!(data, Some(d) if d.active_layer.is_some())
}

/// Remove-layer exec. Locked layers refuse; the previous layer (or
/// next, if first) becomes active; ruler layers drop their gizmo;
/// removing the last layer deletes the whole data-block and skips
/// the notifiers (upstream #112683 behaviour).
pub fn layer_remove_exec(slot: &mut DataSlot) -> (OperatorStatus, Vec<Action>) {
    let Some(Some(data)) = slot else {
        return (OperatorStatus::Cancelled, Vec::new());
    };
    let Some(index) = data.active_layer else {
        return (OperatorStatus::Cancelled, Vec::new());
    };
    if data.layers[index].flag & GP_LAYER_LOCKED != 0 {
        return (
            OperatorStatus::Cancelled,
            vec![Action::ReportError("Cannot delete locked layers")],
        );
    }
    let mut actions = Vec::new();
    if data.layers[index].flag & GP_LAYER_IS_RULER != 0 {
        actions.push(Action::RemoveRulerGizmo { index });
    }
    data.layers.remove(index);
    actions.push(Action::DeleteLayer { index });
    data.active_layer = if data.layers.is_empty() {
        None
    } else if index > 0 {
        Some(index - 1)
    } else {
        Some(0)
    };
    if data.layers.is_empty() {
        *slot = Some(None);
        actions.push(Action::DeleteDataBlock);
    } else {
        actions.push(TAG_TG);
        actions.push(NOTIFY_EDITED);
        actions.push(NOTIFY_SELECTED);
    }
    (OperatorStatus::Finished, actions)
}

/// Move-layer exec: upstream negates the enum value, then moves the
/// active layer by that many list positions; tags/notifies only when
/// the move actually happened, but always finishes.
pub fn layer_move_exec(
    data: Option<&mut AnnotationData>,
    enum_value: i32,
) -> (OperatorStatus, Vec<Action>) {
    let Some(data) = data else {
        return (OperatorStatus::Cancelled, Vec::new());
    };
    let Some(index) = data.active_layer else {
        return (OperatorStatus::Cancelled, Vec::new());
    };
    let direction = -enum_value;
    debug_assert!(matches!(direction, -1 | 0 | 1));
    let target = index as i32 + direction;
    let mut actions = Vec::new();
    if direction != 0 && target >= 0 && (target as usize) < data.layers.len() {
        data.layers.swap(index, target as usize);
        data.active_layer = Some(target as usize);
        actions.push(TAG_TG);
        actions.push(NOTIFY_EDITED);
    }
    (OperatorStatus::Finished, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_unlink_data() {
        let mut slot: DataSlot = None;
        assert!(!data_add_poll(&slot));
        assert_eq!(data_add_exec(&mut slot).0, OperatorStatus::Cancelled);

        let mut slot: DataSlot = Some(None);
        assert!(data_add_poll(&slot));
        assert_eq!(data_add_exec(&mut slot).0, OperatorStatus::Finished);
        let data = slot.as_ref().unwrap().as_ref().unwrap();
        assert!(data.is_annotations());
        assert_eq!(data.layers.len(), 1);
        assert_eq!(data.layers[0].name, "Note");
        assert!(data_unlink_poll(&slot));
        assert_eq!(data_unlink_exec(&mut slot).0, OperatorStatus::Finished);
        assert_eq!(slot, Some(None));
        assert!(!data_unlink_poll(&slot));
    }

    #[test]
    fn layer_add_remove_move() {
        let mut slot: DataSlot = Some(None);
        layer_add_exec(&mut slot);
        layer_add_exec(&mut slot);
        {
            let data = slot.as_mut().unwrap().as_mut().unwrap();
            data.layers[0].name = "First".into();
            data.layers[1].name = "Second".into();
            assert_eq!(data.active_layer, Some(1));
            // UP enum (-1) is negated to +1: already last, no move.
            let (_, actions) = layer_move_exec(Some(data), GP_LAYER_MOVE_UP);
            assert!(actions.is_empty());
            // DOWN enum (+1) negates to -1: swaps with previous.
            let (_, actions) = layer_move_exec(Some(data), GP_LAYER_MOVE_DOWN);
            assert_eq!(actions.len(), 2);
            assert_eq!(data.layers[0].name, "Second");
            assert_eq!(data.active_layer, Some(0));
        }
        // Remove active (index 0): next becomes active.
        assert_eq!(layer_remove_exec(&mut slot).0, OperatorStatus::Finished);
        let data = slot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(data.layers.len(), 1);
        assert_eq!(data.active_layer, Some(0));
        // Removing the last layer frees the data-block.
        let (_, actions) = layer_remove_exec(&mut slot);
        assert!(actions.contains(&Action::DeleteDataBlock));
        assert_eq!(slot, Some(None));
    }

    #[test]
    fn locked_layer_refuses() {
        let mut slot: DataSlot = Some(None);
        layer_add_exec(&mut slot);
        slot.as_mut().unwrap().as_mut().unwrap().layers[0].flag |= GP_LAYER_LOCKED;
        let (status, actions) = layer_remove_exec(&mut slot);
        assert_eq!(status, OperatorStatus::Cancelled);
        assert_eq!(actions, vec![Action::ReportError("Cannot delete locked layers")]);
        assert_eq!(OPERATORS.len(), 5);
        assert_eq!(SLOT_MOVE_ITEMS[0].identifier, "UP");
    }
}
