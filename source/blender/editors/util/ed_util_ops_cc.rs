//! Rust equivalent of upstream `source/blender/editors/util/ed_util_ops.cc`.
//! Operator definition table verified against upstream; ID stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_util_ops.cc";
pub const ORIGINAL_LINES: u32 = 605;
pub const STATUS: &str = "written-partial: preview rendering/image loading, RNA context and file-selector plumbing replaced by stand-in IDs";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32,
    pub properties: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "ED_OT_lib_id_load_custom_preview", name: "Load Custom Preview",
        description: "Choose an image to help identify the data-block visually",
        flag: OPTYPE_UNDO | OPTYPE_INTERNAL,
        properties: &["filepath", "filter_glob", "display_type", "sort_method"] },
    OperatorDef { idname: "ED_OT_lib_id_generate_preview", name: "Generate Preview",
        description: "Create an automatic preview for the selected data-block",
        flag: OPTYPE_INTERNAL | OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorDef { idname: "ED_OT_lib_id_generate_preview_from_object",
        name: "Generate Preview from Object",
        description: "Create a preview for this asset by rendering the active object",
        flag: OPTYPE_INTERNAL | OPTYPE_REGISTER | OPTYPE_UNDO, properties: &[] },
    OperatorDef { idname: "ED_OT_lib_id_remove_preview", name: "Remove Preview",
        description: "Remove the preview of this data-block",
        flag: OPTYPE_UNDO | OPTYPE_INTERNAL, properties: &[] },
    OperatorDef { idname: "ED_OT_lib_id_fake_user_toggle", name: "Toggle Fake User",
        description: "Save this data-block even if it has no users",
        flag: OPTYPE_UNDO | OPTYPE_INTERNAL, properties: &[] },
    OperatorDef { idname: "ED_OT_lib_id_unlink", name: "Unlink Data-Block",
        description: "Remove a usage of a data-block, clearing the assignment",
        flag: OPTYPE_UNDO | OPTYPE_INTERNAL, properties: &[] },
    OperatorDef { idname: "ED_OT_lib_id_override_editable_toggle",
        name: "Toggle Library Override Editable",
        description: "Set if this library override data-block can be edited",
        flag: OPTYPE_UNDO | OPTYPE_INTERNAL, properties: &[] },
    OperatorDef { idname: "ED_OT_flush_edits", name: "Flush Edits",
        description: "Flush edit data from active editing modes",
        flag: OPTYPE_INTERNAL, properties: &[] },
];
pub fn ed_operatortypes_edutils() -> &'static [OperatorDef] { OPERATORS }

#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String, pub editable: bool, pub override_library: bool,
    pub supports_preview: bool, pub has_preview: bool, pub preview_is_custom: bool,
    pub fake_user: bool, pub users: usize, pub override_editable: bool,
    pub linked_assignment: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Context { pub selected_ids: Vec<usize>, pub active_id: Option<usize> }
pub fn ed_operator_single_id_from_context(ctx: &Context) -> Vec<usize> {
    ctx.active_id.into_iter().collect()
}
pub fn ed_operator_get_ids_from_context(ctx: &Context) -> Vec<usize> {
    if !ctx.selected_ids.is_empty() { ctx.selected_ids.clone() }
    else { ed_operator_single_id_from_context(ctx) }
}
pub fn lib_id_preview_editing_poll_ex(id: Option<&Id>) -> Result<(), &'static str> {
    let id = id.ok_or("No data-block selected or active")?;
    if !id.editable { return Err("Cannot edit external library data"); }
    if id.override_library {
        return Err("Cannot edit preview of library override data-block");
    }
    if !id.supports_preview { return Err("Data-block does not support previews"); }
    Ok(())
}
fn batch(ids: &mut [Id], ctx: &Context, mut f: impl FnMut(&mut Id)) -> usize {
    let mut n = 0;
    for i in ed_operator_get_ids_from_context(ctx) {
        if let Some(id) = ids.get_mut(i) {
            if lib_id_preview_editing_poll_ex(Some(id)).is_ok() { f(id); n += 1; }
        }
    }
    n
}
pub fn lib_id_batch_editing_preview_poll(ids: &[Id], ctx: &Context) -> Result<(), &'static str> {
    let indices = ed_operator_get_ids_from_context(ctx);
    if indices.is_empty() { return Err("No data-block selected or active"); }
    let mut first_hint = None;
    for i in indices {
        match lib_id_preview_editing_poll_ex(ids.get(i)) {
            Ok(()) => return Ok(()),
            Err(h) => { if first_hint.is_none() { first_hint = Some(h); } }
        }
    }
    Err(first_hint.unwrap_or("No data-block selected or active"))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
