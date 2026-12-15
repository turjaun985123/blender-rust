//! JPEG 2000 via OpenJPEG: header check, component upsampling,
//! precision conversion, cinema presets, quality->rate mapping.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_jp2.cc";
pub const ORIGINAL_LINES: u32 = 1378;
pub const STATUS: &str = "written-partial: OpenJPEG codec/stream behind Jp2Provider trait; header/precision/cinema/rate logic ported";
pub const FILE_EXTENSIONS: &[&str] = &[".jp2", ".j2c"];
pub const JP2_FILEHEADER_SIZE:usize=12;
pub const JP2_HEAD:[u8;12]=[0,0,0,0x0C,0x6A,0x50,0x20,0x20,0x0D,0x0A,0x87,0x0A];
pub const J2K_HEAD:[u8;5]=[0xFF,0x4F,0xFF,0x51,0x00];
pub const CINEMA_24_CS:i32=1_302_083;
pub const CINEMA_48_CS:i32=651_041;
pub const COMP_24_CS:i32=1_041_666;
pub const COMP_48_CS:i32=520_833;
pub const JP2_YCC:u32=1;pub const JP2_J2K:u32=2;pub const JP2_JP2:u32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CodecFormat{Unknown,Jp2,J2k}
pub fn check_jp2(mem:&[u8])->bool{
    mem.len()>=JP2_HEAD.len()&&mem[..JP2_HEAD.len()]==JP2_HEAD }
pub fn check_j2k(mem:&[u8])->bool{
    mem.len()>=J2K_HEAD.len()&&mem[..J2K_HEAD.len()]==J2K_HEAD }
pub fn format_from_header(mem:&[u8])->CodecFormat{
    if check_jp2(mem){CodecFormat::Jp2}
    else if check_j2k(mem){CodecFormat::J2k}
    else{CodecFormat::Unknown} }
pub fn is_a_jp2(mem:&[u8])->bool{check_jp2(mem)||check_j2k(mem)}

#[derive(Clone,Debug)]
pub struct Component{pub w:usize,pub h:usize,pub dx:usize,pub dy:usize,
    pub prec:u32,pub sgnd:bool,pub data:Vec<i32>}
/// Nearest-neighbor upsample component to full size.
pub fn component_at_size(comp:&Component,w:usize,h:usize)->Vec<i32>{
    if comp.w==w&&comp.h==h{return comp.data.clone();}
    let mut out=vec![0i32;w*h];
    for y in 0..h{for x in 0..w{
        let sx=(x*comp.w/w.max(1)).min(comp.w.saturating_sub(1));
        let sy=(y*comp.h/h.max(1)).min(comp.h.saturating_sub(1));
        out[y*w+x]=comp.data[sy*comp.w+sx]; } }
    out }
pub fn upsample_8(value:u8,prec:u32)->i32{
    match prec{8=>value as i32,
        12=>((value as i32)<<4)|((value as i32)&0xF),
        16=>((value as i32)<<8)+value as i32,
        _=>0} }
pub fn downsample_float(value:f32,prec:u32)->i32{
    let max=match prec{8=>255.0,12=>4095.0,16=>65535.0,_=>return 0};
    if value<=0.0{0}else if value>=1.0{max as i32}
    else{(max*value) as i32} }

#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub channels:usize,
    pub byte_data:Option<Vec<u8>>,pub float_data:Option<Vec<f32>>,
    pub foptions_flag:u32,pub foptions_quality:i32,
    pub float_colorspace:bool,pub colorspace_is_data:bool,
    pub color_mode_channels:usize}
#[derive(Clone,Debug)]
pub struct DecodedJp2{pub width:usize,pub height:usize,
    pub components:Vec<Component>}
/// Assemble RGBA float (prec>8 or signed) or byte buffer, rows flipped.
/// Component values normalized by (2^prec-1), signed offset applied.
pub fn assemble(decoded:&DecodedJp2)->ImBuf{
    let (w,h)=(decoded.width,decoded.height);
    let comps=&decoded.components;
    let use_float=comps.iter().any(|c|c.prec>8||c.sgnd);
    let planes:Vec<Vec<i32>>=comps.iter()
        .map(|c|component_at_size(c,w,h)).collect();
    let norm=|ci:usize,v:i32|->f32{
        let c=&comps[ci];
        let offset=if c.sgnd{1i64<<(c.prec-1)}else{0};
        (v as i64+offset) as f32/((1i64<<c.prec)-1) as f32 };
    let mut ibuf=ImBuf{x:w,y:h,channels:4,..Default::default()};
    if use_float{
        let mut dst=vec![0.0f32;w*h*4];
        for y in 0..h{for x in 0..w{
            let si=y*w+x;let di=((h-1-y)*w+x)*4;
            match planes.len(){
                1=>{let v=norm(0,planes[0][si]);
                    dst[di]=v;dst[di+1]=v;dst[di+2]=v;dst[di+3]=1.0;}
                2=>{let v=norm(0,planes[0][si]);
                    dst[di]=v;dst[di+1]=v;dst[di+2]=v;
                    dst[di+3]=norm(1,planes[1][si]);}
                _=>{for c in 0..3.min(planes.len()){
                        dst[di+c]=norm(c,planes[c][si]);}
                    dst[di+3]=if planes.len()>3{
                        norm(3,planes[3][si])}else{1.0};} } } }
        ibuf.float_data=Some(dst);
    } else {
        let mut dst=vec![0u8;w*h*4];
        for y in 0..h{for x in 0..w{
            let si=y*w+x;let di=((h-1-y)*w+x)*4;
            let byte=|ci:usize|->u8{
                (norm(ci,planes[ci][si]).clamp(0.0,1.0)*255.0+0.5) as u8};
            match planes.len(){
                1=>{let v=byte(0);dst[di]=v;dst[di+1]=v;dst[di+2]=v;
                    dst[di+3]=255;}
                2=>{let v=byte(0);dst[di]=v;dst[di+1]=v;dst[di+2]=v;
                    dst[di+3]=byte(1);}
                _=>{for c in 0..3.min(planes.len()){dst[di+c]=byte(c);}
                    dst[di+3]=if planes.len()>3{byte(3)}else{255};} } } }
        ibuf.byte_data=Some(dst);
    }
    ibuf
}

