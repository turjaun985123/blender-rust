//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Discovery and menu construction modelled; bpy class
//! creation is the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/metarig_menu.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy Menu/Operator class creation and registration omitted (metarig discovery, operator/menu construction and registration order modelled)";

use std::collections::BTreeMap;

pub const MENU_IDNAME: &str = "ARMATURE_MT_rigify_metarigs";
pub const MENU_LABEL: &str = "Rigify Meta-Rigs";
pub const MENU_DESCRIPTION: &str = "Add a Rigify Meta-Rig to the scene";
/// Parent menu the Rigify metarigs menu is appended to.
pub const PARENT_MENU: &str = "VIEW3D_MT_armature_add";
pub const METARIG_DIR: &str = "metarigs";

/// Metarig table: nested categories to module names. The top level
/// holds `metarigs` (flat modules) plus one entry per subdirectory
/// category, and `external` for feature sets.
pub type MetarigTable = BTreeMap<String, MetarigNode>;

#[derive(Debug, Clone, PartialEq)]
pub enum MetarigNode {
    Module(String),
    Category(MetarigTable),
}

/// One filesystem entry for discovery: name and whether a directory.
#[derive(Debug, Clone, PartialEq)]
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
}

/// `get_metarigs` discovery over a directory listing (sorted upstream):
/// hidden/underscore entries skipped, names with two dots (or dotted
/// directories) warned and skipped, directories recurse as categories,
/// `.py` files become modules — under `metarigs` when not nested.
/// Returns (table, warnings). `list_dir` supplies nested listings by
/// path; module names are dotted paths built from `base_path`.
pub fn get_metarigs(entries: &[DirEntry], base_path: &[&str], path: &[String],
                    nested: bool,
                    list_dir: &dyn Fn(&[String]) -> Vec<DirEntry>)
    -> (MetarigTable, Vec<String>) {
    let mut sorted: Vec<DirEntry> = entries.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut table = MetarigTable::new();
    let mut warnings = Vec::new();
    for entry in sorted {
        let name = &entry.name;
        if name.starts_with('.') || name.starts_with('_') { continue; }
        if name.matches('.').count() >= 2 || (entry.is_dir && name.contains('.')) {
            let mut full: Vec<String> = path.to_vec();
            full.push(name.clone());
            warnings.push(format!(
                "Warning: '{}', filename contains a '.', skipping",
                full.join("/")));
            continue;
        }
        if entry.is_dir {
            let mut sub_path: Vec<String> = path.to_vec();
            sub_path.push(name.clone());
            let (sub, sub_warnings) = get_metarigs(&list_dir(&sub_path),
                base_path, &sub_path, true, list_dir);
            warnings.extend(sub_warnings);
            table.insert(name.clone(), MetarigNode::Category(sub));
        } else if let Some(stem) = name.strip_suffix(".py") {
            let mut module_parts: Vec<String> =
                base_path.iter().map(|s| s.to_string()).collect();
            module_parts.extend(path.iter().cloned());
            module_parts.push(stem.to_string());
            let module = module_parts.join(".");
            if nested {
                table.insert(stem.to_string(), MetarigNode::Module(module));
            } else {
                let category = table.entry(METARIG_DIR.to_string())
                    .or_insert_with(|| MetarigNode::Category(MetarigTable::new()));
                if let MetarigNode::Category(map) = category {
                    map.insert(stem.to_string(), MetarigNode::Module(module));
                }
            }
        }
    }
    (table, warnings)
}

/// Dynamically created add-metarig operator descriptor.
#[derive(Debug, Clone, PartialEq)]
pub struct MetarigOperator {
    pub class_name: String,
    pub bl_idname: String,
    pub bl_label: String,
    pub bl_options: Vec<&'static str>,
    pub module: String,
    pub name: String,
}

pub fn metarig_operator(module: &str) -> MetarigOperator {
    let name = module.rsplit('.').next().unwrap_or(module).to_string();
    let label_name = {
        let spaced = name.replace('_', " ");
        let mut chars = spaced.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>()
                + &chars.as_str().to_lowercase(),
            None => String::new(),
        }
    };
    MetarigOperator {
        class_name: format!("Add_{}_Metarig", name),
        bl_idname: format!("object.armature_{}_metarig_add", name),
        bl_label: format!("Add {} (metarig)", label_name),
        bl_options: vec!["REGISTER", "UNDO"],
        module: module.to_string(),
        name,
    }
}

/// Execute steps of a metarig add operator.
pub fn metarig_add_steps(module: &str) -> Vec<String> {
    vec![
        "object.armature_add()".into(),
        "obj.name = 'metarig'; obj.data.name = 'metarig'".into(),
        "mode_set(EDIT); remove default bone".into(),
        format!("{}.create(obj)", module),
        "mode_set(OBJECT) -> FINISHED".into(),
    ]
}

/// `create_metarig_ops`: operators per category, recursing into
/// `external`. Category order follows table insertion (sorted here).
pub fn create_metarig_ops(table: &MetarigTable)
    -> BTreeMap<String, Vec<MetarigOperator>> {
    let mut ops: BTreeMap<String, Vec<MetarigOperator>> = BTreeMap::new();
    for (category, node) in table {
        if category == "external" {
            if let MetarigNode::Category(sub) = node {
                for (sub_category, sub_ops) in create_metarig_ops(sub) {
                    ops.entry(sub_category).or_default().extend(sub_ops);
                }
            }
            continue;
        }
        if let MetarigNode::Category(modules) = node {
            let entry = ops.entry(category.clone()).or_default();
            for module_node in modules.values() {
                if let MetarigNode::Module(module) = module_node {
                    entry.push(metarig_operator(module));
                }
            }
        }
    }
    ops
}

