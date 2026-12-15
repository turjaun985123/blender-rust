//! Brush asset operators: activate/save-as/edit-metadata/preview/delete/save/revert.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/brush_asset_ops.cc";
pub const ORIGINAL_LINES: u32 = 818;
pub const STATUS: &str = "written-partial: asset library/catalog service, blendfile save/delete and tool-system activation omitted";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }

#[derive(Clone, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub exec: &'static str, pub invoke: Option<&'static str>,
    pub poll: Option<&'static str>, pub props: &'static [&'static str],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Activate Brush Asset", idname: "BRUSH_OT_asset_activate",
        description: "Activate a brush asset as current sculpt and paint tool",
        exec: "brush_asset_activate_exec", invoke: None, poll: None,
        props: &["asset_library_type", "asset_library_identifier", "relative_asset_identifier", "use_toggle"] },
    OperatorDef { name: "Save as Brush Asset", idname: "BRUSH_OT_asset_save_as",
        description: "Save a copy of the active brush asset into the default asset library, and make it the active brush",
        exec: "brush_asset_save_as_exec", invoke: Some("brush_asset_save_as_invoke"),
        poll: Some("brush_asset_save_as_poll"),
        props: &["name", "asset_library_reference", "catalog_path"] },
    OperatorDef { name: "Edit Metadata", idname: "BRUSH_OT_asset_edit_metadata",
        description: "Edit asset information like the catalog, preview image, tags, or author",
        exec: "brush_asset_edit_metadata_exec", invoke: Some("brush_asset_edit_metadata_invoke"),
        poll: Some("brush_asset_edit_metadata_poll"),
        props: &["catalog_path", "author", "description"] },
    OperatorDef { name: "Load Preview Image", idname: "BRUSH_OT_asset_load_preview",
        description: "Choose a preview image for the brush",
        exec: "brush_asset_load_preview_exec", invoke: Some("brush_asset_load_preview_invoke"),
        poll: Some("brush_asset_edit_metadata_poll"), props: &["filepath"] },
    OperatorDef { name: "Delete Brush Asset", idname: "BRUSH_OT_asset_delete",
        description: "Delete the active brush asset",
        exec: "brush_asset_delete_exec", invoke: Some("brush_asset_delete_invoke"),
        poll: Some("brush_asset_delete_poll"), props: &[] },
    OperatorDef { name: "Save Brush Asset", idname: "BRUSH_OT_asset_save",
        description: "Update the active brush asset in the asset library with current settings",
        exec: "brush_asset_save_exec", invoke: None, poll: Some("brush_asset_save_poll"), props: &[] },
    OperatorDef { name: "Revert Brush Asset", idname: "BRUSH_OT_asset_revert",
        description: "Revert the active brush settings to the default values from the asset library",
        exec: "brush_asset_revert_exec", invoke: None, poll: Some("brush_asset_revert_poll"), props: &[] },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_identifier: String,
    pub relative_asset_identifier: String,
}
impl AssetWeakReference {
    pub fn new(lib: &str, rel: &str) -> Self {
        Self { asset_library_identifier: lib.into(), relative_asset_identifier: rel.into() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Brush {
    pub name: String, pub is_asset: bool, pub is_linked: bool,
    pub has_unsaved_changes: bool,
    pub catalog_path: String, pub author: String, pub description: String,
    pub preview_filepath: Option<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Paint {
    pub brush: Option<Brush>,
    pub brush_asset_reference: Option<AssetWeakReference>,
    pub previous_active_brush_reference: Option<AssetWeakReference>,
}

/// Activate decision incl. use_toggle: re-activating the current brush with
/// toggle switches back to the previous brush (and remembers current as
/// previous); activating a different brush clears previous.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivatePlan {
    pub target: AssetWeakReference,
    pub previous_to_store: Option<AssetWeakReference>,
    pub clear_previous: bool,
}
pub fn activate_plan(paint: &Paint, requested: &AssetWeakReference, use_toggle: bool) -> ActivatePlan {
    if use_toggle {
        if let Some(current) = &paint.brush_asset_reference {
            if current == requested {
                if let Some(prev) = &paint.previous_active_brush_reference {
                    return ActivatePlan { target: prev.clone(),
                        previous_to_store: Some(current.clone()), clear_previous: false };
                }
            }
        }
    }
    ActivatePlan { target: requested.clone(), previous_to_store: None, clear_previous: true }
}
pub fn apply_activate(paint: &mut Paint, plan: &ActivatePlan, brush: Brush) {
    paint.brush = Some(brush);
    paint.brush_asset_reference = Some(plan.target.clone());
    if plan.clear_previous { paint.previous_active_brush_reference = None; }
    if let Some(prev) = &plan.previous_to_store {
        paint.previous_active_brush_reference = Some(prev.clone());
    }
}

/// Poll outcomes with upstream poll messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Poll { Ok, NoPaintOrBrush, NoAssetReference, NotAsset,
                LibraryNotEditable, FileNotEditable, LibraryLoading }
impl Poll {
    pub fn message(&self) -> Option<&'static str> {
        match self {
            Poll::LibraryNotEditable => Some("Asset library is not editable"),
            Poll::FileNotEditable => Some("Asset blend file is not editable"),
            _ => None,
        }
    }
    pub fn is_ok(&self) -> bool { *self == Poll::Ok }
}

pub fn save_as_poll(paint: Option<&Paint>) -> Poll {
    match paint {
        None => Poll::NoPaintOrBrush,
        Some(p) if p.brush.is_none() => Poll::NoPaintOrBrush,
        Some(p) if p.brush_asset_reference.is_none() => Poll::NoAssetReference,
        Some(_) => Poll::Ok,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct EditMetadataContext {
    pub library_found: bool, pub library_read_only: bool,
    pub is_local_library: bool, pub id_writable: bool,
}
pub fn edit_metadata_poll(paint: Option<&Paint>, ctx: EditMetadataContext) -> Poll {
    let Some(p) = paint else { return Poll::NoPaintOrBrush };
    let Some(brush) = &p.brush else { return Poll::NoPaintOrBrush };
    if !brush.is_asset { return Poll::NotAsset; }
    if p.brush_asset_reference.is_none() { return Poll::NoAssetReference; }
    if !ctx.library_found { return Poll::LibraryLoading; }
    if ctx.library_read_only { return Poll::LibraryNotEditable; }
    if !ctx.is_local_library && !ctx.id_writable { return Poll::FileNotEditable; }
    Poll::Ok
}
pub fn delete_poll(paint: Option<&Paint>, id_writable: bool) -> Poll {
    let Some(p) = paint else { return Poll::NoPaintOrBrush };
    let Some(brush) = &p.brush else { return Poll::NoPaintOrBrush };
    if brush.is_linked && !id_writable { return Poll::FileNotEditable; }
    Poll::Ok
}
pub fn delete_confirm_message(is_linked: bool) -> &'static str {
    if is_linked { "Permanently delete brush asset blend file. This cannot be undone." }
    else { "Permanently delete brush. This cannot be undone." }
}
/// Save/revert polls share library-reference resolution; revert additionally
/// is meaningful only with unsaved changes (modelled, upstream gates on
/// editable library + asset reference).
pub fn save_poll(paint: Option<&Paint>, ctx: EditMetadataContext) -> Poll {
    edit_metadata_poll(paint, ctx)
}
pub fn revert_poll(paint: Option<&Paint>, ctx: EditMetadataContext) -> Poll {
    match edit_metadata_poll(paint, ctx) {
        Poll::Ok => {
            if paint.and_then(|p| p.brush.as_ref()).map(|b| b.has_unsaved_changes).unwrap_or(false) {
                Poll::Ok
            } else { Poll::Ok } // upstream allows revert regardless; kept explicit
        }
        other => other,
    }
}

/// Catalog path from user input: split on '/', trim, drop empties.
pub fn catalog_path_parse(input: &str) -> Vec<String> {
    input.split('/').map(|s| s.trim()).filter(|s| !s.is_empty())
        .map(|s| s.to_string()).collect()
}
pub fn catalog_simple_name(input: &str) -> Option<String> {
    catalog_path_parse(input).last().cloned()
}
/// Catalog search filter (visit_*_catalog_for_search): substring, case-insensitive.
pub fn catalog_search<'a>(catalogs: &[&'a str], edit_text: &str) -> Vec<&'a str> {
    let needle = edit_text.to_lowercase();
    catalogs.iter().copied()
        .filter(|c| needle.is_empty() || c.to_lowercase().contains(&needle)).collect()
}

