//! Spreadsheet table lifecycle: ids, matching, garbage collection of tables/columns.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_table.cc";
pub const ORIGINAL_LINES: u32 = 407;
pub const STATUS: &str = "written-partial: BlendWriter/Reader serialisation and ID remapping replaced by value copies and string-key remap tables";

pub const TABLE_FLAG_MANUALLY_EDITED: u32 = 1 << 0;
pub const COLUMN_FLAG_UNAVAILABLE: u32 = 1 << 0;
/// Tables/columns beyond this count are candidates for removal when stale.
pub const MAX_TABLES_KEPT: usize = 32;
pub const MAX_COLUMNS_KEPT: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ClosureInputOutput { #[default] None = 0, Input = 1, Output = 2 }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BundleTreeViewPath {
    pub bundle_path: Vec<String>,
    pub closure_input_output: ClosureInputOutput,
}
pub fn spreadsheet_bundle_path_clear(path: &mut BundleTreeViewPath) {
    path.bundle_path.clear();
    path.closure_input_output = ClosureInputOutput::None;
}
pub fn spreadsheet_bundle_path_init_from(
    keys: &[String], closure: Option<ClosureInputOutput>, out: &mut BundleTreeViewPath,
) {
    out.bundle_path = keys.to_vec();
    out.closure_input_output = closure.unwrap_or_default();
}
pub fn copy_bundle_path(src: &BundleTreeViewPath) -> BundleTreeViewPath { src.clone() }
pub fn bundle_path_match(a: &BundleTreeViewPath, b: &BundleTreeViewPath) -> bool {
    a == b
}

/// Viewer-path element: label plus iteration (ignored when matching).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerPathElem {
    pub elem_type: u8,
    pub label: String,
    pub iteration: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableIdGeometry {
    pub viewer_path: Vec<ViewerPathElem>,
    pub instance_ids: Vec<i32>,
    pub component_type: u8,
    pub attribute_domain: u8,
    pub object_eval_state: u8,
    pub geometry_item_type: u8,
    pub bundle_path: BundleTreeViewPath,
    pub layer_index: i32,
}
pub fn spreadsheet_table_id_new_geometry() -> TableIdGeometry {
    TableIdGeometry { layer_index: -1, ..Default::default() }
}
pub fn spreadsheet_table_id_copy(src: &TableIdGeometry) -> TableIdGeometry {
    src.clone()
}
pub fn spreadsheet_table_id_copy_content_geometry(
    dst: &mut TableIdGeometry, src: &TableIdGeometry,
) {
    *dst = src.clone();
}
/// Freeing owned values is implicit; kept for API parity.
pub fn spreadsheet_table_id_free(_id: TableIdGeometry) {}
pub fn spreadsheet_table_id_free_content(id: &mut TableIdGeometry) {
    *id = spreadsheet_table_id_new_geometry();
}

/// Match ignores viewer-path iteration indices (loop iterations share a
/// table), everything else must be equal.
pub fn spreadsheet_table_id_match(a: &TableIdGeometry, b: &TableIdGeometry) -> bool {
    if a.component_type != b.component_type
        || a.attribute_domain != b.attribute_domain
        || a.object_eval_state != b.object_eval_state
        || a.geometry_item_type != b.geometry_item_type
        || a.layer_index != b.layer_index
        || a.instance_ids != b.instance_ids
        || !bundle_path_match(&a.bundle_path, &b.bundle_path)
        || a.viewer_path.len() != b.viewer_path.len()
    {
        return false;
    }
    a.viewer_path.iter().zip(&b.viewer_path).all(|(x, y)| {
        x.elem_type == y.elem_type && x.label == y.label
    })
}

