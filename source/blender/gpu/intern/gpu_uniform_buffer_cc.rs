//! Rust mirror of `source/blender/gpu/intern/gpu_uniform_buffer.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_uniform_buffer.cc";
pub const ORIGINAL_LINES: u32 = 376;
pub const STATUS: &str = "written-partial: backend UBO allocation omitted; std140-style layout, sorting, packing and bind registry mirrored";

use std::collections::HashMap;
pub const GPU_UBO_ALIGNMENT:usize=16;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum GpuType{
    None,Bool,Int,Int2,Int3,Int4,Float,Vec2,Vec3,Vec4,Mat3,Mat4,Tex1dArray,Tex2d,Tex2dArray,Tex3d,Closure,Attr,KernelGlobals,ShadingData}
impl GpuType{
    pub fn component_count(self)->usize{
        match self{
            Self::Bool|Self::Int|Self::Float=>1,Self::Int2|Self::Vec2=>2,Self::Int3|Self::Vec3=>3,Self::Int4|Self::Vec4=>4,Self::Mat3=>9,Self::Mat4=>16,_=>0}
    }
    pub fn is_scalar(self)->bool{
        matches!(self,Self::Bool|Self::Int|Self::Float)}
    pub fn is_ubo_supported(self)->bool{
        !matches!(self,Self::None|Self::Tex1dArray|Self::Tex2d|Self::Tex2dArray|Self::Tex3d|Self::Closure|Self::Attr|Self::KernelGlobals|Self::ShadingData)}
    pub fn padded(self)->Self{
        match self{
            Self::Vec3=>Self::Vec4,Self::Int3=>Self::Int4,Self::Mat3=>Self::Mat4,o=>o}
    }
    pub fn byte_size(self)->usize{
        match self{
            Self::Mat3=>48,Self::Mat4=>64,_=>self.component_count()*4}
    }
    pub fn alignment(self)->usize{
        match self{
            Self::Vec2|Self::Int2=>8,Self::Vec3|Self::Vec4|Self::Int3|Self::Int4|Self::Mat3|Self::Mat4=>16,_=>4}
    }
}
pub fn align_up(v:usize,a:usize)->usize{
    (v+a-1)/a*a}
#[derive(Clone,Debug)] pub struct UboInput{
    pub name:String,pub ty:GpuType,pub array_len:usize}
impl UboInput{
    pub fn new(name:&str,ty:GpuType)->Self{
        Self{
            name:name.into(),ty,array_len:1}
    }
}
/// Reorder so scalars pack after vec3 padding where possible, largest first otherwise.
pub fn inputs_sort(inputs:&mut Vec<UboInput>){
    inputs.retain(|i|i.ty.is_ubo_supported());
    inputs.sort_by(|a,b|b.ty.alignment().cmp(&a.ty.alignment()).then(b.ty.byte_size().cmp(&a.ty.byte_size())).then(a.name.cmp(&b.name)));
    // Move a scalar into the tail slot following each vec3/int3 when one exists.
    let mut i=0;
    while i<inputs.len(){
        if matches!(inputs[i].ty,GpuType::Vec3|GpuType::Int3){
            if let Some(pos)=(i+1..inputs.len()).find(|&j|inputs[j].ty.is_scalar()){
                let s=inputs.remove(pos);
                inputs.insert(i+1,s);
                i+=1;
            }
        }
        i+=1;
    }
}
#[derive(Clone,Debug,PartialEq)] pub struct FieldLayout{
    pub name:String,pub offset:usize,pub size:usize}
pub fn buffer_layout(inputs:&[UboInput])->(Vec<FieldLayout>,usize){
    let mut off=0usize;
    let mut out=vec![];
    for inp in inputs{
        let a=inp.ty.alignment();
        off=align_up(off,a);
        let stride=if inp.array_len>1{
            align_up(inp.ty.byte_size(),GPU_UBO_ALIGNMENT)}
        else{
            inp.ty.byte_size()};
        let size=stride*inp.array_len.max(1);
        out.push(FieldLayout{
            name:inp.name.clone(),offset:off,size});
        off+=size;
    }
    (out,align_up(off,GPU_UBO_ALIGNMENT))}