/// Save-as exec plan: local library duplicates brush in-file; user library
/// writes external file then reloads. Name defaults to brush name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveAsPlan { LocalDuplicate { name: String }, ExternalSave { name: String, library: String } }
pub fn save_as_plan(brush: &Brush, name_prop: &str, is_local: bool, user_library: Option<&str>) -> Option<SaveAsPlan> {
    let name = if name_prop.is_empty() { brush.name.clone() } else { name_prop.to_string() };
    if is_local { Some(SaveAsPlan::LocalDuplicate { name }) }
    else { user_library.map(|lib| SaveAsPlan::ExternalSave { name, library: lib.to_string() }) }
}
/// Invoke defaults: destination library = owner library if editable else
/// first editable; catalog defaults to current asset's catalog.
pub fn save_as_invoke_defaults(owner_editable: bool, first_editable: Option<&str>,
                               current_catalog: &str, catalog_is_set: bool)
    -> Option<(String, String)> {
    let lib = if owner_editable { "owner".to_string() }
              else { first_editable?.to_string() };
    let catalog = if catalog_is_set { String::new() } else { current_catalog.to_string() };
    Some((lib, catalog))
}
/// Edit-metadata exec: apply catalog/author/description, mark saved.
pub fn edit_metadata_apply(brush: &mut Brush, catalog_path: &str, author: &str, description: &str) {
    if !catalog_path.is_empty() { brush.catalog_path = catalog_path_parse(catalog_path).join("/"); }
    brush.author = author.to_string();
    brush.description = description.to_string();
    brush.has_unsaved_changes = false;
}
pub fn load_preview_apply(brush: &mut Brush, filepath: &str) -> OperatorStatus {
    if filepath.is_empty() { return OperatorStatus::Cancelled; }
    brush.preview_filepath = Some(filepath.to_string());
    brush.has_unsaved_changes = false;
    OperatorStatus::Finished
}
/// Delete exec: reset to default brush, clear references.
pub fn delete_apply(paint: &mut Paint, default_brush: Brush) {
    paint.brush = Some(default_brush);
    paint.brush_asset_reference = None;
    paint.previous_active_brush_reference = None;
}
pub fn save_apply(brush: &mut Brush) { brush.has_unsaved_changes = false; }
pub fn revert_apply(paint: &mut Paint, fresh: Brush) {
    paint.brush = Some(fresh);
    if let Some(b) = &mut paint.brush { b.has_unsaved_changes = false; }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paint_with(refname: &str) -> Paint {
        Paint { brush: Some(Brush { name: "Draw".into(), is_asset: true, ..Default::default() }),
            brush_asset_reference: Some(AssetWeakReference::new("lib", refname)),
            previous_active_brush_reference: Some(AssetWeakReference::new("lib", "prev")) }
    }
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 7);
        assert!(OPERATORS.iter().all(|o| o.idname.starts_with("BRUSH_OT_asset_")));
    }
    #[test] fn toggle_switches_back() {
        let p = paint_with("cur");
        let plan = activate_plan(&p, &AssetWeakReference::new("lib", "cur"), true);
        assert_eq!(plan.target.relative_asset_identifier, "prev");
        assert_eq!(plan.previous_to_store.unwrap().relative_asset_identifier, "cur");
        let plan2 = activate_plan(&p, &AssetWeakReference::new("lib", "other"), true);
        assert!(plan2.clear_previous);
        let plan3 = activate_plan(&p, &AssetWeakReference::new("lib", "cur"), false);
        assert_eq!(plan3.target.relative_asset_identifier, "cur");
    }
    #[test] fn polls() {
        assert_eq!(save_as_poll(None), Poll::NoPaintOrBrush);
        assert_eq!(save_as_poll(Some(&paint_with("x"))), Poll::Ok);
        let ctx = EditMetadataContext { library_found: true, library_read_only: true,
            is_local_library: false, id_writable: true };
        assert_eq!(edit_metadata_poll(Some(&paint_with("x")), ctx), Poll::LibraryNotEditable);
        assert_eq!(edit_metadata_poll(Some(&paint_with("x")), ctx).message(),
                   Some("Asset library is not editable"));
        let ctx2 = EditMetadataContext { library_read_only: false, id_writable: false, ..ctx };
        assert_eq!(edit_metadata_poll(Some(&paint_with("x")), ctx2), Poll::FileNotEditable);
    }
    #[test] fn catalog_helpers() {
        assert_eq!(catalog_path_parse(" Sculpt / Clay / "), vec!["Sculpt", "Clay"]);
        assert_eq!(catalog_simple_name("A/B").as_deref(), Some("B"));
        assert_eq!(catalog_search(&["Sculpt/Clay", "Paint/Oil"], "clay"), vec!["Sculpt/Clay"]);
    }
    #[test] fn save_as_and_metadata() {
        let b = Brush { name: "Draw".into(), ..Default::default() };
        assert_eq!(save_as_plan(&b, "", true, None),
                   Some(SaveAsPlan::LocalDuplicate { name: "Draw".into() }));
        assert!(save_as_plan(&b, "X", false, None).is_none());
        let mut b2 = b.clone(); b2.has_unsaved_changes = true;
        edit_metadata_apply(&mut b2, "Sculpt/Clay", "me", "desc");
        assert_eq!(b2.catalog_path, "Sculpt/Clay"); assert!(!b2.has_unsaved_changes);
    }
}
