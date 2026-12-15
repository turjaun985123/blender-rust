//! Geometry node utilities implementation.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/node_geometry_util.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: RNA enum callbacks and UI search operators are stand-ins; poll/filter/error logic modeled";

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


pub const TREE_IDNAME:&str="GeometryNodeTree";
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeTypeBase{ pub idname:String, pub legacy_type:Option<i16>, pub allow_compositor:bool }
pub fn geo_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
    NodeTypeBase{idname:idname.into(),legacy_type,allow_compositor:false} }
pub fn geo_cmp_node_type_base(idname:&str,legacy_type:Option<i16>)->NodeTypeBase{
    NodeTypeBase{idname:idname.into(),legacy_type,allow_compositor:true} }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TreeKind{ Geometry, Compositor, Other }
pub fn geo_node_poll_default(kind:TreeKind)->Result<(),&'static str>{
    if kind==TreeKind::Geometry{Ok(())}else{Err("Not a geometry node tree")} }
pub fn geo_cmp_node_poll_default(kind:TreeKind)->Result<(),&'static str>{
    if matches!(kind,TreeKind::Geometry|TreeKind::Compositor){Ok(())}
    else{Err("Not a geometry or compositor node tree")} }
#[derive(Clone,Debug,Default)]
pub struct ExecParams{ pub is_tool:bool, pub errors:Vec<String> }
pub fn check_tool_context_and_error(p:&mut ExecParams)->bool{
    if p.is_tool{true}else{p.errors.push("Node must be run as tool".into());false} }
/// Tool nodes only appear in link search inside a tool tree.
pub fn search_link_ops_for_tool_node(is_tool_tree:bool, ops:&[&str])->Vec<String>{
    if is_tool_tree{ops.iter().map(|s|s.to_string()).collect()}else{Vec::new()} }
pub fn node_geo_sdf_grid_error_not_levelset(p:&mut ExecParams){
    p.errors.push("Grid is not a level set".into()); }
pub fn node_geo_exec_with_missing_openvdb(p:&mut ExecParams){
    p.errors.push("OpenVDB is not available".into()); }
pub fn node_geo_exec_with_too_old_openvdb(p:&mut ExecParams){
    p.errors.push("OpenVDB version is too old".into()); }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EnumItem{ pub identifier:&'static str, pub socket_type:SocketType }
pub const ATTRIBUTE_TYPE_ITEMS:&[EnumItem]=&[
    EnumItem{identifier:"FLOAT",socket_type:SocketType::Float},
    EnumItem{identifier:"INT",socket_type:SocketType::Int},
    EnumItem{identifier:"BOOLEAN",socket_type:SocketType::Bool},
    EnumItem{identifier:"FLOAT_VECTOR",socket_type:SocketType::Vector},
    EnumItem{identifier:"FLOAT_COLOR",socket_type:SocketType::Color},
    EnumItem{identifier:"QUATERNION",socket_type:SocketType::Rotation}];
pub fn generic_attribute_type_supported(item:&EnumItem)->bool{
    item.socket_type!=SocketType::String }
pub fn attribute_type_type_with_socket_fn()->Vec<EnumItem>{
    ATTRIBUTE_TYPE_ITEMS.iter().copied().filter(generic_attribute_type_supported).collect() }
pub fn grid_data_type_socket_items_filter_fn(items:&[EnumItem])->Vec<EnumItem>{
    items.iter().copied().filter(|i|matches!(i.socket_type,
        SocketType::Float|SocketType::Int|SocketType::Bool|SocketType::Vector)).collect() }
pub fn grid_socket_type_items_filter_fn(items:&[EnumItem])->Vec<EnumItem>{
    grid_data_type_socket_items_filter_fn(items) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn filters(){ assert_eq!(attribute_type_type_with_socket_fn().len(),6);
        assert!(search_link_ops_for_tool_node(false,&["x"]).is_empty());
        assert_eq!(search_link_ops_for_tool_node(true,&["x"]).len(),1); }
}
