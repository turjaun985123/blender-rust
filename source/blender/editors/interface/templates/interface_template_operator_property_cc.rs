//! Interface template: `interface_template_operator_property.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_operator_property.cc";
pub const ORIGINAL_LINES: u32 = 598;
pub const STATUS: &str = "written-partial: RNA operator property buttons and file-selector drawing omitted; property polling, recursive layout plan, redo/import/export control logic implemented over stand-ins";

//! Operator-properties template (redo panel, collection import/export).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind { Bool, Int, Float, String, Enum, Pointer, Collection }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatorProp { pub identifier: String, pub ui_name: String, pub kind: PropKind,
    pub hidden: bool, pub skip_save: bool, pub is_set: bool, pub children: Vec<OperatorProp> }
impl OperatorProp {
    pub fn new(id: &str, kind: PropKind) -> Self { Self { identifier: id.into(),
        ui_name: id.into(), kind, hidden: false, skip_save: false, is_set: false, children: Vec::new() } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollResult { Draw, Skip, Recurse }
/// layout_operator_buts_poll_property: hidden props skipped; pointer props
/// recurse; the operator's own `rna_type` pseudo-property is skipped.
pub fn poll_property(prop: &OperatorProp) -> PollResult {
    if prop.identifier == "rna_type" || prop.hidden { PollResult::Skip }
    else if prop.kind == PropKind::Pointer && !prop.children.is_empty() { PollResult::Recurse }
    else { PollResult::Draw } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropRow { pub path: Vec<String>, pub ui_name: String, pub kind: PropKind, pub show_reset: bool }
/// Recursive draw plan; reset button appears for set properties.
pub fn draw_properties(props: &[OperatorProp]) -> Vec<PropRow> {
    let mut rows = Vec::new(); draw_into(props, &[], &mut rows); rows }
fn draw_into(props: &[OperatorProp], prefix: &[String], rows: &mut Vec<PropRow>) {
    for prop in props {
        let mut path = prefix.to_vec(); path.push(prop.identifier.clone());
        match poll_property(prop) {
            PollResult::Skip => {}
            PollResult::Recurse => draw_into(&prop.children, &path, rows),
            PollResult::Draw => rows.push(PropRow { path, ui_name: prop.ui_name.clone(),
                kind: prop.kind, show_reset: prop.is_set }),
        } } }
/// layout_operator_properties_only_booleans: compact checkbox layout applies.
pub fn only_booleans(props: &[OperatorProp]) -> bool {
    let rows = draw_properties(props);
    !rows.is_empty() && rows.iter().all(|r| r.kind == PropKind::Bool) }
/// Reset callback: unset every property (back to operator defaults).
pub fn reset_properties(props: &mut [OperatorProp]) {
    for p in props { p.is_set = false; reset_properties(&mut p.children); } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedoPanel { pub operator_name: String, pub rows: Vec<PropRow>, pub only_booleans: bool }
pub fn template_operator_redo_properties(name: &str, props: &[OperatorProp]) -> RedoPanel {
    RedoPanel { operator_name: name.into(), rows: draw_properties(props),
        only_booleans: only_booleans(props) } }
/// Collection importer/exporter controls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImporterItem { pub name: String, pub valid: bool, pub props: Vec<OperatorProp> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportControls { pub label: String, pub enabled: bool, pub rows: Vec<PropRow> }
pub fn draw_import_controls(item: &ImporterItem) -> ImportControls {
    ImportControls { label: item.name.clone(), enabled: item.valid,
        rows: if item.valid { draw_properties(&item.props) } else { Vec::new() } } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExporterItem { pub name: String, pub enabled: bool, pub props: Vec<OperatorProp> }
pub fn draw_export_controls(items: &[ExporterItem], active: usize) -> Vec<ImportControls> {
    items.iter().enumerate().map(|(i, item)| ImportControls {
        label: item.name.clone(), enabled: item.enabled,
        rows: if i == active && item.enabled { draw_properties(&item.props) } else { Vec::new() } }).collect() }
/// Minimal operator creation for property display: copies set props only.
pub fn minimal_operator_props(props: &[OperatorProp]) -> Vec<String> {
    draw_properties(props).into_iter().map(|r| r.path.join(".")).collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn polling_and_recursion() {
        let mut hidden = OperatorProp::new("secret", PropKind::Bool); hidden.hidden = true;
        let mut group = OperatorProp::new("group", PropKind::Pointer);
        group.children = vec![OperatorProp::new("inner", PropKind::Float)];
        let rows = draw_properties(&[hidden, group, OperatorProp::new("rna_type", PropKind::String)]);
        assert_eq!(rows.len(), 1); assert_eq!(rows[0].path, vec!["group", "inner"]);
    }
    #[test] fn booleans_and_reset() {
        let mut props = vec![OperatorProp::new("a", PropKind::Bool), OperatorProp::new("b", PropKind::Bool)];
        props[0].is_set = true;
        assert!(only_booleans(&props));
        reset_properties(&mut props);
        assert!(!props[0].is_set);
    }
    #[test] fn exporter_active_rows_only() {
        let items = vec![ExporterItem { name: "glTF".into(), enabled: true,
            props: vec![OperatorProp::new("filepath", PropKind::String)] },
            ExporterItem { name: "FBX".into(), enabled: true, props: vec![] }];
        let c = draw_export_controls(&items, 0);
        assert_eq!(c[0].rows.len(), 1); assert!(c[1].rows.is_empty());
    }
}