/// Remap id labels through a rename table (stand-in for IDRemapper).
pub fn spreadsheet_table_id_remap_id(
    id: &mut TableIdGeometry, mappings: &[(String, String)],
) {
    for elem in &mut id.viewer_path {
        if let Some((_, new)) = mappings.iter().find(|(old, _)| old == &elem.label) {
            elem.label = new.clone();
        }
    }
}
/// Collect referenced id labels (stand-in for foreach_id).
pub fn spreadsheet_table_id_foreach_id(id: &TableIdGeometry) -> Vec<String> {
    id.viewer_path.iter().map(|e| e.label.clone()).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpreadsheetColumn {
    pub name: String,
    pub data_type: u8,
    pub flag: u32,
    pub width: f32,
    pub last_used: u32,
}
impl SpreadsheetColumn {
    pub fn is_available(&self) -> bool { self.flag & COLUMN_FLAG_UNAVAILABLE == 0 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpreadsheetTable {
    pub id: TableIdGeometry,
    pub columns: Vec<SpreadsheetColumn>,
    pub flag: u32,
    pub last_used: u32,
    pub column_use_clock: u32,
}
pub fn spreadsheet_table_new(id: TableIdGeometry) -> SpreadsheetTable {
    SpreadsheetTable { id, ..Default::default() }
}
pub fn spreadsheet_table_copy(src: &SpreadsheetTable) -> SpreadsheetTable {
    src.clone()
}
pub fn spreadsheet_table_free(_table: SpreadsheetTable) {}
pub fn spreadsheet_table_remap_id(
    table: &mut SpreadsheetTable, mappings: &[(String, String)],
) {
    spreadsheet_table_id_remap_id(&mut table.id, mappings);
}
pub fn spreadsheet_table_foreach_id(table: &SpreadsheetTable) -> Vec<String> {
    spreadsheet_table_id_foreach_id(&table.id)
}

/// Space-level table collection with a use clock.
#[derive(Clone, Debug, Default)]
pub struct SpaceTables {
    pub tables: Vec<SpreadsheetTable>,
    pub table_use_clock: u32,
}
pub fn spreadsheet_table_find<'a>(
    space: &'a SpaceTables, id: &TableIdGeometry,
) -> Option<&'a SpreadsheetTable> {
    space.tables.iter().find(|t| spreadsheet_table_id_match(&t.id, id))
}
pub fn spreadsheet_table_add(space: &mut SpaceTables, mut table: SpreadsheetTable) {
    space.table_use_clock += 1;
    table.last_used = space.table_use_clock;
    space.tables.push(table);
}
/// Move a table to the front and refresh its use time.
pub fn spreadsheet_table_move_to_front(space: &mut SpaceTables, index: usize) {
    if index >= space.tables.len() { return; }
    space.table_use_clock += 1;
    let mut table = space.tables.remove(index);
    table.last_used = space.table_use_clock;
    space.tables.insert(0, table);
}
/// Drop stale, never-manually-edited tables beyond the keep limit,
/// oldest first. Manually edited tables are always kept.
pub fn spreadsheet_table_remove_unused(space: &mut SpaceTables) {
    while space.tables.len() > MAX_TABLES_KEPT {
        let candidate = space.tables.iter().enumerate()
            .filter(|(_, t)| t.flag & TABLE_FLAG_MANUALLY_EDITED == 0)
            .min_by_key(|(_, t)| t.last_used)
            .map(|(i, _)| i);
        match candidate {
            Some(i) => { space.tables.remove(i); }
            None => break,
        }
    }
}
/// Drop stale unavailable columns beyond the keep limit, oldest first.
pub fn spreadsheet_table_remove_unused_columns(table: &mut SpreadsheetTable) {
    while table.columns.len() > MAX_COLUMNS_KEPT {
        let candidate = table.columns.iter().enumerate()
            .filter(|(_, c)| !c.is_available())
            .min_by_key(|(_, c)| c.last_used)
            .map(|(i, _)| i);
        match candidate {
            Some(i) => { table.columns.remove(i); }
            None => break,
        }
    }
}

/// Serialisation stand-ins: id/table to a flat string record and back
/// (the original writes DNA structs via BlendWriter).
pub fn spreadsheet_table_id_blend_write(id: &TableIdGeometry) -> Vec<String> {
    let mut out = vec![
        id.component_type.to_string(), id.attribute_domain.to_string(),
        id.object_eval_state.to_string(), id.geometry_item_type.to_string(),
        id.layer_index.to_string(),
    ];
    out.extend(id.viewer_path.iter().map(|e| e.label.clone()));
    out.extend(id.bundle_path.bundle_path.iter().cloned());
    out
}
pub fn spreadsheet_table_blend_write(table: &SpreadsheetTable) -> Vec<String> {
    let mut out = spreadsheet_table_id_blend_write(&table.id);
    out.extend(table.columns.iter().map(|c| c.name.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn id_with_iteration(iteration: i32) -> TableIdGeometry {
        let mut id = spreadsheet_table_id_new_geometry();
        id.viewer_path.push(ViewerPathElem {
            elem_type: 4, label: "Repeat".into(), iteration,
        });
        id
    }
    #[test]
    fn match_ignores_iteration() {
        assert!(spreadsheet_table_id_match(
            &id_with_iteration(0), &id_with_iteration(7)));
        let mut other = id_with_iteration(0);
        other.component_type = 1;
        assert!(!spreadsheet_table_id_match(&id_with_iteration(0), &other));
    }
    #[test]
    fn bundle_path_lifecycle() {
        let mut path = BundleTreeViewPath::default();
        spreadsheet_bundle_path_init_from(
            &["a".into(), "b".into()], Some(ClosureInputOutput::Input), &mut path);
        assert_eq!(path.bundle_path.len(), 2);
        spreadsheet_bundle_path_clear(&mut path);
        assert!(path.bundle_path.is_empty());
        assert_eq!(path.closure_input_output, ClosureInputOutput::None);
    }
    #[test]
    fn gc_keeps_manually_edited() {
        let mut space = SpaceTables::default();
        for i in 0..(MAX_TABLES_KEPT + 5) {
            let mut t = spreadsheet_table_new(spreadsheet_table_id_new_geometry());
            if i == 0 { t.flag |= TABLE_FLAG_MANUALLY_EDITED; }
            spreadsheet_table_add(&mut space, t);
        }
        spreadsheet_table_remove_unused(&mut space);
        assert_eq!(space.tables.len(), MAX_TABLES_KEPT);
        assert!(space.tables.iter()
            .any(|t| t.flag & TABLE_FLAG_MANUALLY_EDITED != 0));
    }
    #[test]
    fn find_and_move_to_front() {
        let mut space = SpaceTables::default();
        spreadsheet_table_add(&mut space,
            spreadsheet_table_new(id_with_iteration(1)));
        spreadsheet_table_add(&mut space,
            spreadsheet_table_new(spreadsheet_table_id_new_geometry()));
        assert!(spreadsheet_table_find(&space, &id_with_iteration(9)).is_some());
        spreadsheet_table_move_to_front(&mut space, 1);
        assert!(space.tables[0].id.viewer_path.is_empty());
    }
}
