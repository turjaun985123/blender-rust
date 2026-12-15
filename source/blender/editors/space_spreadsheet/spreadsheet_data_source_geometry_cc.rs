//! Geometry data sources: default columns, selection filtering, bundle/list/closure/single-value sources.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_data_source_geometry.cc";
pub const ORIGINAL_LINES: u32 = 1341;
pub const STATUS: &str = "written-partial: live GeometrySet/attribute access, BMesh selection masks, OpenVDB grids and viewer-node log lookup replaced by stand-in tables";

use std::collections::BTreeMap;

/// Cell variants (local stand-in, same shapes as the column-values module).
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    Bool(bool), Int(i64), Float(f32), Float2([f32; 2]), Float3([f32; 3]),
    Float4([f32; 4]), Text(String), ByteColor([u8; 4]), Unknown,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Column {
    pub name: String,
    pub display_name: String,
    pub values: Vec<CellValue>,
    pub is_extra: bool,
}
impl Column {
    fn new(name: &str, values: Vec<CellValue>) -> Self {
        Self { name: name.into(), display_name: name.into(), values, is_extra: false }
    }
}

/// Attribute table for one component/domain.
#[derive(Clone, Debug, Default)]
pub struct AttributeTable {
    pub domain_size: usize,
    /// name -> (values, is_internal)
    pub attributes: BTreeMap<String, (Vec<CellValue>, bool)>,
    /// Selection per row of the *original* geometry, when available.
    pub selection: Option<Vec<bool>>,
}

/// Internal attribute names hidden unless internal attributes are shown.
/// Names starting with '.' are internal by convention in the original.
pub fn is_internal_attribute(name: &str) -> bool { name.starts_with('.') }

/// Whether an attribute is displayed for the given settings. The selection
/// attribute of the shown domain is handled by the selection filter instead.
pub fn display_attribute(name: &str, show_internal: bool) -> bool {
    if name == ".selection" && !show_internal { return false; }
    show_internal || !is_internal_attribute(name)
}

/// Debug columns prepended for meshes (original index / corner mapping).
pub fn mesh_debug_column_names(domain: &str) -> Vec<&'static str> {
    match domain {
        "corner" => vec!["Corner Start", "Corner Size"],
        "face" => vec!["Corner Start", "Corner Size"],
        _ => vec!["Original Index"],
    }
}

/// Geometry data source over a stand-in attribute table.
#[derive(Clone, Debug, Default)]
pub struct GeometryDataSource {
    pub table: AttributeTable,
    pub component_label: String,
    pub domain_label: String,
    pub show_internal_attributes: bool,
    pub layer_index: i32,
    pub has_original_object: bool,
    pub debug_columns: Vec<Column>,
}
impl GeometryDataSource {
    pub fn new(table: AttributeTable, component_label: &str, domain_label: &str) -> Self {
        Self {
            table, component_label: component_label.into(),
            domain_label: domain_label.into(), show_internal_attributes: false,
            layer_index: -1, has_original_object: false, debug_columns: Vec::new(),
        }
    }
    pub fn tot_rows(&self) -> i32 { self.table.domain_size as i32 }
    pub fn has_selection_filter(&self) -> bool {
        self.has_original_object && self.table.selection.is_some()
    }
    /// Row indices kept by the selection filter (all rows when unavailable).
    pub fn apply_selection_filter(&self) -> Vec<usize> {
        match &self.table.selection {
            Some(sel) if self.has_original_object => {
                sel.iter().enumerate().filter(|(_, s)| **s).map(|(i, _)| i).collect()
            }
            _ => (0..self.table.domain_size).collect(),
        }
    }
    pub fn foreach_default_column_ids(&self, f: &mut dyn FnMut(&str, bool)) {
        for col in &self.debug_columns { f(&col.name, true); }
        for name in self.table.attributes.keys() {
            if display_attribute(name, self.show_internal_attributes) { f(name, false); }
        }
    }
    pub fn default_column_names(&self) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        self.foreach_default_column_ids(&mut |n, e| out.push((n.to_string(), e)));
        out
    }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        if let Some(c) = self.debug_columns.iter().find(|c| c.name == name) {
            return Some(c.clone());
        }
        let (values, _) = self.table.attributes.get(name)?;
        let mut col = Column::new(name, values.clone());
        if self.layer_index >= 0 {
            col.display_name = format!("{name} (Layer)");
        }
        Some(col)
    }
}

