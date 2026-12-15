//! Rust equivalent of upstream `source/blender/editors/util/ed_util.cc`.
//! Stand-in types model Main/objects/spaces; mode-entry side effects are
//! recorded as decisions instead of calling the real editors.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/ed_util.cc";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written-partial: real mode entry/exit, depsgraph tagging, popup UI and packed-file comparison replaced by stand-in state and menu model";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode { Object, Edit, Pose, Sculpt, VertexPaint, WeightPaint, TexturePaint, Other }
#[derive(Clone, Debug)]
pub struct Object {
    pub name: String, pub kind: String, pub mode: ObjectMode,
    pub has_mode_data: bool, pub editable: bool, pub data_editable: bool,
    pub in_scene: bool, pub hidden_viewport: bool,
    pub sculpt_needs_flush: bool, pub sculpt_stroke_active: bool,
    pub edit_needs_flush: Option<bool>, pub flushed_count: usize,
}
impl Object {
    pub fn new(name: &str, kind: &str, mode: ObjectMode) -> Self {
        Self { name: name.into(), kind: kind.into(), mode, has_mode_data: false,
               editable: true, data_editable: true, in_scene: true, hidden_viewport: false,
               sculpt_needs_flush: false, sculpt_stroke_active: false,
               edit_needs_flush: None, flushed_count: 0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub objects: Vec<Object>,
    pub animation_playing: bool,
    pub local_view_maybe_empty: bool,
    pub undo_stack_present: bool,
    pub memfile_undo_flush_needed: bool,
    pub mirror_tables_cleared: bool,
}
/// Undo restore: stop playback, flag local views for emptiness check.
pub fn ed_editors_init_for_undo(main: &mut Main, active_texture_paint: bool) -> bool {
    main.animation_playing = false;
    main.local_view_maybe_empty = true;
    active_texture_paint
}
/// Decide, per object, whether its saved mode can be re-entered on load.
/// Mirrors upstream ordering: object mode / existing mode data skip,
/// type mismatch or non-editable forces object mode, pose is lenient,
/// other modes need scene visibility.
pub fn ed_editors_init(main: &mut Main, active: Option<usize>) -> Vec<(String, ObjectMode)> {
    let active_kind = active.and_then(|i| main.objects.get(i)).map(|o| o.kind.clone());
    let mut entered = Vec::new();
    for (i, ob) in main.objects.iter_mut().enumerate() {
        let mode = ob.mode;
        if mode == ObjectMode::Object || ob.has_mode_data { continue; }
        ob.mode = ObjectMode::Object;
        if active_kind.as_deref() != Some(ob.kind.as_str()) { continue; }
        if !ob.editable || !ob.data_editable { continue; }
        if mode == ObjectMode::Pose {
            ob.mode = mode; ob.has_mode_data = true;
            entered.push((ob.name.clone(), mode)); continue;
        }
        if !ob.in_scene || ob.hidden_viewport { continue; }
        let sculpt_like = matches!(mode, ObjectMode::Sculpt | ObjectMode::VertexPaint
            | ObjectMode::WeightPaint | ObjectMode::TexturePaint);
        if sculpt_like && active != Some(i) {
            // Non-active sculpt-session objects only get their data created.
            ob.mode = mode; ob.has_mode_data = true;
            entered.push((ob.name.clone(), mode)); continue;
        }
        ob.mode = mode; ob.has_mode_data = true;
        entered.push((ob.name.clone(), mode));
    }
    entered
}
pub fn ed_editors_exit(main: &mut Main, do_undo_system: bool) {
    if do_undo_system { main.undo_stack_present = false; }
    for ob in &mut main.objects {
        if ob.mode == ObjectMode::Edit { ob.has_mode_data = false; }
    }
    main.mirror_tables_cleared = true;
}
pub fn ed_editors_flush_edits_for_object_ex(ob: &mut Object, check_needs_flush: bool) -> bool {
    match ob.mode {
        ObjectMode::Sculpt => {
            if ob.sculpt_stroke_active { return false; }
            if check_needs_flush && !ob.sculpt_needs_flush { return false; }
            ob.sculpt_needs_flush = false; ob.flushed_count += 1; true
        }
        ObjectMode::Edit => {
            if let Some(needs) = ob.edit_needs_flush {
                if check_needs_flush && !needs { return false; }
                ob.edit_needs_flush = Some(false);
            }
            ob.flushed_count += 1; true
        }
        _ => false,
    }
}
pub fn ed_editors_flush_edits_for_object(ob: &mut Object) -> bool {
    ed_editors_flush_edits_for_object_ex(ob, false)
}
pub fn ed_editors_flush_edits_ex(main: &mut Main, check_needs_flush: bool) -> bool {
    let mut any = false;
    for ob in &mut main.objects {
        any |= ed_editors_flush_edits_for_object_ex(ob, check_needs_flush);
    }
    main.memfile_undo_flush_needed = false;
    any
}
pub fn ed_editors_flush_edits(main: &mut Main) -> bool { ed_editors_flush_edits_ex(main, false) }

/// Snap `val` to the keyboard grid: fac1 plain, fac2 ctrl, fac3 ctrl+shift.
pub fn apply_keyb_grid(shift: bool, ctrl: bool, val: &mut f32,
                       fac1: f32, fac2: f32, fac3: f32, invert: bool) {
    let ctrl = if invert { !ctrl } else { ctrl };
    let fac = if ctrl && shift { fac3 } else if ctrl { fac2 } else { fac1 };
    if fac != 0.0 { *val = fac * (*val / fac + 0.5).floor(); }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackedCompare { NoFile, Equal, Differs }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpackMethod { Remove, WriteLocal, UseLocal, WriteOriginal, UseOriginal }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnpackMenuItem { pub label: String, pub method: UnpackMethod, pub id: String }
fn push_compare(items: &mut Vec<UnpackMenuItem>, path: &str, cmp: PackedCompare,
                write: UnpackMethod, use_: UnpackMethod, id: &str) {
    match cmp {
        PackedCompare::NoFile => items.push(UnpackMenuItem {
            label: format!("Create {path}"), method: write, id: id.into() }),
        PackedCompare::Equal => items.push(UnpackMenuItem {
            label: format!("Use {path} (identical)"), method: use_, id: id.into() }),
        PackedCompare::Differs => {
            items.push(UnpackMenuItem {
                label: format!("Use {path} (differs)"), method: use_, id: id.into() });
            items.push(UnpackMenuItem {
                label: format!("Overwrite {path}"), method: write, id: id.into() });
        }
    }
}
pub fn unpack_menu(id_name: &str, abs_name: &str, local_name: Option<&str>,
                   local_cmp: PackedCompare, orig_cmp: PackedCompare) -> Vec<UnpackMenuItem> {
    let mut items = vec![UnpackMenuItem {
        label: "Remove Pack".into(), method: UnpackMethod::Remove, id: id_name.into() }];
    if let Some(local) = local_name {
        if local != abs_name {
            push_compare(&mut items, local, local_cmp,
                         UnpackMethod::WriteLocal, UnpackMethod::UseLocal, id_name);
        }
    }
    push_compare(&mut items, abs_name, orig_cmp,
                 UnpackMethod::WriteOriginal, UnpackMethod::UseOriginal, id_name);
    items
}
#[derive(Clone, Debug, Default)]
pub struct SpaceData { pub space_type: String, pub id_refs: Vec<Option<u64>> }
pub fn ed_spacedata_id_remap(sl: &mut SpaceData, mappings: &[(u64, Option<u64>)]) {
    for r in &mut sl.id_refs {
        if let Some(id) = *r {
            if let Some((_, new)) = mappings.iter().find(|(old, _)| *old == id) { *r = *new; }
        }
    }
}
pub fn ed_spacedata_id_remap_single(sl: &mut SpaceData, old_id: u64, new_id: Option<u64>) {
    ed_spacedata_id_remap(sl, &[(old_id, new_id)]);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flush_rules() {
        let mut ob = Object::new("Cube", "MESH", ObjectMode::Edit);
        ob.edit_needs_flush = Some(false);
        assert!(!ed_editors_flush_edits_for_object_ex(&mut ob, true));
        assert!(ed_editors_flush_edits_for_object(&mut ob));
        let mut sc = Object::new("S", "MESH", ObjectMode::Sculpt);
        sc.sculpt_stroke_active = true;
        assert!(!ed_editors_flush_edits_for_object(&mut sc));
    }
    #[test] fn grid() {
        let mut v = 1.3; apply_keyb_grid(false, false, &mut v, 1.0, 0.1, 0.01, false);
        assert_eq!(v, 1.0);
        let mut v = 1.26; apply_keyb_grid(false, true, &mut v, 1.0, 0.1, 0.01, false);
        assert!((v - 1.3).abs() < 1e-6);
    }
    #[test] fn init_and_unpack_and_remap() {
        let mut main = Main { objects: vec![
            Object::new("A", "MESH", ObjectMode::Edit),
            Object::new("B", "CURVE", ObjectMode::Edit)], ..Default::default() };
        let entered = ed_editors_init(&mut main, Some(0));
        assert_eq!(entered.len(), 1);
        assert_eq!(main.objects[1].mode, ObjectMode::Object);
        let menu = unpack_menu("img", "/tmp/a.png", Some("//textures/a.png"),
                               PackedCompare::Differs, PackedCompare::NoFile);
        assert_eq!(menu.len(), 4);
        assert_eq!(menu[0].method, UnpackMethod::Remove);
        let mut sl = SpaceData { space_type: "IMAGE".into(), id_refs: vec![Some(1), Some(2)] };
        ed_spacedata_id_remap_single(&mut sl, 1, None);
        assert_eq!(sl.id_refs, vec![None, Some(2)]);
    }
}
