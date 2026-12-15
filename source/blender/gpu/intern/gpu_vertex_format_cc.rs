//! Rust mirror of `source/blender/gpu/intern/gpu_vertex_format.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_vertex_format.cc";
pub const ORIGINAL_LINES: u32 = 659;
pub const STATUS: &str = "written-partial: legacy attribute type tables and debug pack printing abbreviated; packing, naming, combine and deinterleave mirrored";

pub const GPU_VERT_ATTR_MAX_LEN:usize=16;
pub const GPU_VERT_ATTR_NAMES_BUF_LEN:usize=256;
pub const GPU_VERT_FORMAT_MAX_NAMES:usize=16;
pub const GPU_VERT_ATTR_MAX_NAMES:usize=4;
pub const GPU_MAX_SAFE_ATTR_NAME:usize=32;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum CompType{
    I8,U8,I16,U16,I32,U32,F32,I10}
impl CompType{
    pub fn byte_size(self)->usize{
        match self{
            Self::I8|Self::U8=>1,Self::I16|Self::U16=>2,Self::I32|Self::U32|Self::F32|Self::I10=>4}
    }
    pub fn is_integer(self)->bool{
        self!=Self::F32}
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum FetchMode{
    Float,Int,IntToFloatUnit}
#[derive(Clone,Debug,PartialEq)] pub struct VertAttr{
    pub names:Vec<String>,pub comp_type:CompType,pub comp_len:u8,pub fetch:FetchMode,pub offset:usize,pub size:usize}
impl VertAttr{
    pub fn new(name:&str,comp_type:CompType,comp_len:u8,fetch:FetchMode)->Self{
        Self{
            names:vec![name.into()],comp_type,comp_len,fetch,offset:0,size:0}
    }
    pub fn byte_size(&self)->usize{
        if self.comp_type==CompType::I10{
            4}
        else{
            self.comp_type.byte_size()*self.comp_len as usize}
    }
}
pub fn padding(offset:usize,alignment:usize)->usize{
    if alignment==0{
        0}
    else{
        (alignment-offset%alignment)%alignment}
}
pub fn is_fetch_normalized(fetch:FetchMode)->bool{
    fetch==FetchMode::IntToFloatUnit}
pub fn is_fetch_float(fetch:FetchMode)->bool{
    matches!(fetch,FetchMode::Float|FetchMode::IntToFloatUnit)}
pub fn recommended_fetch_mode_and_comp_type(is_float:bool,comp_len:u8)->(FetchMode,CompType){
    let _=comp_len;
    if is_float{
        (FetchMode::Float,CompType::F32)}
    else{
        (FetchMode::Int,CompType::I32)}
}
#[derive(Clone,Debug,Default,PartialEq)] pub struct VertFormat{
    pub attrs:Vec<VertAttr>,pub stride:usize,pub packed:bool,pub multiload:bool}
