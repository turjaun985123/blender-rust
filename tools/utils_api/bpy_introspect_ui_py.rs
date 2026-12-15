//! Rust conversion of upstream Blender tool `tools/utils_api/bpy_introspect_ui.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_api/bpy_introspect_ui.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 496;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: fake bpy module installation, bl_ui imports and draw() execution recorded as actions, not executed";

use std::collections::BTreeMap;

/// Value recorded for an attribute access/call in the fake UI tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
    Tuple(Vec<Value>),
    Builder(Box<AttributeBuilder>),
}

impl Value {
    fn to_xml_str(&self) -> String {
        match self {
            Value::Text(s) => format!("\"{}\"",
                s.replace('&', " ").replace('<', " ").replace('>', " ")),
            Value::Number(n) => format!("\"{n}\""),
            Value::Bool(b) => format!("\"{}\"", if *b { "True" } else { "False" }),
            Value::Tuple(items) => format!("\"({})\"",
                items.iter().map(|i| i.to_xml_str().trim_matches('"').to_string())
                    .collect::<Vec<_>>().join(", ")),
            Value::Builder(b) => format!("\"{}\"", b.attr),
        }
    }
}

/// Records attribute chains and calls, rendering them as XML — the
/// core of the original fake-`bpy` introspection.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeBuilder {
    pub attr: String,
    pub attr_single: String,
    pub attr_list: Vec<AttributeBuilder>,
    pub item_set: Vec<AttributeBuilder>,
    pub args: BTreeMap<String, Value>,
    pub args_tuple: Vec<Value>,
    pub is_seq: bool,
}

impl AttributeBuilder {
    pub fn new(attr: &str, attr_single: &str) -> Self {
        Self { attr: attr.into(), attr_single: attr_single.into(),
               attr_list: Vec::new(), item_set: Vec::new(),
               args: BTreeMap::new(), args_tuple: Vec::new(), is_seq: false }
    }
    pub fn new_seq(attr: &str, attr_single: &str) -> Self {
        let mut b = Self::new(attr, attr_single);
        b.is_seq = true;
        b
    }
    pub fn call(&mut self, args: Vec<Value>, kwargs: BTreeMap<String, Value>) {
        self.args_tuple = args;
        self.args = kwargs;
    }
    /// Child builder for `self.<attr>`, honouring the override table
    /// for sequence-typed attributes.
    pub fn getattr(&mut self, attr: &str) -> &mut AttributeBuilder {
        let attr_next = format!("{}.{}", self.attr, attr);
        let child = if OVERRIDE_SEQ.contains(&attr_next.as_str()) {
            AttributeBuilder::new_seq(&attr_next, attr)
        } else {
            AttributeBuilder::new(&attr_next, attr)
        };
        self.attr_list.push(child);
        self.attr_list.last_mut().unwrap()
    }
    pub fn getitem(&mut self, item: &str) -> &mut AttributeBuilder {
        let child = AttributeBuilder::new(
            &format!("{}[{item:?}]", self.attr), item);
        self.item_set.push(child);
        self.item_set.last_mut().unwrap()
    }
    pub fn len(&self) -> usize { 0 }
    pub fn as_int(&self) -> i64 { 0 }
    pub fn as_float(&self) -> f64 { 0.0 }
    pub fn lower(&self) -> String { String::new() }
    pub fn upper(&self) -> String { String::new() }
    pub fn keys(&self) -> Vec<String> { Vec::new() }

    fn dict_to_kw(&self) -> String {
        let mut args_str = String::new();
        for (i, arg) in self.args_tuple.iter().enumerate() {
            args_str.push_str(&format!("arg{}={} ", i + 1, arg.to_xml_str()));
        }
        let kwargs: Vec<String> = self.args.iter()
            .map(|(k, v)| format!("{k}={}", v.to_xml_str())).collect();
        args_str.push_str(&kwargs.join(" "));
        if args_str.is_empty() { String::new() } else { format!(" {args_str}") }
    }

    pub fn as_xml(&self, indent: &str) -> String {
        fn py_to_xml(item: &AttributeBuilder, indent_ctx: &str, indent: &str,
                     lines: &mut Vec<String>) {
            if item.attr_list.is_empty() {
                lines.push(format!("{indent_ctx}<{}{}/>",
                                   item.attr_single, item.dict_to_kw()));
            } else {
                lines.push(format!("{indent_ctx}<{}{}>",
                                   item.attr_single, item.dict_to_kw()));
                for child in &item.attr_list {
                    py_to_xml(child, &format!("{indent_ctx}{indent}"), indent, lines);
                }
                lines.push(format!("{indent_ctx}</{}>", item.attr_single));
            }
        }
        let mut lines = Vec::new();
        py_to_xml(self, indent, indent, &mut lines);
        lines.join("\n")
    }
}

/// Attributes whose fake value is a sequence builder.
pub const OVERRIDE_SEQ: &[&str] = &[
    "context.gpencil.layers", "context.gpencil_data.layers",
];
/// Attributes whose fake value is an empty tuple.
pub const OVERRIDE_EMPTY_TUPLE: &[&str] = &[
    "context.object.material_slots", "context.selected_nodes",
    "context.selected_strips", "context.space_data.bookmarks",
    "context.selected_objects",
];
/// Attributes whose fake value is an empty string.
pub const OVERRIDE_EMPTY_STR: &[&str] = &[
    "context.space_data.text.filepath",
    "context.preferences.filepaths.script_directory",
];
/// Attributes whose fake value is `(True, True, True)`.
pub const OVERRIDE_TRUE_TRIPLE: &[&str] = &[
    "context.tool_settings.snap_elements",
    "context.tool_settings.mesh_select_mode",
];
pub const OVERRIDE_MODE: &str = "PAINT_TEXTURE";