pub fn lib_id_load_custom_preview_exec(id: &mut Id, filepath: &str) -> OperatorStatus {
    if filepath.is_empty() || lib_id_preview_editing_poll_ex(Some(id)).is_err() {
        return OperatorStatus::Cancelled;
    }
    id.has_preview = true; id.preview_is_custom = true;
    OperatorStatus::Finished
}
pub fn lib_id_generate_preview_exec(ids: &mut [Id], ctx: &Context) -> OperatorStatus {
    let n = batch(ids, ctx, |id| { id.has_preview = true; id.preview_is_custom = false; });
    if n > 0 { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}
pub fn lib_id_generate_preview_from_object_exec(
    ids: &mut [Id], ctx: &Context, has_active_object: bool) -> OperatorStatus {
    if !has_active_object { return OperatorStatus::Cancelled; }
    lib_id_generate_preview_exec(ids, ctx)
}
pub fn lib_id_remove_preview_exec(ids: &mut [Id], ctx: &Context) -> OperatorStatus {
    let n = batch(ids, ctx, |id| { id.has_preview = false; id.preview_is_custom = false; });
    if n > 0 { OperatorStatus::Finished } else { OperatorStatus::Cancelled }
}
pub fn lib_id_fake_user_toggle_exec(id: Option<&mut Id>) -> OperatorStatus {
    match id {
        Some(id) => { id.fake_user = !id.fake_user; OperatorStatus::Finished }
        None => OperatorStatus::Cancelled,
    }
}
pub fn lib_id_unlink_exec(id: Option<&mut Id>) -> OperatorStatus {
    match id {
        Some(id) if id.linked_assignment => {
            id.linked_assignment = false;
            id.users = id.users.saturating_sub(1);
            OperatorStatus::Finished
        }
        _ => OperatorStatus::Cancelled,
    }
}
pub fn lib_id_override_editable_toggle_poll(id: Option<&Id>) -> bool {
    matches!(id, Some(i) if i.override_library)
}
pub fn lib_id_override_editable_toggle_exec(id: Option<&mut Id>) -> OperatorStatus {
    match id {
        Some(id) if id.override_library => {
            id.override_editable = !id.override_editable; OperatorStatus::Finished
        }
        _ => OperatorStatus::Cancelled,
    }
}
pub fn ed_flush_edits_exec(flush: impl FnOnce() -> bool) -> OperatorStatus {
    let _ = flush();
    OperatorStatus::Finished
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str) -> Id {
        Id { name: name.into(), editable: true, supports_preview: true,
             linked_assignment: true, users: 1, ..Default::default() }
    }
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 8);
        assert_eq!(OPERATORS[0].idname, "ED_OT_lib_id_load_custom_preview");
        assert!(OPERATORS[1].flag & OPTYPE_REGISTER != 0);
    }
    #[test] fn batch_preview() {
        let mut ids = vec![id("A"), id("B")];
        ids[1].editable = false;
        let ctx = Context { selected_ids: vec![0, 1], active_id: None };
        assert!(lib_id_batch_editing_preview_poll(&ids, &ctx).is_ok());
        assert_eq!(lib_id_generate_preview_exec(&mut ids, &ctx), OperatorStatus::Finished);
        assert!(ids[0].has_preview && !ids[1].has_preview);
        assert_eq!(lib_id_remove_preview_exec(&mut ids, &ctx), OperatorStatus::Finished);
        assert!(!ids[0].has_preview);
    }
    #[test] fn toggles() {
        let mut a = id("A");
        assert_eq!(lib_id_fake_user_toggle_exec(Some(&mut a)), OperatorStatus::Finished);
        assert!(a.fake_user);
        assert_eq!(lib_id_unlink_exec(Some(&mut a)), OperatorStatus::Finished);
        assert_eq!(a.users, 0);
        assert_eq!(lib_id_override_editable_toggle_exec(Some(&mut a)),
                   OperatorStatus::Cancelled);
    }
}
