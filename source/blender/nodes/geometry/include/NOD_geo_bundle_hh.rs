//! Bundle item accessors (combine/separate) and name validation.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/include/NOD_geo_bundle.hh";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str = "written-partial: separate-bundle accessor shares combine model; RNA/UI list registration omitted";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Bool, Vector, Color, Geometry, String, Object,
    Collection, Material, Image, Rotation, Matrix, Bundle, Closure, List, Grid, Menu, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef { pub direction: Direction, pub socket_type: SocketType, pub name: &'static str }
pub type Vec3 = [f32; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l=v_len(a); if l>1e-8 { v_scale(a,1.0/l) } else { [0.0;3] } }
pub fn socket_named(name: &str, direction: Direction) -> Option<&'static SocketDef> {
    SOCKETS.iter().find(|s| s.name==name && s.direction==direction) }

pub const SOCKETS: &[SocketDef] = &[
];


pub const NODE_IDNAME: &str = "NodeCombineBundle";
pub const OPERATOR_IDNAMES: &[&str] = &["NODE_OT_combine_bundle_item_add", "NODE_OT_combine_bundle_item_remove", "NODE_OT_combine_bundle_item_move"];
pub const SUPPORTED_SOCKET_TYPES: &[SocketType] = &[SocketType::Float, SocketType::Int, SocketType::Bool, SocketType::Vector, SocketType::Color, SocketType::Geometry, SocketType::String, SocketType::Object, SocketType::Collection, SocketType::Material, SocketType::Image, SocketType::Rotation, SocketType::Matrix, SocketType::Bundle, SocketType::Closure, SocketType::List, SocketType::Grid];
pub fn supports_socket_type(t: SocketType) -> bool { SUPPORTED_SOCKET_TYPES.contains(&t) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item { pub identifier: i32, pub name: String, pub socket_type: SocketType }
impl Item { pub fn socket_identifier(&self) -> String { format!("Item_{}", self.identifier) } }
/// Dynamic socket-item list: add/remove/move/rename, unique names,
/// monotonically increasing identifiers (never reused after removal).
#[derive(Clone, Debug, Default)]
pub struct CombineBundleItemsAccessor { items: Vec<Item>, next_identifier: i32 }
impl CombineBundleItemsAccessor {
    pub fn new() -> Self { Self::default() }
    pub fn items(&self) -> &[Item] { &self.items }
    pub fn get_items_from_node(&self) -> &[Item] { &self.items }
    fn unique_name(&self, wanted: &str) -> String {
        let base = if wanted.trim().is_empty() { "Item" } else { wanted.trim() };
        if !self.items.iter().any(|i| i.name==base) { return base.to_string(); }
        let mut n=1; loop { let c=format!("{base}_{n}");
            if !self.items.iter().any(|i| i.name==c) { return c; } n+=1; } }
    pub fn add_item(&mut self, socket_type: SocketType, name: &str) -> Option<&Item> {
        if !supports_socket_type(socket_type) { return None; }
        let item=Item{ identifier:self.next_identifier, name:self.unique_name(name), socket_type };
        self.next_identifier+=1; self.items.push(item); self.items.last() }
    pub fn init_with_socket_type_and_name(&mut self, t: SocketType, name: &str) -> Option<&Item> {
        self.add_item(t, name) }
    pub fn remove_item(&mut self, index: usize) -> Option<Item> {
        if index<self.items.len() { Some(self.items.remove(index)) } else { None } }
    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from>=self.items.len() || to>=self.items.len() { return false; }
        let it=self.items.remove(from); self.items.insert(to,it); true }
    pub fn rename_item(&mut self, index: usize, name: &str) -> bool {
        if index>=self.items.len() || name.trim().is_empty() { return false; }
        if self.items.iter().enumerate().any(|(i,it)| i!=index && it.name==name.trim()) { return false; }
        self.items[index].name=name.trim().to_string(); true }
    pub fn copy_item(&self, index: usize) -> Option<Item> { self.items.get(index).cloned() }
    pub fn socket_identifier_for_item(&self, index: usize) -> Option<String> {
        self.items.get(index).map(|i| i.socket_identifier()) }
    pub fn find_by_name(&self, name: &str) -> Option<&Item> { self.items.iter().find(|i| i.name==name) }
}

pub const SEPARATE_NODE_IDNAME: &str = "NodeSeparateBundle";
pub const SEPARATE_OPERATOR_IDNAMES: &[&str] = &["NODE_OT_separate_bundle_item_add",
    "NODE_OT_separate_bundle_item_remove","NODE_OT_separate_bundle_item_move"];
pub const UI_LIST_IDNAMES: &[&str] = &["DATA_UL_combine_bundle_items","DATA_UL_separate_bundle_items"];
pub type SeparateBundleItemsAccessor = CombineBundleItemsAccessor;
pub fn socket_type_supported_in_bundle(t: SocketType) -> bool { supports_socket_type(t) }
/// Bundle item names must be non-empty and unique within the bundle.
pub fn validate_name(name: &str, existing: &[Item]) -> Result<String,String> {
    let n=name.trim();
    if n.is_empty() { return Err("Bundle item name must not be empty".into()); }
    if existing.iter().any(|i| i.name==n) { return Err(format!("Duplicate bundle item: {n}")); }
    Ok(n.to_string()) }
/// A bundle value: named, typed slots looked up by name on separate.
#[derive(Clone,Debug,Default)]
pub struct Bundle { pub slots: Vec<(String, SocketType, f64)> }
impl Bundle {
    pub fn insert(&mut self, name:&str, t:SocketType, v:f64)->bool{
        if self.slots.iter().any(|s|s.0==name){return false;}
        self.slots.push((name.into(),t,v)); true }
    pub fn get(&self,name:&str)->Option<(SocketType,f64)>{
        self.slots.iter().find(|s|s.0==name).map(|s|(s.1,s.2)) }
}



#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn accessor_roundtrip() {
        let mut a=CombineBundleItemsAccessor::new();
        assert!(a.add_item(SUPPORTED_SOCKET_TYPES[0],"Alpha").is_some());
        assert!(a.add_item(SUPPORTED_SOCKET_TYPES[0],"Alpha").is_some());
        assert_eq!(a.items()[1].name,"Alpha_1");
        assert!(a.move_item(1,0)); assert_eq!(a.items()[0].name,"Alpha_1");
        assert!(a.remove_item(0).is_some()); assert_eq!(a.items().len(),1);
        assert!(a.socket_identifier_for_item(0).is_some());
    }
    #[test] fn validate_and_bundle(){ assert!(validate_name(" ",&[]).is_err());
        let mut b=Bundle::default(); assert!(b.insert("x",SocketType::Float,2.0));
        assert!(!b.insert("x",SocketType::Float,3.0)); assert_eq!(b.get("x").unwrap().1,2.0); }
}
