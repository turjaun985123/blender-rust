//! Manager sync lifecycle, visibility, command generation and submission.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_manager.cc` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_manager.cc";
pub const ORIGINAL_LINES: u32 = 469;
pub const STATUS: &str = "written-partial: GPU finalize/visibility/submit recorded as plan";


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

pub const DRW_FINALIZE_GROUP_SIZE:u32=64;
pub const DRW_DEBUG_DRAW_SLOT:u32=14;
pub const DRW_OBJ_MAT_SLOT:u32=10;
pub const DRW_OBJ_INFOS_SLOT:u32=9;
pub const DRW_OBJ_ATTR_SLOT:u32=8;
pub const DRW_LAYER_ATTR_UBO_SLOT:u32=8;
#[derive(Clone,Debug,Default)]
pub struct View{ pub manager_fingerprint:u64, pub fingerprint:u64, pub inverted:bool,
    pub view_len:i32, pub visibility:Vec<u32>, pub freeze_culling:bool, pub plan:Vec<String> }
impl View{
    pub fn fingerprint_get(&self)->u64{ self.fingerprint }
    pub fn is_inverted(&self)->bool{ self.inverted }
    pub fn bind(&mut self){ self.plan.push("view_bind".into()); }
    pub fn visibility_word_per_draw(&self)->i32{ 1 }
}
#[derive(Clone,Debug,Default)]
pub struct Pass{ pub name:String, pub empty:bool, pub manager_fingerprint:u64, pub view_fingerprint:u64,
    pub use_custom_ids:bool, pub generated:bool, pub sorted:bool,
    pub resource_ids:Vec<u32>, pub plan:Vec<String> }
