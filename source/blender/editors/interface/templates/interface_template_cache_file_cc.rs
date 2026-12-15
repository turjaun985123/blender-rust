//! Cache-file template: velocity/time settings, layer list and the
//! main template layout decisions over stand-in RNA/layout types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_cache_file.cc";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written-partial: RNA property resolution, uiList drawing";

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    Prop {
        name: String,
        label: Option<String>,
        icon_only: bool,
        no_bg: bool,
        active: bool,
    },
    Op {
        idname: String,
        label: String,
        icon: String,
        /// Operator property assignments, e.g. direction for move.
        props: Vec<(String, i32)>,
    },
    Separator(f32),
    UiList {
        list_id: String,
        list_idname: String,
        dataptr_prop: String,
        active_prop: String,
        rows: i32,
        maxrows: i32,
    },
    Decorator {
        prop: String,
        index: i32,
    },
    Label(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    pub items: Vec<LayoutItem>,
    pub context_ptrs: Vec<String>,
    pub use_property_split: bool,
}
impl Layout {
    fn prop(&mut self, name: &str) {
        self.items.push(LayoutItem::Prop {
            name: name.into(),
            label: None,
            icon_only: false,
            no_bg: false,
            active: true,
        });
    }
    fn prop_active(&mut self, name: &str, label: Option<&str>, active: bool) {
        self.items.push(LayoutItem::Prop {
            name: name.into(),
            label: label.map(|s| s.to_string()),
            icon_only: false,
            no_bg: false,
            active,
        });
    }
    fn op(&mut self, idname: &str, icon: &str) {
        self.items.push(LayoutItem::Op {
            idname: idname.into(),
            label: String::new(),
            icon: icon.into(),
            props: vec![],
        });
    }
}

/// Stand-in CacheFile RNA pointer + data.
#[derive(Clone, Debug, Default)]
pub struct CacheFilePtr {
    pub is_null: bool,
    pub is_sequence: bool,
    pub override_frame: bool,
    pub layer_count: usize,
    pub filepath: String,
}

/// `template_cache_file_velocity`.
pub fn template_cache_file_velocity(layout: &mut Layout, file: &CacheFilePtr) {
    if file.is_null {
        return;
    }
    layout.context_ptrs.push("edit_cachefile".into());
    layout.prop("velocity_name");
    layout.prop("velocity_unit");
}

/// `template_cache_file_time_settings`.
pub fn template_cache_file_time_settings(layout: &mut Layout, file: &CacheFilePtr) {
    if file.is_null {
        return;
    }
    layout.context_ptrs.push("edit_cachefile".into());
    layout.prop("is_sequence");
    // "Override Frame" row: toggle, frame field active only when
    // overriding, plus its decorator.
    layout.items.push(LayoutItem::Label("Override Frame".into()));
    layout.prop_active("override_frame", Some(""), true);
    layout.prop_active("frame", Some(""), file.override_frame);
    layout.items.push(LayoutItem::Decorator {
        prop: "frame".into(),
        index: 0,
    });
    // Frame offset only applies to non-sequence files.
    layout.prop_active("frame_offset", None, !file.is_sequence);
}

