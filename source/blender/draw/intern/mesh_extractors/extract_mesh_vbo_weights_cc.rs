//! Rust equivalent of upstream `source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_weights.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/mesh_extractors/extract_mesh_vbo_weights.cc";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial: GPU corner gather and subdiv interpolation are CPU stand-ins";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MeshExtractType{BMesh,Mesh}
pub const DRW_MESH_WEIGHT_STATE_MULTIPAINT:i32=1<<0;
pub const DRW_MESH_WEIGHT_STATE_AUTO_NORMALIZE:i32=1<<1;
pub const DRW_MESH_WEIGHT_STATE_LOCK_RELATIVE:i32=1<<2;
pub const OB_DRAW_GROUPUSER_NONE:i32=0;
pub const OB_DRAW_GROUPUSER_ACTIVE:i32=1;
pub const OB_DRAW_GROUPUSER_ALL:i32=2;
#[derive(Clone,Debug,Default)]
pub struct DeformVert{pub weights:Vec<(i32,f32)>}
impl DeformVert{
    pub fn find_weight(&self,group:i32)->f32{
        self.weights.iter().find(|(g,_)|*g==group).map(|(_,w)|*w).unwrap_or(0.0)}
    pub fn is_weight_zero(&self,group_len:i32)->bool{
        (0..group_len).all(|g|self.find_weight(g)==0.0)}
    pub fn multipaint_collective_weight(&self,group_len:i32,selected:&[bool],
                                        _sel_count:i32,normalized:bool)->f32{
        let _=group_len;
        let mut sum=0.0;
        for &(g,w) in &self.weights{
            if selected.get(g as usize).copied().unwrap_or(false){sum+=w;}
        }
        if normalized{
            let total:f32=self.weights.iter().map(|(_,w)|*w).sum();
            if total>0.0{return sum/total;}
        }
        sum
    }
    pub fn lock_relative_weight(&self,input:f32,group_len:i32,
                                locked:&[bool],unlocked:&[bool])->f32{
        let _=group_len;
        let unlocked_total:f32=self.weights.iter()
            .filter(|(g,_)|unlocked.get(*g as usize).copied().unwrap_or(false)
                && !locked.get(*g as usize).copied().unwrap_or(false))
            .map(|(_,w)|*w).sum();
        if unlocked_total>0.0{input/unlocked_total}else{input}
    }
}
#[derive(Clone,Debug,Default)]
pub struct MeshWeightState{
    pub defgroup_active:i32,pub defgroup_len:i32,pub flags:i32,pub alert_mode:i32,
    pub defgroup_sel:Vec<bool>,pub defgroup_sel_count:i32,
    pub defgroup_locked:Vec<bool>,pub defgroup_unlocked:Vec<bool>,
}
#[derive(Clone,Debug,Default)]
pub struct VertBuf{pub name:String,pub attr_type:String,pub values:Vec<f32>,
                   pub on_device:bool}
#[derive(Clone,Debug,Default)]
pub struct MeshRenderData{
    pub extract_type:Option<MeshExtractType>,
    pub verts_num:usize,pub corners_num:usize,pub corner_verts:Vec<i32>,
    pub deform_verts:Vec<DeformVert>,
    pub bm_deform_verts:Vec<Option<DeformVert>>,
}
#[derive(Clone,Debug,Default)]
pub struct MeshBatchCache{pub weight_state:MeshWeightState}
#[derive(Clone,Debug,Default)]
pub struct MeshBufferCache{pub corner_verts:Option<Vec<i32>>}
#[derive(Clone,Debug,Default)]
pub struct SubdivCache{pub num_subdiv_loops:usize,pub subdiv_corner_source:Vec<i32>}

pub fn evaluate_vertex_weight(dvert:&DeformVert,wstate:&MeshWeightState)->f32{
    if wstate.defgroup_active<0 && wstate.defgroup_len>0{return -2.0;}
    let mut input;
    if wstate.flags & DRW_MESH_WEIGHT_STATE_MULTIPAINT!=0{
        let is_normalized=wstate.flags
            & (DRW_MESH_WEIGHT_STATE_AUTO_NORMALIZE
               |DRW_MESH_WEIGHT_STATE_LOCK_RELATIVE)!=0;
        input=dvert.multipaint_collective_weight(wstate.defgroup_len,
            &wstate.defgroup_sel,wstate.defgroup_sel_count,is_normalized);
        if input==0.0{return -1.0;}
    } else {
        input=dvert.find_weight(wstate.defgroup_active);
        if input==0.0{
            match wstate.alert_mode{
                OB_DRAW_GROUPUSER_ACTIVE=>return -1.0,
                OB_DRAW_GROUPUSER_ALL=>{
                    if dvert.is_weight_zero(wstate.defgroup_len){return -1.0;}
                }
                _=>{}
            }
        }
    }
    if wstate.flags & DRW_MESH_WEIGHT_STATE_LOCK_RELATIVE!=0{
        input=dvert.lock_relative_weight(input,wstate.defgroup_len,
            &wstate.defgroup_locked,&wstate.defgroup_unlocked);
    }
    input.clamp(0.0,1.0)
}
fn empty_fill(wstate:&MeshWeightState)->f32{
    if wstate.alert_mode==OB_DRAW_GROUPUSER_NONE{0.0}else{-1.0}}
