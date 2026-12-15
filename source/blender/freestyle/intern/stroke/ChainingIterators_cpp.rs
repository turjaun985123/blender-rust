//! Freestyle stroke: ChainingIterators implementation.
//! Self-contained Rust port (stand-ins for cross-file types).

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/ChainingIterators.cpp";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewVertex{pub id:u64,pub point:(f32,f32)}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ViewEdge{pub id:u64,pub first:u64,pub second:u64,pub nature:u32,pub timestamp:u32}
impl ViewEdge{pub fn other(&self,v:u64)->u64{if v==self.first{self.second}else{self.first}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct AdjacencyIterator{pub edges:Vec<ViewEdge>,pub index:usize,pub vertex:u64}
impl AdjacencyIterator{pub fn new(edges:Vec<ViewEdge>,vertex:u64)->Self{Self{edges,index:0,vertex}}
 pub fn get_exact_type_name(&self)->&'static str{"AdjacencyIterator"}
 pub fn is_end(&self)->bool{self.index>=self.edges.len()} pub fn is_begin(&self)->bool{self.index==0}
 pub fn current(&self)->Option<&ViewEdge>{self.edges.get(self.index)}
 pub fn is_incoming(&self)->bool{self.current().map(|e|e.second==self.vertex).unwrap_or(false)}
 pub fn is_valid(&self,edge:&ViewEdge)->bool{edge.first==self.vertex||edge.second==self.vertex}
 pub fn increment(&mut self)->i32{if self.is_end(){-1}else{self.index+=1;0}}
 pub fn decrement(&mut self)->i32{if self.index==0{-1}else{self.index-=1;0}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ChainingIterator{pub adjacency:Vec<ViewEdge>,pub current:Option<ViewEdge>,pub vertex:u64,pub incrementing:bool,pub visited:Vec<u64>}
impl ChainingIterator{pub fn new(adjacency:Vec<ViewEdge>,start:ViewEdge,vertex:u64)->Self{Self{adjacency,current:Some(start),vertex,incrementing:true,visited:vec![start.id]}}
 pub fn get_exact_type_name(&self)->&'static str{"ChainingIterator"}
 pub fn get_vertex(&self)->u64{self.vertex} pub fn is_incrementing(&self)->bool{self.incrementing}
 pub fn init(&mut self)->i32{if self.current.is_some(){0}else{-1}}
 pub fn traverse(&mut self,it:&AdjacencyIterator)->bool{it.current().map(|e|self.is_valid_next(e)).unwrap_or(false)}
 pub fn is_valid_next(&self,e:&ViewEdge)->bool{(e.first==self.vertex||e.second==self.vertex)&&!self.visited.contains(&e.id)}
 pub fn increment(&mut self)->i32{let next=self.adjacency.iter().find(|e|self.is_valid_next(e)).cloned();match next{Some(e)=>{self.vertex=e.other(self.vertex);self.visited.push(e.id);self.current=Some(e);0}None=>-1}}
 pub fn decrement(&mut self)->i32{if self.visited.len()<=1{-1}else{self.visited.pop();let id=*self.visited.last().unwrap();self.current=self.adjacency.iter().find(|e|e.id==id).cloned();0}}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ChainSilhouetteIterator{pub base:ChainingIterator,pub silhouette_nature:u32}
impl ChainSilhouetteIterator{pub fn get_exact_type_name(&self)->&'static str{"ChainSilhouetteIterator"}
 pub fn traverse(&mut self,it:&AdjacencyIterator)->bool{it.current().map(|e|e.nature&self.silhouette_nature!=0&&self.base.is_valid_next(e)).unwrap_or(false)}
 pub fn init(&mut self)->i32{self.base.init()}}
#[derive(Clone,Debug,PartialEq)] pub struct ChainPredicateIterator{pub base:ChainingIterator,pub predicate:fn(&ViewEdge)->bool}
impl ChainPredicateIterator{pub fn get_exact_type_name(&self)->&'static str{"ChainPredicateIterator"}
 pub fn traverse(&mut self,it:&AdjacencyIterator)->bool{it.current().map(|e|(self.predicate)(e)&&self.base.is_valid_next(e)).unwrap_or(false)}
 pub fn init(&mut self)->i32{self.base.init()}}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn behaviour() { let e1=ViewEdge{id:1,first:1,second:2,nature:1,timestamp:0}; let e2=ViewEdge{id:2,first:2,second:3,nature:1,timestamp:0}; let mut it=ChainingIterator::new(vec![e1.clone(),e2],e1,2); assert_eq!(it.init(),0); assert_eq!(it.increment(),0); assert_eq!(it.get_vertex(),3); assert_eq!(it.decrement(),0); }
}