fn capwords(text: &str) -> String {
    text.split(' ').map(|word| {
        let mut chars = word.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>()
                + &chars.as_str().to_lowercase(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ")
}

/// One menu function row: operator or submenu with icon and text.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuRow {
    pub kind: &'static str,
    pub idname: String,
    pub icon: &'static str,
    pub text: String,
}

/// `create_menu_funcs`: flat metarigs first, in operator order.
pub fn create_menu_funcs(ops: &BTreeMap<String, Vec<MetarigOperator>>)
    -> Vec<MenuRow> {
    ops.get(METARIG_DIR).map(|list| list.iter().map(|op| MenuRow {
        kind: "operator", idname: op.bl_idname.clone(),
        icon: "OUTLINER_OB_ARMATURE",
        text: capwords(&op.name.replace('_', " ")),
    }).collect()).unwrap_or_default()
}

/// Submenu descriptor for a category.
#[derive(Debug, Clone, PartialEq)]
pub struct SubMenu {
    pub class_name: String,
    pub bl_label: String,
    pub bl_idname: String,
    pub operators: Vec<(String, String)>,
}

/// `create_armature_submenus`: categories sorted, `external` recursed,
/// `metarigs` skipped; each submenu also appends a menu row. Rows of a
/// submenu draw its label then operators with capwords text.
pub fn create_armature_submenus(table: &MetarigTable,
                                ops: &BTreeMap<String, Vec<MetarigOperator>>)
    -> (Vec<SubMenu>, Vec<MenuRow>) {
    let mut submenus = Vec::new();
    let mut rows = Vec::new();
    for (category, node) in table {
        if category == "external" {
            if let MetarigNode::Category(sub) = node {
                let (sub_menus, sub_rows) = create_armature_submenus(sub, ops);
                submenus.extend(sub_menus);
                rows.extend(sub_rows);
            }
            continue;
        }
        if category == METARIG_DIR { continue; }
        let bl_idname = format!("ARMATURE_MT_{}_class", category);
        rows.push(MenuRow { kind: "menu", idname: bl_idname.clone(),
            icon: "OUTLINER_OB_ARMATURE", text: category.clone() });
        let operators = ops.get(category).map(|list| list.iter()
            .map(|op| (op.bl_idname.clone(), op.name.clone())).collect())
            .unwrap_or_default();
        submenus.push(SubMenu {
            class_name: format!("Class_{}_submenu", category),
            bl_label: category.clone(), bl_idname, operators });
    }
    (submenus, rows)
}

pub fn submenu_rows(submenu: &SubMenu) -> Vec<MenuRow> {
    let mut rows = vec![MenuRow { kind: "label", idname: String::new(),
        icon: "", text: submenu.bl_label.clone() }];
    rows.extend(submenu.operators.iter().map(|(op, name)| MenuRow {
        kind: "operator", idname: op.clone(), icon: "OUTLINER_OB_ARMATURE",
        text: capwords(&name.replace('_', " ")),
    }));
    rows
}

/// Init sequence: internal metarigs, ops, menu funcs, submenus.
pub const INIT_STEPS: &[&str] = &[
    "get_internal_metarigs()", "create_metarig_ops()",
    "create_menu_funcs()", "create_armature_submenus()",
];

/// Register order: metarig operators, submenus, main menu, append to
/// the armature-add menu. Unregister mirrors it.
pub fn register_steps(ops: &BTreeMap<String, Vec<MetarigOperator>>,
                      submenus: &[SubMenu]) -> Vec<String> {
    let mut steps: Vec<String> = ops.values().flatten()
        .map(|op| format!("register_class {}", op.class_name)).collect();
    steps.extend(submenus.iter()
        .map(|s| format!("register_class {}", s.class_name)));
    steps.push(format!("register_class {}", MENU_IDNAME));
    steps.push(format!("{}.append(_menu_add_rigify_metarigs)", PARENT_MENU));
    steps
}

/// External reload: unregister, clear and refill the table (internal
/// plus each feature set, failures marked as exceptions), rebuild ops/
/// menus/submenus, register again.
pub const EXTERNAL_RELOAD_STEPS: &[&str] = &[
    "unregister()", "metarigs.clear()", "get_internal_metarigs()",
    "per feature set: get_metarigs(metarigs['external'], ...) or mark exception",
    "metarig_ops.clear(); armature_submenus.clear(); menu_funcs.clear()",
    "create_metarig_ops()", "create_menu_funcs()",
    "create_armature_submenus()", "register()",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_and_ops() {
        let entries = vec![
            DirEntry { name: "human.py".into(), is_dir: false },
            DirEntry { name: "Animals".into(), is_dir: true },
            DirEntry { name: "_private.py".into(), is_dir: false },
            DirEntry { name: "bad.name.py".into(), is_dir: false },
        ];
        let list_dir = |path: &[String]| {
            if path == ["Animals"] {
                vec![DirEntry { name: "bird.py".into(), is_dir: false }]
            } else { Vec::new() }
        };
        let (table, warnings) = get_metarigs(&entries,
            &["rigify", "metarigs"], &[], false, &list_dir);
        assert_eq!(warnings.len(), 1);
        let ops = create_metarig_ops(&table);
        assert_eq!(ops["Animals"][0].bl_idname,
            "object.armature_bird_metarig_add");
        assert_eq!(ops["metarigs"][0].bl_label, "Add Human (metarig)");
        let (submenus, _) = create_armature_submenus(&table, &ops);
        assert_eq!(submenus[0].bl_idname, "ARMATURE_MT_Animals_class");
    }
}
