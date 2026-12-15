//! Byte<->float pixel buffer conversion, grayscale, saturation.
//! OCIO colorspace conversion is behind [`ColorProcessor`].
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/conversion.cc";
pub const ORIGINAL_LINES: u32 = 452;
pub const STATUS: &str = "written-partial: OCIO ColormanageProcessor behind ColorProcessor trait; threading::parallel_for is sequential";
pub const FILTER_MASK_USED: i8 = 2;
pub fn unit_float_to_uchar_clamp(v:f32)->u8{
    if v<=0.0{0}else if v>=1.0{255}else{(v*255.0+0.5) as u8}}
/// Deterministic hash (iqint3-style integer hash) -> [0,1).
fn hash_iqint3_f(x:i32,y:i32)->f32{
    let mut h=(x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841);
    h^=h>>13; h=h.wrapping_mul(0x165667b1); h^=h>>16;
    (h>>8) as f32 / 16777216.0 }
/// Triangle-distribution dither value in [-1,1].
pub fn dither_random_value(x:i32,y:i32)->f32{
    let v=hash_iqint3_f(x,y)*2.0-1.0;
    v.signum()*(1.0-(1.0-v.abs()).sqrt()) }
fn float_to_byte_dither_v4(f:[f32;4],dither:f32,x:i32,y:i32)->[u8;4]{
    let d=dither_random_value(x,y)*0.0033*dither;
    [unit_float_to_uchar_clamp(d+f[0]),unit_float_to_uchar_clamp(d+f[1]),
     unit_float_to_uchar_clamp(d+f[2]),unit_float_to_uchar_clamp(f[3])] }
fn premul_to_straight(f:[f32;4])->[f32;4]{
    if f[3]!=0.0{[f[0]/f[3],f[1]/f[3],f[2]/f[3],f[3]]}else{f} }

#[derive(Clone,Debug,Default)]
pub struct ImBuf {
    pub x: usize, pub y: usize, pub channels: usize,
    pub byte_data: Option<Vec<u8>>, pub float_data: Option<Vec<f32>>,
    pub alpha_channel_packed: bool, pub dither: f32,
    pub byte_colorspace: Option<String>, pub float_colorspace: Option<String>,
}
impl ImBuf { pub fn pixel_count(&self)->usize{self.x*self.y} }

pub trait ColorProcessor {
    fn is_noop(&self)->bool;
    /// In-place convert `pixels` (channels per pixel) between spaces.
    fn apply(&self, pixels:&mut [f32], channels:usize);
}
pub struct NoopProcessor;
impl ColorProcessor for NoopProcessor {
    fn is_noop(&self)->bool{true}
    fn apply(&self,_p:&mut [f32],_c:usize){}
}

pub fn alpha_affects_rgb(ibuf:Option<&ImBuf>)->bool{
    ibuf.map_or(false,|i|!i.alpha_channel_packed) }

/// Float (1/3/4 channels, `stride` pixels per row) -> RGBA bytes.
pub fn buffer_byte_from_float(dest:&mut [u8],src:&[f32],src_channels:usize,
    dither:f32,predivide:bool,width:usize,height:usize,stride:usize,start_y:i32){
    for y in 0..height { for x in 0..width {
        let si=(y*stride+x)*src_channels; let di=(y*stride+x)*4;
        if si+src_channels>src.len()||di+4>dest.len(){continue;}
        let px=match src_channels{
            1=>{let v=unit_float_to_uchar_clamp(src[si]);[v,v,v,255]}
            3=>[unit_float_to_uchar_clamp(src[si]),unit_float_to_uchar_clamp(src[si+1]),
                unit_float_to_uchar_clamp(src[si+2]),255],
            4=>{let f=[src[si],src[si+1],src[si+2],src[si+3]];
                if dither!=0.0&&predivide{float_to_byte_dither_v4(premul_to_straight(f),dither,x as i32,y as i32+start_y)}
                else if dither!=0.0{float_to_byte_dither_v4(f,dither,x as i32,y as i32+start_y)}
                else if predivide{let s=premul_to_straight(f);
                    [unit_float_to_uchar_clamp(s[0]),unit_float_to_uchar_clamp(s[1]),
                     unit_float_to_uchar_clamp(s[2]),unit_float_to_uchar_clamp(s[3])]}
                else{[unit_float_to_uchar_clamp(f[0]),unit_float_to_uchar_clamp(f[1]),
                      unit_float_to_uchar_clamp(f[2]),unit_float_to_uchar_clamp(f[3])]}}
            _=>continue };
        dest[di..di+4].copy_from_slice(&px);
    } } }