/// `cache_file_layer_item` row contents.
pub fn cache_file_layer_item(layout: &mut Layout) {
    for name in ["hide_layer", "filepath"] {
        layout.items.push(LayoutItem::Prop {
            name: name.into(),
            label: Some(String::new()),
            icon_only: false,
            no_bg: true,
            active: true,
        });
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UiListType {
    pub idname: String,
    pub draw_item: fn(&mut Layout),
}
/// `UI_UL_cache_file_layers` registration.
pub fn ui_ul_cache_file_layers() -> UiListType {
    UiListType {
        idname: "UI_UL_cache_file_layers".into(),
        draw_item: cache_file_layer_item,
    }
}

/// `template_uilist_flags` (layer list + add/remove/move buttons).
pub fn template_uilist_flags(layout: &mut Layout, file: &CacheFilePtr) {
    if file.is_null {
        return;
    }
    layout.context_ptrs.push("edit_cachefile".into());
    layout.items.push(LayoutItem::UiList {
        list_id: "UI_UL_cache_file_layers".into(),
        list_idname: "cache_file_layers".into(),
        dataptr_prop: "layers".into(),
        active_prop: "active_index".into(),
        rows: 1,
        maxrows: 5,
    });
    layout.op("cachefile.layer_add", "ADD");
    layout.op("cachefile.layer_remove", "REMOVE");
    if file.layer_count > 1 {
        layout.items.push(LayoutItem::Separator(1.0));
        layout.op("cachefile.layer_move", "TRIA_UP");
        layout.op("cachefile.layer_move", "TRIA_DOWN");
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Pointer,
    String,
    Bool,
    Other,
}
#[derive(Clone, Debug)]
pub struct PointerProp {
    pub struct_name: String,
    pub prop_name: String,
    pub kind: Option<PropKind>,
    pub target: CacheFilePtr,
}

/// `template_cache_file_pointer`: resolve + type-check, with the
/// upstream printf diagnostics returned as errors.
pub fn template_cache_file_pointer(prop: &PointerProp) -> Result<CacheFilePtr, String> {
    match prop.kind {
        None => Err(format!(
            "template_cache_file_pointer: property not found: {}.{}",
            prop.struct_name, prop.prop_name
        )),
        Some(PropKind::Pointer) => Ok(prop.target.clone()),
        Some(_) => Err(format!(
            "template_cache_file_pointer: expected pointer property for {}.{}",
            prop.struct_name, prop.prop_name
        )),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertiesContext {
    Constraint,
    Modifier,
    Other,
}

/// `template_cache_file`.
pub fn template_cache_file(
    layout: &mut Layout,
    ptr_is_null: bool,
    prop: &PointerProp,
    context: PropertiesContext,
) -> Result<(), String> {
    if ptr_is_null {
        return Ok(());
    }
    let file = template_cache_file_pointer(prop)?;
    layout.context_ptrs.push("edit_cachefile".into());
    // template_id with the open operator.
    layout.items.push(LayoutItem::Op {
        idname: "CACHEFILE_OT_open".into(),
        label: String::new(),
        icon: String::new(),
        props: vec![],
    });
    if file.is_null {
        return Ok(());
    }
    layout.use_property_split = true;
    layout.prop("filepath");
    layout.op("cachefile.reload", "FILE_REFRESH");
    if context == PropertiesContext::Constraint {
        layout.prop_active("scale", Some("Manual Scale"), true);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn file() -> CacheFilePtr {
        CacheFilePtr {
            is_null: false,
            is_sequence: true,
            override_frame: false,
            layer_count: 3,
            filepath: "sim.abc".into(),
        }
    }
    #[test]
    fn velocity_and_null_gate() {
        let mut layout = Layout::default();
        template_cache_file_velocity(&mut layout, &file());
        assert_eq!(layout.items.len(), 2);
        let mut layout = Layout::default();
        template_cache_file_velocity(
            &mut layout,
            &CacheFilePtr {
                is_null: true,
                ..Default::default()
            },
        );
        assert!(layout.items.is_empty());
    }
    #[test]
    fn time_settings_active_states() {
        let mut layout = Layout::default();
        template_cache_file_time_settings(&mut layout, &file());
        let frame = layout.items.iter().find_map(|i| match i {
            LayoutItem::Prop { name, active, .. } if name == "frame" => Some(*active),
            _ => None,
        });
        assert_eq!(frame, Some(false)); // override off
        let offset = layout.items.iter().find_map(|i| match i {
            LayoutItem::Prop { name, active, .. } if name == "frame_offset" => Some(*active),
            _ => None,
        });
        assert_eq!(offset, Some(false)); // is_sequence
    }
    #[test]
    fn move_buttons_only_with_multiple_layers() {
        let mut layout = Layout::default();
        template_uilist_flags(&mut layout, &file());
        assert!(layout.items.iter().any(|i| matches!(i, LayoutItem::Op { idname, .. } if idname == "cachefile.layer_move")));
        let mut one = file();
        one.layer_count = 1;
        let mut layout = Layout::default();
        template_uilist_flags(&mut layout, &one);
        assert!(!layout.items.iter().any(|i| matches!(i, LayoutItem::Op { idname, .. } if idname == "cachefile.layer_move")));
    }
    #[test]
    fn pointer_type_check() {
        let prop = PointerProp {
            struct_name: "MeshSequenceCacheModifier".into(),
            prop_name: "cache_file".into(),
            kind: Some(PropKind::String),
            target: file(),
        };
        assert!(template_cache_file_pointer(&prop).is_err());
        let prop = PointerProp {
            kind: None,
            ..prop.clone()
        };
        assert!(template_cache_file_pointer(&prop)
            .unwrap_err()
            .contains("property not found"));
    }
    #[test]
    fn constraint_context_shows_scale() {
        let prop = PointerProp {
            struct_name: "Object".into(),
            prop_name: "cache_file".into(),
            kind: Some(PropKind::Pointer),
            target: file(),
        };
        let mut layout = Layout::default();
        template_cache_file(&mut layout, false, &prop, PropertiesContext::Constraint).unwrap();
        assert!(layout.items.iter().any(|i| matches!(i, LayoutItem::Prop { name, .. } if name == "scale")));
        let mut layout = Layout::default();
        template_cache_file(&mut layout, false, &prop, PropertiesContext::Modifier).unwrap();
        assert!(!layout.items.iter().any(|i| matches!(i, LayoutItem::Prop { name, .. } if name == "scale")));
    }
}