/// Selection mask propagation helpers (vertex/edge/face/corner domains).
/// A face is selected when all its corners' vertices are selected; an edge
/// when both endpoints are; a corner follows its vertex.
pub fn calc_selection_mask_faces(face_vertices: &[Vec<usize>], vert_sel: &[bool]) -> Vec<bool> {
    face_vertices.iter()
        .map(|vs| !vs.is_empty() && vs.iter().all(|v| vert_sel.get(*v).copied().unwrap_or(false)))
        .collect()
}
pub fn calc_selection_mask_edges(edges: &[(usize, usize)], vert_sel: &[bool]) -> Vec<bool> {
    edges.iter().map(|(a, b)| {
        vert_sel.get(*a).copied().unwrap_or(false) && vert_sel.get(*b).copied().unwrap_or(false)
    }).collect()
}
pub fn calc_selection_mask_corners(corner_vertex: &[usize], vert_sel: &[bool]) -> Vec<bool> {
    corner_vertex.iter().map(|v| vert_sel.get(*v).copied().unwrap_or(false)).collect()
}

/// Volume source: one row per grid, columns name/class/data type.
#[derive(Clone, Debug, Default)]
pub struct VolumeGridInfo {
    pub name: String,
    pub grid_class: String, // e.g. "Fog Volume", "Level Set"
    pub data_type: String,
}
#[derive(Clone, Debug, Default)]
pub struct VolumeDataSource { pub grids: Vec<VolumeGridInfo> }
impl VolumeDataSource {
    pub fn tot_rows(&self) -> i32 { self.grids.len() as i32 }
    pub fn default_column_names(&self) -> Vec<&'static str> {
        vec!["Grid Name", "Class", "Data Type"]
    }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        let values: Vec<CellValue> = match name {
            "Grid Name" => self.grids.iter().map(|g| CellValue::Text(g.name.clone())).collect(),
            "Class" => self.grids.iter().map(|g| CellValue::Text(g.grid_class.clone())).collect(),
            "Data Type" => self.grids.iter().map(|g| CellValue::Text(g.data_type.clone())).collect(),
            _ => return None,
        };
        Some(Column::new(name, values))
    }
}

/// Single volume grid source: voxel statistics as name/value rows.
#[derive(Clone, Debug, Default)]
pub struct VolumeGridDataSource {
    pub name: String,
    pub voxels: i64,
    pub tiles: i64,
    pub leaf_voxels: i64,
    pub min_voxel: [i32; 3],
    pub voxel_extent: [i32; 3],
}
impl VolumeGridDataSource {
    pub fn rows(&self) -> Vec<(String, CellValue)> {
        vec![
            ("Grid".into(), CellValue::Text(self.name.clone())),
            ("Voxels".into(), CellValue::Int(self.voxels)),
            ("Tiles".into(), CellValue::Int(self.tiles)),
            ("Leaf Voxels".into(), CellValue::Int(self.leaf_voxels)),
            ("Min Voxel".into(), CellValue::Text(format!("{:?}", self.min_voxel))),
            ("Voxel Extent".into(), CellValue::Text(format!("{:?}", self.voxel_extent))),
        ]
    }
    pub fn tot_rows(&self) -> i32 { self.rows().len() as i32 }
}

/// List source: a single "Value" column (plus index handled by the drawer).
#[derive(Clone, Debug, Default)]
pub struct ListDataSource { pub values: Vec<CellValue>, pub stored_as_single: bool }
impl ListDataSource {
    pub fn tot_rows(&self) -> i32 { if self.stored_as_single { 1 } else { self.values.len() as i32 } }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        if name != "Value" { return None; }
        let vals = if self.stored_as_single {
            self.values.first().cloned().into_iter().collect()
        } else { self.values.clone() };
        Some(Column::new("Value", vals))
    }
}