pub fn buffer_byte_from_float_mask(dest:&mut [u8],src:&[f32],src_channels:usize,
    dither:f32,width:usize,height:usize,mask:&[i8]){
    for y in 0..height { for x in 0..width {
        if mask.get(y*width+x)!=Some(&FILTER_MASK_USED){continue;}
        let si=(y*width+x)*src_channels; let di=(y*width+x)*4;
        if si+src_channels>src.len()||di+4>dest.len(){continue;}
        let px=match src_channels{
            1=>{let v=unit_float_to_uchar_clamp(src[si]);[v,v,v,255]}
            3=>[unit_float_to_uchar_clamp(src[si]),unit_float_to_uchar_clamp(src[si+1]),
                unit_float_to_uchar_clamp(src[si+2]),255],
            4=>{let f=[src[si],src[si+1],src[si+2],src[si+3]];
                if dither!=0.0{float_to_byte_dither_v4(f,dither,x as i32,y as i32)}
                else{[unit_float_to_uchar_clamp(f[0]),unit_float_to_uchar_clamp(f[1]),
                      unit_float_to_uchar_clamp(f[2]),unit_float_to_uchar_clamp(f[3])]}}
            _=>continue };
        dest[di..di+4].copy_from_slice(&px);
    } } }

pub fn buffer_float_from_byte(dest:&mut [f32],src:&[u8],width:usize,height:usize,
    dest_stride:usize,src_stride:usize){
    for y in 0..height { for x in 0..width {
        let si=(y*src_stride+x)*4; let di=(y*dest_stride+x)*4;
        if si+4>src.len()||di+4>dest.len(){continue;}
        for c in 0..4{dest[di+c]=src[si+c] as f32/255.0;}
    } } }

pub fn buffer_float_rgba_from_float(dest:&mut [f32],src:&[f32],src_channels:usize,
    width:usize,height:usize){
    for i in 0..width*height {
        let si=i*src_channels; let di=i*4;
        if si+src_channels>src.len()||di+4>dest.len(){continue;}
        match src_channels{
            1=>{dest[di]=src[si];dest[di+1]=src[si];dest[di+2]=src[si];dest[di+3]=1.0;}
            3=>{dest[di..di+3].copy_from_slice(&src[si..si+3]);dest[di+3]=1.0;}
            4=>{dest[di..di+4].copy_from_slice(&src[si..si+4]);}
            _=>{} }
    } }

pub fn buffer_float_rgba_from_float_mask(dest:&mut [f32],src:&[f32],src_channels:usize,
    width:usize,height:usize,mask:&[i8]){
    for i in 0..width*height {
        if mask.get(i)!=Some(&FILTER_MASK_USED){continue;}
        let si=i*src_channels; let di=i*4;
        if si+src_channels>src.len()||di+4>dest.len(){continue;}
        match src_channels{
            1=>{dest[di]=src[si];dest[di+1]=src[si];dest[di+2]=src[si];dest[di+3]=1.0;}
            3=>{dest[di..di+3].copy_from_slice(&src[si..si+3]);dest[di+3]=1.0;}
            4=>{dest[di..di+4].copy_from_slice(&src[si..si+4]);}
            _=>{} }
    } }

fn srgb_to_linearrgb(c:f32)->f32{
    if c<0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)} }
/// sRGB -> linear with alpha predivide (straight sRGB in, premul linear out).
pub fn buffer_float_rgba_srgb_to_linear(buffer:&mut [f32],width:usize,height:usize){
    for px in buffer.chunks_exact_mut(4).take(width*height){
        let a=px[3];
        for c in 0..3{px[c]=srgb_to_linearrgb(px[c])*a;}
    } }

fn unpremultiply(pixels:&mut [f32],channels:usize){
    if channels!=4{return;}
    for px in pixels.chunks_exact_mut(4){
        if px[3]!=0.0{let v=1.0/px[3];px[0]*=v;px[1]*=v;px[2]*=v;} } }
fn premultiply(pixels:&mut [f32],channels:usize){
    if channels!=4{return;}
    for px in pixels.chunks_exact_mut(4){let a=px[3];px[0]*=a;px[1]*=a;px[2]*=a;} }