pub fn buffer_size_from_list(inputs:&[UboInput])->usize{
    buffer_layout(inputs).1}
pub fn buffer_fill_from_list(inputs:&[UboInput],values:&HashMap<String,Vec<u8>>)->Vec<u8>{
    let (layout,size)=buffer_layout(inputs);
    let mut buf=vec![0u8;
    size];
    for f in layout{
        if let Some(v)=values.get(&f.name){
            let n=v.len().min(f.size);
            buf[f.offset..f.offset+n].copy_from_slice(&v[..n]);
        }
    }
    buf}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    Alloc(usize,String),Free(u64),Update(u64,usize),Bind(u64,i32),BindAsSsbo(u64,i32),Unbind(u64),DebugUnbindAll,ClearToZero(u64)}
pub struct UniformBuffer{
    pub size:usize,pub data:Vec<u8>,pub name:String,pub bound:Option<(i32,bool)>}
pub struct Registry{
    next:u64,map:HashMap<u64,UniformBuffer>,pub actions:Vec<Action>}
impl Default for Registry{
    fn default()->Self{
        Self{
            next:1,map:HashMap::new(),actions:vec![]}
    }
}
impl Registry{
    pub fn create(&mut self,size:usize,name:&str)->u64{
        let size=align_up(size.max(1),GPU_UBO_ALIGNMENT);
        let id=self.next;
        self.next+=1;
        self.map.insert(id,UniformBuffer{
            size,data:vec![0;
            size],name:name.into(),bound:None});
        self.actions.push(Action::Alloc(size,name.into()));
        id}
    pub fn create_from_inputs(&mut self,inputs:&[UboInput],name:&str)->u64{
        self.create(buffer_size_from_list(inputs),name)}
    pub fn free(&mut self,id:u64){
        self.map.remove(&id);
        self.actions.push(Action::Free(id));
    }
    pub fn update(&mut self,id:u64,data:&[u8]){
        if let Some(b)=self.map.get_mut(&id){
            let n=data.len().min(b.data.len());
            b.data[..n].copy_from_slice(&data[..n]);
        }
        self.actions.push(Action::Update(id,data.len()));
    }
    pub fn bind(&mut self,id:u64,slot:i32){
        if let Some(b)=self.map.get_mut(&id){
            b.bound=Some((slot,false));
        }
        self.actions.push(Action::Bind(id,slot));
    }
    pub fn bind_as_ssbo(&mut self,id:u64,slot:i32){
        if let Some(b)=self.map.get_mut(&id){
            b.bound=Some((slot,true));
        }
        self.actions.push(Action::BindAsSsbo(id,slot));
    }
    pub fn unbind(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.bound=None;
        }
        self.actions.push(Action::Unbind(id));
    }
    pub fn debug_unbind_all(&mut self){
        for b in self.map.values_mut(){
            b.bound=None;
        }
        self.actions.push(Action::DebugUnbindAll);
    }
    pub fn clear_to_zero(&mut self,id:u64){
        if let Some(b)=self.map.get_mut(&id){
            b.data.iter_mut().for_each(|x|*x=0);
        }
        self.actions.push(Action::ClearToZero(id));
    }
    pub fn get(&self,id:u64)->Option<&UniformBuffer>{
        self.map.get(&id)}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn layout_aligns(){
        let ins=vec![UboInput::new("a",GpuType::Float),UboInput::new("b",GpuType::Vec4)];
        let(l,s)=buffer_layout(&ins);
        assert_eq!(l[1].offset,16);
        assert_eq!(s,32);
    }
    #[test]fn unsupported_filtered(){
        let mut v=vec![UboInput::new("t",GpuType::Tex2d),UboInput::new("f",GpuType::Float)];
        inputs_sort(&mut v);
        assert_eq!(v.len(),1);
    }
}
