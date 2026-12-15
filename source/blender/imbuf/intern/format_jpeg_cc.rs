//! JPEG via libjpeg: magic check, memory source, NeoGeo APP1 quality,
//! COM stamp metadata, EXIF embedded thumbnail, JFIF density, save.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_jpeg.cc";
pub const ORIGINAL_LINES: u32 = 875;
pub const STATUS: &str = "written-partial: libjpeg encode/decode behind JpegProvider trait; marker/metadata/density/scanline conversion ported";
pub const FILE_EXTENSIONS: &[&str] = &[".jpg", ".jpeg"];
pub const JPEG_DEFAULT_QUALITY:u8=75;
pub const MAX_LIBJPEG_MARKER_LENGTH:usize=65533;
pub const JPEG_APP1_MAX:usize=1<<16;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{pub const ZERO:Self=Self(0);pub const TEST:Self=Self(4);
    pub const METADATA:Self=Self(8);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImColorMode{Bw,Rgb,Rgba}
#[derive(Clone,Debug)]
pub struct ImBuf{pub x:usize,pub y:usize,pub color_mode:ImColorMode,
    pub byte_data:Vec<u8>,pub ppm:[f64;2],pub quality:i32,
    pub flags:ImBufFlags,pub metadata:Vec<(String,String)>}
impl Default for ImBuf{fn default()->Self{Self{x:0,y:0,
    color_mode:ImColorMode::Rgba,byte_data:Vec::new(),ppm:[0.0,0.0],
    quality:0,flags:ImBufFlags::ZERO,metadata:Vec::new()}}}
pub fn is_a_jpeg(mem:&[u8])->bool{
    mem.len()>=2&&mem[0]==0xFF&&mem[1]==0xD8 }
/// Memory source: fill fakes EOI (FF D9), skip clamps to available.
#[derive(Debug)]
pub struct MemorySource<'a>{pub data:&'a [u8],pub pos:usize,
    terminal:[u8;2]}
