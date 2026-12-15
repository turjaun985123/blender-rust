//! UI drop boxes: view drops, name drops onto text buttons, and
//! material drops onto material slots, registered on the
//! "User Interface" drop-box map. Context/RNA/drag are stand-ins;
//! polls are predicates over a snapshot, copies record RNA writes,
//! registration returns the drop-box definition table.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_dropboxes.cc";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragType {
    Id,
    Asset,
    Path,
    Name,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdType {
    Material,
    Object,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedId {
    /// Full ID name including two-char type prefix.
    pub name: String,
    pub session_uid: u64,
    pub id_type: IdType,
}
impl ResolvedId {
    pub fn name_without_prefix(&self) -> &str {
        self.name.get(2..).unwrap_or("")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drag {
    pub drag_type: DragType,
    pub id_type: Option<IdType>,
    pub item_name: String,
    pub resolved_id: Option<ResolvedId>,
    pub disabled_info: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewTarget {
    pub can_drop: bool,
    pub disabled_info: Option<String>,
    pub tooltip: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterialSlot {
    pub slot_index: i32,
    pub material_name: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectContext {
    pub name: String,
    pub editable: bool,
    pub override_library: bool,
    /// Active slot, one-based (`actcol`).
    pub active_slot: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Context {
    pub view_target: Option<ViewTarget>,
    pub active_drop_name: bool,
    pub material_slot: Option<MaterialSlot>,
    pub object: Option<ObjectContext>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RnaWrite {
    String { property: &'static str, value: String },
    Int { property: &'static str, value: i64 },
}

/// No target under mouse rejects; else verdict stands and any
/// disabled hint is stored on the drag.
pub fn view_drop_poll(ctx: &Context, drag: &mut Drag) -> bool {
    let Some(target) = &ctx.view_target else { return false };
    if let Some(info) = &target.disabled_info {
        drag.disabled_info = Some(info.clone());
    }
    target.can_drop
}
pub fn view_drop_tooltip(ctx: &Context) -> String {
    ctx.view_target.as_ref().map(|t| t.tooltip.clone()).unwrap_or_default()
}
pub fn drop_name_poll(ctx: &Context, drag: &Drag) -> bool {
    ctx.active_drop_name && matches!(drag.drag_type, DragType::Id | DragType::Asset)
}
pub fn drop_name_copy(drag: &Drag) -> Option<RnaWrite> {
    drag.resolved_id.as_ref().map(|id| RnaWrite::String {
        property: "string",
        value: id.name_without_prefix().to_string(),
    })
}
pub fn drag_is_material(drag: &Drag) -> bool {
    drag.id_type == Some(IdType::Material)
}
/// Needs slot + object in context, material drag, editable object
/// that is not a library override.
pub fn drop_material_poll(ctx: &Context, drag: &Drag) -> bool {
    if ctx.material_slot.is_none() {
        return false;
    }
    let Some(object) = &ctx.object else { return false };
    drag_is_material(drag) && object.editable && !object.override_library
}
pub fn drop_material_copy(drag: &Drag) -> Option<RnaWrite> {
    drag.resolved_id
        .as_ref()
        .filter(|id| id.id_type == IdType::Material)
        .map(|id| RnaWrite::Int { property: "session_uid", value: id.session_uid as i64 })
}
pub fn drop_material_tooltip(ctx: &Context, drag: &Drag) -> String {
    let (Some(object), Some(slot)) = (&ctx.object, &ctx.material_slot) else {
        return String::new();
    };
    let target_slot = slot.slot_index + 1;
    let object_name = object.name.get(2..).unwrap_or(&object.name);
    if let Some(prev) = &slot.material_name {
        format!(
            "Drop {} on slot {} (replacing {}) of {}",
            drag.item_name,
            target_slot,
            prev.get(2..).unwrap_or(prev),
            object_name
        )
    } else if target_slot == object.active_slot {
        format!("Drop {} on slot {} (active slot) of {}", drag.item_name, target_slot, object_name)
    } else {
        format!("Drop {} on slot {} of {}", drag.item_name, target_slot, object_name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropBoxDef {
    pub operator: &'static str,
    pub poll: &'static str,
    pub copy: Option<&'static str>,
    pub cancel: Option<&'static str>,
    pub tooltip: Option<&'static str>,
    pub on_event_while_hover: Option<&'static str>,
}
pub const DROPBOX_MAP: (&str, &str, &str) = ("User Interface", "SPACE_EMPTY", "RGN_TYPE_WINDOW");

/// `dropboxes_ui`, registration order; name/material boxes free
/// imported drag IDs on cancel.
pub fn dropboxes_ui() -> Vec<DropBoxDef> {
    vec![
        DropBoxDef {
            operator: "UI_OT_view_drop",
            poll: "view_drop_poll",
            copy: None,
            cancel: None,
            tooltip: Some("view_drop_tooltip"),
            on_event_while_hover: Some("region_view_scroll_at_borders"),
        },
        DropBoxDef {
            operator: "UI_OT_drop_name",
            poll: "drop_name_poll",
            copy: Some("drop_name_copy"),
            cancel: Some("WM_drag_free_imported_drag_ID"),
            tooltip: None,
            on_event_while_hover: None,
        },
        DropBoxDef {
            operator: "UI_OT_drop_material",
            poll: "drop_material_poll",
            copy: Some("drop_material_copy"),
            cancel: Some("WM_drag_free_imported_drag_ID"),
            tooltip: Some("drop_material_tooltip"),
            on_event_while_hover: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn drag() -> Drag {
        Drag {
            drag_type: DragType::Id,
            id_type: Some(IdType::Material),
            item_name: "Steel".into(),
            resolved_id: Some(ResolvedId { name: "MASteel".into(), session_uid: 77, id_type: IdType::Material }),
            disabled_info: None,
        }
    }
    fn ctx() -> Context {
        Context {
            material_slot: Some(MaterialSlot { slot_index: 1, material_name: None }),
            object: Some(ObjectContext {
                name: "OBCube".into(),
                editable: true,
                override_library: false,
                active_slot: 2,
            }),
            ..Context::default()
        }
    }
    #[test]
    fn material_poll_tooltip_copy() {
        let d = drag();
        assert!(drop_material_poll(&ctx(), &d));
        assert_eq!(drop_material_tooltip(&ctx(), &d), "Drop Steel on slot 2 (active slot) of Cube");
        let mut c = ctx();
        c.material_slot.as_mut().unwrap().material_name = Some("MAWood".into());
        assert_eq!(drop_material_tooltip(&c, &d), "Drop Steel on slot 2 (replacing Wood) of Cube");
        c.object.as_mut().unwrap().override_library = true;
        assert!(!drop_material_poll(&c, &d));
        assert_eq!(drop_material_copy(&d), Some(RnaWrite::Int { property: "session_uid", value: 77 }));
    }
    #[test]
    fn name_and_view_polls() {
        let mut d = drag();
        let mut c = ctx();
        assert!(!drop_name_poll(&c, &d));
        c.active_drop_name = true;
        assert!(drop_name_poll(&c, &d));
        assert_eq!(
            drop_name_copy(&d),
            Some(RnaWrite::String { property: "string", value: "Steel".into() })
        );
        assert!(!view_drop_poll(&c, &mut d));
        c.view_target = Some(ViewTarget {
            can_drop: false,
            disabled_info: Some("Locked".into()),
            tooltip: String::new(),
        });
        assert!(!view_drop_poll(&c, &mut d));
        assert_eq!(d.disabled_info.as_deref(), Some("Locked"));
    }
    #[test]
    fn registration() {
        let b = dropboxes_ui();
        assert_eq!(b.len(), 3);
        assert_eq!(b[0].on_event_while_hover, Some("region_view_scroll_at_borders"));
        assert_eq!(b[2].cancel, Some("WM_drag_free_imported_drag_ID"));
    }
}
