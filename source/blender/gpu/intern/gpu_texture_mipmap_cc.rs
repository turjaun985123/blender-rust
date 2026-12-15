//! Rust mirror of `source/blender/gpu/intern/gpu_texture_mipmap.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_texture_mipmap.cc";
pub const ORIGINAL_LINES: u32 = 401;
pub const STATUS: &str = "written-partial: builtin compute shader dispatch omitted; shader selection, chunking and CPU box-filter mirror included";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum MipmapShader{
    Unorm8,Unorm8888,Sfloat16,Sfloat16161616,Sfloat32,Sfloat32323232,Srgba8888,Unorm8Layered,Unorm8888Layered,Sfloat16Layered,Sfloat16161616Layered,Sfloat32Layered,Sfloat32323232Layered,Srgba8888Layered}
impl MipmapShader{
    pub fn name(self)->&'static str{
        match self{
            Self::Unorm8=>"update_mipmaps_unorm_8",Self::Unorm8888=>"update_mipmaps_unorm_8_8_8_8",Self::Sfloat16=>"update_mipmaps_sfloat_16",Self::Sfloat16161616=>"update_mipmaps_sfloat_16_16_16_16",Self::Sfloat32=>"update_mipmaps_sfloat_32",Self::Sfloat32323232=>"update_mipmaps_sfloat_32_32_32_32",Self::Srgba8888=>"update_mipmaps_srgba_8_8_8_8",Self::Unorm8Layered=>"update_mipmaps_unorm_8_layered",Self::Unorm8888Layered=>"update_mipmaps_unorm_8_8_8_8_layered",Self::Sfloat16Layered=>"update_mipmaps_sfloat_16_layered",Self::Sfloat16161616Layered=>"update_mipmaps_sfloat_16_16_16_16_layered",Self::Sfloat32Layered=>"update_mipmaps_sfloat_32_layered",Self::Sfloat32323232Layered=>"update_mipmaps_sfloat_32_32_32_32_layered",Self::Srgba8888Layered=>"update_mipmaps_srgba_8_8_8_8_layered"}
    }
}
pub fn shader_for(format:&str,layered:bool)->Option<MipmapShader>{
    use MipmapShader::*;
    Some(match(format,layered){
        ("UNORM_8",false)=>Unorm8,("UNORM_8_8_8_8",false)=>Unorm8888,("SFLOAT_16",false)=>Sfloat16,("SFLOAT_16_16_16_16",false)=>Sfloat16161616,("SFLOAT_32",false)=>Sfloat32,("SFLOAT_32_32_32_32",false)=>Sfloat32323232,("SRGBA_8_8_8_8",false)=>Srgba8888,("UNORM_8",true)=>Unorm8Layered,("UNORM_8_8_8_8",true)=>Unorm8888Layered,("SFLOAT_16",true)=>Sfloat16Layered,("SFLOAT_16_16_16_16",true)=>Sfloat16161616Layered,("SFLOAT_32",true)=>Sfloat32Layered,("SFLOAT_32_32_32_32",true)=>Sfloat32323232Layered,("SRGBA_8_8_8_8",true)=>Srgba8888Layered,_=>return None})}
}
pub const CHUNK_SIZE:i32=16;
pub mod barrier{
    pub const SHADER_IMAGE_ACCESS:u32=1;
    pub const TEXTURE_FETCH:u32=2;
}
#[derive(Clone,Debug,PartialEq)] pub enum Action{
    BindImage{
        tex:u64,mip:i32,layer:i32,write:bool},Dispatch{
        shader:MipmapShader,groups:[i32;
        3]},Barrier(u32),Lock,Unlock}
#[derive(Clone,Debug)] pub struct MipLevel{
    pub w:i32,pub h:i32,pub layers:i32}
pub fn mip_extent(w:i32,h:i32,mip:i32)->(i32,i32){
    ((w>>mip.max(0)).max(1),(h>>mip.max(0)).max(1))}