/// Float buffer -> byte buffer: un-premultiply, colorspace-convert, quantize.
pub fn byte_from_float(ibuf:&mut ImBuf,processor:&dyn ColorProcessor){
    let Some(float_data)=ibuf.float_data.clone() else{return};
    if ibuf.byte_data.is_none(){
        ibuf.byte_data=Some(vec![0;ibuf.pixel_count()*4]); }
    let channels=if ibuf.channels==0{4}else{ibuf.channels};
    let mut work=float_data;
    if alpha_affects_rgb(Some(ibuf)){unpremultiply(&mut work,channels);}
    if !processor.is_noop(){processor.apply(&mut work,channels);}
    let (w,h,dither)=(ibuf.x,ibuf.y,ibuf.dither);
    let dest=ibuf.byte_data.as_mut().unwrap();
    buffer_byte_from_float(dest,&work,channels,dither,false,w,h,w,0);
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RectI{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}

/// Byte -> float for a region; processor converts to scene-linear.
pub fn float_from_byte_ex(dst:&mut ImBuf,src:&ImBuf,region:RectI,
    processor:&dyn ColorProcessor){
    assert_eq!((dst.x,dst.y),(src.x,src.y));
    assert_eq!(dst.channels,4);
    assert!(region.xmin>=0&&region.ymin>=0);
    assert!(region.xmax<=dst.x as i32&&region.ymax<=dst.y as i32);
    let Some(byte_data)=src.byte_data.clone() else{return};
    let premul=alpha_affects_rgb(Some(src));
    let width=dst.x;
    let float_data=dst.float_data.as_mut().expect("float buffer assigned");
    for y in region.ymin..region.ymax {
        let row=((y as usize)*width+region.xmin as usize)*4;
        let n=(region.xmax-region.xmin) as usize;
        for x in 0..n{for c in 0..4{
            float_data[row+x*4+c]=byte_data[row+x*4+c] as f32/255.0;}}
        if !processor.is_noop(){
            processor.apply(&mut float_data[row..row+n*4],4); }
        if premul{premultiply(&mut float_data[row..row+n*4],4);}
    }
}

pub fn float_from_byte(ibuf:&mut ImBuf,processor:&dyn ColorProcessor){
    if ibuf.byte_data.is_none(){return;}
    if ibuf.float_data.is_none(){
        ibuf.float_data=Some(vec![0.0;ibuf.pixel_count()*4]); }
    ibuf.channels=4;
    ibuf.float_colorspace=None; // converted to scene-linear
    let region=RectI{xmin:0,xmax:ibuf.x as i32,ymin:0,ymax:ibuf.y as i32};
    let src=ibuf.clone();
    float_from_byte_ex(ibuf,&src,region,processor);
}

pub fn color_to_bw(ibuf:&mut ImBuf,luma:[f32;3]){
    let channels=ibuf.channels;
    if let Some(f)=ibuf.float_data.as_mut(){
        if channels>=3{for px in f.chunks_exact_mut(channels){
            let v=luma[0]*px[0]+luma[1]*px[1]+luma[2]*px[2];
            px[0]=v;px[1]=v;px[2]=v;}} }
    if let Some(b)=ibuf.byte_data.as_mut(){
        for px in b.chunks_exact_mut(4){
            let v=unit_float_to_uchar_clamp(
                luma[0]*px[0] as f32/255.0+luma[1]*px[1] as f32/255.0+luma[2]*px[2] as f32/255.0);
            px[0]=v;px[1]=v;px[2]=v; } }
}

pub fn rgb_to_hsv(rgb:[f32;3])->[f32;3]{
    let (r,g,b)=(rgb[0],rgb[1],rgb[2]);
    let max=r.max(g).max(b); let min=r.min(g).min(b); let d=max-min;
    let h=if d==0.0{0.0}else if max==r{((g-b)/d).rem_euclid(6.0)}
        else if max==g{(b-r)/d+2.0}else{(r-g)/d+4.0};
    [h/6.0, if max==0.0{0.0}else{d/max}, max] }
pub fn hsv_to_rgb(h:f32,s:f32,v:f32)->[f32;3]{
    let h=h.rem_euclid(1.0)*6.0; let i=h.floor(); let f=h-i;
    let p=v*(1.0-s); let q=v*(1.0-s*f); let t=v*(1.0-s*(1.0-f));
    match i as i32{0=>[v,t,p],1=>[q,v,p],2=>[p,v,t],3=>[p,q,v],4=>[t,p,v],_=>[v,p,q]} }

pub fn saturation(ibuf:&mut ImBuf,sat:f32){
    if let Some(b)=ibuf.byte_data.as_mut(){
        for px in b.chunks_exact_mut(4){
            let rgb=[px[0] as f32/255.0,px[1] as f32/255.0,px[2] as f32/255.0];
            let hsv=rgb_to_hsv(rgb);
            let out=hsv_to_rgb(hsv[0],hsv[1]*sat,hsv[2]);
            for c in 0..3{px[c]=unit_float_to_uchar_clamp(out[c]);} } }
    let channels=ibuf.channels;
    if let Some(f)=ibuf.float_data.as_mut(){
        if channels>=3{for px in f.chunks_exact_mut(channels){
            let hsv=rgb_to_hsv([px[0],px[1],px[2]]);
            let out=hsv_to_rgb(hsv[0],hsv[1]*sat,hsv[2]);
            px[0]=out[0];px[1]=out[1];px[2]=out[2];}} }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn conversions(){
        let mut dest=vec![0u8;8];
        buffer_byte_from_float(&mut dest,&[1.0,0.5,0.0,0.5, 0.25],4,0.0,false,1,1,1,0);
        assert_eq!(&dest[0..4],&[255,128,0,128]);
        let mut ibuf=ImBuf{x:1,y:1,channels:4,byte_data:Some(vec![255,0,0,255]),
            ..Default::default()};
        float_from_byte(&mut ibuf,&NoopProcessor);
        assert_eq!(ibuf.float_data.unwrap(),vec![1.0,0.0,0.0,1.0]);
        let mut bw=ImBuf{x:1,y:1,channels:4,byte_data:Some(vec![255,255,255,9]),
            ..Default::default()};
        color_to_bw(&mut bw,[0.2126,0.7152,0.0722]);
        assert_eq!(bw.byte_data.unwrap(),vec![255,255,255,9]);
        assert!((dither_random_value(3,4)).abs()<=1.0); } }
