// Library-override outliner elements: base, property and collection-operation rows.
// Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_overrides.cc";
pub const ORIGINAL_LINES: u32 = 555;
pub const STATUS: &str = "written-partial: live RNA pointer resolution, collection item lookup and warning text from IDOverrideLibraryProperty omitted";

use std::collections::HashMap;
pub type IconId = &'static str;
#[derive(Clone, Debug, PartialEq, Eq)] pub struct OwnerId(pub String);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverrideOperation { InsertAfter, InsertBefore, Replace, Noop, Add, Subtract, Multiply, Custom }
impl OverrideOperation {
    pub fn label(self) -> &'static str { match self {
        Self::InsertAfter | Self::InsertBefore => "Insert", Self::Replace => "Replace",
        Self::Noop => "No-op", Self::Add => "Add", Self::Subtract => "Subtract",
        Self::Multiply => "Multiply", Self::Custom => "Custom" } }
}
/// One override operation on a collection property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverrideOperationInfo {
    pub operation: OverrideOperation,
    pub label: Option<String>,
    pub tooltip: Option<String>,
    pub subitem_local_index: i32,
    pub flag_idpointer_match_reference: bool,
}
impl OverrideOperationInfo {
    pub fn display_label(&self) -> &str { self.label.as_deref().unwrap_or_else(|| self.operation.label()) }
    pub fn display_tooltip(&self) -> &str { self.tooltip.as_deref().unwrap_or("") }
    /// Icon of the collection item when it has a dedicated one, else override icon.
    pub fn icon(&self, collection_item_icon: Option<IconId>) -> IconId {
        match collection_item_icon { Some(i) if i != "ICON_DOT" => i, _ => "ICON_LIBRARY_DATA_OVERRIDE" }
    }
}
/// One overridden property with its operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverridePropertyInfo {
    pub rna_path: String,
    pub is_rna_path_valid: bool,
    pub operations: Vec<OverrideOperationInfo>,
}
impl OverridePropertyInfo {
    pub fn warning(&self) -> Option<&'static str> {
        if self.is_rna_path_valid { None } else { Some("Invalid RNA path") }
    }
}
/// Base element warning: set when any operation lacks the ID-pointer match flag
/// on a property whose path is otherwise valid.
pub fn base_warning(properties: &[OverridePropertyInfo]) -> Option<&'static str> {
    let bad = properties.iter().any(|p| p.operations.iter().any(|o| !o.flag_idpointer_match_reference));
    if bad { Some("Override operation does not match reference") } else { None }
}
/// Tree node built while walking an RNA path (label / property / operation rows).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverrideNode { pub kind: &'static str, pub name: String, pub children: Vec<OverrideNode> }
impl OverrideNode { fn new(kind: &'static str, name: impl Into<String>) -> Self { Self{kind,name:name.into(),children:Vec::new()} } }
/// Builds nested label elements for dotted / indexed RNA paths, reusing nodes
/// already created for a path prefix.
#[derive(Default)]
pub struct OverrideRnaPathTreeBuilder { pub path_map: HashMap<String, Vec<usize>> }
impl OverrideRnaPathTreeBuilder {
    pub fn new() -> Self { Self::default() }
    /// Split `a.b[2].c` into segments `["a", "b[2]", "c"]`.
    pub fn path_segments(path: &str) -> Vec<String> {
        path.split('.').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect()
    }
    /// Ensure label nodes for every prefix of `path` under `root`; returns the
    /// deepest node index path. Existing prefixes are reused, not duplicated.
    pub fn ensure_path(&mut self, root: &mut OverrideNode, path: &str) -> Vec<usize> {
        let mut prefix = String::new();
        let mut indices = Vec::new();
        let mut current: *mut OverrideNode = root;
        for segment in Self::path_segments(path) {
            if !prefix.is_empty() { prefix.push('.'); }
            prefix.push_str(&segment);
            if let Some(existing) = self.path_map.get(&prefix) {
                indices = existing.clone();
                // Walk to the existing node.
                current = root as *mut OverrideNode;
                for &i in &indices { current = unsafe { &raw mut (*current).children[i] }; }
                continue;
            }
            // SAFETY: `current` always points into `root`'s tree, which outlives
            // this call, and no other reference into the tree is held across
            // the push. This mirrors the upstream raw TreeElement* map.
            let node = unsafe { &mut *current };
            node.children.push(OverrideNode::new("TreeElementLabel", segment.clone()));
            indices.push(node.children.len() - 1);
            self.path_map.insert(prefix.clone(), indices.clone());
            current = node.children.last_mut().unwrap() as *mut OverrideNode;
        }
        indices
    }
    /// Attach a property (and its operation rows) at the end of its RNA path.
    pub fn build_property(&mut self, root: &mut OverrideNode, property: &OverridePropertyInfo) {
        let indices = self.ensure_path(root, &property.rna_path);
        let mut node = root;
        for &i in &indices { node = &mut node.children[i]; }
        node.kind = "TreeElementOverridesProperty";
        for op in &property.operations {
            node.children.push(OverrideNode::new(
                "TreeElementOverridesPropertyOperation", op.display_label().to_string()));
        }
    }
    /// Ensure every item of a collection is present, marking items that have an
    /// insert/replace operation. Returns (name, has_operation) per item.
    pub fn ensure_entire_collection(items: &[String], operations: &[OverrideOperationInfo])
        -> Vec<(String, bool)> {
        items.iter().enumerate().map(|(i, name)| {
            let has = operations.iter().any(|o| o.subitem_local_index == i as i32);
            (name.clone(), has)
        }).collect()
    }
}
/// Operation elements are only supported for collections; missing operation is an error.
pub fn make_operation_element(operation: Option<&OverrideOperationInfo>, is_collection: bool)
    -> Result<String, &'static str> {
    if !is_collection { return Err("Override operations are only supported for collections"); }
    let op = operation.ok_or("missing operation")?;
    Ok(op.display_label().to_string())
}
#[cfg(test)] mod tests { use super::*;
 fn op(idx: i32) -> OverrideOperationInfo { OverrideOperationInfo{operation:OverrideOperation::InsertAfter,
   label:None,tooltip:None,subitem_local_index:idx,flag_idpointer_match_reference:true} }
 #[test] fn path_reuse_and_operations(){
   let mut b=OverrideRnaPathTreeBuilder::new();
   let mut root=OverrideNode::new("TreeElementOverridesBase","Cube");
   let p=OverridePropertyInfo{rna_path:"modifiers[0].strength".into(),is_rna_path_valid:true,operations:vec![op(0)]};
   b.build_property(&mut root,&p); b.build_property(&mut root,&p);
   assert_eq!(root.children.len(),1);
   assert_eq!(OverrideRnaPathTreeBuilder::path_segments("a.b[2].c"),vec!["a","b[2]","c"]);
   assert!(make_operation_element(None,true).is_err());
   assert_eq!(OverrideRnaPathTreeBuilder::ensure_entire_collection(
     &["x".into(),"y".into()],&[op(1)]),vec![("x".to_string(),false),("y".to_string(),true)]);
 }
}