pub fn dispatch_groups(w:i32,h:i32,layers:i32)->[i32;
3]{
    [(w+CHUNK_SIZE-1)/CHUNK_SIZE,(h+CHUNK_SIZE-1)/CHUNK_SIZE,layers.max(1)]}
pub fn update_mipmaps_layers(tex:u64,format:&str,w:i32,h:i32,layers:i32,base_mip:i32,mip_count:i32)->Vec<Action>{
    let layered=layers>1;
    let Some(shader)=shader_for(format,layered)else{
        return vec![]};
    let mut out=vec![Action::Lock];
    for mip in base_mip+1..base_mip+mip_count{
        let (mw,mh)=mip_extent(w,h,mip);
        out.push(Action::BindImage{
            tex,mip:mip-1,layer:0,write:false});
        out.push(Action::BindImage{
            tex,mip,layer:0,write:true});
        out.push(Action::Dispatch{
            shader,groups:dispatch_groups(mw,mh,layers)});
        out.push(Action::Barrier(barrier::SHADER_IMAGE_ACCESS|barrier::TEXTURE_FETCH));
    }
    out.push(Action::Unlock);
    out}
pub fn update_mipmap_chain(tex:u64,format:&str,w:i32,h:i32,layers:i32,mip_count:i32)->Vec<Action>{
    update_mipmaps_layers(tex,format,w,h,layers,0,mip_count)}
pub fn update_mipmap_chain_partial(tex:u64,format:&str,w:i32,h:i32,layers:i32,base:i32,count:i32)->Vec<Action>{
    update_mipmaps_layers(tex,format,w,h,layers,base,count)}
pub fn mipmap_usage(format:&str)->bool{
    shader_for(format,false).is_some()}
/// CPU mirror: 2x2 box downsample of RGBA8, edge-clamped.
pub fn downsample_rgba8(src:&[u8],w:usize,h:usize)->(Vec<u8>,usize,usize){
    let (dw,dh)=((w/2).max(1),(h/2).max(1));
    let mut dst=vec![0u8;
    dw*dh*4];
    for y in 0..dh{
        for x in 0..dw{
            for c in 0..4{
                let mut sum=0u32;
                let mut n=0u32;
                for dy in 0..2{
                    for dx in 0..2{
                        let sx=(x*2+dx).min(w-1);
                        let sy=(y*2+dy).min(h-1);
                        sum+=src[(sy*w+sx)*4+c]as u32;
                        n+=1;
                    }
                }
                dst[(y*dw+x)*4+c]=(sum/n)as u8;
            }
        }
    }
    (dst,dw,dh)}
pub fn downsample_f32(src:&[f32],w:usize,h:usize,comp:usize)->(Vec<f32>,usize,usize){
    let (dw,dh)=((w/2).max(1),(h/2).max(1));
    let mut dst=vec![0f32;
    dw*dh*comp];
    for y in 0..dh{
        for x in 0..dw{
            for c in 0..comp{
                let mut s=0.0;
                for dy in 0..2{
                    for dx in 0..2{
                        let sx=(x*2+dx).min(w-1);
                        let sy=(y*2+dy).min(h-1);
                        s+=src[(sy*w+sx)*comp+c];
                    }
                }
                dst[(y*dw+x)*comp+c]=s/4.0;
            }
        }
    }
    (dst,dw,dh)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn chain(){
        let a=update_mipmap_chain(1,"UNORM_8_8_8_8",64,64,1,4);
        assert_eq!(a.iter().filter(|x|matches!(x,Action::Dispatch{
            ..})).count(),3);
    }
    #[test]fn box_filter(){
        let src=vec![0,0,0,255, 100,0,0,255, 0,100,0,255, 100,100,100,255];
        let(d,w,h)=downsample_rgba8(&src,2,2);
        assert_eq!((w,h),(1,1));
        assert_eq!(d[0],50);
    }
}
