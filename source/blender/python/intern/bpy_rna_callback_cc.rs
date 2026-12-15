//! Conversion of upstream Blender file `source/blender/python/intern/bpy_rna_callback.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_callback.cc";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); ED/WM draw-callback registration against live screens, GIL/context handling";

use std::collections::BTreeMap;
/// Capsule names guarding handles against misuse/reuse.
pub const RNA_CAPSULE_ID: &str = "RNA_HANDLE";
pub const RNA_CAPSULE_ID_INVALID: &str = "RNA_HANDLE_REMOVED";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionDrawMode { PostPixel, PostView, PreView, Backdrop }
impl RegionDrawMode {
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "POST_PIXEL" => Self::PostPixel, "POST_VIEW" => Self::PostView,
            "PRE_VIEW" => Self::PreView, "BACKDROP" => Self::Backdrop,
            _ => return None,
        })
    }
    pub fn id(self) -> &'static str {
        match self { Self::PostPixel => "POST_PIXEL", Self::PostView => "POST_VIEW",
                     Self::PreView => "PRE_VIEW", Self::Backdrop => "BACKDROP" }
    }
}
pub const REGION_DRAW_MODE_ITEMS: &[(&str, &str)] = &[
    ("POST_PIXEL", "Post Pixel"), ("POST_VIEW", "Post View"),
    ("PRE_VIEW", "Pre View"), ("BACKDROP", "Backdrop"),
];

