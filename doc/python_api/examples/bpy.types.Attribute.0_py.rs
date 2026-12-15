//! Geometry attributes: domains, types, foreach_get/set (documentation).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Attribute.0.py";
pub const ORIGINAL_LINES: u32 = 114;
pub const STATUS: &str = "written-partial: bpy attributes and numpy buffers (attribute model and bulk access logic)";
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Domain{ Point, Curve, Face }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AttrType{ Float, Int, FloatVector, FloatColor }
impl AttrType{ pub fn value_prop(&self)->&'static str{ match self{
    AttrType::FloatVector=>"vector",AttrType::FloatColor=>"color",_=>"value" } } }
#[derive(Clone,Debug,PartialEq)] pub struct Attribute{ pub name:String,
    pub attr_type:AttrType, pub domain:Domain, pub data:Vec<f64> }
impl Attribute{ pub fn is_hidden(&self)->bool{ self.name.starts_with('.') }
    pub fn is_required(&self)->bool{ self.name=="position" } }
#[derive(Clone,Debug,Default,PartialEq)] pub struct Attributes{ pub items:Vec<Attribute> }
impl Attributes{
    pub fn new_attr(&mut self,name:&str,t:AttrType,d:Domain,size:usize)->&mut Attribute{
        self.items.push(Attribute{name:name.into(),attr_type:t,domain:d,
            data:vec![0.0;size]}); self.items.last_mut().unwrap() }
    pub fn get(&self,name:&str)->Option<&Attribute>{
        self.items.iter().find(|a|a.name==name) }
    pub fn remove(&mut self,name:&str)->bool{
        match self.items.iter().position(|a|a.name==name){
            Some(i) if !self.items[i].is_required()=>{self.items.remove(i);true}
            _=>false } }
    pub fn domain_size(&self,domain:Domain)->usize{
        self.items.iter().filter(|a|a.domain==domain)
            .map(|a|a.data.len()).max().unwrap_or(0) } }
pub fn foreach_get(attr:&Attribute)->Vec<f64>{ attr.data.clone() }
pub fn foreach_set(attr:&mut Attribute,values:&[f64]){ attr.data.copy_from_slice(values); }
pub fn ravel(vectors:&[[f64;3]])->Vec<f64>{
    vectors.iter().flat_map(|v|v.iter().copied()).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn attributes(){ let mut attrs=Attributes::default();
        attrs.new_attr("radius",AttrType::Float,Domain::Point,3);
        foreach_set(attrs.items.last_mut().unwrap(),&[0.1,0.2,0.3]);
        assert_eq!(foreach_get(attrs.get("radius").unwrap()),vec![0.1,0.2,0.3]);
        assert_eq!(attrs.domain_size(Domain::Point),3);
        assert_eq!(ravel(&[[0.1,0.2,0.3]]),vec![0.1,0.2,0.3]);
        attrs.new_attr("position",AttrType::FloatVector,Domain::Point,3);
        assert!(!attrs.remove("position")); assert!(attrs.remove("radius")); } }
