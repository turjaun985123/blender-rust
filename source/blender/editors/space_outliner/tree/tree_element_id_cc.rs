//! Rust equivalent of upstream Blender file `source/blender/editors/space_outliner/tree/tree_element_id.cc`.
//!
//! Factory from ID type to concrete element kind, expand poll, animation-data child.
//! Self-contained: local stand-in types replace DNA/RNA/UI handles; the
//! element types, names, icons and expansion rules mirror the original.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_id.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: concrete ID element construction modelled as kind dispatch over ID codes";
/// DNA tree-store element type `TSE_SOME_ID`.
pub const TSE_SOME_ID: i16 = 0;
/// DNA tree-store element type `TSE_ID_BASE`.
pub const TSE_ID_BASE: i16 = 36;
/// DNA tree-store element type `TSE_ANIM_DATA`.
pub const TSE_ANIM_DATA: i16 = 15;

/// Stand-in for a legacy outliner tree element: display name, tree-store
/// type, optional icon name, open/selected state and owned children.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub element_type: i16,
    pub icon: Option<&'static str>,
    pub closed: bool,
    pub selected: bool,
    pub index: i64,
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    pub fn new(name: impl Into<String>, element_type: i16) -> Self {
        Self { name: name.into(), element_type, icon: None, closed: false, selected: false, index: 0, children: Vec::new() }
    }
    pub fn with_icon(mut self, icon: &'static str) -> Self { self.icon = Some(icon); self }
    pub fn with_index(mut self, index: i64) -> Self { self.index = index; self }
    pub fn add(&mut self, child: TreeNode) { self.children.push(child); }
    /// Total nodes in this subtree, including self.
    pub fn count_recursive(&self) -> usize {
        1 + self.children.iter().map(|c| c.count_recursive()).sum::<usize>()
    }
    pub fn find_child(&self, name: &str) -> Option<&TreeNode> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Slash-joined path of names from this node down to `target`, if present.
    pub fn path_to(&self, target: &str) -> Option<String> {
        if self.name == target { return Some(self.name.clone()); }
        for c in &self.children {
            if let Some(p) = c.path_to(target) { return Some(format!("{}/{}", self.name, p)); }
        }
        None
    }
}
/// Tree-store flag: element is collapsed.
pub const TSE_CLOSED: i16 = 1 << 0;
/// Tree-store flag: element is selected.
pub const TSE_SELECTED: i16 = 1 << 1;
/// Whether a tree-store type carries a real ID pointer (DNA rule).
pub fn tse_is_real_id(element_type: i16) -> bool {
    !matches!(element_type, 1 | 33 | 16 | 26 | 27 | 28 | 30 | 31 | 32 | 36 | 37 | 47)
}

/// Concrete element kind chosen for an ID type code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdElementKind {
    Library, Scene, Mesh, Curve, MetaBall, Texture, LineStyle,
    GpencilLegacy, GreasePencil, Collection, Armature, Object, Action,
    Generic, None,
}
fn code(a: u8, b: u8) -> u16 { (a as u16) | ((b as u16) << 8) }
/// Dispatch on the two-character ID code. Shape keys get no element
/// here (handled by their base element); unknown/deprecated types none.
pub fn create_from_id(id_code: u16) -> IdElementKind {
    match id_code {
        c if c == code(b'L', b'I') => IdElementKind::Library,
        c if c == code(b'S', b'C') => IdElementKind::Scene,
        c if c == code(b'M', b'E') => IdElementKind::Mesh,
        c if c == code(b'C', b'U') => IdElementKind::Curve,
        c if c == code(b'M', b'B') => IdElementKind::MetaBall,
        c if c == code(b'T', b'E') => IdElementKind::Texture,
        c if c == code(b'L', b'S') => IdElementKind::LineStyle,
        c if c == code(b'G', b'D') => IdElementKind::GpencilLegacy,
        c if c == code(b'G', b'P') => IdElementKind::GreasePencil,
        c if c == code(b'G', b'R') => IdElementKind::Collection,
        c if c == code(b'A', b'R') => IdElementKind::Armature,
        c if c == code(b'O', b'B') => IdElementKind::Object,
        c if c == code(b'A', b'C') => IdElementKind::Action,
        c if c == code(b'K', b'E') => IdElementKind::None,
        c if [code(b'M',b'A'), code(b'L',b'T'), code(b'L',b'A'), code(b'C',b'A'),
              code(b'S',b'R'), code(b'W',b'O'), code(b'N',b'T'), code(b'B',b'R'),
              code(b'P',b'A'), code(b'M',b'C'), code(b'M',b'S'), code(b'L',b'P'),
              code(b'W',b'S'), code(b'C',b'V'), code(b'I',b'M'), code(b'T',b'X'),
              code(b'S',b'O'), code(b'P',b'C')].contains(&c) => IdElementKind::Generic,
        _ => IdElementKind::None,
    }
}
/// ID element state.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeElementID {
    pub id_name: String,
    pub id_code: u16,
    pub parent_type: Option<i16>,
    pub filter_id_type: u16,
    pub anim_data_present: bool,
    pub anim_data_has_content: bool,
}
impl TreeElementID {
    pub fn new(id_name: impl Into<String>, id_code: u16) -> Self {
        Self { id_name: id_name.into(), id_code, parent_type: None, filter_id_type: 0,
               anim_data_present: false, anim_data_has_content: false }
    }
    pub fn kind(&self) -> IdElementKind { create_from_id(self.id_code) }
    pub fn display_name(&self) -> &str {
        if self.id_name.len() > 2 { &self.id_name[2..] } else { &self.id_name }
    }
    pub fn expand_poll(&self) -> bool {
        self.parent_type != Some(TSE_ID_BASE) || self.filter_id_type != 0
    }
    /// Animation child only when anim-data exists and has content.
    pub fn expand(&self) -> Vec<TreeNode> {
        if self.anim_data_present && self.anim_data_has_content {
            vec![TreeNode::new("Animation", TSE_ANIM_DATA).with_icon("ICON_ANIM_DATA")]
        } else { Vec::new() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch() {
        assert_eq!(create_from_id(code(b'O', b'B')), IdElementKind::Object);
        assert_eq!(create_from_id(code(b'K', b'E')), IdElementKind::None);
        assert_eq!(create_from_id(code(b'M', b'A')), IdElementKind::Generic);
        assert_eq!(create_from_id(0), IdElementKind::None);
    }
    #[test]
    fn expand_animation() {
        let mut e = TreeElementID::new("OBCube", code(b'O', b'B'));
        assert!(e.expand().is_empty());
        e.anim_data_present = true; e.anim_data_has_content = true;
        assert_eq!(e.expand()[0].name, "Animation");
        assert_eq!(e.display_name(), "Cube");
    }
}
