//! Capture Attribute: evaluate fields on a domain and store as attributes.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_attribute_capture.cc";
pub const ORIGINAL_LINES: u32 = 339;
pub const STATUS: &str = "written-partial: real geometry attribute storage, anonymous-attribute lifetime and blend IO omitted";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Geometry" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Geometry" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Selection" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Selection" },
];


pub const NODE_IDNAME:&str="GeometryNodeCaptureAttribute";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Domain{ Point, Edge, Face, Corner, Curve, Instance }
#[derive(Clone,Debug,PartialEq)]
pub struct CaptureItem{ pub name:String, pub socket_type:SocketType, pub domain:Domain }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Geometry{ pub domain_sizes:Vec<(Domain,usize)>,
    pub attributes:Vec<(String,Domain,Vec<f64>)> }
impl Geometry{
    pub fn domain_size(&self,d:Domain)->usize{
        self.domain_sizes.iter().find(|x|x.0==d).map(|x|x.1).unwrap_or(0) }
    pub fn attribute(&self,name:&str)->Option<&Vec<f64>>{
        self.attributes.iter().find(|a|a.0==name).map(|a|&a.2) }
}
/// Capture each field onto its domain. Unselected elements keep the field
/// default (0 here); a field shorter than the domain is zero-padded, a
/// longer one truncated. Existing attributes of the same name are replaced.
pub fn node_geo_exec(mut geo:Geometry, selection:&[bool],
    items:&[(CaptureItem,Vec<f64>)])->Geometry{
    for (item,field) in items{
        let size=geo.domain_size(item.domain);
        let mut data=vec![0.0;size];
        for i in 0..size{
            let selected=selection.get(i).copied().unwrap_or(true);
            if selected { data[i]=field.get(i).copied().unwrap_or(0.0); } }
        geo.attributes.retain(|a|a.0!=item.name);
        geo.attributes.push((item.name.clone(),item.domain,data));
    }
    geo }
/// Attributes not referenced by any capture item are cleaned up when the
/// geometry leaves the node (anonymous attributes only, modeled by prefix).
pub fn clean_unused_attributes(geo:&mut Geometry, keep:&[&str]){
    geo.attributes.retain(|a| !a.0.starts_with('.') || keep.contains(&a.0.as_str())); }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn capture(){ let g=Geometry{domain_sizes:vec![(Domain::Point,3)],attributes:vec![]};
        let item=CaptureItem{name:"w".into(),socket_type:SocketType::Float,domain:Domain::Point};
        let out=node_geo_exec(g,&[true,false,true],&[(item,vec![1.0,2.0,3.0])]);
        assert_eq!(out.attribute("w").unwrap(),&vec![1.0,0.0,3.0]); }
}
