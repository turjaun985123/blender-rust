//! Interface template: `interface_template_search_operator.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_search_operator.cc";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";

//! Operator-search template: poll-filtered operator list with shortcuts.
pub const SEARCH_BUFFER_LEN: usize = 256;
pub const SEARCH_WIDTH_UNITS: f32 = 6.0;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorType { pub idname: String, pub ui_name: String, pub internal: bool,
    pub poll_ok: bool, pub shortcut: Option<String> }
impl OperatorType { pub fn new(idname: &str, ui_name: &str) -> Self { Self {
    idname: idname.into(), ui_name: ui_name.into(), internal: false, poll_ok: true, shortcut: None } } }
/// Split query into words (BLI_string_find_split_words on spaces).
pub fn split_words(query: &str) -> Vec<&str> { query.split(' ').filter(|w| !w.is_empty()).collect() }
pub fn all_words_matched(name: &str, query: &str) -> bool {
    let lower = name.to_lowercase();
    split_words(query).iter().all(|w| lower.contains(&w.to_lowercase())) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorSearchItem { pub display_name: String, pub idname: String, pub icon: &'static str }
/// operator_search_update_fn: skip internal operators unless WM debug is on,
/// require all query words in the UI name, require poll, append shortcut
/// after the UI separator; stop when the item list is full.
pub fn operator_search_update(operators: &[OperatorType], query: &str,
                              debug_wm: bool, limit: usize) -> Vec<OperatorSearchItem> {
    let mut items = Vec::new();
    for ot in operators {
        if ot.internal && !debug_wm { continue; }
        if !all_words_matched(&ot.ui_name, query) { continue; }
        if !ot.poll_ok { continue; }
        let mut name = ot.ui_name.clone();
        if let Some(shortcut) = &ot.shortcut { name += "\u{1f}"; name += shortcut; }
        items.push(OperatorSearchItem { display_name: name, idname: ot.idname.clone(), icon: "NONE" });
        if limit > 0 && items.len() >= limit { break; } }
    items }
/// operator_search_exec_fn: invoke the chosen operator, if any.
pub fn operator_search_exec(picked: Option<&OperatorType>) -> Option<String> {
    picked.map(|ot| ot.idname.clone()) }
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorSearchButton { pub icon: &'static str, pub width_units: f32, pub buffer_len: usize }
pub fn ui_template_operator_search() -> OperatorSearchButton {
    OperatorSearchButton { icon: "VIEWZOOM", width_units: SEARCH_WIDTH_UNITS, buffer_len: SEARCH_BUFFER_LEN } }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn filtering_rules() {
        let mut internal = OperatorType::new("wm.internal", "Internal Thing"); internal.internal = true;
        let mut polled = OperatorType::new("object.delete", "Delete"); polled.poll_ok = false;
        let mut add = OperatorType::new("mesh.add_cube", "Add Cube");
        add.shortcut = Some("Shift+A".into());
        let ops = vec![internal, polled, add];
        let items = operator_search_update(&ops, "add", false, 0);
        assert_eq!(items.len(), 1);
        assert!(items[0].display_name.contains("Shift+A"));
        assert_eq!(operator_search_update(&ops, "internal", true, 0).len(), 1);
        assert!(operator_search_update(&ops, "delete", true, 0).is_empty());
    }
    #[test] fn exec_and_button() {
        assert_eq!(operator_search_exec(None), None);
        assert_eq!(ui_template_operator_search().icon, "VIEWZOOM");
    }
}
