//! Interface template: `interface_template_keymap.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_keymap.cc";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written";

//! Keymap-item operator-properties template.
//! Recursion into nested OperatorProperties, unset buttons for set props,
//! and the modified-callback / delayed-update tagging of created buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind { Boolean, Int, Float, String, Enum, Pointer, Collection }
#[derive(Clone, Debug, PartialEq)]
pub struct KeymapProp {
    pub identifier: String, pub ui_name: String, pub kind: PropKind,
    pub is_set: bool, pub is_operator_properties: bool, pub children: Vec<KeymapProp>,
}
impl KeymapProp {
    pub fn leaf(id: &str, name: &str, kind: PropKind, is_set: bool) -> Self {
        Self { identifier: id.into(), ui_name: name.into(), kind, is_set,
               is_operator_properties: false, children: Vec::new() } }
    pub fn group(id: &str, name: &str, children: Vec<KeymapProp>) -> Self {
        Self { identifier: id.into(), ui_name: name.into(), kind: PropKind::Pointer,
               is_set: true, is_operator_properties: true, children } }
}
#[derive(Clone, Debug, PartialEq)]
pub enum KeymapRow {
    Separator,
    Title(String),
    /// Box in the 2-column flow; `active` mirrors is_set, `unset` shows the X button.
    Property { path: Vec<String>, ui_name: String, kind: PropKind, active: bool, unset_operator: Option<&'static str> },
}
pub const UNSET_OPERATOR: &str = "UI_OT_unset_property_button";
pub const FLOW_COLUMNS: usize = 2;
/// template_keymap_item_properties: separator, optional title, then rows;
/// nested operator-property pointers recurse with their UI name as title.
pub fn build_rows(title: Option<&str>, props: &[KeymapProp]) -> Vec<KeymapRow> {
    let mut rows = vec![KeymapRow::Separator];
    if let Some(t) = title { rows.push(KeymapRow::Title(t.to_string())); }
    build_into(props, &[], &mut rows);
    rows
}
fn build_into(props: &[KeymapProp], prefix: &[String], rows: &mut Vec<KeymapRow>) {
    for prop in props {
        let mut path = prefix.to_vec(); path.push(prop.identifier.clone());
        if prop.kind == PropKind::Pointer && prop.is_operator_properties {
            rows.push(KeymapRow::Separator);
            rows.push(KeymapRow::Title(prop.ui_name.clone()));
            build_into(&prop.children, &path, rows);
            continue;
        }
        rows.push(KeymapRow::Property { path, ui_name: prop.ui_name.clone(), kind: prop.kind,
            active: prop.is_set,
            unset_operator: if prop.is_set { Some(UNSET_OPERATOR) } else { None } });
    }
}
/// Buttons created by the template: only RNA-property buttons get the
/// keymap_item_modified callback and BUT_UPDATE_DELAY (avoids regenerating
/// the keymap being edited); operator buttons are left alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatedButton { pub has_rna_prop: bool, pub modified_callback: bool, pub update_delay: bool }
pub fn tag_created_buttons(buttons: &mut [CreatedButton], old_count: usize) {
    for but in buttons.iter_mut().skip(old_count) {
        if but.has_rna_prop { but.modified_callback = true; but.update_delay = true; }
    }
}
/// keymap_item_modified side effects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyConfigState { pub update_tagged_item: Option<String>, pub userpref_dirty: bool }
pub fn keymap_item_modified(state: &mut KeyConfigState, item_id: &str) {
    state.update_tagged_item = Some(item_id.to_string());
    state.userpref_dirty = true;
}
/// uiTemplateKeymapItemProperties entry: no `properties` pointer -> no rows.
/// Properties are sanitized first (drop unknown/duplicate identifiers).
pub fn template_keymap_item_properties(properties: Option<&[KeymapProp]>) -> Vec<KeymapRow> {
    match properties {
        None => Vec::new(),
        Some(props) => build_rows(None, &sanitize(props)),
    }
}
pub fn sanitize(props: &[KeymapProp]) -> Vec<KeymapProp> {
    let mut seen = std::collections::BTreeSet::new(); let mut out = Vec::new();
    for p in props {
        if p.identifier.is_empty() || !seen.insert(p.identifier.clone()) { continue; }
        let mut p = p.clone(); p.children = sanitize(&p.children); out.push(p);
    }
    out
}
pub fn count_set(props: &[KeymapProp]) -> usize {
    props.iter().map(|p| (p.is_set && !p.is_operator_properties) as usize + count_set(&p.children)).sum()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nested_recursion_and_unset() {
        let props = vec![
            KeymapProp::leaf("mode", "Mode", PropKind::Enum, true),
            KeymapProp::group("nested", "Nested", vec![KeymapProp::leaf("x", "X", PropKind::Float, false)]),
        ];
        let rows = template_keymap_item_properties(Some(&props));
        assert!(rows.contains(&KeymapRow::Title("Nested".into())));
        assert_eq!(count_set(&props), 1);
        let unset = rows.iter().filter(|r| matches!(r, KeymapRow::Property { unset_operator: Some(_), .. })).count();
        assert_eq!(unset, 1);
    }
    #[test] fn tagging_skips_old_and_operator_buttons() {
        let mut buts = vec![CreatedButton { has_rna_prop: true, ..Default::default() },
                            CreatedButton { has_rna_prop: false, ..Default::default() },
                            CreatedButton { has_rna_prop: true, ..Default::default() }];
        tag_created_buttons(&mut buts, 1);
        assert!(!buts[0].modified_callback && !buts[1].modified_callback && buts[2].update_delay);
    }
    #[test] fn missing_properties_is_empty() {
        assert!(template_keymap_item_properties(None).is_empty());
    }
}
