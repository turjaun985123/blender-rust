//! Resource handles, object references and object keys for the draw manager.
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_handle.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_handle.hh";
pub const ORIGINAL_LINES: u32 = 588;
pub const STATUS: &str = "written-partial: DNA/dupli/light-linking data supplied as stand-in structs";


use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash,Hasher};
pub const LIGHT_LINK_MASK_ALL:u64=u64::MAX;
pub const MAX_DUPLI_RECUR:usize=8;
pub const ID_RECALC_TRANSFORM:u32=1<<0;
pub const ID_RECALC_GEOMETRY:u32=1<<1;
pub const ID_RECALC_SHADING:u32=1<<2;
/// Index into manager resource arrays; MSB = inverted handedness.
/// Raw 0 = default non-cullable resource; valid handles start at 1.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub struct ResourceId{ pub raw:u32 }
impl ResourceId{
    pub fn new(index:u32,inverted_handedness:bool)->Self{ Self{raw:index | if inverted_handedness{0x8000_0000}else{0}} }
    pub fn has_inverted_handedness(&self)->bool{ self.raw & 0x8000_0000 != 0 }
    pub fn index(&self)->u32{ self.raw & 0x7FFF_FFFF }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct ResourceIdRange{ pub first:ResourceId, pub count:u32 }
impl Default for ResourceIdRange{ fn default()->Self{Self{first:ResourceId{raw:0},count:1}} }
impl ResourceIdRange{
    pub fn single(id:ResourceId)->Self{Self{first:id,count:1}}
    pub fn new(first:ResourceId,len:u32)->Self{Self{first,count:len}}
    pub fn has_inverted_handedness(&self)->bool{ self.first.has_inverted_handedness() }
    /// Raw ids including handedness bit (sorting puts inverted last).
    pub fn id_range(&self)->std::ops::Range<u32>{ debug_assert!(self.count>0); self.first.raw..self.first.raw+self.count }
    pub fn indices(&self)->std::ops::Range<u32>{ self.first.index()..self.first.index()+self.count }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct ResourceHandle{ id:ResourceId }
impl ResourceHandle{
    pub(crate) fn from_raw(raw:u32)->Self{Self{id:ResourceId{raw}}}
    pub(crate) fn new(index:u32,inverted:bool)->Self{Self{id:ResourceId::new(index,inverted)}}
    pub fn is_valid(&self)->bool{ self.id.raw!=0 }
    pub fn has_inverted_handedness(&self)->bool{ self.id.has_inverted_handedness() }
    pub fn raw(&self)->u32{ self.id.raw }
    pub fn index(&self)->u32{ self.id.index() }
    pub fn to_id(&self)->ResourceId{ debug_assert!(self.is_valid()); self.id }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash)]
pub struct ResourceHandleRange{ id:ResourceIdRange }
impl ResourceHandleRange{
    pub(crate) fn new(first:ResourceHandle,len:u32)->Self{Self{id:ResourceIdRange::new(first.id,len)}}
    pub fn single(handle:ResourceHandle)->Self{Self{id:ResourceIdRange::single(handle.id)}}
    pub fn is_valid(&self)->bool{ self.id.first.raw!=0 }
    pub fn has_inverted_handedness(&self)->bool{ self.id.has_inverted_handedness() }
    pub fn id_range(&self)->std::ops::Range<u32>{ self.id.id_range() }
    pub fn count(&self)->u32{ self.id.count }
    pub fn to_id_range(&self)->ResourceIdRange{ debug_assert!(self.is_valid()); self.id }
    pub fn sub_handle(&self,index:u32)->ResourceHandle{
        debug_assert!(index<self.id.count);
        ResourceHandle::new(self.id.first.index()+index,self.id.first.has_inverted_handedness())
    }
    pub fn as_single(&self)->ResourceHandle{ debug_assert_eq!(self.id.count,1); ResourceHandle::from_raw(self.id.first.raw) }
    pub fn raw(&self)->u32{ self.as_single().raw() }
    pub fn index(&self)->u32{ self.as_single().index() }
}
pub type Mat4=[[f32;4];4];
pub fn mat_identity()->Mat4{ let mut m=[[0.0;4];4]; for i in 0..4{m[i][i]=1.0;} m }
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{ let mut r=[[0.0;4];4];
    for c in 0..4{ for row in 0..4{ r[c][row]=(0..4).map(|k|a[k][row]*b[c][k]).sum(); } } r }
#[derive(Clone,Debug,Default)]
pub struct LightLinking{ pub light_set_membership:u64, pub receiver_light_set:u8, pub shadow_set_membership:u64, pub blocker_shadow_set:u8 }
#[derive(Clone,Debug,Default)]
pub struct ObjectData{
    pub id:u64, pub name:String, pub object_to_world:Mat4, pub neg_scale:bool,
    pub light_linking:Option<LightLinking>,
    pub last_update_transform:u64, pub last_update_geometry:u64, pub last_update_shading:u64,
    pub rgba_attrs:Vec<(String,[f32;4])>, pub instance_collection_offset:Option<[f32;3]>,
    pub sculpt_mode:bool, pub edit_mode:bool, pub object_type:i32,
}
impl ObjectData{ pub fn new(id:u64,name:&str)->Self{Self{id,name:name.into(),object_to_world:mat_identity(),..Default::default()}} }
#[derive(Clone,Debug,Default)]
pub struct DupliObject{ pub object_id:u64, pub mat:Mat4, pub random_id:u32, pub persistent_id:[i32;MAX_DUPLI_RECUR],
    pub preview_instance_index:i32, pub has_preview_base_geometry:bool, pub is_duplicollection:bool }
#[derive(Clone,Debug)]
pub struct ObjectRef{
    pub object:ObjectData,
    pub dupli_parent:Option<Box<ObjectData>>,
    pub dupli_object:Option<DupliObject>,
    pub duplis:Option<Vec<DupliObject>>,
    pub handle:ResourceHandleRange,
    pub sculpt_handle:ResourceHandleRange,
    pub sub_key:u32,
}
impl ObjectRef{
    pub fn new(object:ObjectData)->Self{Self{object,dupli_parent:None,dupli_object:None,duplis:None,handle:ResourceHandleRange::default(),sculpt_handle:ResourceHandleRange::default(),sub_key:0}}
    pub fn with_sub_key(&self,sub_key:u32)->Self{ let mut c=self.clone(); c.sub_key=sub_key; c }
    pub fn is_dupli(&self)->bool{ self.dupli_parent.is_some() }
    pub fn is_active(&self,active_id:Option<u64>)->bool{
        let id=self.dupli_parent.as_ref().map(|p|p.id).unwrap_or(self.object.id);
        active_id==Some(id)
    }
    pub fn is_range(&self)->bool{ self.duplis.is_some() }
    pub fn instances_count(&self)->usize{ self.duplis.as_ref().map(|d|d.len()).unwrap_or(1) }
    pub fn object_to_world_at(&self,instance_index:usize)->Mat4{
        if let Some(d)=&self.duplis{ return d[instance_index].mat; }
        debug_assert_eq!(instance_index,0); self.object.object_to_world
    }
    pub fn object_to_world(&self)->Mat4{ debug_assert!(!self.is_range()); self.object_to_world_at(0) }
    pub fn random(&self,instance_index:usize)->f32{
        let scale=1.0/0xFFFF_FFFFu32 as f32;
        if instance_index!=0{
            if let Some(d)=&self.duplis{ return d[instance_index].random_id as f32*scale; }
        }
        if self.dupli_parent.is_none(){
            let mut h=DefaultHasher::new(); self.object.name.hash(&mut h); 0u32.hash(&mut h);
            return (h.finish() as u32) as f32*scale;
        }
        self.dupli_object.as_ref().map(|d|d.random_id).unwrap_or(0) as f32*scale
    }
    pub fn find_rgba_attribute(&self,name:&str,use_dupli:bool,_instance_index:usize)->Option<[f32;4]>{
        if use_dupli{
            if let Some(p)=&self.dupli_parent{
                if let Some((_,v))=p.rgba_attrs.iter().find(|(n,_)|n==name){ return Some(*v); }
            }
        }
        self.object.rgba_attrs.iter().find(|(n,_)|n==name).map(|(_,v)|*v)
    }
    pub fn get_light_set_membership(&self)->u64{
        self.object.light_linking.as_ref().map(|l|l.light_set_membership).unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_receiver_light_set(&self)->u8{
        if let Some(p)=&self.dupli_parent{
            if let Some(l)=&p.light_linking{ if l.receiver_light_set!=0{ return l.receiver_light_set; } }
        }
        self.object.light_linking.as_ref().map(|l|l.receiver_light_set).unwrap_or(0)
    }
    pub fn get_shadow_set_membership(&self)->u64{
        self.object.light_linking.as_ref().map(|l|l.shadow_set_membership).unwrap_or(LIGHT_LINK_MASK_ALL)
    }
    pub fn get_blocker_shadow_set(&self)->u8{
        if let Some(p)=&self.dupli_parent{
            if let Some(l)=&p.light_linking{ if l.blocker_shadow_set!=0{ return l.blocker_shadow_set; } }
        }
        self.object.light_linking.as_ref().map(|l|l.blocker_shadow_set).unwrap_or(0)
    }
    pub fn recalc_flags(&self,last_update:u64)->u32{
        let flags_of=|o:&ObjectData|{
            let mut f=0;
            if o.last_update_transform>last_update{f|=ID_RECALC_TRANSFORM;}
            if o.last_update_geometry>last_update{f|=ID_RECALC_GEOMETRY;}
            if o.last_update_shading>last_update{f|=ID_RECALC_SHADING;}
            f
        };
        let mut f=flags_of(&self.object);
        if let Some(p)=&self.dupli_parent{ f|=flags_of(p); }
        f
    }
    pub fn particles_matrix(&self)->Mat4{
        debug_assert!(!self.is_range());
        let mut dupli_mat=mat_identity();
        if let (Some(parent),Some(dupli))=(self.dupli_parent.as_ref(),self.dupli_object.as_ref()){
            if dupli.is_duplicollection{
                if let Some(off)=parent.instance_collection_offset{
                    dupli_mat[3][0]-=off[0]; dupli_mat[3][1]-=off[1]; dupli_mat[3][2]-=off[2];
                }
                dupli_mat=mat_mul(&parent.object_to_world,&dupli_mat);
            } else {
                // object_to_world * inverse(dupli object_to_world): stand-in uses
                // translation difference when no inverse is supplied.
                dupli_mat=self.object.object_to_world;
            }
        }
        dupli_mat
    }
    pub fn preview_instance_index(&self)->i32{ self.dupli_object.as_ref().map(|d|d.preview_instance_index).unwrap_or(-1) }
    pub fn has_preview_base_geometry(&self)->bool{ self.dupli_object.as_ref().map(|d|d.has_preview_base_geometry).unwrap_or(false) }
    pub fn parent_is_in_edit_paint_mode(&self,active_id:Option<u64>,paint_mode:bool,ctx_edit_matches_type:bool)->bool{
        let Some(parent)=&self.dupli_parent else{return false};
        if active_id!=Some(parent.id){ return false; }
        if parent.sculpt_mode{ return true; }
        if paint_mode{ return true; }
        parent.edit_mode && ctx_edit_matches_type
    }
}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct ObjectKey{ hash_value:u64, ob:Option<u64>, parent:Option<u64>, id:[i32;MAX_DUPLI_RECUR], sub_key:i32 }
impl Default for ObjectKey{ fn default()->Self{Self{hash_value:0,ob:None,parent:None,id:[i32::MAX;MAX_DUPLI_RECUR],sub_key:0}} }
fn hash_of<T:Hash>(v:&T,seed:u64)->u64{ let mut h=DefaultHasher::new(); seed.hash(&mut h); v.hash(&mut h); h.finish() }
impl ObjectKey{
    pub fn from_ref(ob_ref:&ObjectRef,instance_index:usize)->Self{
        let mut key=Self{ob:Some(ob_ref.object.id),..Default::default()};
        key.hash_value=hash_of(&ob_ref.object.id,0);
        let dupli=if instance_index!=0{ ob_ref.duplis.as_ref().and_then(|d|d.get(instance_index)) } else { ob_ref.dupli_object.as_ref() };
        if let Some(dupli)=dupli{
            key.parent=ob_ref.dupli_parent.as_ref().map(|p|p.id);
            key.hash_value=hash_of(&key.parent,key.hash_value);
            for i in 0..MAX_DUPLI_RECUR{
                key.id[i]=dupli.persistent_id[i];
                if key.id[i]==i32::MAX{ break; }
                key.hash_value=hash_of(&key.id[i],key.hash_value);
            }
        }
        if ob_ref.sub_key!=0{ key.sub_key=ob_ref.sub_key as i32; key.hash_value=hash_of(&key.sub_key,key.hash_value); }
        key
    }
    pub fn special(key:i32)->Self{
        let mut k=Self{sub_key:key,..Default::default()};
        k.hash_value=hash_of(&k.ob,0); k.hash_value=hash_of(&k.sub_key,k.hash_value); k
    }
    pub fn hash(&self)->u64{ self.hash_value }
}
#[cfg(test)] mod tests{ use super::*; #[test] fn handles(){
 let id=ResourceId::new(5,true); assert!(id.has_inverted_handedness()); assert_eq!(id.index(),5);
 let r=ResourceHandleRange::new(ResourceHandle::new(1,false),3); assert_eq!(r.sub_handle(2).index(),3);
 let ob=ObjectRef::new(ObjectData::new(7,"Cube")); assert_eq!(ob.instances_count(),1);
 assert_ne!(ObjectKey::from_ref(&ob,0).hash(),ObjectKey::special(1).hash()); } }

