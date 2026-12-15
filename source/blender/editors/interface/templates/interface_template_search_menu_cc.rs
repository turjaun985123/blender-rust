//! Interface template: `interface_template_search_menu.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_search_menu.cc";
pub const ORIGINAL_LINES: u32 = 1178;
pub const STATUS: &str = "written-partial: menu-tree walking, keymap scanning and tooltip region creation omitted; menu item collection model, sorting, space-menu table and exec logic implemented over stand-ins";

//! Menu-search template: searchable flattening of menus and operators.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSearchItem {
    pub draw_name: String, pub full_path: String, pub operator_idname: Option<String>,
    pub menu_idname: Option<String>, pub icon: &'static str, pub shortcut: Option<String>,
    pub poll_ok: bool, pub internal: bool,
}
impl MenuSearchItem {
    pub fn operator(name: &str, idname: &str, path: &str) -> Self { Self {
        draw_name: name.into(), full_path: path.into(), operator_idname: Some(idname.into()),
        menu_idname: None, icon: "NONE", shortcut: None, poll_ok: true, internal: false } }
    pub fn search_text(&self) -> String { format!("{} {}", self.full_path, self.draw_name) }
}
/// Sort by full draw string (menu_item_sort_by_drawstr_full).
pub fn sort_items(items: &mut [MenuSearchItem]) {
    items.sort_by(|a, b| a.full_path.to_lowercase().cmp(&b.full_path.to_lowercase())
        .then_with(|| a.draw_name.to_lowercase().cmp(&b.draw_name.to_lowercase()))); }
pub fn all_words_match(text: &str, query: &str) -> bool {
    let lower = text.to_lowercase();
    query.split_whitespace().all(|w| lower.contains(&w.to_lowercase())) }
/// Filter: poll must pass; internal operators hidden without debug flag.
pub fn filter_items(items: &[MenuSearchItem], query: &str, debug: bool) -> Vec<MenuSearchItem> {
    let mut out: Vec<MenuSearchItem> = items.iter()
        .filter(|i| i.poll_ok && (debug || !i.internal))
        .filter(|i| all_words_match(&i.search_text(), query)).cloned().collect();
    sort_items(&mut out); out }
/// De-duplicate identical operator+path entries collected from several menus.
pub fn dedupe_items(items: Vec<MenuSearchItem>) -> Vec<MenuSearchItem> {
    let mut seen = std::collections::BTreeSet::new(); let mut out = Vec::new();
    for item in items {
        let key = format!("{:?}|{}", item.operator_idname, item.full_path);
        if seen.insert(key) { out.push(item); } }
    out }
/// SPACE_MENU_MAP stand-in: editor space -> its root menu idname.
pub const SPACE_MENUS: &[(&str, Option<&str>)] = &[
    ("VIEW_3D", Some("VIEW3D_MT_editor_menus")), ("IMAGE_EDITOR", Some("IMAGE_MT_editor_menus")),
    ("UV", Some("IMAGE_MT_editor_menus")), ("NODE_EDITOR", Some("NODE_MT_editor_menus")),
    ("SEQUENCE_EDITOR", Some("SEQUENCER_MT_editor_menus")), ("CLIP_EDITOR", Some("CLIP_MT_editor_menus")),
    ("DOPESHEET", Some("DOPESHEET_MT_editor_menus")), ("GRAPH_EDITOR", Some("GRAPH_MT_editor_menus")),
    ("NLA_EDITOR", Some("NLA_MT_editor_menus")), ("TEXT_EDITOR", Some("TEXT_MT_editor_menus")),
    ("CONSOLE", None), ("INFO", None), ("OUTLINER", Some("OUTLINER_MT_editor_menus")),
    ("PROPERTIES", None), ("FILE_BROWSER", Some("FILEBROWSER_MT_editor_menus")),
    ("SPREADSHEET", Some("SPREADSHEET_MT_editor_menus")),
];
pub fn space_menu(space_type: &str) -> Option<&'static str> {
    SPACE_MENUS.iter().find(|(s, _)| *s == space_type).and_then(|(_, m)| *m) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecOutcome { Operator(String), Menu(String), Nothing }
/// menu_search_exec_fn: operator items call the operator, menu items open it.
pub fn search_exec(item: Option<&MenuSearchItem>) -> ExecOutcome {
    match item { None => ExecOutcome::Nothing,
        Some(i) => if let Some(op) = &i.operator_idname { ExecOutcome::Operator(op.clone()) }
            else if let Some(menu) = &i.menu_idname { ExecOutcome::Menu(menu.clone()) }
            else { ExecOutcome::Nothing } } }
/// Tooltip text: full path plus shortcut when bound.
pub fn item_tooltip(item: &MenuSearchItem) -> String {
    match &item.shortcut { Some(s) => format!("{}\nShortcut: {s}", item.full_path),
        None => item.full_path.clone() } }
#[derive(Clone, Debug, Default)]
pub struct MenuSearchData { pub items: Vec<MenuSearchItem>, pub single_menu: Option<String> }
impl MenuSearchData {
    pub fn update(&self, query: &str, debug: bool) -> Vec<MenuSearchItem> {
        filter_items(&self.items, query, debug) } }
pub fn ui_template_menu_search(items: Vec<MenuSearchItem>) -> MenuSearchData {
    MenuSearchData { items: dedupe_items(items), single_menu: None } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filter_sort_dedupe() {
        let mut a = MenuSearchItem::operator("Add Cube", "mesh.primitive_cube_add", "Add > Mesh");
        let b = a.clone();
        let mut c = MenuSearchItem::operator("Delete", "object.delete", "Object");
        c.poll_ok = false;
        let data = ui_template_menu_search(vec![a.clone(), b, c]);
        assert_eq!(data.items.len(), 2);
        assert_eq!(data.update("add cube", false).len(), 1);
        a.internal = true;
        assert!(filter_items(&[a], "", false).is_empty());
    }
    #[test] fn space_table_and_exec() {
        assert_eq!(space_menu("VIEW_3D"), Some("VIEW3D_MT_editor_menus"));
        assert_eq!(space_menu("CONSOLE"), None);
        let item = MenuSearchItem::operator("X", "object.x", "Object");
        assert_eq!(search_exec(Some(&item)), ExecOutcome::Operator("object.x".into()));
    }
}