pub fn override_value(attr_next: &str) -> Option<Value> {
    if OVERRIDE_EMPTY_TUPLE.contains(&attr_next) { return Some(Value::Tuple(vec![])); }
    if OVERRIDE_EMPTY_STR.contains(&attr_next) { return Some(Value::Text(String::new())); }
    if OVERRIDE_TRUE_TRIPLE.contains(&attr_next) {
        return Some(Value::Tuple(vec![Value::Bool(true); 3]));
    }
    if attr_next == "context.mode" {
        return Some(Value::Text(OVERRIDE_MODE.to_string()));
    }
    None
}

/// Fake UI base classes.
pub const FAKE_UI_CLASSES: &[&str] =
    &["Panel", "Header", "Menu", "UIList", "PropertyGroup", "Operator"];
pub const FAKE_ID_TYPES: &[&str] = &["Annotation", "Armature", "Brush", "Camera", "Curve", "Lattice", "Light", "Material", "Mesh", "MetaBall", "Object", "ParticleSettings", "Scene", "Speaker", "Strip", "SurfaceCurve", "TextCurve", "Texture", "WindowManager", "WorkSpace", "World"];
pub const FAKE_OTHER_TYPES: &[&str] = &["Bone", "EditBone", "Event", "FreestyleLineStyle", "PoseBone", "Theme", "ToolSettings"];
pub const FAKE_PROPS: &[&str] = &["StringProperty", "BoolProperty", "BoolVectorProperty", "IntProperty", "EnumProperty", "FloatProperty", "FloatVectorProperty", "CollectionProperty"];
pub const FAKE_BUILD_OPTIONS: &[&str] = &["fluid", "freestyle", "mod_fluid", "international", "mod_smoke", "alembic", "bullet", "usd"];
pub const FAKE_DATA_COLLECTIONS: &[&str] = &["scenes", "speakers", "collections", "meshes", "shape_keys", "materials", "lattices", "lights", "lightprobes", "fonts", "textures", "cameras", "curves", "linestyles", "masks", "metaballs", "movieclips", "armatures", "particles", "annotations", "cache_files", "workspaces"];
pub const FAKE_TRANSLATION_CONTEXTS: &[(&str, &str)] = &[
    ("default", "CONTEXT_DEFAULT"),
    ("operator_default", "CONTEXT_DEFAULT"),
    ("id_particlesettings", "CONTEXT_DEFAULT"),
    ("id_movieclip", "CONTEXT_ID_MOVIECLIP"),
    ("id_windowmanager", "CONTEXT_ID_WM"),
    ("plural", "CONTEXT_PLURAL"),
];
pub const FAKE_APP_VERSION: (u32, u32, u32) = (2, 55, 1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Install fake `bpy` / `rna_prop_ui` / `rigify` modules.
    InstallFakeModules,
    /// Import a `bl_ui` module and register its UI classes.
    ImportUiModule(String),
    /// Call `draw(context)` on this class and print layout XML.
    DrawClass { module: String, class: String },
    Print(String),
}

/// A UI class found in a module: name plus whether it defines `draw`
/// directly and derives from the fake UI base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiClass { pub name: String, pub has_draw: bool, pub is_fake_ui: bool }

pub fn module_classes(classes: &[UiClass]) -> Vec<&UiClass> {
    classes.iter().filter(|c| c.is_fake_ui).collect()
}

/// `bl_ui` module files to import, in order.
pub fn ui_module_files(listing: &[String]) -> Vec<String> {
    let mut files: Vec<String> = listing.iter()
        .filter(|f| f.ends_with(".py") && !f.starts_with("__init__"))
        .cloned().collect();
    files.sort();
    files
}

pub fn main_plan(listing: &[String],
                 classes_by_module: &[(String, Vec<UiClass>)]) -> Vec<Action> {
    let mut actions = vec![Action::InstallFakeModules];
    for file in ui_module_files(listing) {
        actions.push(Action::ImportUiModule(
            format!("bl_ui.{}", file.strip_suffix(".py").unwrap_or(&file))));
    }
    actions.push(Action::Print("<ui>".into()));
    for (module, classes) in classes_by_module {
        for class in module_classes(classes) {
            if class.has_draw {
                actions.push(Action::DrawClass {
                    module: module.clone(), class: class.name.clone() });
            }
        }
    }
    actions.push(Action::Print("</ui>".into()));
    actions
}

/// Render one class layout with its `id` argument set, as in `main`.
pub fn layout_xml(module: &str, class: &str, layout: &mut AttributeBuilder) -> String {
    layout.args.insert("id".into(),
        Value::Text(format!("{module}.{class}")));
    layout.as_xml("  ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn xml_tree() {
        let mut layout = AttributeBuilder::new("self.layout", "layout");
        layout.getattr("label").call(
            vec![], BTreeMap::from([("text".to_string(), Value::Text("Hi & bye".into()))]));
        let xml = layout_xml("bl_ui.space_view3d", "VIEW3D_PT_x", &mut layout);
        assert!(xml.contains("<layout id=\"bl_ui.space_view3d.VIEW3D_PT_x\">"));
        assert!(xml.contains("<label text=\"Hi   bye\"/>"));
        assert_eq!(override_value("context.mode"),
                   Some(Value::Text("PAINT_TEXTURE".into())));
    }
}