impl VertFormat{
    pub fn clear(&mut self){
        self.attrs.clear();
        self.stride=0;
        self.packed=false;
    }
    pub fn copy_from(&mut self,other:&VertFormat){
        *self=other.clone();
    }
    pub fn attr_add(&mut self,attr:VertAttr)->Option<usize>{
        if self.attrs.len()>=GPU_VERT_ATTR_MAX_LEN{
            return None;
        }
        self.attrs.push(attr);
        self.packed=false;
        Some(self.attrs.len()-1)}
    pub fn attr_add_legacy(&mut self,name:&str,comp_len:u8)->Option<usize>{
        self.attr_add(VertAttr::new(name,CompType::F32,comp_len,FetchMode::Float))}
    pub fn alias_add(&mut self,attr_id:usize,name:&str)->bool{
        if let Some(a)=self.attrs.get_mut(attr_id){
            if a.names.len()<GPU_VERT_ATTR_MAX_NAMES{
                a.names.push(name.into());
                return true;
            }
        }
        false}
    pub fn attr_id_get(&self,name:&str)->Option<usize>{
        self.attrs.iter().position(|a|a.names.iter().any(|n|n==name))}
    pub fn attr_rename(&mut self,attr_id:usize,new_name:&str)->bool{
        if let Some(a)=self.attrs.get_mut(attr_id){
            if !a.names.is_empty(){
                a.names[0]=new_name.into();
                return true;
            }
        }
        false}
    pub fn multiload_enable(&mut self){
        self.multiload=true;
    }
    pub fn pack(&mut self){
        // Largest components first reduces padding; keep declaration order within a size class.
        let mut order:Vec<usize>=(0..self.attrs.len()).collect();
        order.sort_by_key(|&i|std::cmp::Reverse(self.attrs[i].comp_type.byte_size()));
        let mut offset=0usize;
        let mut placed=vec![0usize;
        self.attrs.len()];
        for i in order{
            let align=self.attrs[i].comp_type.byte_size().min(4);
            offset+=padding(offset,align);
            placed[i]=offset;
            offset+=self.attrs[i].byte_size();
        }
        for (i,a) in self.attrs.iter_mut().enumerate(){
            a.offset=placed[i];
            a.size=a.byte_size();
        }
        self.stride=offset+padding(offset,4);
        self.packed=true;
    }
    pub fn vertex_buffer_size(&self,vertex_len:usize)->usize{
        self.stride*vertex_len}
    pub fn deinterleave(&self,data:&[u8],vertex_len:usize)->Vec<Vec<u8>>{
        self.attrs.iter().map(|a|{
            let mut out=vec![0u8;
            a.size*vertex_len];
            for v in 0..vertex_len{
                let s=v*self.stride+a.offset;
                if s+a.size<=data.len(){
                    out[v*a.size..(v+1)*a.size].copy_from_slice(&data[s..s+a.size]);
                }
            }
            out}).collect()}
    pub fn show_pack(&self)->String{
        self.attrs.iter().map(|a|format!("{} @{} size{} stride{}",a.names.first().cloned().unwrap_or_default(),a.offset,a.size,self.stride)).collect::<Vec<_>>().join("\n")}
}
pub fn vertex_format_combine(a:&VertFormat,b:&VertFormat)->VertFormat{
    let mut out=a.clone();
    for attr in &b.attrs{
        if out.attr_id_get(&attr.names[0]).is_none(){
            out.attr_add(attr.clone());
        }
    }
    out.pack();
    out}
pub fn safe_attr_name(name:&str)->String{
    let mut s:String=name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{
        c}
    else{
        '_'}).take(GPU_MAX_SAFE_ATTR_NAME).collect();
    if s.is_empty()||s.chars().next().map_or(false,|c|c.is_ascii_digit()){
        s.insert(0,'_');
    }
    s}
pub fn from_attribute(name:&str,is_float:bool,comp_len:u8)->VertFormat{
    let(f,c)=recommended_fetch_mode_and_comp_type(is_float,comp_len);
    let mut fmt=VertFormat::default();
    fmt.attr_add(VertAttr::new(name,c,comp_len,f));
    fmt.pack();
    fmt}
pub fn from_shader(attrs:&[(String,CompType,u8,FetchMode)])->VertFormat{
    let mut fmt=VertFormat::default();
    for(n,c,l,f)in attrs{
        fmt.attr_add(VertAttr::new(n,*c,*l,*f));
    }
    fmt.pack();
    fmt}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn pack_aligns(){
        let mut f=VertFormat::default();
        f.attr_add(VertAttr::new("c",CompType::U8,4,FetchMode::IntToFloatUnit));
        f.attr_add(VertAttr::new("pos",CompType::F32,3,FetchMode::Float));
        f.pack();
        assert_eq!(f.stride,16);
        assert_eq!(f.attr_id_get("pos"),Some(1));
    }
    #[test]fn safe_name(){
        assert_eq!(safe_attr_name("9 uv!"),"_9_uv_");
    }
}