/// Bundle source: flattened key/value rows, nested bundles joined by '/'.
#[derive(Clone, Debug, Default)]
pub struct BundleDataSource { pub flat_items: Vec<(String, CellValue)> }
impl BundleDataSource {
    pub fn from_nested(items: &[(String, BundleItem)]) -> Self {
        let mut flat = Vec::new();
        collect_flat_items(items, "", &mut flat);
        Self { flat_items: flat }
    }
    pub fn tot_rows(&self) -> i32 { self.flat_items.len() as i32 }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        let values = match name {
            "Identifier" => self.flat_items.iter().map(|(k, _)| CellValue::Text(k.clone())).collect(),
            "Value" => self.flat_items.iter().map(|(_, v)| v.clone()).collect(),
            _ => return None,
        };
        Some(Column::new(name, values))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum BundleItem {
    Value(CellValue),
    Nested(Vec<(String, BundleItem)>),
}
pub fn collect_flat_items(
    items: &[(String, BundleItem)], parent: &str, out: &mut Vec<(String, CellValue)>,
) {
    for (key, item) in items {
        let path = if parent.is_empty() { key.clone() } else { format!("{parent}/{key}") };
        match item {
            BundleItem::Value(v) => out.push((path, v.clone())),
            BundleItem::Nested(inner) => collect_flat_items(inner, &path, out),
        }
    }
}

/// Closure signature source: name/type rows for inputs or outputs.
#[derive(Clone, Debug, Default)]
pub struct ClosureSignatureDataSource {
    pub inputs: Vec<(String, String)>,
    pub outputs: Vec<(String, String)>,
    pub show_inputs: bool,
}
impl ClosureSignatureDataSource {
    fn active(&self) -> &[(String, String)] {
        if self.show_inputs { &self.inputs } else { &self.outputs }
    }
    pub fn tot_rows(&self) -> i32 { self.active().len() as i32 }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        let values = match name {
            "Name" => self.active().iter().map(|(n, _)| CellValue::Text(n.clone())).collect(),
            "Type" => self.active().iter().map(|(_, t)| CellValue::Text(t.clone())).collect(),
            _ => return None,
        };
        Some(Column::new(name, values))
    }
}

/// Single-value source: exactly one row.
#[derive(Clone, Debug)]
pub struct SingleValueDataSource { pub value: CellValue }
impl SingleValueDataSource {
    pub fn tot_rows(&self) -> i32 { 1 }
    pub fn get_column_values(&self, name: &str) -> Option<Column> {
        if name == "Value" { Some(Column::new(name, vec![self.value.clone()])) } else { None }
    }
}

/// Instance reference kinds and their tree icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstanceReferenceKind { Object, Collection, GeometrySet, Empty }
pub fn get_instance_reference_icon(kind: InstanceReferenceKind) -> i32 {
    match kind {
        InstanceReferenceKind::Object => 3,
        InstanceReferenceKind::Collection => 2,
        InstanceReferenceKind::GeometrySet => 1,
        InstanceReferenceKind::Empty => 0,
    }
}

/// Resolve a bundle path (sequence of keys) against nested bundle items.
pub fn lookup_bundle_path<'a>(
    items: &'a [(String, BundleItem)], path: &[String],
) -> Option<&'a BundleItem> {
    let (first, rest) = path.split_first()?;
    let item = &items.iter().find(|(k, _)| k == first)?.1;
    if rest.is_empty() { return Some(item); }
    match item {
        BundleItem::Nested(inner) => lookup_bundle_path(inner, rest),
        BundleItem::Value(_) => None,
    }
}

/// Instance columns always offered for the instances domain.
pub fn instance_default_columns() -> Vec<&'static str> {
    vec!["Position", "Rotation", "Scale", "instance_transform"]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table() -> AttributeTable {
        let mut t = AttributeTable { domain_size: 3, ..Default::default() };
        t.attributes.insert("position".into(),
            (vec![CellValue::Float3([0.0; 3]); 3], false));
        t.attributes.insert(".selection".into(),
            (vec![CellValue::Bool(true); 3], true));
        t.selection = Some(vec![true, false, true]);
        t
    }
    #[test]
    fn internal_attributes_hidden() {
        let mut s = GeometryDataSource::new(table(), "Mesh", "Point");
        assert_eq!(s.default_column_names().len(), 1);
        s.show_internal_attributes = true;
        assert_eq!(s.default_column_names().len(), 2);
    }
    #[test]
    fn selection_filter_rows() {
        let mut s = GeometryDataSource::new(table(), "Mesh", "Point");
        assert_eq!(s.apply_selection_filter(), vec![0, 1, 2]);
        s.has_original_object = true;
        assert!(s.has_selection_filter());
        assert_eq!(s.apply_selection_filter(), vec![0, 2]);
    }
    #[test]
    fn face_selection_needs_all_vertices() {
        let sel = vec![true, true, false];
        assert_eq!(calc_selection_mask_faces(&[vec![0, 1], vec![1, 2]], &sel),
                   vec![true, false]);
    }
    #[test]
    fn bundle_flattening() {
        let items = vec![("a".to_string(), BundleItem::Nested(vec![
            ("b".to_string(), BundleItem::Value(CellValue::Int(2))),
        ]))];
        let src = BundleDataSource::from_nested(&items);
        assert_eq!(src.flat_items[0].0, "a/b");
        assert!(lookup_bundle_path(&items, &["a".into(), "b".into()]).is_some());
    }
}
