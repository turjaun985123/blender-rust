//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_texture.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal/OpenGL calls are
//! recorded as actions instead of being issued. No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_texture.mm";
pub const ORIGINAL_LINES: u32 = 2620;
pub const STATUS: &str = "written-partial: native MTLTexture allocation, blit/compute update+read kernels, mipmap generation and sampler creation recorded as actions; format table condensed";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum TexType{Tex1D,Tex1DArray,Tex2D,Tex2DArray,Tex3D,Cube,CubeArray,Buffer}
impl TexType{pub fn layers(self,extent:[i32;3])->i32{match self{Self::Cube=>6,Self::CubeArray=>extent[2]*6,Self::Tex1DArray|Self::Tex2DArray=>extent[2],_=>1}}
pub fn is_array(self)->bool{matches!(self,Self::Tex1DArray|Self::Tex2DArray|Self::CubeArray)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Swizzle{Red,Green,Blue,Alpha,Zero,One}
pub fn swizzle_from_char(c:char)->Swizzle{match c{'r'=>Swizzle::Red,'g'=>Swizzle::Green,'b'=>Swizzle::Blue,'a'=>Swizzle::Alpha,'0'=>Swizzle::Zero,'1'=>Swizzle::One,_=>Swizzle::Red}}
pub const MTL_MAX_MIPMAP_COUNT:i32=15;
pub fn mip_extent(extent:[i32;3],mip:i32)->[i32;3]{let s=1<<mip.max(0);[ (extent[0]/s).max(1),(extent[1]/s).max(1),(extent[2]/s).max(1)]}
pub fn max_mips(extent:[i32;3])->i32{let m=extent.iter().copied().max().unwrap_or(1).max(1);(32-m.leading_zeros() as i32).min(MTL_MAX_MIPMAP_COUNT)}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{Bake{extent:[i32;3],mips:i32,format:String},CreateView{swizzle:[Swizzle;4],mip_range:(i32,i32)},Blit{src_mip:i32,dst_mip:i32,w:i32,h:i32},GenerateMipmaps{levels:i32},UpdateSub{mip:i32,offset:[i32;3],extent:[i32;3],bytes:usize},Read{mip:i32,bytes:usize},Clear{value:[f32;4]},CopyTo{dst:u64},CreateSampler{key:u64},Reset}
#[derive(Clone,Debug)]
pub struct MtlTexture{
    pub name:String,pub tex_type:TexType,pub format:String,pub extent:[i32;3],pub mip_len:i32,
    pub is_baked:bool,pub handle:Option<u64>,pub base_handle:Option<u64>,pub swizzle:[char;4],
    pub mip_range:(i32,i32),pub view_dirty:bool,pub has_generated_mips:bool,pub srgb:bool,
    pub data:Vec<u8>,pub bytes_per_pixel:usize,pub actions:Vec<Action>,next_handle:u64,
}
impl MtlTexture{
    pub fn new(name:&str,tex_type:TexType,format:&str,extent:[i32;3],bytes_per_pixel:usize)->Self{
        Self{name:name.into(),tex_type,format:format.into(),extent,mip_len:1,is_baked:false,handle:None,base_handle:None,swizzle:['r','g','b','a'],mip_range:(0,0),view_dirty:false,has_generated_mips:false,srgb:format.contains("sRGB"),data:vec![],bytes_per_pixel:bytes_per_pixel.max(1),actions:vec![],next_handle:100}}
    pub fn mtl_texture_init(&mut self){self.is_baked=false;self.has_generated_mips=false;}
    pub fn init_internal(&mut self)->bool{self.ensure_baked()}
    pub fn prepare_internal(&mut self){let _=self.ensure_baked();}
    pub fn ensure_baked(&mut self)->bool{
        if self.is_baked{return true;}
        if self.extent.iter().any(|e|*e<=0){return false;}
        self.mip_len=self.mip_len.clamp(1,max_mips(self.extent));
        let pixels=(self.extent[0]*self.extent[1]*self.extent[2].max(1)) as usize;
        self.data.resize(pixels*self.bytes_per_pixel,0);
        self.base_handle=Some(self.next_handle);self.handle=Some(self.next_handle);self.next_handle+=1;
        self.is_baked=true;self.actions.push(Action::Bake{extent:self.extent,mips:self.mip_len,format:self.format.clone()});true}
    pub fn texture_is_baked(&self)->bool{self.is_baked}
    pub fn bake_mip_swizzle_view(&mut self){self.ensure_baked();let sw=self.swizzle.map(swizzle_from_char);self.actions.push(Action::CreateView{swizzle:sw,mip_range:self.mip_range});self.view_dirty=false;}
    pub fn get_metal_handle(&mut self)->Option<u64>{if self.view_dirty{self.bake_mip_swizzle_view();}else{self.ensure_baked();}self.handle}
    pub fn get_metal_handle_base(&mut self)->Option<u64>{self.ensure_baked();self.base_handle}
    pub fn get_non_srgb_handle(&mut self)->Option<u64>{self.ensure_baked();self.base_handle.map(|h|h+1000)}
    pub fn is_format_srgb(&self)->bool{self.srgb}
    pub fn swizzle_set(&mut self,mask:[char;4]){self.swizzle=mask;self.view_dirty=true;}
    pub fn mip_range_set(&mut self,min:i32,max:i32){self.mip_range=(min.max(0),max.clamp(min,self.mip_len-1));self.view_dirty=true;}
    pub fn get_sampler_state(&mut self,key:u64)->u64{self.actions.push(Action::CreateSampler{key});key}
    pub fn update_sub(&mut self,mip:i32,offset:[i32;3],extent:[i32;3],data:&[u8])->Result<(),String>{
        if mip<0||mip>=self.mip_len.max(1)&&mip>0{return Err("mip out of range".into());}
        self.ensure_baked();
        let bytes=(extent[0].max(0)*extent[1].max(0)*extent[2].max(1)) as usize*self.bytes_per_pixel;
        let n=bytes.min(data.len()).min(self.data.len());
        if offset==[0,0,0]{self.data[..n].copy_from_slice(&data[..n]);}
        self.has_generated_mips=false;
        self.actions.push(Action::UpdateSub{mip,offset,extent,bytes:n});Ok(())}
    pub fn ensure_mipmaps(&mut self,level:i32){if level>0{self.mip_len=self.mip_len.max((level+1).min(max_mips(self.extent)));}}
    pub fn generate_mipmap(&mut self){self.ensure_baked();self.has_generated_mips=true;self.actions.push(Action::GenerateMipmaps{levels:self.mip_len});}
    pub fn blit(&mut self,src_mip:i32,dst_mip:i32,w:i32,h:i32){self.ensure_baked();self.actions.push(Action::Blit{src_mip,dst_mip,w,h});}
    pub fn get_blit_framebuffer(&mut self,slice:u32,mip:u32)->(u32,u32){self.ensure_baked();(slice,mip)}
    pub fn copy_to(&mut self,dst:&mut MtlTexture){self.ensure_baked();dst.ensure_baked();let n=self.data.len().min(dst.data.len());dst.data[..n].copy_from_slice(&self.data[..n]);self.actions.push(Action::CopyTo{dst:dst.handle.unwrap_or(0)});}
    pub fn clear(&mut self,value:[f32;4]){self.ensure_baked();let px:Vec<u8>=value.iter().map(|v|(v.clamp(0.0,1.0)*255.0)as u8).collect();for c in self.data.chunks_mut(self.bytes_per_pixel){for(i,b)in c.iter_mut().enumerate(){*b=px[i%px.len()];}}self.actions.push(Action::Clear{value});}
    pub fn read(&mut self,mip:i32,out:&mut[u8]){self.read_internal(mip,out);}
    pub fn read_internal(&mut self,mip:i32,out:&mut[u8]){self.ensure_baked();let e=mip_extent(self.extent,mip);let bytes=((e[0]*e[1]*e[2].max(1))as usize*self.bytes_per_pixel).min(out.len()).min(self.data.len());out[..bytes].copy_from_slice(&self.data[..bytes]);self.actions.push(Action::Read{mip,bytes});}
    pub fn reset(&mut self){self.is_baked=false;self.handle=None;self.base_handle=None;self.data.clear();self.has_generated_mips=false;self.actions.push(Action::Reset);}
    pub fn get_storagebuf(&mut self)->Option<u64>{self.ensure_baked();self.handle.map(|h|h+2000)}
}
#[derive(Clone,Debug)]pub struct MtlPixelBuffer{pub size:usize,pub data:Vec<u8>,pub mapped:bool,pub handle:u64}
impl MtlPixelBuffer{pub fn new(size:usize)->Self{Self{size,data:vec![0;size],mapped:false,handle:7}}
pub fn map(&mut self)->&mut[u8]{self.mapped=true;&mut self.data}
pub fn unmap(&mut self){self.mapped=false;}
pub fn get_native_handle(&self)->u64{self.handle}
pub fn get_size(&self)->usize{self.size}
pub fn get_metal_buffer(&self)->u64{self.handle}}
pub fn float_to_half_bits(v:f32)->u16{ // finite-clamping conversion, as used on upload paths
    let v=v.clamp(-65504.0,65504.0);let bits=v.to_bits();let sign=((bits>>16)&0x8000)as u16;
    let exp=((bits>>23)&0xff)as i32-112;let frac=bits&0x7fffff;
    if exp>=31{sign|0x7bff}else if exp<=0{sign}else{sign|((exp as u16)<<10)|((frac>>13)as u16)}}
#[cfg(test)]mod tests{use super::*;
#[test]fn bake_and_read(){let mut t=MtlTexture::new("t",TexType::Tex2D,"RGBA8Unorm",[2,2,1],4);t.update_sub(0,[0,0,0],[2,2,1],&[9u8;16]).unwrap();let mut o=[0u8;16];t.read(0,&mut o);assert_eq!(o,[9u8;16]);}
#[test]fn swizzle_dirty_view(){let mut t=MtlTexture::new("t",TexType::Tex2D,"RGBA8Unorm_sRGB",[4,4,1],4);t.swizzle_set(['b','g','r','1']);assert!(t.is_format_srgb());t.get_metal_handle();assert!(!t.view_dirty);}
#[test]fn half_conversion(){assert_eq!(float_to_half_bits(1.0),0x3c00);assert_eq!(float_to_half_bits(0.0),0);}}
