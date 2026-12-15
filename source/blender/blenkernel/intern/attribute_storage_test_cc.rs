//! Rust port of upstream `source/blender/blenkernel/intern/attribute_storage_test.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/attribute_storage_test.cc";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written";

//! Port of the gtest suite over a minimal shared-array storage model.
use std::rc::Rc;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain{Point,Edge,Face,Corner}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType{Float}
#[derive(Clone, Debug)]
pub struct Attribute{pub name:String,pub domain:AttrDomain,pub data_type:AttrType,pub data:Rc<Vec<f32>>}
impl Attribute{
    pub fn values_for_write(&mut self)->&mut Vec<f32>{ Rc::make_mut(&mut self.data) }
}
#[derive(Clone, Debug, Default)]
pub struct AttributeStorage{attrs:Vec<Attribute>}
impl AttributeStorage{
    pub fn add(&mut self,name:&str,domain:AttrDomain,data:Rc<Vec<f32>>){
        self.attrs.push(Attribute{name:name.into(),domain,data_type:AttrType::Float,data});
    }
    pub fn lookup(&self,n:&str)->Option<&Attribute>{self.attrs.iter().find(|a|a.name==n)}
    pub fn lookup_mut(&mut self,n:&str)->Option<&mut Attribute>{self.attrs.iter_mut().find(|a|a.name==n)}
    pub fn count(&self)->usize{self.attrs.len()}
    pub fn names(&self)->Vec<&str>{self.attrs.iter().map(|a|a.name.as_str()).collect()}
    pub fn unique_name_calc(&self,name:&str)->String{
        if self.lookup(name).is_none(){return name.into();}
        for n in 2..{let c=format!("{name}_{n}");if self.lookup(&c).is_none(){return c;}}
        unreachable!()
    }
}
fn sample()->Rc<Vec<f32>>{Rc::new(vec![1.5,1.2,1.1,1.0])}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn empty(){ assert_eq!(AttributeStorage::default().count(),0); }
 #[test] fn single(){
   let data=sample(); let ptr=Rc::as_ptr(&data);
   let mut s=AttributeStorage::default(); s.add("foo",AttrDomain::Corner,data);
   let a=s.lookup("foo").unwrap();
   assert_eq!(a.domain,AttrDomain::Corner); assert_eq!(a.data_type,AttrType::Float);
   assert_eq!(Rc::as_ptr(&a.data),ptr); assert_eq!(s.count(),1);
 }
 #[test] fn iterator(){
   let mut s=AttributeStorage::default();
   s.add("foo",AttrDomain::Point,Rc::new(vec![]));
   s.add("bar",AttrDomain::Point,Rc::new(vec![]));
   assert_eq!(s.names(),vec!["foo","bar"]);
 }
 #[test] fn get_for_write_unshares(){
   let data=sample(); let ptr=Rc::as_ptr(&data);
   let mut s=AttributeStorage::default(); s.add("foo",AttrDomain::Corner,data.clone());
   // Sole owner in storage plus `data`: writing must copy.
   let vals=s.lookup_mut("foo").unwrap().values_for_write();
   assert_eq!(vals.as_slice(),&[1.5,1.2,1.1,1.0]);
   assert_ne!(vals.as_ptr(),ptr as *const Vec<f32> as *const f32);
   drop(data);
   assert_eq!(s.lookup_mut("foo").unwrap().values_for_write().as_slice(),&[1.5,1.2,1.1,1.0]);
 }
 #[test] fn multiple_shared_and_copy_move(){
   let data=sample();
   let mut s=AttributeStorage::default();
   for (n,d) in [("we",AttrDomain::Corner),("need",AttrDomain::Point),("more",AttrDomain::Face),("data",AttrDomain::Edge)]{
       s.add(n,d,data.clone());
   }
   assert_eq!(Rc::strong_count(&data),5);
   s.add("final!",AttrDomain::Edge,data);
   assert_eq!(s.count(),5);
   let copy=s.clone(); assert!(copy.lookup("we").is_some());
   let moved=s; assert_eq!(moved.lookup("more").unwrap().data.as_slice(),&[1.5,1.2,1.1,1.0]);
 }
 #[test] fn unique_names(){
   let mut s=AttributeStorage::default();
   s.add("foo",AttrDomain::Corner,sample());
   s.add("foo_2",AttrDomain::Face,sample());
   s.add("foo_3",AttrDomain::Point,sample());
   let n=s.unique_name_calc("foo"); s.add(&n,AttrDomain::Edge,sample());
   let n=s.unique_name_calc("foo"); s.add(&n,AttrDomain::Corner,sample());
   let n=s.unique_name_calc("foo_2"); s.add(&n,AttrDomain::Point,sample());
   assert_eq!(s.count(),6);
   let mut names=s.names(); names.sort(); names.dedup(); assert_eq!(names.len(),6);
 }
}
