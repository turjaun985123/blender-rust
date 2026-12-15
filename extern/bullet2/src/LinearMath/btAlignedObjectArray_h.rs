//! Rust port of `extern/bullet2/src/LinearMath/btAlignedObjectArray.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btAlignedObjectArray.h";
pub const ORIGINAL_LINES: u32 = 504;
pub const STATUS: &str = "written";

/// btAlignedObjectArray<T>: growable array with Bullet's capacity policy
/// (double on growth), swap-remove, sorting and binary/linear search.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct AlignedObjectArray<T>{data:Vec<T>,capacity:usize}
impl<T> AlignedObjectArray<T>{
 pub fn new()->Self{Self{data:Vec::new(),capacity:0}}
 pub fn with_capacity(capacity:usize)->Self{
  Self{data:Vec::with_capacity(capacity),capacity}}
 pub fn size(&self)->usize{self.data.len()}
 pub fn capacity(&self)->usize{self.capacity}
 pub fn is_empty(&self)->bool{self.data.is_empty()}
 pub fn at(&self,index:usize)->&T{&self.data[index]}
 pub fn at_mut(&mut self,index:usize)->&mut T{&mut self.data[index]}
 pub fn as_slice(&self)->&[T]{&self.data}
 pub fn as_mut_slice(&mut self)->&mut [T]{&mut self.data}
 fn grow_for(&mut self,needed:usize){
  if needed>self.capacity{
   let mut cap=if self.capacity==0{1}else{self.capacity};
   while cap<needed{cap*=2;}
   self.data.reserve(cap-self.data.capacity());
   self.capacity=cap;}}
 pub fn reserve(&mut self,capacity:usize){
  if capacity>self.capacity{self.data.reserve(capacity-self.data.capacity());
   self.capacity=capacity;}}
 pub fn push_back(&mut self,value:T){
  self.grow_for(self.data.len()+1);self.data.push(value);}
 pub fn pop_back(&mut self)->Option<T>{self.data.pop()}
 pub fn clear(&mut self){self.data.clear();}
 pub fn resize(&mut self,size:usize,value:T)where T:Clone{
  self.grow_for(size);self.data.resize(size,value);}
 /// resizeNoInitialize / expandNonInitializing: length change without
 /// value-initializing new slots is represented by a filler value in
 /// safe Rust; capacity growth matches upstream.
 pub fn expand(&mut self)->&mut T where T:Default{
  self.grow_for(self.data.len()+1);self.data.push(T::default());
  self.data.last_mut().expect("just pushed")}
 pub fn copy_from_array(&mut self,other:&[T])where T:Clone{
  self.clear();self.reserve(other.len());
  self.data.extend_from_slice(other);}
 pub fn initialize_from_buffer(&mut self,buffer:Vec<T>){
  self.capacity=buffer.capacity();self.data=buffer;}
 /// removeAtIndex: swap-with-last removal (order not preserved).
 pub fn remove_at_index(&mut self,index:usize)->T{
  self.data.swap_remove(index)}
 pub fn remove(&mut self,value:&T)->bool where T:PartialEq{
  if let Some(i)=self.find_linear_search(value){
   self.remove_at_index(i);true}else{false}}
 pub fn find_linear_search(&self,value:&T)->Option<usize>where T:PartialEq{
  self.data.iter().position(|v|v==value)}
 pub fn find_linear_search2<F:Fn(&T)->bool>(&self,pred:F)->Option<usize>{
  self.data.iter().position(|v|pred(v))}
 pub fn swap(&mut self,a:usize,b:usize){self.data.swap(a,b);}
 /// quickSort with a less-than comparator (upstream default: operator<).
 pub fn quick_sort<F:Fn(&T,&T)->bool>(&mut self,less:F){
  fn sort<T,F:Fn(&T,&T)->bool>(data:&mut [T],less:&F){
   if data.len()<=1{return;}
   let pivot=data.len()/2;
   let mut i=0;let mut j=data.len()-1;
   data.swap(pivot,j);
   for k in 0..j{if less(&data[k],&data[j]){data.swap(i,k);i+=1;}}
   data.swap(i,j);
   let (left,right)=data.split_at_mut(i);
   sort(left,less);
   if !right.is_empty(){sort(&mut right[1..],less);}}
  sort(&mut self.data,&less);}
 pub fn heap_sort<F:Fn(&T,&T)->bool>(&mut self,less:F){
  // Build max-heap by `less`, then repeatedly extract the maximum.
  let n=self.data.len();
  let sift_down=|data:&mut [T],mut root:usize,end:usize,less:&F|{
   loop{let mut child=2*root+1;if child>=end{break;}
    if child+1<end&&less(&data[child],&data[child+1]){child+=1;}
    if less(&data[root],&data[child]){data.swap(root,child);root=child;}
    else{break;}}};
  if n>1{for i in (0..n/2).rev(){sift_down(&mut self.data,i,n,&less);}
   for end in (1..n).rev(){self.data.swap(0,end);
    sift_down(&mut self.data,0,end,&less);}}}
 pub fn find_binary_search(&self,value:&T)->Option<usize>
 where T:PartialOrd{
  let mut lo=0usize;let mut hi=self.data.len();
  while lo<hi{let mid=(lo+hi)/2;
   if self.data[mid]<*value{lo=mid+1;}
   else if self.data[mid]>*value{hi=mid;}
   else{return Some(mid);}}
  None}
}
impl<T> std::ops::Index<usize> for AlignedObjectArray<T>{
 type Output=T;fn index(&self,i:usize)->&T{&self.data[i]}}
