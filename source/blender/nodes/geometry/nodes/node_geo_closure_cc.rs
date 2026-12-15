//! Closure zone input/output nodes and signature sync.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_closure.cc";
pub const ORIGINAL_LINES: u32 = 386;
pub const STATUS: &str = "written-partial: zone node pairing/sync in real node tree, blend IO and UI omitted; closure signature model";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Dynamic, name: "Item" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Closure, name: "Closure" },
];


pub const INPUT_IDNAME:&str="NodeClosureInput";
pub const OUTPUT_IDNAME:&str="NodeClosureOutput";
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ClosureItem{ pub name:String, pub socket_type:SocketType }
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct ClosureSignature{ pub inputs:Vec<ClosureItem>, pub outputs:Vec<ClosureItem> }
impl ClosureSignature{
    pub fn validate(&self)->Result<(),String>{
        for items in [&self.inputs,&self.outputs]{
            let mut seen:Vec<&str>=Vec::new();
            for it in items{
                if it.name.trim().is_empty(){return Err("Closure item name is empty".into());}
                if seen.contains(&it.name.as_str()){
                    return Err(format!("Duplicate closure item: {}",it.name));}
                seen.push(&it.name); } }
        Ok(()) }
    /// Sync: evaluate-side items are replaced by the closure signature.
    pub fn synced_evaluate_items(&self)->(Vec<ClosureItem>,Vec<ClosureItem>){
        (self.inputs.clone(),self.outputs.clone()) }
    pub fn label(&self)->String{
        format!("Closure ({} in, {} out)",self.inputs.len(),self.outputs.len()) }
}
/// A closure value binds a signature to captured input values (f64 stand-ins).
#[derive(Clone,Debug,PartialEq)]
pub struct Closure{ pub signature:ClosureSignature, pub captured:Vec<(String,f64)> }
impl Closure{
    pub fn evaluate(&self, inputs:&[(String,f64)],
        body:impl Fn(&[(String,f64)])->Vec<(String,f64)>)->Result<Vec<(String,f64)>,String>{
        self.signature.validate()?;
        for item in &self.signature.inputs{
            if !inputs.iter().any(|i|i.0==item.name){
                return Err(format!("Missing closure input: {}",item.name)); } }
        let mut all=self.captured.clone(); all.extend(inputs.iter().cloned());
        Ok(body(&all)) }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn closure(){ let sig=ClosureSignature{
            inputs:vec![ClosureItem{name:"x".into(),socket_type:SocketType::Float}],
            outputs:vec![ClosureItem{name:"y".into(),socket_type:SocketType::Float}]};
        let c=Closure{signature:sig,captured:vec![]};
        let out=c.evaluate(&[("x".into(),2.0)],|i|vec![("y".into(),i[0].1*3.0)]).unwrap();
        assert_eq!(out[0].1,6.0); assert!(c.evaluate(&[],|_|vec![]).is_err()); }
}
