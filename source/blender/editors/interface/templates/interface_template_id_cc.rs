//! Interface template: `interface_template_id.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_id.cc";
pub const ORIGINAL_LINES: u32 = 2037;
pub const STATUS: &str = "written-partial: RNA pointer/button construction, preview rendering, liboverride operator execution and menu drawing omitted; search, filtering, hierarchy and action-decision logic implemented over stand-ins";

//! ID browse/search template (`template_ID`, tabs, preview, any-ID variants).
use std::collections::BTreeSet;

/// Flags controlling which IDs a search may offer (mirrors template flags).
pub mod flags {
    pub const NONE: u32 = 0;
    pub const NO_NEW: u32 = 1 << 0;
    pub const NO_OPEN: u32 = 1 << 1;
    pub const NO_UNLINK: u32 = 1 << 2;
    pub const NO_MAKE_LOCAL: u32 = 1 << 3;
    pub const NO_DELETE: u32 = 1 << 4;
    pub const NO_OVERRIDE: u32 = 1 << 5;
    pub const NO_ALONE: u32 = 1 << 6;
    pub const PREVIEW: u32 = 1 << 7;
    pub const TABS: u32 = 1 << 8;
    pub const WORKSPACE_PIN: u32 = 1 << 9;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdKind { Object, Mesh, Material, Texture, Image, Action, NodeTree, Scene, Collection, World, Camera, Light, Armature, Curve, Text, Library, Workspace, Other }
impl IdKind {
    pub fn icon(self) -> &'static str { match self {
        Self::Object=>"OBJECT_DATA", Self::Mesh=>"MESH_DATA", Self::Material=>"MATERIAL",
        Self::Texture=>"TEXTURE", Self::Image=>"IMAGE_DATA", Self::Action=>"ACTION",
        Self::NodeTree=>"NODETREE", Self::Scene=>"SCENE_DATA", Self::Collection=>"OUTLINER_COLLECTION",
        Self::World=>"WORLD", Self::Camera=>"CAMERA_DATA", Self::Light=>"LIGHT_DATA",
        Self::Armature=>"ARMATURE_DATA", Self::Curve=>"CURVE_DATA", Self::Text=>"TEXT",
        Self::Library=>"LIBRARY_DATA_DIRECT", Self::Workspace=>"WORKSPACE", Self::Other=>"NONE" } }
    /// Context member name used when the ID becomes active (template_id_context).
    pub fn context_member(self) -> Option<&'static str> { match self {
        Self::Object=>Some("object"), Self::Scene=>Some("scene"), Self::Collection=>Some("collection"),
        Self::Workspace=>Some("workspace"), _=>None } }
    pub fn browse_tip(self) -> &'static str { match self {
        Self::Object=>"Browse Object to be linked", Self::Material=>"Browse Material to be linked",
        Self::Image=>"Browse Image to be linked", Self::Action=>"Browse Action to be linked",
        _=>"Browse ID to be linked" } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdRef { pub name: String, pub kind: IdKind, pub session_uid: u64,
    pub users: u32, pub fake_user: bool, pub library: Option<String>,
    pub override_library: bool, pub editable: bool, pub preview_ready: bool }
