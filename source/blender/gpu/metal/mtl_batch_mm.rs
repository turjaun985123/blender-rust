//! Rust mirror of `source/blender/gpu/metal/mtl_batch.mm`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_batch.mm";
pub const ORIGINAL_LINES: u32 = 821;
pub const STATUS: &str = "written-partial: Metal render-encoder encoding and PSO creation recorded as actions; topology emulation, vertex-descriptor caching and draw validation mirrored";

pub const GPU_VAO_STATIC_LEN:usize=64;
pub const GPU_BATCH_VBO_MAX_LEN:usize=16;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum PrimType{
    Points,Lines,LineStrip,LineLoop,Tris,TriStrip,TriFan,LinesAdj,LineStripAdj,TrisAdj}
impl PrimType{
    pub fn needs_emulation(self)->bool{
        matches!(self,Self::LineLoop|Self::TriFan|Self::LinesAdj|Self::LineStripAdj|Self::TrisAdj)}
    pub fn metal_name(self)->&'static str{
        match self{
            Self::Points=>"point",Self::Lines|Self::LineStrip|Self::LineLoop=>"line",_=>"triangle"}
    }
}
/// Index expansion for primitives Metal cannot draw natively.
pub fn emulated_indices(prim:PrimType,v_count:u32)->Vec<u32>{
    match prim{
        PrimType::TriFan=>{
            let mut o=vec![];
            for i in 1..v_count.saturating_sub(1){
                o.extend([0,i,i+1]);
            }
            o}
        PrimType::LineLoop=>{
            let mut o=vec![];
            for i in 0..v_count{
                o.extend([i,(i+1)%v_count]);
            }
            o}
        PrimType::LinesAdj=>{
            (0..v_count/4).flat_map(|i|[i*4+1,i*4+2]).collect()}
        PrimType::TrisAdj=>{
            (0..v_count/6).flat_map(|i|[i*6,i*6+2,i*6+4]).collect()}
        PrimType::LineStripAdj=>{
            let mut o=vec![];
            for i in 1..v_count.saturating_sub(2){
                o.extend([i,i+1]);
            }
            o}
        _=>(0..v_count).collect()}
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum FetchMode{
    Float,Int}
#[derive(Clone,Debug)] pub struct AttrDesc{
    pub name:String,pub buffer_index:usize,pub offset:usize,pub format:u32,pub fetch:FetchMode}
