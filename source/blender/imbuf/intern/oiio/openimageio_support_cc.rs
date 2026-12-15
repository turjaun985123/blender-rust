//! OIIO-backed generic image read/write: channel expansion to RGBA,
//! colorspace/ppm/metadata transfer, write channel remapping, specs.
//! Actual codec I/O is behind [`OiioProvider`].
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/oiio/openimageio_support.cc";
pub const ORIGINAL_LINES: u32 = 587;
pub const STATUS: &str = "written-partial: OIIO ImageInput/ImageOutput/ImageBufAlgo behind OiioProvider trait; channel remap/luminance/ppm/metadata logic ported";
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TypeDesc{Uint8,Uint16,Half,Float}
impl TypeDesc{pub fn base_size(self)->usize{
    match self{Self::Uint8=>1,Self::Uint16|Self::Half=>2,Self::Float=>4}}}
#[derive(Clone,Debug,PartialEq)]
pub enum AttributeValue{Int(i32),Float(f32),String(String),Int4([i32;4]),Bytes(Vec<u8>)}
#[derive(Clone,Debug)]
pub struct ImageSpec{pub width:usize,pub height:usize,pub depth:usize,
    pub nchannels:usize,pub format:TypeDesc,pub alpha_channel:i32,
    pub channel_names:Vec<String>,
    pub attributes:BTreeMap<String,AttributeValue>,
    pub extra_attribs:Vec<(String,String)>}
impl Default for ImageSpec{fn default()->Self{Self{width:0,height:0,depth:1,
    nchannels:0,format:TypeDesc::Uint8,alpha_channel:-1,channel_names:Vec::new(),
    attributes:BTreeMap::new(),extra_attribs:Vec::new()}}}
