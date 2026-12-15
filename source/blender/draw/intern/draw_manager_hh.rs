//! Draw Manager: per-resource data, handles, deferred textures, layer attributes.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_manager.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_manager.hh";
pub const ORIGINAL_LINES: u32 = 597;
pub const STATUS: &str = "written-partial: GPU buffers recorded; attribute sync from stand-in data";


use std::collections::HashMap;
use std::sync::atomic::{AtomicU32,Ordering};
pub type Mat4=[[f32;4];4];
pub fn mat_identity()->Mat4{ let mut m=[[0.0;4];4]; for i in 0..4{m[i][i]=1.0;} m }
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ObjectMatrices{ pub model:Mat4, pub model_inverse:Mat4 }
impl ObjectMatrices{ pub fn sync_matrix(&mut self,m:Mat4){ self.model=m; self.model_inverse=m; } }
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ObjectBounds{ pub center:[f32;3], pub half_extent:[f32;3], pub cullable:bool }
impl ObjectBounds{
    pub fn sync_default(&mut self){ self.center=[0.0;3]; self.half_extent=[1.0;3]; self.cullable=false; }
    pub fn sync_bounds(&mut self,center:[f32;3],half_extent:[f32;3]){ self.center=center; self.half_extent=half_extent; self.cullable=true; }
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct ObjectInfos{ pub random:f32, pub object_attrs_offset:u32, pub object_attrs_len:u32,
    pub is_active:bool, pub is_active_edit:bool, pub shadow_terminator_normal_offset:f32 }
impl ObjectInfos{ pub fn sync_default(&mut self){ *self=ObjectInfos::default(); } }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ObjectAttribute{ pub name:String, pub value:[f32;4] }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LayerAttribute{ pub hash_code:u32, pub name:String, pub value:[f32;4], pub buffer_length:i32 }
#[derive(Clone,Debug,Default)]
pub struct StorageArrayBuffer<T:Clone+Default>{ pub data:Vec<T>, pub block_size:usize, pub push_updates:u64, pub capacity:usize }
impl<T:Clone+Default> StorageArrayBuffer<T>{
    pub fn new(block_size:usize)->Self{Self{data:Vec::new(),block_size,push_updates:0,capacity:0}}
    pub fn get_or_resize(&mut self,index:usize)->&mut T{
        if index>=self.data.len(){ self.data.resize(index+1,T::default()); }
        &mut self.data[index]
    }
    pub fn trim_to_next_power_of_2(&mut self,len:usize){
        self.capacity=if len==0{0}else{len.next_power_of_two()};
        self.data.truncate(len.max(self.data.len().min(self.capacity)));
    }
    pub fn push_update(&mut self){ self.push_updates+=1; }
    pub fn size(&self)->usize{ self.data.len() }
}
#[derive(Clone,Debug)]
pub struct SwapChain<T:Clone+Default>{ pub bufs:[T;2], pub current:usize }
impl<T:Clone+Default> Default for SwapChain<T>{ fn default()->Self{Self{bufs:[T::default(),T::default()],current:0}} }
impl<T:Clone+Default> SwapChain<T>{
    pub fn current(&mut self)->&mut T{ &mut self.bufs[self.current] }
    pub fn current_ref(&self)->&T{ &self.bufs[self.current] }
    pub fn swap(&mut self){ self.current=1-self.current; }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct ResourceHandle{ pub raw:u32 }
impl ResourceHandle{
    pub fn new(index:u32,inverted:bool)->Self{Self{raw:index|if inverted{0x8000_0000}else{0}}}
    pub fn is_valid(&self)->bool{self.raw!=0}
    pub fn index(&self)->u32{self.raw&0x7FFF_FFFF}
    pub fn inverted(&self)->bool{self.raw&0x8000_0000!=0}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct ResourceHandleRange{ pub first:ResourceHandle, pub count:u32 }
impl ResourceHandleRange{
    pub fn single(h:ResourceHandle)->Self{Self{first:h,count:1}}
    pub fn new(first:ResourceHandle,count:u32)->Self{Self{first,count}}
    pub fn is_valid(&self)->bool{self.first.is_valid()}
    pub fn id_range(&self)->std::ops::Range<u32>{ self.first.raw..self.first.raw+self.count }
    pub fn indices(&self)->std::ops::Range<u32>{ self.first.index()..self.first.index()+self.count }
}
#[derive(Clone,Debug,Default)]
pub struct ObjectRef{
    pub object_id:u64, pub is_active:bool, pub neg_scale:bool,
    pub object_to_world:Mat4, pub bounds_center:[f32;3], pub bounds_half_extent:[f32;3],
    pub dupli_matrices:Option<Vec<Mat4>>, pub dupli_random_ids:Vec<u32>,
    pub handle:ResourceHandleRange, pub sculpt_handle:ResourceHandleRange,
    pub rgba_attrs:Vec<(String,[f32;4])>, pub random:f32,
}
impl ObjectRef{
    pub fn new(object_id:u64)->Self{Self{object_id,object_to_world:mat_identity(),
        bounds_half_extent:[1.0;3],..Default::default()}}
    pub fn is_range(&self)->bool{ self.dupli_matrices.is_some() }
}
#[derive(Clone,Debug,Default)]
pub struct DeferredTexture{ pub image:u64, pub image_user:u64, pub use_tile_mapping:bool,
    pub texture:Option<u64>, pub tile_mapping:Option<u64> }
#[derive(Clone,Debug,Default)]
pub struct SubmitDebugOutput{ pub visibility:Vec<u32>, pub resource_id:Vec<u32> }
#[derive(Clone,Debug,Default)]
pub struct DataDebugOutput{ pub matrices:Vec<ObjectMatrices>, pub bounds:Vec<ObjectBounds>, pub infos:Vec<ObjectInfos> }
pub static GLOBAL_SYNC_COUNTER:AtomicU32=AtomicU32::new(1);

#[derive(Clone,Debug,Default)]
pub struct MaterialAttr{ pub name:String, pub hash_code:u32, pub use_dupli:bool }
#[derive(Clone,Debug,Default)]
pub struct View{ pub manager_fingerprint:u64, pub fingerprint:u64, pub inverted:bool, pub view_len:i32, pub plan:Vec<String> }
impl View{
    pub fn fingerprint_get(&self)->u64{ self.fingerprint }
    pub fn is_inverted(&self)->bool{ self.inverted }
    pub fn bind(&mut self){ self.plan.push("view_bind".into()); }
}
#[derive(Clone,Debug,Default)]
pub struct Pass{ pub name:String, pub empty:bool, pub manager_fingerprint:u64, pub view_fingerprint:u64,
    pub use_custom_ids:bool, pub generated:bool, pub plan:Vec<String> }
impl Pass{
    pub fn new(name:&str)->Self{Self{name:name.into(),..Default::default()}}
    pub fn is_empty(&self)->bool{ self.empty }
    pub fn has_generated_commands(&self)->bool{ self.generated }
}
pub type PassSimple=Pass;
pub type PassMain=Pass;
pub type PassSortable=Pass;
/// Interface between scene data and viewport engines. Holds per-component
/// data indexed by ResourceHandle. Buffer block sizes match upstream:
/// matrices/bounds/infos/attributes 128, layer attributes 512.
pub struct Manager{
    pub matrix_buf:SwapChain<StorageArrayBuffer<ObjectMatrices>>,
    pub bounds_buf:SwapChain<StorageArrayBuffer<ObjectBounds>>,
    pub infos_buf:SwapChain<StorageArrayBuffer<ObjectInfos>>,
    pub attributes_buf:StorageArrayBuffer<ObjectAttribute>,
    pub layer_attributes:HashMap<u32,LayerAttribute>,
    pub layer_attributes_buf:StorageArrayBuffer<LayerAttribute>,
    pub acquired_textures:Vec<u64>,
    pub deferred_textures:Vec<Box<DeferredTexture>>,
    pub sync_counter:u32,
    pub resource_len:u32,
    pub attribute_len:u32,
    pub object_active:Option<u64>,
    pub plan:Vec<String>,
}
impl Default for Manager{
    fn default()->Self{
        let mut m=Self{
            matrix_buf:SwapChain::default(),bounds_buf:SwapChain::default(),infos_buf:SwapChain::default(),
            attributes_buf:StorageArrayBuffer::new(128),
            layer_attributes:HashMap::new(),
            layer_attributes_buf:StorageArrayBuffer::new(512),
            acquired_textures:Vec::new(),deferred_textures:Vec::new(),
            sync_counter:1,resource_len:0,attribute_len:0,object_active:None,plan:Vec::new(),
        };
        for buf in &mut m.matrix_buf.bufs{ buf.block_size=128; }
        for buf in &mut m.bounds_buf.bufs{ buf.block_size=128; }
        for buf in &mut m.infos_buf.bufs{ buf.block_size=128; }
        m.layer_attributes_buf.data.resize(512,LayerAttribute::default());
        m
    }
}
impl Manager{
    pub fn new()->Self{Self::default()}
    pub fn hold_texture(&mut self,texture:Option<u64>){
        if let Some(t)=texture{ self.acquired_textures.push(t); }
    }
    pub fn add_texture_deferred(&mut self,image:u64,image_user:u64,use_tile_mapping:bool)->usize{
        self.deferred_textures.push(Box::new(DeferredTexture{image,image_user,use_tile_mapping,..Default::default()}));
        self.deferred_textures.len()-1
    }
    pub fn has_deferred_textures(&self)->bool{ !self.deferred_textures.is_empty() }
    pub fn resource_handle_count(&self)->u32{ self.resource_len }
    pub fn fingerprint_get(&self)->u64{ self.sync_counter as u64 | ((self.resource_len as u64)<<32) }
    fn alloc_slot(&mut self)->usize{ let idx=self.resource_len as usize; self.resource_len+=1; idx }
    pub fn resource_handle_matrix(&mut self,model_matrix:Mat4)->ResourceHandle{
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(model_matrix);
        self.bounds_buf.current().get_or_resize(idx).sync_default();
        self.infos_buf.current().get_or_resize(idx).sync_default();
        ResourceHandle::new(idx as u32,false)
    }
    pub fn resource_handle_matrix_bounds(&mut self,model_matrix:Mat4,center:[f32;3],half_extent:[f32;3])->ResourceHandle{
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(model_matrix);
        self.bounds_buf.current().get_or_resize(idx).sync_bounds(center,half_extent);
        self.infos_buf.current().get_or_resize(idx).sync_default();
        ResourceHandle::new(idx as u32,false)
    }
    pub fn resource_handle(&mut self,ob_ref:&ObjectRef,inflate_bounds:f32)->ResourceHandleRange{
        if let Some(duplis)=&ob_ref.dupli_matrices{
            let start=self.resource_len;
            let proto_bounds=ObjectBounds{center:ob_ref.bounds_center,
                half_extent:ob_ref.bounds_half_extent.map(|v|v+inflate_bounds),cullable:true};
            let proto_info=ObjectInfos{random:ob_ref.random,is_active:ob_ref.is_active,..Default::default()};
            for (i,mat) in duplis.iter().enumerate(){
                let idx=self.alloc_slot();
                self.matrix_buf.current().get_or_resize(idx).sync_matrix(*mat);
                *self.bounds_buf.current().get_or_resize(idx)=proto_bounds;
                let info=self.infos_buf.current().get_or_resize(idx);
                *info=proto_info;
                if let Some(&rid)=ob_ref.dupli_random_ids.get(i){
                    info.random=rid as f32*(1.0/0xFFFF_FFFFu32 as f32);
                }
            }
            return ResourceHandleRange::new(ResourceHandle::new(start,ob_ref.neg_scale),self.resource_len-start);
        }
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(ob_ref.object_to_world);
        self.bounds_buf.current().get_or_resize(idx).sync_bounds(
            ob_ref.bounds_center,ob_ref.bounds_half_extent.map(|v|v+inflate_bounds));
        let info=self.infos_buf.current().get_or_resize(idx);
        info.sync_default(); info.random=ob_ref.random; info.is_active=ob_ref.is_active;
        ResourceHandleRange::single(ResourceHandle::new(idx as u32,ob_ref.neg_scale))
    }
    pub fn resource_handle_override(&mut self,ob_ref:&ObjectRef,model_matrix:Option<Mat4>,
                                    bounds_center:Option<[f32;3]>,bounds_half_extent:Option<[f32;3]>)->ResourceHandleRange{
        debug_assert!(!ob_ref.is_range());
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(model_matrix.unwrap_or(ob_ref.object_to_world));
        match (bounds_center,bounds_half_extent){
            (Some(c),Some(h))=>self.bounds_buf.current().get_or_resize(idx).sync_bounds(c,h),
            _=>self.bounds_buf.current().get_or_resize(idx).sync_bounds(ob_ref.bounds_center,ob_ref.bounds_half_extent),
        }
        let info=self.infos_buf.current().get_or_resize(idx);
        info.sync_default(); info.random=ob_ref.random; info.is_active=ob_ref.is_active;
        ResourceHandleRange::single(ResourceHandle::new(idx as u32,ob_ref.neg_scale))
    }
    pub fn resource_handle_for_psys(&mut self,ob_ref:&ObjectRef,model_matrix:Mat4)->ResourceHandle{
        debug_assert!(!ob_ref.is_range());
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(model_matrix);
        self.bounds_buf.current().get_or_resize(idx).sync_default();
        let info=self.infos_buf.current().get_or_resize(idx);
        info.sync_default(); info.random=ob_ref.random; info.is_active=ob_ref.is_active;
        ResourceHandle::new(idx as u32,ob_ref.neg_scale)
    }
    pub fn unique_handle(&mut self,ob_ref:&mut ObjectRef)->ResourceHandleRange{
        if !ob_ref.handle.is_valid(){
            let handle=self.resource_handle(&ob_ref.clone(),0.0);
            ob_ref.handle=handle;
        }
        ob_ref.handle
    }
    pub fn update_handle_bounds(&mut self,handle:ResourceHandle,ob_ref:&ObjectRef,inflate_bounds:f32){
        self.bounds_buf.current().get_or_resize(handle.index() as usize).sync_bounds(
            ob_ref.bounds_center,ob_ref.bounds_half_extent.map(|v|v+inflate_bounds));
    }
    pub fn extract_object_attributes(&mut self,handle:ResourceHandleRange,ob_ref:&ObjectRef,attrs:&[MaterialAttr]){
        if attrs.is_empty(){ return; }
        for resource_index in handle.indices(){
            let offset=self.attribute_len;
            let mut added=0u32;
            for attr in attrs{
                if let Some((_,value))=ob_ref.rgba_attrs.iter().find(|(n,_)|n==&attr.name){
                    let slot=self.attributes_buf.get_or_resize(self.attribute_len as usize);
                    slot.name=attr.name.clone(); slot.value=*value;
                    self.attribute_len+=1; added+=1;
                }
            }
            let infos=self.infos_buf.current().get_or_resize(resource_index as usize);
            infos.object_attrs_offset=offset; infos.object_attrs_len=added;
        }
    }
    pub fn extract_object_attributes_multi(&mut self,handle:ResourceHandleRange,ob_ref:&ObjectRef,materials:&[Vec<MaterialAttr>]){
        let mut by_hash:HashMap<u32,MaterialAttr>=HashMap::new();
        for mat in materials{ for attr in mat{ by_hash.entry(attr.hash_code).or_insert_with(||attr.clone()); } }
        let attrs:Vec<MaterialAttr>=by_hash.into_values().collect();
        self.extract_object_attributes(handle,ob_ref,&attrs);
    }
    pub fn extract_all_object_attributes(&mut self,handle:ResourceHandleRange,ob_ref:&ObjectRef){
        let attrs:Vec<MaterialAttr>=ob_ref.rgba_attrs.iter().map(|(n,_)|MaterialAttr{name:n.clone(),hash_code:0,use_dupli:false}).collect();
        self.extract_object_attributes(handle,ob_ref,&attrs);
    }
    pub fn register_layer_attributes(&mut self,attrs:&[LayerAttribute]){
        for attr in attrs{ self.layer_attributes.entry(attr.hash_code).or_insert_with(||attr.clone()); }
    }
    // Lifecycle / submission declared here, implemented in companion .cc unit.
    pub fn begin_sync(&mut self,object_active:Option<u64>){
        self.sync_counter=GLOBAL_SYNC_COUNTER.fetch_add(2,Ordering::SeqCst)+2;
        self.matrix_buf.swap(); self.bounds_buf.swap(); self.infos_buf.swap();
        let rl=self.resource_len as usize; let al=self.attribute_len as usize;
        self.matrix_buf.current().trim_to_next_power_of_2(rl);
        self.bounds_buf.current().trim_to_next_power_of_2(rl);
        self.infos_buf.current().trim_to_next_power_of_2(rl);
        self.attributes_buf.trim_to_next_power_of_2(al);
        self.acquired_textures.clear();
        self.deferred_textures.clear();
        self.layer_attributes.clear();
        self.resource_len=0; self.attribute_len=0;
        self.object_active=object_active;
        self.resource_handle_matrix(mat_identity()); // resource 0
    }
    pub fn end_sync(&mut self){
        self.plan.push("manager_end_sync".into());
        self.matrix_buf.current().push_update();
        self.bounds_buf.current().push_update();
        self.infos_buf.current().push_update();
        self.attributes_buf.push_update();
        self.layer_attributes_buf.push_update();
    }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn handles(){
 let mut m=Manager::new(); m.begin_sync(Some(1));
 assert_eq!(m.resource_handle_count(),1); // identity resource 0
 let mut ob=ObjectRef::new(2); ob.rgba_attrs.push(("col".into(),[1.0,0.0,0.0,1.0]));
 let h=m.unique_handle(&mut ob);
 assert_eq!(h.first.index(),1);
 assert_eq!(m.unique_handle(&mut ob),h);
 m.extract_object_attributes(h,&ob,&[MaterialAttr{name:"col".into(),hash_code:1,use_dupli:false}]);
 assert_eq!(m.attribute_len,1);
 let mut range_ob=ObjectRef::new(3);
 range_ob.dupli_matrices=Some(vec![mat_identity(),mat_identity()]);
 range_ob.dupli_random_ids=vec![0,u32::MAX];
 let range=m.resource_handle(&range_ob,0.0);
 assert_eq!(range.count,2);
 assert_eq!(m.infos_buf.current_ref().data[range.indices().nth(1).unwrap() as usize].random,1.0);} }

