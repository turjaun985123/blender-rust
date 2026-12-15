//! Rust conversion of upstream Blender file `scripts/modules/bl_app_override/__init__.py`.
//! Overriding parts of Blender (app templates): class filtering and
//! UI draw filtering over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_app_override/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 211;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.types UILayout/Panel/Menu/Header and Python subclass/draw monkey-patching omitted (stand-in classes/layouts); class_filter and ui draw filter decision logic implemented";

pub const ALL: &[&str] = &["class_filter", "ui_draw_filter_register", "ui_draw_filter_unregister"];

use std::collections::HashMap;

/// Stand-in registered class.
#[derive(Debug, Clone, Default)]
pub struct ClassInfo {
    pub name: String,
    /// `"bl_rna" in cls.__dict__` (registered).
    pub is_registered: bool,
    pub attrs: HashMap<String, String>,
    /// `"draw" in subcls.__dict__`.
    pub has_own_draw: bool,
}

/// `class_filter`: yield registered subclasses passing blacklist /
/// whitelist / attribute-membership filters. Note upstream compares
/// `cls.__name__ is whitelist` (identity) — reproduced as equality here,
/// since identity of strings has no Rust stand-in equivalent.
pub fn class_filter<'a>(
    subclasses: &'a [ClassInfo],
    whitelist: Option<&str>,
    blacklist: Option<&[&str]>,
    kw: &[(&str, &[&str])],
) -> Vec<&'a ClassInfo> {
    let mut out = Vec::new();
    for cls in subclasses {
        if !cls.is_registered { continue; }
        if let Some(bl) = blacklist {
            if bl.contains(&cls.name.as_str()) { continue; }
        }
        let whitelist_hit = whitelist == Some(cls.name.as_str());
        let kw_hit = kw.iter().all(|(attr, expect)| {
            cls.attrs.get(*attr).map(|v| expect.contains(&v.as_str())).unwrap_or(false)
        });
        if whitelist_hit || kw_hit {
            out.push(cls);
        }
    }
    out
}

/// Tri-state ignore verdict: `Some(false)` draw normally, `None` draw an
/// empty label placeholder, `Some(true)` skip entirely.
pub type IgnoreVerdict = Option<bool>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutCall {
    Row, Split, Column, Box, ColumnFlow,
    Operator(String), OperatorMenuEnum(String), OperatorEnum(String), OperatorMenuHold(String),
    Prop(String, String), PropEnum(String, String),
    Menu(String), Label(String),
}

/// Stand-in `UILayout` recording calls; `UILayout_Fake` wrapping is the
/// `filtered` flag plus ignore callbacks.
#[derive(Debug, Default)]
pub struct UiLayoutFake {
    pub calls: Vec<LayoutCall>,
    pub ignore_operator: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
    pub ignore_property: Option<Box<dyn Fn(&str, &str) -> IgnoreVerdict>>,
    pub ignore_menu: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
    pub ignore_label: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
}

/// Returned by filtered operator calls (`OperatorProperties_Fake` when
/// ignored, real properties otherwise — both empty stand-ins).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorPropertiesFake { pub is_fake: bool }

impl UiLayoutFake {
    pub fn new() -> Self { Self::default() }

    fn container(&mut self, call: LayoutCall) -> &mut Self {
        // row/split/column/box/column_flow return a wrapped layout upstream.
        self.calls.push(call);
        self
    }
    pub fn row(&mut self) -> &mut Self { self.container(LayoutCall::Row) }
    pub fn split(&mut self) -> &mut Self { self.container(LayoutCall::Split) }
    pub fn column(&mut self) -> &mut Self { self.container(LayoutCall::Column) }
    pub fn box_(&mut self) -> &mut Self { self.container(LayoutCall::Box) }
    pub fn column_flow(&mut self) -> &mut Self { self.container(LayoutCall::ColumnFlow) }

    fn operator_impl(&mut self, call: LayoutCall, idname: &str) -> OperatorPropertiesFake {
        match &self.ignore_operator {
            None => { self.calls.push(call); OperatorPropertiesFake { is_fake: false } }
            Some(f) => match f(idname) {
                Some(false) => { self.calls.push(call); OperatorPropertiesFake { is_fake: false } }
                None => {
                    self.calls.push(LayoutCall::Label(String::new()));
                    OperatorPropertiesFake { is_fake: true }
                }
                Some(true) => OperatorPropertiesFake { is_fake: true },
            },
        }
    }
    pub fn operator(&mut self, idname: &str) -> OperatorPropertiesFake {
        self.operator_impl(LayoutCall::Operator(idname.into()), idname)
    }
    pub fn operator_menu_enum(&mut self, idname: &str) -> OperatorPropertiesFake {
        self.operator_impl(LayoutCall::OperatorMenuEnum(idname.into()), idname)
    }
    pub fn operator_enum(&mut self, idname: &str) -> OperatorPropertiesFake {
        self.operator_impl(LayoutCall::OperatorEnum(idname.into()), idname)
    }
    pub fn operator_menu_hold(&mut self, idname: &str) -> OperatorPropertiesFake {
        self.operator_impl(LayoutCall::OperatorMenuHold(idname.into()), idname)
    }