/// Space struct identifier -> space type id (`rna_Space_refine_reverse`);
/// unknown structs map to SPACE_EMPTY, which callers reject.
pub fn space_refine_reverse(srna: &str) -> &'static str {
    match srna {
        "SpaceView3D" => "SPACE_VIEW3D", "SpaceGraphEditor" => "SPACE_GRAPH",
        "SpaceOutliner" => "SPACE_OUTLINER", "SpaceProperties" => "SPACE_PROPERTIES",
        "SpaceFileBrowser" => "SPACE_FILE", "SpaceImageEditor" => "SPACE_IMAGE",
        "SpaceInfo" => "SPACE_INFO", "SpaceSequenceEditor" => "SPACE_SEQ",
        "SpaceTextEditor" => "SPACE_TEXT", "SpaceDopeSheetEditor" => "SPACE_ACTION",
        "SpaceNLA" => "SPACE_NLA", "SpaceNodeEditor" => "SPACE_NODE",
        "SpaceConsole" => "SPACE_CONSOLE", "SpacePreferences" => "SPACE_USERPREF",
        "SpaceClipEditor" => "SPACE_CLIP", "SpaceSpreadsheet" => "SPACE_SPREADSHEET",
        "SpaceProject" => "SPACE_PROJECT",
        _ => "SPACE_EMPTY",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CallbackKind {
    /// WindowManager.draw_cursor_add(space_type, region_type); defaults ANY.
    Cursor { space_type: String, region_type: String },
    /// Space.draw_handler_add(region_type, draw_type).
    RegionDraw { space_id: String, region_type: String, mode: RegionDrawMode },
}
#[derive(Clone, Debug, PartialEq)]
pub struct CallbackHandle {
    pub id: u64, pub capsule_name: String, pub kind: CallbackKind,
    pub args_kept: bool, // args tuple referenced while callback exists
}

/// Registry stand-in for ED region / WM cursor callback lists.
#[derive(Clone, Debug, Default)]
pub struct CallbackRegistry {
    pub handles: BTreeMap<u64, CallbackHandle>, next_id: u64,
    /// Region types present per space id.
    pub regions: BTreeMap<String, Vec<String>>,
}
impl CallbackRegistry {
    fn activate(&mut self, kind: CallbackKind) -> CallbackHandle {
        self.next_id += 1;
        let handle = CallbackHandle { id: self.next_id,
            capsule_name: RNA_CAPSULE_ID.into(), kind, args_kept: true };
        self.handles.insert(handle.id, handle.clone());
        handle
    }
}

/// `pyrna_callback_classmethod_add`: at least (cls, callback); callback
/// must be callable; dispatch on WindowManager vs Space subclass.
pub fn callback_classmethod_add(reg: &mut CallbackRegistry, arg_count: usize,
                                cls_srna: Option<&str>, is_space_subclass: bool,
                                callable: bool, region_type: Option<&str>,
                                draw_type: Option<&str>, space_type: Option<&str>)
    -> Result<CallbackHandle, String> {
    if arg_count < 2 {
        return Err("handler_add(handler): expected at least 2 args".into());
    }
    let srna = cls_srna.ok_or("handler_add: not an RNA struct")?;
    if !callable { return Err("first argument isn't callable".into()); }
    if srna == "WindowManager" {
        Ok(reg.activate(CallbackKind::Cursor {
            space_type: space_type.unwrap_or("SPACE_TYPE_ANY").into(),
            region_type: region_type.unwrap_or("RGN_TYPE_ANY").into(),
        }))
    } else if is_space_subclass {
        let space_id = space_refine_reverse(srna);
        if space_id == "SPACE_EMPTY" {
            return Err(format!("unknown space type '{srna:.200}'"));
        }
        let region = region_type.ok_or("Space.draw_handler_add: region_type required")?;
        let known = reg.regions.get(space_id).map(|v| v.iter().any(|r| r == region))
            .unwrap_or(false);
        if !known { return Err(format!("region type '{region}' not in space")); }
        let mode = draw_type.and_then(RegionDrawMode::from_id)
            .ok_or("Space.draw_handler_add: invalid draw_type")?;
        Ok(reg.activate(CallbackKind::RegionDraw {
            space_id: space_id.into(), region_type: region.into(), mode }))
    } else {
        Err("callback_add(): type does not support callbacks".into())
    }
}

/// `pyrna_callback_classmethod_remove`: capsule must still be valid;
/// removal invalidates it against reuse. Returns whether the underlying
/// handle was still registered (false = already freed with screen data,
/// in which case args were already released upstream).
pub fn callback_classmethod_remove(reg: &mut CallbackRegistry, arg_count: usize,
                                   cls_srna: Option<&str>, is_space_subclass: bool,
                                   handle: &mut CallbackHandle,
                                   region_type: Option<&str>) -> Result<bool, String> {
    if arg_count < 2 {
        return Err("callback_remove(handler): expected at least 2 args".into());
    }
    let srna = cls_srna.ok_or("callback_remove: not an RNA struct")?;
    if handle.capsule_name != RNA_CAPSULE_ID {
        return Err("callback_remove(handler): null handler given, invalid or already removed".into());
    }
    if srna == "WindowManager" {
        // draw_cursor_remove(cls, handler)
    } else if is_space_subclass {
        let space_id = space_refine_reverse(srna);
        if space_id == "SPACE_EMPTY" {
            return Err(format!("Space.draw_handler_remove: unknown space type '{srna:.200}'"));
        }
        let region = region_type.ok_or("Space.draw_handler_remove: region_type required")?;
        let known = reg.regions.get(space_id).map(|v| v.iter().any(|r| r == region))
            .unwrap_or(false);
        if !known {
            return Err(format!("Space.draw_handler_remove: region type '{region}' not in space"));
        }
    } else {
        return Err("callback_remove(): type does not support callbacks".into());
    }
    let removed = reg.handles.remove(&handle.id).is_some();
    if removed { handle.args_kept = false; }
    handle.capsule_name = RNA_CAPSULE_ID_INVALID.into();
    Ok(removed)
}

/// Cursor draw: callback args gain a trailing (x, y) tuple
/// (`cb_wm_cursor_draw` + `PyC_Tuple_CopySized`).
pub fn cursor_draw_args<T: Clone>(args: &[T], xy: (i32, i32)) -> Vec<CursorArg<T>> {
    let mut out: Vec<CursorArg<T>> = args.iter().cloned().map(CursorArg::Value).collect();
    out.push(CursorArg::Xy(xy));
    out
}
#[derive(Clone, Debug, PartialEq)]
pub enum CursorArg<T> { Value(T), Xy((i32, i32)) }

/// `BPY_callback_screen_free` / `BPY_callback_wm_free`: drop every handle
/// of the matching kind, releasing kept args.
pub fn callback_screen_free(reg: &mut CallbackRegistry) {
    reg.handles.retain(|_, h| !matches!(h.kind, CallbackKind::RegionDraw { .. }));
}
pub fn callback_wm_free(reg: &mut CallbackRegistry) {
    reg.handles.retain(|_, h| !matches!(h.kind, CallbackKind::Cursor { .. }));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reg() -> CallbackRegistry {
        let mut r = CallbackRegistry::default();
        r.regions.insert("SPACE_VIEW3D".into(), vec!["WINDOW".into()]); r
    }
    #[test] fn space_mapping() {
        assert_eq!(space_refine_reverse("SpaceView3D"), "SPACE_VIEW3D");
        assert_eq!(space_refine_reverse("Object"), "SPACE_EMPTY");
        assert_eq!(RegionDrawMode::from_id("POST_VIEW"), Some(RegionDrawMode::PostView));
    }
    #[test] fn add_remove_region_handler() {
        let mut r = reg();
        let mut h = callback_classmethod_add(&mut r, 5, Some("SpaceView3D"), true, true,
                                             Some("WINDOW"), Some("POST_PIXEL"), None).unwrap();
        assert_eq!(h.capsule_name, "RNA_HANDLE");
        assert!(callback_classmethod_remove(&mut r, 3, Some("SpaceView3D"), true,
                                            &mut h, Some("WINDOW")).unwrap());
        assert_eq!(h.capsule_name, "RNA_HANDLE_REMOVED");
        // reuse is rejected
        assert!(callback_classmethod_remove(&mut r, 3, Some("SpaceView3D"), true,
                                            &mut h, Some("WINDOW")).is_err());
    }
    #[test] fn cursor_defaults_and_args() {
        let mut r = reg();
        let h = callback_classmethod_add(&mut r, 3, Some("WindowManager"), false, true,
                                         None, None, None).unwrap();
        assert!(matches!(h.kind, CallbackKind::Cursor { ref space_type, .. }
                         if space_type == "SPACE_TYPE_ANY"));
        assert_eq!(cursor_draw_args(&[1, 2], (10, 20)),
                   vec![CursorArg::Value(1), CursorArg::Value(2), CursorArg::Xy((10, 20))]);
        callback_wm_free(&mut r);
        assert!(r.handles.is_empty());
    }
    #[test] fn unsupported_and_bad_region() {
        let mut r = reg();
        assert!(callback_classmethod_add(&mut r, 3, Some("Object"), false, true,
                                         None, None, None).is_err());
        assert!(callback_classmethod_add(&mut r, 5, Some("SpaceView3D"), true, true,
                                         Some("HEADER"), Some("POST_PIXEL"), None).is_err());
        assert!(callback_classmethod_add(&mut r, 1, Some("WindowManager"), false, true,
                                         None, None, None).is_err());
    }
}