pub fn extract_weights_mesh(mr:&MeshRenderData,wstate:&MeshWeightState,out:&mut [f32]){
    if mr.deform_verts.is_empty(){
        out.fill(empty_fill(wstate));
        return;
    }
    for (vert,dvert) in mr.deform_verts.iter().enumerate(){
        out[vert]=evaluate_vertex_weight(dvert,wstate);
    }
}
pub fn extract_weights_bmesh(mr:&MeshRenderData,wstate:&MeshWeightState,out:&mut [f32]){
    if mr.bm_deform_verts.iter().all(|d|d.is_none()){
        out.fill(empty_fill(wstate));
        return;
    }
    for (vert,dvert) in mr.bm_deform_verts.iter().enumerate(){
        out[vert]=match dvert{
            Some(d)=>evaluate_vertex_weight(d,wstate),
            None=>empty_fill(wstate),
        };
    }
}
pub fn extract_weights(mr:&MeshRenderData,batch:&MeshBatchCache,
                       _cache:&mut MeshBufferCache)->VertBuf{
    let mut vert_data=vec![0.0;mr.verts_num];
    let wstate=&batch.weight_state;
    if wstate.defgroup_active==-1{
        vert_data.fill(empty_fill(wstate));
    } else if mr.extract_type==Some(MeshExtractType::Mesh){
        extract_weights_mesh(mr,wstate,&mut vert_data);
    } else {
        extract_weights_bmesh(mr,wstate,&mut vert_data);
    }
    let mut vbo=VertBuf{name:"weight".into(),attr_type:"SFLOAT_32".into(),
        values:vec![0.0;mr.corners_num],on_device:true};
    for (corner,&vert) in mr.corner_verts.iter().enumerate(){
        vbo.values[corner]=vert_data[vert as usize];
    }
    vbo
}
pub fn extract_weights_subdiv(mr:&MeshRenderData,subdiv:&SubdivCache,
                              batch:&MeshBatchCache,
                              cache:&mut MeshBufferCache)->VertBuf{
    let coarse=extract_weights(mr,batch,cache);
    let mut vbo=VertBuf{name:"weight".into(),attr_type:"SFLOAT_32".into(),
        values:vec![0.0;subdiv.num_subdiv_loops],on_device:true};
    for (i,&src) in subdiv.subdiv_corner_source.iter().enumerate(){
        if src>=0{vbo.values[i]=coarse.values[src as usize];}
    }
    vbo
}
#[cfg(test)]
mod tests{
    use super::*;
    fn state()->MeshWeightState{MeshWeightState{defgroup_active:0,defgroup_len:2,
        alert_mode:OB_DRAW_GROUPUSER_ACTIVE,..Default::default()}}
    #[test] fn alert_for_zero(){
        let dvert=DeformVert{weights:vec![(1,0.5)]};
        assert_eq!(evaluate_vertex_weight(&dvert,&state()),-1.0);
    }
    #[test] fn error_state(){
        let mut s=state(); s.defgroup_active=-1;
        assert_eq!(evaluate_vertex_weight(&DeformVert::default(),&s),-2.0);
    }
    #[test] fn gather_to_corners(){
        let mr=MeshRenderData{extract_type:Some(MeshExtractType::Mesh),
            verts_num:2,corners_num:3,corner_verts:vec![0,1,1],
            deform_verts:vec![DeformVert{weights:vec![(0,0.25)]},
                              DeformVert{weights:vec![(0,0.75)]}],
            ..Default::default()};
        let batch=MeshBatchCache{weight_state:state()};
        let mut cache=MeshBufferCache::default();
        assert_eq!(extract_weights(&mr,&batch,&mut cache).values,vec![0.25,0.75,0.75]);
    }
}