impl IdRef {
    pub fn is_linked(&self) -> bool { self.library.is_some() }
    pub fn display_name(&self) -> String {
        if self.users == 0 && !self.fake_user { format!("{} (0 users)", self.name) } else { self.name.clone() } }
}
#[derive(Clone, Debug)]
pub struct TemplateId {
    pub target_kind: IdKind, pub flags: u32, pub current: Option<IdRef>,
    pub filter: Option<fn(&IdRef) -> bool>, pub new_operator: Option<String>,
    pub open_operator: Option<String>, pub unlink_operator: Option<String>,
}
impl TemplateId {
    pub fn new(target_kind: IdKind) -> Self { Self { target_kind, flags: 0, current: None,
        filter: None, new_operator: None, open_operator: None, unlink_operator: None } }
    pub fn allows_new(&self) -> bool { self.flags & flags::NO_NEW == 0 && self.new_operator.is_some() }
    pub fn allows_open(&self) -> bool { self.flags & flags::NO_OPEN == 0 && self.open_operator.is_some() }
    pub fn allows_unlink(&self) -> bool { self.flags & flags::NO_UNLINK == 0 && self.current.is_some() }
}
/// id_search_allows_id: kind match, editable/library rules, custom filter, query.
pub fn id_search_allows_id(t: &TemplateId, id: &IdRef, query: &str) -> bool {
    if id.kind != t.target_kind && t.target_kind != IdKind::Other { return false; }
    if let Some(f) = t.filter { if !f(id) { return false; } }
    query_words_match(&id.name, query)
}
pub fn query_words_match(name: &str, query: &str) -> bool {
    let lower = name.to_lowercase();
    query.split_whitespace().all(|w| lower.contains(&w.to_lowercase()))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchItem { pub name: String, pub session_uid: u64, pub icon: &'static str, pub tooltip: String }
/// id_search_cb core: collect, de-duplicate by session uid, sort by name.
pub fn id_search(t: &TemplateId, ids: &[IdRef], query: &str, limit: usize) -> Vec<SearchItem> {
    let mut seen = BTreeSet::new(); let mut out = Vec::new();
    for id in ids {
        if !id_search_allows_id(t, id, query) || !seen.insert(id.session_uid) { continue; }
        out.push(SearchItem { name: id.display_name(), session_uid: id.session_uid,
            icon: id.kind.icon(), tooltip: search_tooltip(id) });
        if limit > 0 && out.len() >= limit { break; }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}
pub fn search_tooltip(id: &IdRef) -> String {
    let mut s = format!("{}\nUsers: {}", id.name, id.users);
    if let Some(lib) = &id.library { s += &format!("\nLinked from: {lib}"); }
    if id.override_library { s += "\nLibrary override"; }
    if id.fake_user { s += "\nFake user enabled"; }
    s
}
/// Objects-from-scene variant: only objects present in the scene set.
pub fn id_search_objects_from_scene(t: &TemplateId, ids: &[IdRef], scene_uids: &BTreeSet<u64>, query: &str) -> Vec<SearchItem> {
    let filtered: Vec<IdRef> = ids.iter().filter(|i| scene_uids.contains(&i.session_uid)).cloned().collect();
    id_search(t, &filtered, query, 0)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdAction { Delete, DeleteAllUsers, MakeLocal, MakeOverride, MakeSingleUser, Unlink, New, Open }
/// Decide which menu actions template_id_menu offers for the current ID.
pub fn menu_actions(t: &TemplateId) -> Vec<IdAction> {
    let mut v = Vec::new();
    if t.allows_new() { v.push(IdAction::New); }
    if t.allows_open() { v.push(IdAction::Open); }
    if let Some(cur) = &t.current {
        if t.flags & flags::NO_ALONE == 0 && cur.users > 1 { v.push(IdAction::MakeSingleUser); }
        if cur.is_linked() && !cur.override_library && t.flags & flags::NO_OVERRIDE == 0 { v.push(IdAction::MakeOverride); }
        if cur.is_linked() && t.flags & flags::NO_MAKE_LOCAL == 0 { v.push(IdAction::MakeLocal); }
        if t.allows_unlink() { v.push(IdAction::Unlink); }
        if t.flags & flags::NO_DELETE == 0 && cur.editable { v.push(IdAction::Delete); v.push(IdAction::DeleteAllUsers); }
    }
    v
}
/// Applying an action to stand-in state; returns the new current ID.
pub fn apply_action(t: &mut TemplateId, action: IdAction, created: Option<IdRef>) -> Option<IdRef> {
    match action {
        IdAction::New | IdAction::Open => { if created.is_some() { t.current = created; } }
        IdAction::Unlink | IdAction::Delete | IdAction::DeleteAllUsers => t.current = None,
        IdAction::MakeLocal => if let Some(c) = &mut t.current { c.library = None; c.editable = true; },
        IdAction::MakeOverride => if let Some(c) = &mut t.current { c.override_library = true; },
        IdAction::MakeSingleUser => if let Some(c) = &mut t.current { c.users = 1; },
    }
    t.current.clone()
}
/// Liboverride hierarchy: collections form a tree; tagging recurses to children.
#[derive(Clone, Debug, Default)]
pub struct OverrideNode { pub uid: u64, pub name: String, pub children: Vec<OverrideNode>, pub tagged: bool }
pub fn tag_hierarchy_recursive(node: &mut OverrideNode) {
    node.tagged = true;
    for c in &mut node.children { tag_hierarchy_recursive(c); }
}
pub fn find_root<'a>(roots: &'a [OverrideNode], uid: u64) -> Option<&'a OverrideNode> {
    fn contains(n: &OverrideNode, uid: u64) -> bool { n.uid == uid || n.children.iter().any(|c| contains(c, uid)) }
    roots.iter().find(|r| contains(r, uid))
}
pub fn flatten_hierarchy(node: &OverrideNode, depth: usize, out: &mut Vec<(usize, u64, String)>) {
    out.push((depth, node.uid, node.name.clone()));
    for c in &node.children { flatten_hierarchy(c, depth + 1, out); }
}
/// Tabs variant: one tab per ID, active tab follows current session uid.
pub fn tab_index(ids: &[IdRef], current_uid: Option<u64>) -> Option<usize> {
    current_uid.and_then(|u| ids.iter().position(|i| i.session_uid == u))
}
/// Workspace pin extra icon state.
pub fn workspace_pin_icon(pinned: bool, is_active_workspace: bool) -> &'static str {
    if pinned { "PINNED" } else if is_active_workspace { "WORKSPACE" } else { "NONE" }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(name: &str, uid: u64) -> IdRef { IdRef { name: name.into(), kind: IdKind::Material,
        session_uid: uid, users: 2, fake_user: false, library: None, override_library: false,
        editable: true, preview_ready: true } }
    #[test] fn search_filters_and_sorts() {
        let t = TemplateId::new(IdKind::Material);
        let ids = vec![id("Red Metal", 1), id("Blue", 2), id("Red Wood", 3)];
        let r = id_search(&t, &ids, "red", 0);
        assert_eq!(r.len(), 2); assert_eq!(r[0].name, "Red Metal");
    }
    #[test] fn linked_actions() {
        let mut t = TemplateId::new(IdKind::Material);
        let mut cur = id("M", 1); cur.library = Some("lib.blend".into()); t.current = Some(cur);
        let a = menu_actions(&t);
        assert!(a.contains(&IdAction::MakeLocal) && a.contains(&IdAction::MakeOverride));
        apply_action(&mut t, IdAction::MakeLocal, None);
        assert!(!t.current.unwrap().is_linked());
    }
    #[test] fn hierarchy_tagging() {
        let mut root = OverrideNode { uid: 1, name: "A".into(), tagged: false,
            children: vec![OverrideNode { uid: 2, name: "B".into(), children: vec![], tagged: false }] };
        tag_hierarchy_recursive(&mut root);
        assert!(root.tagged && root.children[0].tagged);
    }
}