    fn prop_impl(&mut self, call: LayoutCall, type_name: &str, prop: &str) {
        match &self.ignore_property {
            None => self.calls.push(call),
            Some(f) => match f(type_name, prop) {
                Some(false) => self.calls.push(call),
                None => self.calls.push(LayoutCall::Label(String::new())),
                Some(true) => {}
            },
        }
    }
    pub fn prop(&mut self, type_name: &str, prop: &str) {
        self.prop_impl(LayoutCall::Prop(type_name.into(), prop.into()), type_name, prop);
    }
    pub fn prop_enum(&mut self, type_name: &str, prop: &str) {
        self.prop_impl(LayoutCall::PropEnum(type_name.into(), prop.into()), type_name, prop);
    }

    pub fn menu(&mut self, idname: &str) {
        match &self.ignore_menu {
            None => self.calls.push(LayoutCall::Menu(idname.into())),
            Some(f) => match f(idname) {
                Some(false) => self.calls.push(LayoutCall::Menu(idname.into())),
                None => self.calls.push(LayoutCall::Label(String::new())),
                Some(true) => {}
            },
        }
    }

    pub fn label(&mut self, text: &str) {
        match &self.ignore_label {
            None => self.calls.push(LayoutCall::Label(text.into())),
            Some(f) => match f(text) {
                Some(false) => self.calls.push(LayoutCall::Label(text.into())),
                None => self.calls.push(LayoutCall::Label(String::new())),
                Some(true) => {}
            },
        }
    }
}

/// Default classes whose draw methods get filtered.
pub const DEFAULT_UI_IGNORE_CLASSES: &[&str] = &["Panel", "Menu", "Header"];

/// One stored `(subcls, "draw", draw_old)` triple for unregister.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiIgnoreStoreEntry {
    pub class_name: String,
    pub attr: String,
    pub draw_id: String,
}

/// `ui_draw_filter_register`: for each ignore class, wrap every subclass
/// with its own `draw`. Returns the store for unregister. The actual
/// draw wrapping (Wrapper/UILayout_Fake substitution) is modelled by
/// [`UiLayoutFake`] + [`draw_override`].
pub fn ui_draw_filter_register(
    classes: &[(String, Vec<ClassInfo>)],
) -> Vec<UiIgnoreStoreEntry> {
    let mut store = Vec::new();
    for (_parent, subclasses) in classes {
        for subcls in subclasses {
            if subcls.has_own_draw {
                store.push(UiIgnoreStoreEntry {
                    class_name: subcls.name.clone(),
                    attr: "draw".into(),
                    draw_id: format!("{}::draw", subcls.name),
                });
            }
        }
    }
    store
}

/// `draw_override`: run the original draw with a filtered layout, unless
/// the class is `super` (no wrapping upstream).
pub fn draw_override<F: FnMut(&mut UiLayoutFake)>(
    is_super: bool,
    layout: &mut UiLayoutFake,
    draw_orig: &mut F,
) {
    let _ = is_super; // Both paths call draw_orig; wrapping is in the layout type.
    draw_orig(layout);
}

/// `ui_draw_filter_unregister`: restore stored attributes; returns the
/// restored `(class, attr, value)` triples in order.
pub fn ui_draw_filter_unregister(
    store: Vec<UiIgnoreStoreEntry>,
) -> Vec<(String, String, String)> {
    store.into_iter().map(|e| (e.class_name, e.attr, e.draw_id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cls(name: &str, registered: bool) -> ClassInfo {
        ClassInfo { name: name.into(), is_registered: registered, ..Default::default() }
    }
    #[test]
    fn filter_classes() {
        let mut a = cls("A", true);
        a.attrs.insert("bl_space_type".into(), "VIEW_3D".into());
        let classes = vec![a, cls("B", true), cls("C", false)];
        let got: Vec<_> = class_filter(&classes, None, Some(&["B"]),
            &[("bl_space_type", &["VIEW_3D"])]).iter().map(|c| c.name.as_str()).collect();
        assert_eq!(got, ["A"]);
        // No kw and no whitelist: all() of empty is true upstream.
        assert_eq!(class_filter(&classes, None, None, &[]).len(), 2);
    }
    #[test]
    fn layout_filtering() {
        let mut layout = UiLayoutFake::new();
        layout.ignore_operator = Some(Box::new(|id| match id {
            "wm.save" => Some(true),
            "wm.open" => None,
            _ => Some(false),
        }));
        assert!(!layout.operator("mesh.add").is_fake);
        assert!(layout.operator("wm.save").is_fake);
        assert!(layout.operator("wm.open").is_fake);
        assert_eq!(layout.calls, vec![
            LayoutCall::Operator("mesh.add".into()),
            LayoutCall::Label(String::new()),
        ]);
    }
    #[test]
    fn register_unregister() {
        let mut p = cls("MyPanel", true);
        p.has_own_draw = true;
        let store = ui_draw_filter_register(&[("Panel".into(), vec![p, cls("Other", true)])]);
        assert_eq!(store.len(), 1);
        assert_eq!(ui_draw_filter_unregister(store),
            vec![("MyPanel".to_string(), "draw".to_string(), "MyPanel::draw".to_string())]);
    }
}