#[derive(Clone,Debug,Default)] pub struct VertexDescriptor{
    pub attrs:Vec<AttrDesc>,pub layouts:Vec<(usize,usize)>}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    BindEncoder,UnbindEncoder,SetVertexBuffer{
        slot:usize,buf:u64,offset:usize},SetIndexBuffer(u64),DrawPrimitives{
        prim:PrimType,first:u32,count:u32},DrawIndexed{
        prim:PrimType,count:u32,first_index:u32,base_vertex:i32},DrawIndirect{
        buf:u64,offset:i64},MultiDrawIndirect{
        buf:u64,count:i32,offset:i64,stride:i64},CreateEmulatedBuffer{
        prim:PrimType,indices:usize},Log(&'static str,String)}
pub struct MtlBatch{
    pub verts:Vec<u64>,pub elem:Option<u64>,pub index_type_u16:bool,pub active_shader:Option<u64>,pub dirty:bool,pub descriptor_cache:Vec<(u64,VertexDescriptor,u32)>,pub cache_life:u32,pub emulated:Option<(PrimType,u32,Vec<u32>)>,pub actions:Vec<Action>}
impl Default for MtlBatch{
    fn default()->Self{
        Self{
            verts:vec![],elem:None,index_type_u16:false,active_shader:None,dirty:true,descriptor_cache:vec![],cache_life:0,emulated:None,actions:vec![]}
    }
}
impl MtlBatch{
    pub fn mark_dirty(&mut self){
        self.dirty=true;
        self.cache_life+=1;
    }
    pub fn bind(&mut self,shader:u64,descriptor:VertexDescriptor)->bool{
        if self.verts.is_empty()&&self.elem.is_none(){
            self.actions.push(Action::Log("error","batch has no vertex buffers".into()));
            return false;
        }
        self.active_shader=Some(shader);
        if !self.descriptor_cache.iter().any(|(s,_,l)|*s==shader&&*l==self.cache_life){
            if self.descriptor_cache.len()>=GPU_VAO_STATIC_LEN{
                self.descriptor_cache.remove(0);
            }
            self.descriptor_cache.push((shader,descriptor.clone(),self.cache_life));
        }
        self.actions.push(Action::BindEncoder);
        for (slot,&buf) in self.verts.iter().take(GPU_BATCH_VBO_MAX_LEN).enumerate(){
            self.actions.push(Action::SetVertexBuffer{
                slot,buf,offset:0});
        }
        if let Some(e)=self.elem{
            self.actions.push(Action::SetIndexBuffer(e));
        }
        self.dirty=false;
        true}
    pub fn unbind(&mut self){
        self.actions.push(Action::UnbindEncoder);
    }
    fn prepare_topology(&mut self,prim:PrimType,v_count:u32)->(PrimType,u32){
        if prim.needs_emulation(){
            let idx=emulated_indices(prim,v_count);
            let n=idx.len() as u32;
            self.actions.push(Action::CreateEmulatedBuffer{
                prim,indices:idx.len()});
            self.emulated=Some((prim,v_count,idx));
            (if matches!(prim,PrimType::LineLoop|PrimType::LinesAdj|PrimType::LineStripAdj){
                PrimType::Lines}
            else{
                PrimType::Tris},n)}
        else{
            (prim,v_count)}
    }
    pub fn draw_advanced(&mut self,prim:PrimType,v_first:i32,v_count:i32,i_first:i32,i_count:i32){
        if self.elem.is_some()&&i_count>0{
            let(p,n)=self.prepare_topology(prim,i_count as u32);
            self.actions.push(Action::DrawIndexed{
                prim:p,count:n,first_index:i_first.max(0)as u32,base_vertex:v_first});
        }
        else if v_count>0{
            let(p,n)=self.prepare_topology(prim,v_count as u32);
            self.actions.push(Action::DrawPrimitives{
                prim:p,first:v_first.max(0)as u32,count:n});
        }
    }
    pub fn draw(&mut self,prim:PrimType,v_first:i32,v_count:i32,i_first:i32,i_count:i32){
        self.draw_advanced(prim,v_first,v_count,i_first,i_count);
    }
    pub fn draw_indirect(&mut self,buf:u64,offset:i64){
        self.actions.push(Action::DrawIndirect{
            buf,offset});
    }
    pub fn multi_draw_indirect(&mut self,buf:u64,count:i32,offset:i64,stride:i64){
        if count<=0{
            self.actions.push(Action::Log("warning","multi-draw with non-positive count".into()));
            return;
        }
        self.actions.push(Action::MultiDrawIndirect{
            buf,count,offset,stride});
    }
    pub fn prepare_vertex_descriptor(&self,attrs:&[AttrDesc])->VertexDescriptor{
        let mut layouts:Vec<(usize,usize)>=vec![];
        for a in attrs{
            if !layouts.iter().any(|(i,_)|*i==a.buffer_index){
                layouts.push((a.buffer_index,0));
            }
        }
        VertexDescriptor{
            attrs:attrs.to_vec(),layouts}
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn fan_expansion(){
        assert_eq!(emulated_indices(PrimType::TriFan,5),vec![0,1,2,0,2,3,0,3,4]);
    }
    #[test]fn loop_expansion(){
        assert_eq!(emulated_indices(PrimType::LineLoop,3),vec![0,1,1,2,2,0]);
    }
    #[test]fn draw_indexed(){
        let mut b=MtlBatch::default();
        b.verts=vec![1];
        b.elem=Some(2);
        assert!(b.bind(9,VertexDescriptor::default()));
        b.draw(PrimType::Tris,0,0,0,3);
        assert!(b.actions.iter().any(|a|matches!(a,Action::DrawIndexed{
            ..})));
    }
}