impl ImageSpec{
    pub fn new(w:usize,h:usize,n:usize,f:TypeDesc)->Self{
        Self{width:w,height:h,nchannels:n,format:f,..Default::default()}}
    pub fn set(&mut self,n:&str,v:AttributeValue){
        self.attributes.insert(n.to_string(),v);}
    pub fn get_int(&self,n:&str,d:i32)->i32{
        match self.attributes.get(n){Some(AttributeValue::Int(v))=>*v,_=>d}}
    pub fn get_float(&self,n:&str,d:f32)->f32{
        match self.attributes.get(n){Some(AttributeValue::Float(v))=>*v,_=>d}}
    pub fn get_string(&self,n:&str,d:&str)->String{
        match self.attributes.get(n){Some(AttributeValue::String(v))=>v.clone(),
            _=>d.to_string()}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{
    pub const ZERO:Self=Self(0);pub const BYTE_DATA:Self=Self(1);
    pub const FLOAT_DATA:Self=Self(2);pub const TEST:Self=Self(4);
    pub const METADATA:Self=Self(8);pub const ALPHA_PREMUL:Self=Self(32);
    pub const UNINITIALIZED_PIXELS:Self=Self(512);pub const POOL_PIXELS:Self=Self(1024);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
impl std::ops::BitOr for ImBufFlags{type Output=Self;
    fn bitor(self,o:Self)->Self{Self(self.0|o.0)}}
impl std::ops::BitAnd for ImBufFlags{type Output=Self;
    fn bitand(self,o:Self)->Self{Self(self.0&o.0)}}
impl std::ops::BitOrAssign for ImBufFlags{
    fn bitor_assign(&mut self,o:Self){self.0|=o.0;}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImColorMode{Bw,BwA,Rgb,Rgba}
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub channels:usize,
    pub color_mode:Option<ImColorMode>,pub ftype:i32,pub flags:ImBufFlags,
    pub foptions_flag:u32,pub byte_data:Option<Vec<u8>>,
    pub float_data:Option<Vec<f32>>,pub ppm:[f64;2],
    pub metadata:Vec<(String,String)>,
    pub byte_colorspace:Option<String>,pub float_colorspace:Option<String>,
    pub colorspace_is_data:bool,pub quality:f32,pub compress:i32}
impl ImBuf{
    pub fn color_mode_channels(&self)->usize{
        match self.color_mode{Some(ImColorMode::Bw)=>1,Some(ImColorMode::BwA)=>2,
            Some(ImColorMode::Rgb)=>3,_=>4}} }
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool,pub metadata_colorspace:String}
#[derive(Clone,Debug)]
pub struct ReadContext<'a>{pub mem:&'a [u8],pub file_format:&'a str,
    pub file_type:i32,pub flags:ImBufFlags,pub use_all_planes:bool,
    pub use_metadata_colorspace:bool}
impl<'a> ReadContext<'a>{
    pub fn new(mem:&'a [u8],f:&'a str,t:i32,flags:ImBufFlags)->Self{
        Self{mem,file_format:f,file_type:t,flags,use_all_planes:false,
            use_metadata_colorspace:false}}}
#[derive(Clone,Copy,Debug,Default)]
pub struct ImageSpan{pub offset:usize,pub nchannels:usize,pub width:usize,
    pub height:usize,pub depth:usize,pub chan_stride:isize,pub x_stride:isize,
    pub y_stride:isize,pub z_stride:isize,pub chan_size:usize}
#[derive(Clone,Debug)]
pub struct WriteContext{pub file_format:String,pub flags:ImBufFlags,
    pub mem_span:ImageSpan,pub mem_spec:ImageSpec,pub ibuf:ImBuf}

/// In-memory writer (OIIO IOProxy): reserve 80 KiB, pwrite grows buffer.
#[derive(Debug)]
pub struct MemoryBufferWriter{pub buffer:Vec<u8>,pos:usize}
impl Default for MemoryBufferWriter{
    fn default()->Self{Self{buffer:Vec::with_capacity(80*1024),pos:0}}}
impl MemoryBufferWriter{
    pub fn proxy_type(&self)->&'static str{"MemoryBufferWriter"}
    pub fn write(&mut self,data:&[u8])->usize{
        let n=self.pwrite(data,self.pos);self.pos+=n;n}
    pub fn pwrite(&mut self,data:&[u8],offset:usize)->usize{
        let end=offset+data.len();
        if end>self.buffer.len(){self.buffer.resize(end,0);}
        self.buffer[offset..end].copy_from_slice(data);data.len()}
    pub fn size(&self)->usize{self.buffer.len()}
}

/// Expand 1/2/3-component pixels (already in 4-wide slots) to RGBA.
pub fn fill_all_channels<T:Copy>(pixels:&mut [T],width:usize,height:usize,
    components:usize,alpha:T){
    for i in 0..width*height{
        match components{
            3=>{pixels[i*4+3]=alpha;}
            1=>{pixels[i*4+3]=alpha;pixels[i*4+2]=pixels[i*4];
                pixels[i*4+1]=pixels[i*4];}
            2=>{pixels[i*4+3]=pixels[i*4+1];pixels[i*4+2]=pixels[i*4];
                pixels[i*4+1]=pixels[i*4];}
            _=>{} } } }

/// Decoded pixels handed back by the provider, top row first,
/// `channels` per pixel (<=4 used).
pub struct DecodedImage{pub spec:ImageSpec,
    pub byte_pixels:Option<Vec<u8>>,pub float_pixels:Option<Vec<f32>>}
pub trait OiioProvider{
    fn valid_file(&mut self,format:&str,mem:&[u8])->bool;
    fn read(&mut self,format:&str,mem:&[u8],config:&ImageSpec)
        ->Option<DecodedImage>;
    /// Encode remapped RGBA-ish float/byte pixels; None on failure.
    fn write(&mut self,format:&str,filepath:Option<&str>,spec:&ImageSpec,
        byte_pixels:Option<&[u8]>,float_pixels:Option<&[f32]>)
        ->Option<Vec<u8>>;
    fn is_imageio_format_name(&self,name:&str)->bool;
    fn colorspace_from_cicp(&self,cicp:[i32;4])->Option<String>;
    fn icc_profile(&self,colorspace:&str)->Vec<u8>;
    fn cicp_for_colorspace(&self,colorspace:&str,rgb_matrix:bool)
        ->Option<[i32;4]>;
    fn luminance_coefficients(&self)->[f32;3];
}

pub fn oiio_check(provider:&mut dyn OiioProvider,mem:&[u8],format:&str)->bool{
    provider.valid_file(format,mem) }

fn set_file_colorspace(provider:&dyn OiioProvider,
    r:&mut ImFileColorSpace,ctx:&ReadContext,spec:&ImageSpec,is_float:bool){
    r.is_hdr_float=is_float;
    if ctx.use_metadata_colorspace{
        r.metadata_colorspace=spec.get_string("oiio:ColorSpace",""); }
    if let Some(AttributeValue::Int4(cicp))=spec.attributes.get("CICP"){
        if let Some(name)=provider.colorspace_from_cicp(*cicp){
            r.metadata_colorspace=name; } } }

pub fn oiio_read(provider:&mut dyn OiioProvider,ctx:&ReadContext,
    config:&ImageSpec,r_colorspace:&mut ImFileColorSpace,
    r_newspec:&mut ImageSpec)->Option<ImBuf>{
    let decoded=provider.read(ctx.file_format,ctx.mem,config)?;
    let spec=decoded.spec.clone();
    *r_newspec=spec.clone();
    let (width,height)=(spec.width,spec.height);
    let has_alpha=spec.alpha_channel!=-1;
    let is_float=spec.format.base_size()>1;
    let channels=spec.nchannels.min(4);
    if channels<1||spec.depth>1{return None;}
    let use_all_planes=has_alpha||ctx.use_all_planes;
    let color_mode=if channels==2{ImColorMode::BwA}
        else if !use_all_planes&&channels==1{ImColorMode::Bw}
        else if !use_all_planes&&channels==3{ImColorMode::Rgb}
        else{ImColorMode::Rgba};
    let format_flag=if is_float{ImBufFlags::FLOAT_DATA}else{ImBufFlags::BYTE_DATA}
        |ImBufFlags::UNINITIALIZED_PIXELS;
    let ibuf_flags=if ctx.flags.contains(ImBufFlags::TEST){ImBufFlags::ZERO}
        else{format_flag};
    let mut ibuf=ImBuf{x:width,y:height,channels:4,
        color_mode:Some(color_mode),ftype:ctx.file_type,
        flags:ibuf_flags|(ctx.flags&ImBufFlags::POOL_PIXELS),
        ..Default::default()};
    if spec.format==TypeDesc::Half{ibuf.foptions_flag|=1;} // OPENEXR_HALF slot
    if !ctx.flags.contains(ImBufFlags::TEST){
        // Provider rows are top-first; ImBuf rows are bottom-first.
        if is_float{
            let src=decoded.float_pixels?;
            let mut dst=vec![0.0f32;width*height*4];
            for y in 0..height{for x in 0..width{
                let si=(y*width+x)*channels;
                let di=((height-1-y)*width+x)*4;
                for c in 0..channels{dst[di+c]=src[si+c];} }}
            fill_all_channels(&mut dst,width,height,channels,1.0);
            ibuf.float_data=Some(dst);
        } else {
            let src=decoded.byte_pixels?;
            let mut dst=vec![0u8;width*height*4];
            for y in 0..height{for x in 0..width{
                let si=(y*width+x)*channels;
                let di=((height-1-y)*width+x)*4;
                for c in 0..channels{dst[di+c]=src[si+c];} }}
            fill_all_channels(&mut dst,width,height,channels,0xFF);
            ibuf.byte_data=Some(dst);
        } }
    set_file_colorspace(provider,r_colorspace,ctx,&spec,is_float);
    let (mut x_res,mut y_res)=(
        spec.get_float("XResolution",0.0) as f64,
        spec.get_float("YResolution",0.0) as f64);
    if !(x_res>0.0&&y_res>0.0){
        x_res=spec.get_int("XResolution",0) as f64;
        y_res=spec.get_int("YResolution",0) as f64; }
    if x_res>0.0&&y_res>0.0{
        let unit=spec.get_string("ResolutionUnit","");
        let scale=if unit=="in"||unit=="inch"{100.0/2.54}
            else if unit=="cm"{100.0}else{1.0};
        ibuf.ppm=[scale*x_res,scale*y_res]; }
    if ctx.flags.contains(ImBufFlags::METADATA){
        if !spec.extra_attribs.is_empty(){ibuf.flags|=ImBufFlags::METADATA;}
        for (name,value) in &spec.extra_attribs{
            if name.contains("ICCProfile"){continue;}
            ibuf.metadata.push((name.clone(),value.clone())); } }
    Some(ibuf)
}

/// Channel remap for writing: returns (channels, float pixels) applying
/// luminance / gray+alpha / broadcast / trim-fill rules.
pub fn write_prepare(provider:&dyn OiioProvider,file_spec:&ImageSpec,
    orig_channels:usize,pixels:&[f32],pixel_count:usize)->Vec<f32>{
    let file_channels=file_spec.nchannels;
    let luma=provider.luminance_coefficients();
    let mut out=vec![0.0f32;pixel_count*file_channels];
    for i in 0..pixel_count{
        let src=&pixels[i*orig_channels..(i+1)*orig_channels];
        let dst=&mut out[i*file_channels..(i+1)*file_channels];
        if orig_channels>1&&file_channels==1{
            // Alpha weight zero.
            dst[0]=(0..orig_channels.min(3)).map(|c|luma[c]*src[c]).sum();
        } else if orig_channels==1&&file_channels==2{
            dst[0]=src[0];dst[1]=1.0;
        } else if orig_channels==1&&file_channels>1{
            for c in 0..file_channels{dst[c]=if c==3{1.0}else{src[0]};}
        } else if file_channels==2&&orig_channels>=3{
            dst[0]=(0..3).map(|c|luma[c]*src[c]).sum();
            dst[1]=if orig_channels==4{src[3]}else{1.0};
        } else if orig_channels!=file_channels{
            for c in 0..file_channels{
                dst[c]=if c<orig_channels{src[c]}
                    else if c==3{1.0}else{0.0}; }
        } else { dst.copy_from_slice(src); } }
    out
}

fn ctx_pixels_f32(ctx:&WriteContext)->(usize,Vec<f32>){
    let n=ctx.ibuf.x*ctx.ibuf.y;
    if ctx.mem_spec.format==TypeDesc::Float{
        let ch=ctx.mem_spec.nchannels;
        let src=ctx.ibuf.float_data.clone().unwrap_or_default();
        // Flip rows to top-first for the encoder.
        let mut out=vec![0.0f32;n*ch];
        for y in 0..ctx.ibuf.y{
            let s=(ctx.ibuf.y-1-y)*ctx.ibuf.x*ch;
            out[y*ctx.ibuf.x*ch..(y+1)*ctx.ibuf.x*ch]
                .copy_from_slice(&src[s..s+ctx.ibuf.x*ch]); }
        (ch,out)
    } else {
        let src=ctx.ibuf.byte_data.clone().unwrap_or_default();
        let mut out=vec![0.0f32;n*4];
        for y in 0..ctx.ibuf.y{for x in 0..ctx.ibuf.x{
            let si=((ctx.ibuf.y-1-y)*ctx.ibuf.x+x)*4;
            for c in 0..4{out[(y*ctx.ibuf.x+x)*4+c]=src[si+c] as f32/255.0;} }}
        (4,out) } }

pub fn oiio_write(provider:&mut dyn OiioProvider,ctx:&WriteContext,
    filepath:&str,file_spec:&ImageSpec)->bool{
    let (ch,pixels)=ctx_pixels_f32(ctx);
    let remapped=write_prepare(provider,file_spec,ch,&pixels,ctx.ibuf.x*ctx.ibuf.y);
    provider.write(&ctx.file_format,Some(filepath),file_spec,None,
        Some(&remapped)).is_some() }
pub fn oiio_write_buffer(provider:&mut dyn OiioProvider,ctx:&WriteContext,
    file_spec:&ImageSpec)->Vec<u8>{
    let (ch,pixels)=ctx_pixels_f32(ctx);
    let remapped=write_prepare(provider,file_spec,ch,&pixels,ctx.ibuf.x*ctx.ibuf.y);
    provider.write(&ctx.file_format,None,file_spec,None,
        Some(&remapped)).unwrap_or_default() }

pub fn create_write_context(file_format:&str,ibuf:ImBuf,flags:ImBufFlags,
    prefer_float:bool)->WriteContext{
    let (width,height)=(ibuf.x,ibuf.y);
    let use_float=prefer_float&&ibuf.float_data.is_some();
    let (mem_channels,chan_size,format)=if use_float{
        (if ibuf.channels==0{4}else{ibuf.channels},4,TypeDesc::Float)}
        else{(4,1,TypeDesc::Uint8)};
    let x_stride=chan_size*mem_channels;
    let y_stride=x_stride*width;
    let span=ImageSpan{offset:height.saturating_sub(1)*y_stride,
        nchannels:mem_channels,width,height,depth:1,
        chan_stride:chan_size as isize,x_stride:x_stride as isize,
        y_stride:-(y_stride as isize),z_stride:0,chan_size};
    WriteContext{file_format:file_format.to_string(),flags,mem_span:span,
        mem_spec:ImageSpec::new(width,height,mem_channels,format),ibuf} }

pub fn create_write_spec(provider:&dyn OiioProvider,ctx:&WriteContext,
    file_channels:usize,data_format:TypeDesc)->ImageSpec{
    let mut spec=ImageSpec::new(ctx.ibuf.x,ctx.ibuf.y,file_channels,data_format);
    if file_channels==2{
        spec.channel_names=vec!["Y".into(),"A".into()];
        spec.alpha_channel=1; }
    // Metadata first (resolution below overrides), filtering prefixed
    // attributes belonging to oiio or another format.
    for (name,value) in &ctx.ibuf.metadata{
        if let Some(colon)=name.find(':'){
            let prefix=name[..colon].to_lowercase();
            if prefix=="oiio"||(prefix!=ctx.file_format
                &&provider.is_imageio_format_name(&prefix)){continue;} }
        spec.set(name,AttributeValue::String(value.clone())); }
    if ctx.ibuf.ppm[0]>0.0&&ctx.ibuf.ppm[1]>0.0{
        if ctx.file_format=="bmp"{
            spec.set("ResolutionUnit",AttributeValue::String("m".into()));
            spec.set("XResolution",
                AttributeValue::Int(ctx.ibuf.ppm[0].round() as i32));
            spec.set("YResolution",
                AttributeValue::Int(ctx.ibuf.ppm[1].round() as i32));
        } else {
            spec.set("ResolutionUnit",AttributeValue::String("in".into()));
            spec.set("XResolution",
                AttributeValue::Float((ctx.ibuf.ppm[0]*0.0254) as f32));
            spec.set("YResolution",
                AttributeValue::Float((ctx.ibuf.ppm[1]*0.0254) as f32)); } }
    let colorspace=if ctx.mem_spec.format==TypeDesc::Float{
            ctx.ibuf.float_colorspace.clone()}
        else{ctx.ibuf.byte_colorspace.clone()};
    if let Some(cs)=colorspace{
        if file_channels>=3{
            let icc=provider.icc_profile(&cs);
            if !icc.is_empty(){
                spec.set("ICCProfile",AttributeValue::Bytes(icc)); } }
        let rgb_matrix=ctx.file_format=="png";
        if let Some(cicp)=provider.cicp_for_colorspace(&cs,rgb_matrix){
            spec.set("CICP",AttributeValue::Int4(cicp)); } }
    spec
}
#[cfg(test)] mod tests { use super::*;
    struct P;
    impl OiioProvider for P{
        fn valid_file(&mut self,_f:&str,m:&[u8])->bool{!m.is_empty()}
        fn read(&mut self,_f:&str,_m:&[u8],_c:&ImageSpec)->Option<DecodedImage>{
            let mut spec=ImageSpec::new(1,1,1,TypeDesc::Uint8);
            spec.set("XResolution",AttributeValue::Float(72.0));
            spec.set("YResolution",AttributeValue::Float(72.0));
            spec.set("ResolutionUnit",AttributeValue::String("in".into()));
            Some(DecodedImage{spec,byte_pixels:Some(vec![200]),
                float_pixels:None}) }
        fn write(&mut self,_f:&str,_p:Option<&str>,_s:&ImageSpec,
            _b:Option<&[u8]>,f:Option<&[f32]>)->Option<Vec<u8>>{
            Some(f.unwrap().iter().map(|v|(v*255.0) as u8).collect()) }
        fn is_imageio_format_name(&self,n:&str)->bool{n=="tiff"}
        fn colorspace_from_cicp(&self,_c:[i32;4])->Option<String>{None}
        fn icc_profile(&self,_c:&str)->Vec<u8>{Vec::new()}
        fn cicp_for_colorspace(&self,_c:&str,_r:bool)->Option<[i32;4]>{None}
        fn luminance_coefficients(&self)->[f32;3]{[0.2126,0.7152,0.0722]} }
    #[test] fn read_write(){
        let mut p=P;
        let ctx=ReadContext::new(b"x","png",1,ImBufFlags::ZERO);
        let mut cs=ImFileColorSpace::default();
        let mut spec=ImageSpec::default();
        let ib=oiio_read(&mut p,&ctx,&ImageSpec::default(),&mut cs,&mut spec)
            .unwrap();
        assert_eq!(ib.byte_data.unwrap(),vec![200,200,200,255]);
        assert!((ib.ppm[0]-2834.6457).abs()<0.01);
        assert!(!cs.is_hdr_float);
        let gray=write_prepare(&p,&ImageSpec::new(1,1,1,TypeDesc::Float),
            4,&[1.0,0.0,0.0,0.5],1);
        assert!((gray[0]-0.2126).abs()<1e-6);
        let mut w=MemoryBufferWriter::default();
        w.pwrite(b"abc",2); assert_eq!(w.buffer,vec![0,0,b'a',b'b',b'c']); } }
