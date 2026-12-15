//! Getter/setter and transform accessors for properties.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.5.py";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written-partial: bpy.props accessor registration, random enum and path checks (accessor logic over stand-ins)";
use std::collections::BTreeMap;
#[derive(Clone,Debug,Default,PartialEq)] pub struct Scene{ pub id_props:BTreeMap<String,String>,
    pub stored_array:[bool;2], pub stored_string:String }
impl Scene{
    pub fn get_float(&self)->f64{ self.id_props.get("testprop")
        .and_then(|v|v.parse().ok()).unwrap_or(0.0) }
    pub fn set_float(&mut self,value:f64){
        self.id_props.insert("testprop".into(),value.to_string()); }
    pub fn get_array(&self)->[bool;2]{
        [true,self.id_props.get("somebool").map(|v|v=="true").unwrap_or(true)] }
    pub fn set_array(&mut self,values:[bool;2]){
        self.id_props.insert("somebool".into(),(values[0]&&values[1]).to_string()); }
    pub fn get_array_transform(&self)->[bool;2]{ [true,self.stored_array[1]] }
    pub fn set_array_transform(&mut self,new_value:[bool;2]){
        self.stored_array=[true,new_value[0]&&new_value[1]]; }
    pub fn get_string_transform(&self,exists:impl Fn(&str)->bool)->String{
        if exists(&self.stored_string){self.stored_string.clone()}else{String::new()} }
    pub fn set_string_transform(&mut self,new_value:&str,exists:impl Fn(&str)->bool){
        if exists(new_value){ self.stored_string=new_value.into(); } } }
pub fn get_date(now:&str)->String{ now.to_string() } // read-only: get without set
pub const ENUM_ITEMS:[(&str,&str,i32);4]=[("RED","Red",1),("GREEN","Green",2),
    ("BLUE","Blue",3),("YELLOW","Yellow",4)];
pub fn enum_id(name:&str)->Option<i32>{
    ENUM_ITEMS.iter().find(|(n,_,_)|*n==name).map(|(_,_,i)|*i) }
pub fn enum_name(id:i32)->Option<&'static str>{
    ENUM_ITEMS.iter().find(|(_,_,i)|*i==id).map(|(n,_,_)|*n) }
pub fn set_enum(value:i32)->String{ format!("setting value {value}") }
pub const RULES:[&str;3]=["set without get is illegal","get without set is read-only",
    "array size must match vector size exactly"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn accessors(){ let mut s=Scene::default();
        assert_eq!(s.get_float(),0.0); s.set_float(7.5); assert_eq!(s.get_float(),7.5);
        assert_eq!(s.get_array(),[true,true]); s.set_array([true,false]);
        assert_eq!(s.get_array(),[true,false]);
        s.set_array_transform([true,false]); assert_eq!(s.get_array_transform(),[true,false]);
        s.stored_string="an/invalid/path".into();
        assert_eq!(s.get_string_transform(|_|false),"");
        s.set_string_transform("try\\to\\find\\me",|_|false);
        assert_eq!(s.stored_string,"an/invalid/path");
        assert_eq!(enum_id("BLUE"),Some(3)); assert_eq!(set_enum(3),"setting value 3"); } }