impl Pass{
    pub fn new(name:&str)->Self{Self{name:name.into(),..Default::default()}}
    pub fn is_empty(&self)->bool{ self.empty }
    pub fn has_generated_commands(&self)->bool{ self.generated }
    pub fn sort(&mut self){ self.sorted=true; self.plan.push("pass_sort".into()); }
}
pub struct Manager{
    pub matrix_buf:SwapChain<StorageArrayBuffer<ObjectMatrices>>,
    pub bounds_buf:SwapChain<StorageArrayBuffer<ObjectBounds>>,
    pub infos_buf:SwapChain<StorageArrayBuffer<ObjectInfos>>,
    pub attributes_buf:StorageArrayBuffer<ObjectAttribute>,
    pub layer_attributes:HashMap<u32,LayerAttribute>,
    pub layer_attributes_buf:StorageArrayBuffer<LayerAttribute>,
    pub acquired_textures:Vec<u64>,
    pub deferred_textures:Vec<Box<DeferredTexture>>,
    pub sync_counter:u32, pub resource_len:u32, pub attribute_len:u32,
    pub object_active:Option<u64>, pub debug_buf_available:bool,
    pub plan:Vec<String>,
}
impl Default for Manager{
    fn default()->Self{
        let mut m=Self{matrix_buf:SwapChain::default(),bounds_buf:SwapChain::default(),infos_buf:SwapChain::default(),
            attributes_buf:StorageArrayBuffer::new(128),layer_attributes:HashMap::new(),
            layer_attributes_buf:StorageArrayBuffer::new(512),acquired_textures:Vec::new(),
            deferred_textures:Vec::new(),sync_counter:1,resource_len:0,attribute_len:0,
            object_active:None,debug_buf_available:true,plan:Vec::new()};
        m.layer_attributes_buf.data.resize(512,LayerAttribute::default());
        m
    }
}
impl Drop for Manager{
    fn drop(&mut self){ self.acquired_textures.clear(); }
}
impl Manager{
    pub fn new()->Self{Self::default()}
    pub fn hold_texture(&mut self,texture:Option<u64>){ if let Some(t)=texture{ self.acquired_textures.push(t); } }
    pub fn fingerprint_get(&self)->u64{ self.sync_counter as u64 | ((self.resource_len as u64)<<32) }
    fn alloc_slot(&mut self)->usize{ let i=self.resource_len as usize; self.resource_len+=1; i }
    pub fn resource_handle_matrix(&mut self,model:Mat4)->ResourceHandle{
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(model);
        self.bounds_buf.current().get_or_resize(idx).sync_default();
        self.infos_buf.current().get_or_resize(idx).sync_default();
        ResourceHandle::new(idx as u32,false)
    }
    pub fn begin_sync(&mut self,object_active:Option<u64>){
        // Add 2 to always have a non-null number even on overflow.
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
        self.resource_handle_matrix(mat_identity());
    }
    pub fn sync_layer_attributes(&mut self,scene_values:&HashMap<u32,[f32;4]>){
        let mut id_list:Vec<u32>=self.layer_attributes.keys().copied().collect();
        id_list.sort_unstable(); // shaders binary-search by id
        let size=self.layer_attributes_buf.data.len();
        let mut count=0usize;
        for id in id_list{
            if let Some(value)=scene_values.get(&id){
                if count>=size{ break; }
                let attr=self.layer_attributes[&id].clone();
                self.layer_attributes_buf.data[count]=LayerAttribute{value:*value,..attr};
                count+=1;
                if count==size{ break; }
            }
        }
        if !self.layer_attributes_buf.data.is_empty(){
            self.layer_attributes_buf.data[0].buffer_length=count as i32;
        }
    }
    pub fn load_deferred_textures(&mut self){
        if self.deferred_textures.is_empty(){ return; }
        self.plan.push("debug_group:Texture Loading".into());
        // Parallel disk load, then GPU upload (recorded).
        for deferred in &self.deferred_textures{
            self.plan.push(format!("image_get_tile:{}",deferred.image));
        }
        self.plan.push("shader_unbind".into());
        let mut held=Vec::new();
        for deferred in &mut self.deferred_textures{
            deferred.texture=Some(deferred.image*10+1);
            deferred.tile_mapping=if deferred.use_tile_mapping{Some(deferred.image*10+2)}else{None};
            held.push(deferred.texture); held.push(deferred.tile_mapping);
        }
        for tex in held{ self.hold_texture(tex); }
        self.plan.push("debug_group_end".into());
    }
    pub fn end_sync(&mut self,scene_layer_values:&HashMap<u32,[f32;4]>){
        self.plan.push("debug_group:Manager.end_sync".into());
        self.load_deferred_textures();
        self.sync_layer_attributes(scene_layer_values);
        self.matrix_buf.current().push_update();
        self.bounds_buf.current().push_update();
        self.infos_buf.current().push_update();
        self.attributes_buf.push_update();
        self.layer_attributes_buf.push_update();
        self.plan.push("submission_start".into());
        let groups=self.resource_len.div_ceil(DRW_FINALIZE_GROUP_SIZE);
        self.plan.push(format!("bind_shader:draw_resource_finalize resource_len={}",self.resource_len));
        self.plan.push("bind_ssbo:matrix_buf".into());
        self.plan.push("bind_ssbo:bounds_buf".into());
        self.plan.push("bind_ssbo:infos_buf".into());
        self.plan.push(format!("dispatch:[{groups},1,1]"));
        self.plan.push("memory_barrier:shader_storage".into());
        self.plan.push("submission_end".into());
        self.plan.push("debug_group_end".into());
    }
    pub fn debug_bind(&mut self){
        if !self.debug_buf_available{ return; }
        self.plan.push(format!("bind_storagebuf:debug@{DRW_DEBUG_DRAW_SLOT}"));
        self.plan.push("memory_barrier:shader_storage".into());
    }
    pub fn resource_bind(&mut self){
        self.plan.push(format!("bind_storagebuf:matrix@{DRW_OBJ_MAT_SLOT}"));
        self.plan.push(format!("bind_storagebuf:infos@{DRW_OBJ_INFOS_SLOT}"));
        self.plan.push(format!("bind_storagebuf:attributes@{DRW_OBJ_ATTR_SLOT}"));
        self.plan.push(format!("bind_uniformbuf:layer_attributes@{DRW_LAYER_ATTR_UBO_SLOT}"));
    }
    pub fn unique_handle_for_sculpt(&mut self,ob_ref:&mut ObjectRef,pbvh_bounds:([f32;3],[f32;3]))->ResourceHandleRange{
        if ob_ref.sculpt_handle.is_valid(){ return ob_ref.sculpt_handle; }
        let (min,max)=pbvh_bounds;
        let center=[(min[0]+max[0])*0.5,(min[1]+max[1])*0.5,(min[2]+max[2])*0.5];
        let half=[max[0]-center[0],max[1]-center[1],max[2]-center[2]];
        let idx=self.alloc_slot();
        self.matrix_buf.current().get_or_resize(idx).sync_matrix(ob_ref.object_to_world);
        self.bounds_buf.current().get_or_resize(idx).sync_bounds(center,half);
        self.infos_buf.current().get_or_resize(idx).sync_default();
        ob_ref.sculpt_handle=ResourceHandleRange::single(ResourceHandle::new(idx as u32,ob_ref.neg_scale));
        ob_ref.sculpt_handle
    }
    pub fn compute_visibility(&mut self,view:&mut View){
        debug_assert_ne!(view.manager_fingerprint,self.fingerprint_get());
        view.manager_fingerprint=self.fingerprint_get();
        view.bind();
        let words=(self.resource_len as usize).div_ceil(32);
        view.visibility=vec![u32::MAX;words];
        view.plan.push(format!("compute_visibility:resources={} freeze={}",self.resource_len,view.freeze_culling));
    }
    pub fn ensure_visibility(&mut self,view:&mut View){
        if view.manager_fingerprint!=self.fingerprint_get(){ self.compute_visibility(view); }
    }
    pub fn generate_commands_main(&mut self,pass:&mut Pass,view:&View){
        if pass.is_empty(){ return; }
        debug_assert_eq!(view.manager_fingerprint,self.fingerprint_get());
        pass.manager_fingerprint=self.fingerprint_get();
        pass.view_fingerprint=view.fingerprint_get();
        pass.generated=true;
        pass.plan.push(format!("generate_commands:view_len={} custom_ids={}",view.view_len,pass.use_custom_ids));
    }
    pub fn generate_commands_sortable(&mut self,pass:&mut Pass,view:&View){
        if pass.is_empty(){ return; }
        pass.sort();
        self.generate_commands_main(pass,view);
    }
    pub fn generate_commands_simple(&mut self,pass:&mut Pass){
        if pass.is_empty(){ return; }
        pass.manager_fingerprint=self.fingerprint_get();
        pass.generated=true;
        pass.plan.push("generate_commands:simple".into());
    }
    pub fn warm_shader_specialization(&mut self,pass:&Pass){
        if pass.is_empty(){ return; }
        self.plan.push(format!("warm_shader_specialization:{}",pass.name));
    }
    pub fn submit_only(&mut self,pass:&mut Pass,view:&mut View){
        if pass.is_empty(){ return; }
        debug_assert_ne!(view.manager_fingerprint,0);
        debug_assert_eq!(view.manager_fingerprint,self.fingerprint_get());
        debug_assert_eq!(pass.manager_fingerprint,self.fingerprint_get());
        debug_assert_eq!(pass.view_fingerprint,view.fingerprint_get());
        self.debug_bind();
        view.bind();
        pass.plan.push("bind:draw_commands_buf".into());
        self.resource_bind();
        pass.plan.push(format!("submit:{} inverted_view={}",pass.name,view.is_inverted()));
        pass.plan.push("recording_state_cleanup".into());
    }
    pub fn submit_main(&mut self,pass:&mut Pass,view:&mut View){
        if pass.is_empty(){ return; }
        if view.manager_fingerprint!=self.fingerprint_get(){ self.compute_visibility(view); }
        if pass.manager_fingerprint!=self.fingerprint_get() || pass.view_fingerprint!=view.fingerprint_get(){
            self.generate_commands_main(pass,view);
        }
        self.submit_only(pass,view);
    }
    pub fn submit_sortable(&mut self,pass:&mut Pass,view:&mut View){
        if pass.is_empty(){ return; }
        pass.sort();
        self.submit_main(pass,view);
    }
    pub fn submit_simple_inverted(&mut self,pass:&mut Pass,inverted_view:bool){
        if pass.is_empty(){ return; }
        if !pass.has_generated_commands(){ self.generate_commands_simple(pass); }
        self.debug_bind();
        pass.plan.push("bind:draw_commands_buf".into());
        self.resource_bind();
        pass.plan.push(format!("submit:{} inverted_view={inverted_view}",pass.name));
        pass.plan.push("recording_state_cleanup".into());
    }
    pub fn submit_simple(&mut self,pass:&mut Pass,view:&mut View){
        if pass.is_empty(){ return; }
        self.debug_bind();
        view.bind();
        let inverted=view.is_inverted();
        self.submit_simple_inverted(pass,inverted);
    }
    pub fn submit_debug_simple(&mut self,pass:&mut Pass,view:&mut View)->SubmitDebugOutput{
        self.submit_simple(pass,view);
        SubmitDebugOutput{visibility:Vec::new(),resource_id:pass.resource_ids.clone()}
    }
    pub fn submit_debug_main(&mut self,pass:&mut Pass,view:&mut View)->SubmitDebugOutput{
        self.submit_main(pass,view);
        self.plan.push("memory_barrier:buffer_update".into());
        let words=(self.resource_len as usize).div_ceil(32);
        SubmitDebugOutput{visibility:view.visibility.iter().take(words).copied().collect(),
                          resource_id:pass.resource_ids.clone()}
    }
    pub fn data_debug(&self)->DataDebugOutput{
        let n=self.resource_len as usize;
        DataDebugOutput{
            matrices:self.matrix_buf.current_ref().data.iter().take(n).copied().collect(),
            bounds:self.bounds_buf.current_ref().data.iter().take(n).copied().collect(),
            infos:self.infos_buf.current_ref().data.iter().take(n).copied().collect(),
        }
    }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn manager_flow(){
 let mut m=Manager::new(); m.begin_sync(None);
 assert_eq!(m.resource_len,1);
 m.resource_handle_matrix(mat_identity());
 m.layer_attributes.insert(5,LayerAttribute{hash_code:5,name:"a".into(),..Default::default()});
 let mut values=HashMap::new(); values.insert(5,[1.0,0.0,0.0,1.0]);
 m.end_sync(&values);
 assert_eq!(m.layer_attributes_buf.data[0].buffer_length,1);
 assert!(m.plan.iter().any(|s|s.starts_with("dispatch:")));
 let mut view=View{fingerprint:9,view_len:1,..Default::default()};
 let mut pass=Pass::new("main"); pass.resource_ids=vec![0,1];
 m.submit_main(&mut pass,&mut view);
 assert!(pass.generated);
 let out=m.submit_debug_main(&mut pass,&mut view);
 assert_eq!(out.resource_id,vec![0,1]);
 assert_eq!(m.data_debug().matrices.len(),2);} }

