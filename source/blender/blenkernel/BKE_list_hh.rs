// Rust port of upstream Blender file `source/blender/blenkernel/BKE_list.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Omission: type-erased CPPType storage and implicit sharing; typed List<T> single/array storage semantics modelled.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_list.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 495;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
use std::sync::Arc;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum StorageType { Array, Single }
/// `bke::List<T>`: either one repeated value or a full array.
#[derive(Clone,Debug)]
enum Data<T> { Array(Arc<Vec<T>>), Single(Arc<T>) }
#[derive(Clone,Debug)]
pub struct List<T> { data:Data<T>, size:usize }
impl<T:Clone> List<T> {
    pub fn from_single(value:T,size:usize)->Self{ Self{ data:Data::Single(Arc::new(value)), size } }
    pub fn from_container(values:Vec<T>)->Self{ let size=values.len();
        Self{ data:Data::Array(Arc::new(values)), size } }
    pub fn from_value(value:T)->Self{ Self::from_single(value,1) }
    pub fn size(&self)->usize{ self.size }
    pub fn is_empty(&self)->bool{ self.size==0 }
    pub fn index_range(&self)->std::ops::Range<usize>{ 0..self.size }
    pub fn storage_type(&self)->StorageType{ match self.data{ Data::Array(_)=>StorageType::Array,
        Data::Single(_)=>StorageType::Single } }
    pub fn get(&self,index:usize)->Option<T>{ if index>=self.size{ return None; }
        Some(match &self.data{ Data::Array(v)=>v[index].clone(), Data::Single(v)=>(**v).clone() }) }
    pub fn values(&self)->Vec<T>{ self.index_range().filter_map(|i|self.get(i)).collect() }
    /// Materialize array storage (`ensure_array_storage`); returns slice.
    pub fn ensure_array_storage(&mut self)->&[T]{
        if let Data::Single(v)=&self.data{ let vals=vec![(**v).clone();self.size];
            self.data=Data::Array(Arc::new(vals)); }
        match &self.data{ Data::Array(v)=>v, Data::Single(_)=>unreachable!() } }
    /// Mutable span, materializing and unsharing first (`span_for_write`).
    pub fn span_for_write(&mut self)->&mut [T]{ self.ensure_array_storage();
        match &mut self.data{ Data::Array(v)=>Arc::make_mut(v).as_mut_slice(), Data::Single(_)=>unreachable!() } }
    pub fn resize(&mut self,new_size:usize,fill:T){
        if new_size==self.size{ return; }
        let mut vals=self.values(); vals.resize(new_size,fill);
        self.size=new_size; self.data=Data::Array(Arc::new(vals)); }
    pub fn foreach(&self,mut f:impl FnMut(&T)){ for v in self.values(){ f(&v); } }
    pub fn foreach_for_write(&mut self,mut f:impl FnMut(&mut T)){
        for v in self.span_for_write(){ f(v); } }
    /// Bytes owned by array storage (single storage counts one element).
    pub fn count_memory(&self)->usize{ match &self.data{
        Data::Array(v)=>v.len()*std::mem::size_of::<T>(),
        Data::Single(_)=>std::mem::size_of::<T>() } }
}
/// `bke::ListPtr<T>`: shared, copy-on-write handle to a `List<T>`.
#[derive(Clone,Debug,Default)]
pub struct ListPtr<T> { data:Option<Arc<List<T>>> }
impl<T:Clone> ListPtr<T> {
    pub fn new(list:List<T>)->Self{ Self{ data:Some(Arc::new(list)) } }
    pub fn get(&self)->Option<&List<T>>{ self.data.as_deref() }
    pub fn is_mutable(&self)->bool{ self.data.as_ref().is_some_and(|a|Arc::strong_count(a)==1) }
    pub fn get_for_write(&mut self)->Option<&mut List<T>>{
        self.data.as_mut().map(|a|Arc::make_mut(a)) }
    pub fn typed(&self)->Option<&List<T>>{ self.get() }
}
impl<T> From<List<T>> for ListPtr<T>{ fn from(l:List<T>)->Self{ Self{ data:Some(Arc::new(l)) } } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn single_to_array(){ let mut l=List::from_single(3,4);
        assert_eq!(l.storage_type(),StorageType::Single); assert_eq!(l.values(),vec![3,3,3,3]);
        l.span_for_write()[1]=9; assert_eq!(l.values(),vec![3,9,3,3]);
        let mut p=ListPtr::new(l); let q=p.clone(); assert!(!p.is_mutable());
        p.get_for_write().unwrap().resize(2,0); assert_eq!(q.get().unwrap().size(),4); } }