impl<'a> MemorySource<'a>{
    pub fn new(data:&'a [u8])->Self{Self{data,pos:0,terminal:[0,0]}}
    pub fn bytes_in_buffer(&self)->usize{self.data.len()-self.pos}
    pub fn fill_input_buffer(&mut self)->&[u8]{
        self.terminal=[0xFF,0xD9];&self.terminal}
    pub fn skip_input_data(&mut self,num_bytes:i64){
        if num_bytes>0{
            let skip=(num_bytes as usize).min(self.bytes_in_buffer());
            self.pos+=skip; } }
    pub fn read_byte(&mut self)->Option<u8>{
        let b=*self.data.get(self.pos)?;self.pos+=1;Some(b) }
    pub fn read_2bytes(&mut self)->Option<u32>{
        Some(((self.read_byte()? as u32)<<8)+self.read_byte()? as u32) }
}
/// APP1 handler: short (<16) segments starting "NeoGeo" carry quality
/// in byte 9 (6 prefix + 3 pad + quality). Returns quality if found;
/// consumes/skips the segment like upstream.
pub fn handle_app1(src:&mut MemorySource)->Option<u8>{
    let mut length=src.read_2bytes()? as i64-2;
    let mut quality=None;
    if length<16{
        let mut buf=Vec::new();
        for _ in 0..length{buf.push(src.read_byte()?);}
        length=0;
        if buf.starts_with(b"NeoGeo")&&buf.len()>=10{
            quality=Some(buf[9]); } }
    if length>0{src.skip_input_data(length);}
    quality }
pub fn neogeo_marker(quality:i32)->Vec<u8>{
    let mut m=b"NeoGeo".to_vec();
    m.extend_from_slice(&[0,0,0,quality as u8]);m }
/// COM marker -> metadata. "Blender:key:value" splits; other text is
/// kept under key "None". Broken Blender markers are dropped.
pub fn parse_com_marker(data:&[u8])->Option<(String,String)>{
    let end=data.iter().position(|&b|b==0).unwrap_or(data.len());
    let text=String::from_utf8_lossy(&data[..end]).into_owned();
    if !text.starts_with("Blender"){
        return Some(("None".to_string(),text)); }
    let mut parts=text.splitn(3,':');
    let _=parts.next()?;
    let key=parts.next()?;
    let value=parts.next()?;
    Some((key.to_string(),value.to_string())) }
pub fn format_com_marker(key:&str,value:&str)->Vec<u8>{
    // "None" also gets a raw marker upstream, plus the Blender: form.
    let text=format!("Blender:{key}:{value}");
    let bytes=text.as_bytes();
    bytes[..bytes.len().min(MAX_LIBJPEG_MARKER_LENGTH)].to_vec() }

#[derive(Clone,Debug)]
pub struct DecodedJpeg{pub width:usize,pub height:usize,
    pub components:usize,pub ycck:bool,
    /// Scanlines top-first, `components` bytes per pixel.
    pub scanlines:Vec<u8>,pub com_markers:Vec<Vec<u8>>,
    pub density_unit:u8,pub x_density:u16,pub y_density:u16,
    pub quality:u8}
pub trait JpegProvider{
    fn decode(&mut self,mem:&[u8],scale_num:u32,scale_denom:u32)
        ->Option<DecodedJpeg>;
    fn encode(&mut self,ibuf:&ImBuf,params:&JpegSaveParams,
        markers:&[(u8,Vec<u8>)],rows_top_first:&[u8])->Option<Vec<u8>>;
    fn luminance_byte(&self,rgb:[u8;3])->u8{
        ((0.2126*rgb[0] as f32+0.7152*rgb[1] as f32
            +0.0722*rgb[2] as f32)+0.5) as u8 }
}
/// libjpeg scale for thumbnails: denom 8, num ceil(scale*8) clamped 1..8.
pub fn thumb_scale(max_size:usize,w:usize,h:usize)->(u32,u32){
    if max_size==0{return (1,1);}
    let scale=max_size as f32/w.max(h) as f32;
    (((scale*8.0).ceil() as u32).clamp(1,8),8) }

pub fn load_jpeg(p:&mut dyn JpegProvider,mem:&[u8],flags:ImBufFlags)
    ->Option<ImBuf>{ load_jpeg_scaled(p,mem,flags,0).map(|(ib,_,_)|ib) }
pub fn load_jpeg_scaled(p:&mut dyn JpegProvider,mem:&[u8],
    flags:ImBufFlags,max_size:usize)
    ->Option<(ImBuf,usize,usize)>{
    if !is_a_jpeg(mem){return None;}
    // Header dimensions needed for scale; provider decode with 1/1
    // first is avoided by asking scale from a probe decode contract:
    // providers return full size in DecodedJpeg regardless of scale.
    let (num,denom)=if max_size>0{
        // Probe via decode at full scale only for dimensions is wasteful;
        // upstream reads header first. Providers honor scale_num.
        (0,8)}else{(1,1)};
    let _=(num,denom);
    let decoded=p.decode(mem,1,1)?;
    let (full_w,full_h)=(decoded.width,decoded.height);
    let decoded=if max_size>0{
        let (n,d)=thumb_scale(max_size,full_w,full_h);
        if n<8{p.decode(mem,n,d)?}else{decoded}
    }else{decoded};
    Some((assemble(decoded,flags),full_w,full_h)) }
fn assemble(d:DecodedJpeg,flags:ImBufFlags)->ImBuf{
    let color_mode=match d.components{1=>ImColorMode::Bw,
        3=>ImColorMode::Rgb,_=>ImColorMode::Rgba};
    let mut ibuf=ImBuf{x:d.width,y:d.height,color_mode,
        quality:(d.quality as i32).min(100),..Default::default()};
    if flags.contains(ImBufFlags::TEST){return ibuf;}
    ibuf.byte_data=vec![0;d.width*d.height*4];
    for row in 0..d.height{
        // Scanlines arrive top-first; ImBuf rows bottom-first.
        let src_row=row*d.width*d.components;
        let dst_row=(d.height-1-row)*d.width*4;
        for x in 0..d.width{
            let si=src_row+x*d.components;
            let di=dst_row+x*4;
            match d.components{
                1=>{let v=d.scanlines[si];
                    ibuf.byte_data[di]=v;ibuf.byte_data[di+1]=v;
                    ibuf.byte_data[di+2]=v;ibuf.byte_data[di+3]=255;}
                3=>{ibuf.byte_data[di..di+3]
                        .copy_from_slice(&d.scanlines[si..si+3]);
                    ibuf.byte_data[di+3]=255;}
                4=>{let k=d.scanlines[si+3] as u32;
                    for c in 0..3{
                        ibuf.byte_data[di+c]=
                            (d.scanlines[si+c] as u32*k/255) as u8; }
                    ibuf.byte_data[di+3]=255;}
                _=>{} } } }
    for marker in &d.com_markers{
        if let Some(kv)=parse_com_marker(marker){
            ibuf.metadata.push(kv);
            ibuf.flags.0|=ImBufFlags::METADATA.0; } }
    match d.density_unit{
        1=>{ibuf.ppm=[d.x_density as f64/0.0254,
                       d.y_density as f64/0.0254];}
        2=>{ibuf.ppm=[d.x_density as f64*100.0,
                       d.y_density as f64*100.0];}
        _=>{} }
    ibuf }
/// Find EXIF embedded thumbnail: SOI+APP1, scan <=64K for next SOI.
pub fn embedded_thumbnail(data:&[u8])->Option<Vec<u8>>{
    if data.len()<4||data[0]!=0xFF||data[1]!=0xD8
        ||data[2]!=0xFF||data[3]!=0xE1{return None;}
    let limit=data.len().min(4+JPEG_APP1_MAX);
    let mut i=4;
    while i+1<limit{
        if data[i]==0xFF&&data[i+1]==0xD8{
            let mut buf=vec![0u8;JPEG_APP1_MAX];
            let n=(data.len()-i).min(JPEG_APP1_MAX);
            buf[..n].copy_from_slice(&data[i..i+n]);
            return Some(buf); }
        i+=1; }
    None }
pub fn thumbnail_jpeg(p:&mut dyn JpegProvider,data:&[u8],
    flags:ImBufFlags,max_thumb_size:usize)
    ->Option<(ImBuf,usize,usize)>{
    if let Some(thumb)=embedded_thumbnail(data){
        if let Some(ib)=load_jpeg(p,&thumb,flags){
            let (w,h)=(ib.x,ib.y);
            return Some((ib,w,h)); } }
    load_jpeg_scaled(p,data,flags,max_thumb_size) }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JpegColorSpace{Rgb,Grayscale,Unknown}
#[derive(Clone,Debug)]
pub struct JpegSaveParams{pub quality:i32,pub color_space:JpegColorSpace,
    pub input_components:usize,pub density_unit:u8,
    pub x_density:u16,pub y_density:u16}
/// Relative rounding error, or f64::MAX when out of JFIF range.
pub fn density_from_ppm(ppm:[f64;2],unit_scale:f64)
    ->(f64,[u16;2]){
    let mut error=0.0;let mut density=[0u16;2];
    for i in 0..2{
        let d=ppm[i]*unit_scale;
        let rounded=d.round();
        if !(rounded>=1.0&&rounded<=u16::MAX as f64){
            return (f64::MAX,density); }
        density[i]=rounded as u16;
        error+=(rounded-d).abs()/d; }
    (error,density) }
pub fn save_params(ibuf:&ImBuf)->JpegSaveParams{
    let mut quality=ibuf.quality;
    if quality<=0{quality=JPEG_DEFAULT_QUALITY as i32;}
    quality=quality.min(100);
    let (color_space,components)=if ibuf.color_mode==ImColorMode::Bw{
        (JpegColorSpace::Grayscale,1)}else{(JpegColorSpace::Rgb,3)};
    let mut params=JpegSaveParams{quality,color_space,
        input_components:components,density_unit:0,
        x_density:0,y_density:0};
    if ibuf.ppm[0]>0.0&&ibuf.ppm[1]>0.0{
        let mut best=f64::MAX;
        for (code,scale) in [(1u8,0.0254f64),(2,0.01)]{
            let (error,density)=density_from_ppm(ibuf.ppm,scale);
            if error<best{best=error;params.density_unit=code;
                params.x_density=density[0];
                params.y_density=density[1];} } }
    params }
/// Rows top-first in encoder color space.
pub fn encode_rows(p:&dyn JpegProvider,ibuf:&ImBuf,
    params:&JpegSaveParams)->Vec<u8>{
    let mut rows=Vec::with_capacity(
        ibuf.x*ibuf.y*params.input_components);
    for row in (0..ibuf.y).rev(){
        let base=row*ibuf.x*4;
        for x in 0..ibuf.x{
            let px=&ibuf.byte_data[base+x*4..base+x*4+4];
            match params.color_space{
                JpegColorSpace::Rgb=>rows.extend_from_slice(&px[..3]),
                JpegColorSpace::Grayscale=>
                    rows.push(p.luminance_byte([px[0],px[1],px[2]])),
                JpegColorSpace::Unknown=>
                    rows.extend_from_slice(px), } } }
    rows }
pub fn save_jpeg(p:&mut dyn JpegProvider,ibuf:&mut ImBuf,
    flags:ImBufFlags)->Option<Vec<u8>>{
    ibuf.flags=flags;
    let params=save_params(ibuf);
    let mut markers=vec![(0xE1u8,neogeo_marker(ibuf.quality))];
    for (key,value) in &ibuf.metadata{
        if key=="None"{
            markers.push((0xFE,value.as_bytes().to_vec())); }
        markers.push((0xFE,format_com_marker(key,value))); }
    let rows=encode_rows(p,ibuf,&params);
    p.encode(ibuf,&params,&markers,&rows) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn markers_density(){
        assert!(is_a_jpeg(&[0xFF,0xD8,0]));
        assert!(!is_a_jpeg(&[0xFF]));
        let mut seg=vec![0,12];seg.extend_from_slice(&neogeo_marker(90));
        let mut src=MemorySource::new(&seg);
        assert_eq!(handle_app1(&mut src),Some(90));
        assert_eq!(parse_com_marker(b"Blender:Date:2026"),
            Some(("Date".into(),"2026".into())));
        assert_eq!(parse_com_marker(b"hello"),
            Some(("None".into(),"hello".into())));
        assert_eq!(parse_com_marker(b"Blender"),None);
        let ib=ImBuf{quality:0,ppm:[2834.6457,2834.6457],
            ..Default::default()};
        let params=save_params(&ib);
        assert_eq!(params.quality,75);
        assert_eq!((params.density_unit,params.x_density),(1,72));
        assert_eq!(thumb_scale(100,800,400),(1,8));
        assert_eq!(thumb_scale(400,800,400),(4,8));
        let mut exif=vec![0xFF,0xD8,0xFF,0xE1,1,2,0xFF,0xD8,9];
        assert_eq!(embedded_thumbnail(&exif).unwrap()[..3],
            [0xFF,0xD8,9]);
        exif[3]=0xE0;assert!(embedded_thumbnail(&exif).is_none());} }