impl<T> std::ops::IndexMut<usize> for AlignedObjectArray<T>{
 fn index_mut(&mut self,i:usize)->&mut T{&mut self.data[i]}}
impl<T> IntoIterator for AlignedObjectArray<T>{
 type Item=T;type IntoIter=std::vec::IntoIter<T>;
 fn into_iter(self)->Self::IntoIter{self.data.into_iter()}}
impl<'a,T> IntoIterator for &'a AlignedObjectArray<T>{
 type Item=&'a T;type IntoIter=std::slice::Iter<'a,T>;
 fn into_iter(self)->Self::IntoIter{self.data.iter()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn growth_doubles(){let mut a=AlignedObjectArray::new();
  a.push_back(1);assert_eq!(a.capacity(),1);
  a.push_back(2);assert_eq!(a.capacity(),2);
  a.push_back(3);assert_eq!(a.capacity(),4);
  assert_eq!(a.size(),3);assert_eq!(a[2],3);}
 #[test] fn swap_remove_and_search(){let mut a=AlignedObjectArray::new();
  for v in [10,20,30,40]{a.push_back(v);}
  assert_eq!(a.remove_at_index(1),20);
  assert_eq!(a.as_slice(),&[10,40,30]);
  assert_eq!(a.find_linear_search(&30),Some(2));
  assert!(a.remove(&40));assert_eq!(a.as_slice(),&[10,30]);}
 #[test] fn sorts_and_binary_search(){let mut a=AlignedObjectArray::new();
  for v in [5,1,4,1,5,9,2,6]{a.push_back(v);}
  a.quick_sort(|x,y|x<y);assert_eq!(a.as_slice(),&[1,1,2,4,5,5,6,9]);
  assert!(a.find_binary_search(&4).is_some());
  assert_eq!(a.find_binary_search(&7),None);
  let mut b=AlignedObjectArray::new();
  for v in [3,1,2]{b.push_back(v);}
  b.heap_sort(|x,y|x<y);assert_eq!(b.as_slice(),&[1,2,3]);}
 #[test] fn resize_expand_clear(){let mut a=AlignedObjectArray::new();
  a.resize(3,7);assert_eq!(a.as_slice(),&[7,7,7]);
  *a.expand()=9;assert_eq!(a.size(),4);assert_eq!(a.pop_back(),Some(9));
  a.clear();assert!(a.is_empty());assert!(a.capacity()>=4);}
}