/// In-memory stream cursor (opj stream callbacks upstream).
#[derive(Debug)]
pub struct BufferStream<'a>{pub data:&'a [u8],pub pos:usize,
    pub written:Vec<u8>}
impl<'a> BufferStream<'a>{
    pub fn new(data:&'a [u8])->Self{
        Self{data,pos:0,written:Vec::new()}}
    pub fn read(&mut self,out:&mut [u8])->usize{
        let n=out.len().min(self.data.len()-self.pos);
        out[..n].copy_from_slice(&self.data[self.pos..self.pos+n]);
        self.pos+=n;n }
    pub fn write(&mut self,data:&[u8])->usize{
        self.written.extend_from_slice(data);data.len() }
    pub fn skip(&mut self,n:i64)->i64{
        let new=(self.pos as i64+n).clamp(0,self.data.len() as i64);
        let skipped=new-self.pos as i64;self.pos=new as usize;skipped }
    pub fn seek(&mut self,n:i64)->bool{
        if n<0||n as usize>self.data.len(){return false;}
        self.pos=n as usize;true }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Cinema{None,Cinema2k24,Cinema2k48,Cinema4k24}
#[derive(Clone,Debug)]
pub struct Poc{pub tile:i32,pub resno0:i32,pub compno0:i32,pub layno1:i32,
    pub resno1:i32,pub compno1:i32,pub prg_cprl:bool}
pub fn init_4k_poc(numres:i32)->Vec<Poc>{
    vec![Poc{tile:1,resno0:0,compno0:0,layno1:1,resno1:numres-1,
             compno1:3,prg_cprl:true},
         Poc{tile:1,resno0:numres-1,compno0:0,layno1:1,resno1:numres,
             compno1:3,prg_cprl:true}] }
#[derive(Clone,Debug)]
pub struct EncoderParams{
    pub tcp_rates:Vec<f32>,pub tcp_numlayers:usize,pub cp_disto_alloc:bool,
    pub tile_size_on:bool,pub cp_tdx:i32,pub cp_tdy:i32,
    pub cp_tx0:i32,pub cp_ty0:i32,pub numresolution:i32,
    pub subsampling_dx:u32,pub subsampling_dy:u32,
    pub cinema:Cinema,pub prec:u32,pub ycc:bool,pub tcp_mct:bool,
    pub format:CodecFormat,pub poc:Vec<Poc>}
impl Default for EncoderParams{
    fn default()->Self{Self{tcp_rates:vec![0.0],tcp_numlayers:1,
        cp_disto_alloc:true,tile_size_on:false,cp_tdx:0,cp_tdy:0,
        cp_tx0:0,cp_ty0:0,numresolution:6,subsampling_dx:1,
        subsampling_dy:1,cinema:Cinema::None,prec:8,ycc:false,
        tcp_mct:false,format:CodecFormat::Jp2,poc:Vec::new()}} }
/// Quality 10..100 inverted to rate 100..1: ((100-q)/90*99)+1.
pub fn quality_to_rate(quality:i32)->f32{
    (100-quality) as f32/90.0*99.0+1.0 }
pub fn cinema_parameters(p:&mut EncoderParams){
    p.cp_tdx=1;p.cp_tdy=1;p.cp_tx0=0;p.cp_ty0=0;
    p.tile_size_on=false;
    p.subsampling_dx=1;p.subsampling_dy=1; }
/// Clamp resolutions per cinema profile; compute layer rates capped
/// by code-stream length. `rates` are user rates (0 = auto).
pub fn cinema_setup_encoder(p:&mut EncoderParams,numcomps:usize,
    comp_w:usize,comp_h:usize,prec:u32,dx:usize,dy:usize,
    user_rates:&[f32]){
    let cs=match p.cinema{
        Cinema::Cinema2k24|Cinema::Cinema4k24=>CINEMA_24_CS,
        Cinema::Cinema2k48=>CINEMA_48_CS,
        Cinema::None=>return };
    match p.cinema{
        Cinema::Cinema2k24|Cinema::Cinema2k48=>{
            p.numresolution=p.numresolution.min(6); }
        Cinema::Cinema4k24=>{
            p.numresolution=p.numresolution.clamp(1,7);
            p.poc=init_4k_poc(p.numresolution); }
        Cinema::None=>{} }
    let bits=(numcomps*comp_w*comp_h*prec as usize) as f32;
    for i in 0..p.tcp_numlayers{
        let rate=user_rates.get(i).copied().unwrap_or(0.0);
        if rate==0.0{
            if i==0{p.tcp_rates[0]=bits/(cs as f32*8.0*dx as f32*dy as f32);}
        } else {
            let temp=bits/(rate*8.0*dx as f32*dy as f32);
            p.tcp_rates[i]=if temp>cs as f32{
                bits/(cs as f32*8.0*dx as f32*dy as f32)}else{rate}; } }
    p.cp_disto_alloc=true;
}
pub fn encoder_params(ibuf:&ImBuf)->EncoderParams{
    let mut p=EncoderParams::default();
    p.tcp_rates[0]=quality_to_rate(ibuf.foptions_quality);
    p.tcp_numlayers=1;p.cp_disto_alloc=true;
    // Tiling only for >= 12 megapixels.
    if (ibuf.x as i64)*(ibuf.y as i64)>=12_000_000{
        p.tile_size_on=true;p.cp_tdx=1024;p.cp_tdy=1024;
        p.cp_tx0=0;p.cp_ty0=0; }
    p.ycc=ibuf.foptions_flag&JP2_YCC!=0;
    p.format=if ibuf.foptions_flag&JP2_J2K!=0{CodecFormat::J2k}
        else{CodecFormat::Jp2};
    p.prec=if ibuf.float_data.is_some(){16}else{8};
    p.tcp_mct=ibuf.color_mode_channels==3;
    p }
/// Convert ImBuf to component planes at `prec` (rows flipped).
pub fn ibuf_to_components(ibuf:&ImBuf,prec:u32)->Vec<Component>{
    let channels=ibuf.color_mode_channels.max(1).min(4);
    let mut comps:Vec<Component>=(0..channels).map(|_|Component{
        w:ibuf.x,h:ibuf.y,dx:1,dy:1,prec,sgnd:false,
        data:vec![0;ibuf.x*ibuf.y]}).collect();
    for y in 0..ibuf.y{for x in 0..ibuf.x{
        let si=((ibuf.y-1-y)*ibuf.x+x)*4;
        let di=y*ibuf.x+x;
        for c in 0..channels{
            comps[c].data[di]=if let Some(f)=&ibuf.float_data{
                downsample_float(f[si+c],prec)
            } else if let Some(b)=&ibuf.byte_data{
                upsample_8(b[si+c],prec)
            } else {0}; } } }
    comps
}
pub trait Jp2Provider{
    fn decode(&mut self,mem:&[u8],format:CodecFormat)
        ->Option<DecodedJp2>;
    fn encode(&mut self,params:&EncoderParams,
        components:&[Component],w:usize,h:usize)->Option<Vec<u8>>;
}
pub fn load_jp2(p:&mut dyn Jp2Provider,mem:&[u8])->Option<ImBuf>{
    let format=format_from_header(mem);
    if format==CodecFormat::Unknown{return None;}
    p.decode(mem,format).map(|d|assemble(&d)) }
pub fn save_jp2(p:&mut dyn Jp2Provider,ibuf:&ImBuf)->Option<Vec<u8>>{
    let params=encoder_params(ibuf);
    let comps=ibuf_to_components(ibuf,params.prec);
    p.encode(&params,&comps,ibuf.x,ibuf.y) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn jp2(){
        assert!(is_a_jp2(&JP2_HEAD));
        assert!(is_a_jp2(&J2K_HEAD));
        assert!(!is_a_jp2(b"nope"));
        assert_eq!(upsample_8(0xAB,12),0xABB);
        assert_eq!(upsample_8(0xAB,16),0xABAB);
        assert_eq!(downsample_float(0.5,12),2047);
        assert_eq!(downsample_float(2.0,8),255);
        assert!((quality_to_rate(100)-1.0).abs()<1e-6);
        assert!((quality_to_rate(10)-100.0).abs()<1e-4);
        let poc=init_4k_poc(6);
        assert_eq!(poc.len(),2);assert_eq!(poc[1].resno1,6);
        let d=DecodedJp2{width:1,height:1,components:vec![
            Component{w:1,h:1,dx:1,dy:1,prec:8,sgnd:false,
                data:vec![255]}]};
        assert_eq!(assemble(&d).byte_data.unwrap(),vec![255,255,255,255]);
        let mut s=BufferStream::new(b"abcdef");
        let mut out=[0u8;2];assert_eq!(s.read(&mut out),2);
        assert_eq!(s.skip(10),4);assert!(s.seek(0));} }
