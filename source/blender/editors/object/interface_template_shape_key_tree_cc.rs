//! Shape-key tree view template: flat item list with active/selected
//! state, rename/delete rules, and drag-and-drop reordering that
//! protects the basis key, over stand-in key blocks.
pub const ORIGINAL_PATH: &str = "source/blender/editors/object/interface_template_shape_key_tree.cc";
pub const ORIGINAL_LINES: u32 = 388;
pub const STATUS: &str = "written-partial: UI tree-view/layout drawing, RNA property widgets, drag-event plumbing and undo pushing omitted; item state, editability, rename/delete and drop-reorder logic implemented over stand-ins";

pub const CONTEXT_MENU: &str = "MESH_MT_shape_key_tree_context_menu";
pub const VIEW_NAME: &str = "Shape Key Tree View";
pub const CONTEXT_MENU_TITLE: &str = "Shape Key";
pub const DEFAULT_ROWS: usize = 4;
pub const ICON: &str = "ICON_SHAPEKEY_DATA";
pub const FLAG_SEL: u8 = 1;
pub const FLAG_MUTE: u8 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub value: f32,
    pub frame: f32,
    pub mute: bool,
    pub lock_shape: bool,
    pub flag: u8,
}
impl KeyBlock {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), value: 0.0, frame: 0.0, mute: false, lock_shape: false, flag: 0 }
    }
    pub fn selected(&self) -> bool { self.flag & FLAG_SEL != 0 }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyType { Relative, Absolute }
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeKeyList {
    pub blocks: Vec<KeyBlock>,
    /// 1-based active index (object shapenr); 0 = none.
    pub active: usize,
    pub key_type: KeyType,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectState {
    pub has_data: bool,
    pub object_editable: bool,
    pub object_override_library: bool,
    pub data_editable: bool,
    pub data_override_library: bool,
    pub edit_mode: bool,
    pub is_mesh: bool,
    pub shape_edit_mode: bool,
}
/// is_shapekey_editable.
pub fn is_shapekey_editable(ob: &ObjectState) -> bool {
    ob.has_data && ob.object_editable && !ob.object_override_library
        && ob.data_editable && !ob.data_override_library
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeKeyItem {
    pub index: usize,
    pub label: String,
    pub active: bool,
    pub selected: bool,
    /// Row greyed out (not editable, edit-mode restriction, or muted).
    pub row_inactive: bool,
    /// Right-side property shown: "frame" for absolute keys, "value"
    /// for relative non-basis keys, none for the basis.
    pub value_property: Option<&'static str>,
}
/// build_tree + build_row state for every block.
pub fn build_tree(list: &ShapeKeyList, ob: &ObjectState) -> Vec<ShapeKeyItem> {
    let editable = is_shapekey_editable(ob);
    let edit_restricted = ob.edit_mode && !(ob.is_mesh && ob.shape_edit_mode);
    list.blocks.iter().enumerate().map(|(index, kb)| ShapeKeyItem {
        index,
        label: kb.name.clone(),
        active: list.active == index + 1,
        selected: kb.selected(),
        row_inactive: !editable || edit_restricted || kb.mute,
        value_property: match list.key_type {
            KeyType::Absolute => Some("frame"),
            KeyType::Relative => if index > 0 { Some("value") } else { None },
        },
    }).collect()
}
/// on_activate: set active index (undo label returned for the caller).
pub fn activate(list: &mut ShapeKeyList, index: usize) -> Option<&'static str> {
    if index >= list.blocks.len() { return None; }
    list.active = index + 1;
    Some("Set Active Shape Key")
}
pub fn set_selected(list: &mut ShapeKeyList, index: usize, select: bool) {
    if let Some(kb) = list.blocks.get_mut(index) {
        if select { kb.flag |= FLAG_SEL; } else { kb.flag &= !FLAG_SEL; }
    }
}
/// Rename with uniquification against sibling names.
pub fn rename(list: &mut ShapeKeyList, index: usize, new_name: &str, ob: &ObjectState) -> bool {
    if !is_shapekey_editable(ob) || index >= list.blocks.len() || new_name.is_empty() { return false; }
    let mut name = new_name.to_string();
    if list.blocks.iter().enumerate().any(|(i, kb)| i != index && kb.name == name) {
        for suffix in 1..1000 {
            let cand = format!("{new_name}.{suffix:03}");
            if !list.blocks.iter().any(|kb| kb.name == cand) { name = cand; break; }
        }
    }
    list.blocks[index].name = name;
    true
}
/// delete_item: blocked in edit mode or when not editable.
pub fn delete_item(list: &mut ShapeKeyList, index: usize, ob: &ObjectState) -> bool {
    if ob.edit_mode || !is_shapekey_editable(ob) || index >= list.blocks.len() { return false; }
    list.blocks.remove(index);
    if list.active > list.blocks.len() { list.active = list.blocks.len(); }
    true
}
/// Drag controller creation gate.
pub fn can_drag(ob: &ObjectState) -> bool { !ob.edit_mode && is_shapekey_editable(ob) }
/// Selected indices offered as drag data; basis (index 0) excluded.
pub fn drag_indices(list: &ShapeKeyList) -> Vec<usize> {
    list.blocks.iter().enumerate()
        .filter(|(i, kb)| *i > 0 && kb.selected())
        .map(|(i, _)| i).collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation { Before, After }
/// can_drop: same key only, with the original's disabled hint.
pub fn can_drop(drag_is_shape_key: bool, drag_key_id: u32, target_key_id: u32, has_drag_data: bool)
    -> Result<(), Option<&'static str>>
{
    if !drag_is_shape_key || !has_drag_data { return Err(None); }
    if drag_key_id != target_key_id {
        return Err(Some("Cannot drag & drop Shape Keys between different keys."));
    }
    Ok(())
}
/// drop_tooltip.
pub fn drop_tooltip(location: DropLocation, drop_index: usize, drop_name: &str) -> String {
    match location {
        DropLocation::Before if drop_index == 0 => "Cannot move above basis shape key".to_string(),
        DropLocation::Before => format!("Move Selected Keys above {drop_name}"),
        DropLocation::After => format!("Move Selected Keys below {drop_name}"),
    }
}
fn move_block(list: &mut ShapeKeyList, from: usize, to: usize) {
    if from >= list.blocks.len() || to >= list.blocks.len() || from == to { return; }
    let block = list.blocks.remove(from);
    list.blocks.insert(to, block);
    // Keep the active marker on the same block.
    if list.active == from + 1 { list.active = to + 1; }
    else if from < list.active - 1 && to >= list.active - 1 { list.active -= 1; }
    else if from > list.active - 1 && to <= list.active - 1 { list.active += 1; }
}
/// on_drop reorder: move dragged blocks (by name, stable across moves)
/// before/after the drop target; basis can never be displaced upward.
/// Returns the undo label on success.
pub fn on_drop(list: &mut ShapeKeyList, drag_names: &[String], drop_index: usize, location: DropLocation)
    -> Option<&'static str>
{
    if drop_index >= list.blocks.len() { return None; }
    if location == DropLocation::Before && drop_index == 0 { return None; }
    let first_drag = list.blocks.iter().position(|kb| Some(&kb.name) == drag_names.first())?;
    let mut target = drop_index;
    match location {
        DropLocation::Before => { if first_drag < target { target -= 1; } }
        DropLocation::After => { if first_drag > target { target += 1; } }
    }
    for (i, name) in drag_names.iter().enumerate() {
        let Some(drag_index) = list.blocks.iter().position(|kb| &kb.name == name) else { continue };
        if drag_index == 0 { continue; }
        if i > 0 && drag_index > target { target += 1; }
        move_block(list, drag_index, target.min(list.blocks.len() - 1));
    }
    Some("Drop Active Shape Key")
}
/// template_tree configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemplateConfig {
    pub view_name: &'static str,
    pub context_menu_title: &'static str,
    pub default_rows: usize,
    pub flat: bool,
    pub multiselect: bool,
}
pub const TEMPLATE: TemplateConfig = TemplateConfig {
    view_name: VIEW_NAME, context_menu_title: CONTEXT_MENU_TITLE,
    default_rows: DEFAULT_ROWS, flat: true, multiselect: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn editable() -> ObjectState {
        ObjectState { has_data: true, object_editable: true, object_override_library: false,
                      data_editable: true, data_override_library: false,
                      edit_mode: false, is_mesh: true, shape_edit_mode: false }
    }
    fn list() -> ShapeKeyList {
        ShapeKeyList { blocks: vec![KeyBlock::new("Basis"), KeyBlock::new("Smile"), KeyBlock::new("Blink")],
                       active: 2, key_type: KeyType::Relative }
    }
    #[test] fn tree_items() {
        let items = build_tree(&list(), &editable());
        assert_eq!(items.len(), 3);
        assert!(items[1].active);
        assert_eq!(items[0].value_property, None);
        assert_eq!(items[1].value_property, Some("value"));
    }
    #[test] fn drop_reorder() {
        let mut l = list();
        assert_eq!(on_drop(&mut l, &["Blink".to_string()], 1, DropLocation::Before), Some("Drop Active Shape Key"));
        let names: Vec<&str> = l.blocks.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, vec!["Basis", "Blink", "Smile"]);
        assert_eq!(on_drop(&mut l, &["Blink".to_string()], 0, DropLocation::Before), None);
    }
    #[test] fn rename_delete_gates() {
        let mut l = list();
        assert!(rename(&mut l, 1, "Blink", &editable()));
        assert_eq!(l.blocks[1].name, "Blink.001");
        let mut ob = editable(); ob.edit_mode = true;
        assert!(!delete_item(&mut l, 1, &ob));
        assert!(delete_item(&mut l, 1, &editable()));
    }
}
