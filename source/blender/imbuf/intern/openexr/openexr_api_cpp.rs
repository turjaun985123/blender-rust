//! OpenEXR single/multi-layer read/write: compression mapping, DWA
//! quality, half conversion, metadata filtering, chromaticities,
//! channel-name parsing into layers/passes/views, ppm/fps, windows.
//! Codec file I/O is behind [`ExrProvider`].
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/openexr/openexr_api.cpp";
pub const ORIGINAL_LINES: u32 = 2767;
pub const STATUS: &str = "written-partial: OpenEXR/Imath library I/O behind ExrProvider trait; compression/half/metadata/channel-parsing/colorspace logic ported";
pub const FILE_EXTENSIONS: &[&str] = &[".exr"];
pub const OPENEXR_HALF:u32=1<<8;
pub const OPENEXR_CODEC_MASK:u32=0xF;
pub const HALF_MAX:f32=65504.0;
/// Imf magic number bytes (20000630 little-endian).
pub const EXR_MAGIC:[u8;4]=[0x76,0x2F,0x31,0x01];
pub fn is_a_openexr(mem:&[u8])->bool{
    mem.len()>=4&&mem[..4]==EXR_MAGIC }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ExrCodec{None=0,Pxr24=1,Zip=2,Piz=3,Rle=4,Zips=5,B44=6,
    B44a=7,Dwaa=8,Dwab=9,Htj2k=10}
impl ExrCodec{
    pub fn from_foptions(flag:u32)->Self{
        match flag&OPENEXR_CODEC_MASK{
            0=>Self::None,1=>Self::Pxr24,2=>Self::Zip,3=>Self::Piz,
            4=>Self::Rle,5=>Self::Zips,6=>Self::B44,7=>Self::B44a,
            8=>Self::Dwaa,9=>Self::Dwab,10=>Self::Htj2k,
            _=>Self::Zip } } // upstream default: ZIP
    pub fn header_name(self)->&'static str{
        match self{Self::None=>"none",Self::Pxr24=>"pxr24",
            Self::Zip=>"zip",Self::Piz=>"piz",Self::Rle=>"rle",
            Self::Zips=>"zips",Self::B44=>"b44",Self::B44a=>"b44a",
            Self::Dwaa=>"dwaa",Self::Dwab=>"dwab",
            Self::Htj2k=>"htj2k32"} }
    pub fn from_header_name(name:&str)->Self{
        match name{"none"=>Self::None,"rle"=>Self::Rle,
            "zips"=>Self::Zips,"zip"=>Self::Zip,"piz"=>Self::Piz,
            "pxr24"=>Self::Pxr24,"b44"=>Self::B44,"b44a"=>Self::B44a,
            "dwaa"=>Self::Dwaa,"dwab"=>Self::Dwab,
            "htj2k32"|"htj2k256"|"lj2k"=>Self::Htj2k,
            "zstd"=>Self::Zip,_=>Self::None} }
    pub fn is_dwa(self)->bool{matches!(self,Self::Dwaa|Self::Dwab)}
}
/// JPG-like quality -> DWA level: 100->0, 90->45, linear.
pub fn jpg_like_quality_to_dwa_level(q:i32)->i32{
    let q=q.clamp(0,100);
    (q-100)*45/(90-100) }
/// Clamp bound preventing DWA overshoot to infinity.
pub fn compression_half_max(codec:ExrCodec,quality:i32)->f32{
    if codec.is_dwa(){
        let level=jpg_like_quality_to_dwa_level(quality);
        let margin=if level<=50{2048.0+32.0*level as f32}
            else{3624.0+128.0*(level-50) as f32};
        HALF_MAX-margin
    } else { HALF_MAX } }
/// Data passes stay lossless under lossy DWA.
pub fn compression_for_data_colorspace(codec:ExrCodec)->ExrCodec{
    if codec.is_dwa(){ExrCodec::Zip}else{codec} }

pub fn metadata_skip_read(name:&str,is_multi:bool)->bool{
    is_multi&&(name=="name"||name=="view") }
pub fn metadata_skip_write(name:&str,is_multi:bool)->bool{
    matches!(name,"compression"|"colorInteropID"|"framesPerSecond"
        |"Software"|"BlenderMultiChannel"|"type")
        ||(is_multi&&(name=="name"||name=="view")) }
pub fn global_metadata(metadata:&[(String,String)],version:&str)
    ->Vec<(String,String)>{
    let mut out=vec![("Software".to_string(),
        format!("Blender {version}"))];
    for (k,v) in metadata{
        if !metadata_skip_write(k,false){out.push((k.clone(),v.clone()));} }
    out }
/// (xDensity in dpi, pixel aspect ratio) from ppm.
pub fn pixelinfo_from_ppm(ppm:[f64;2])->Option<(f64,f64)>{
    if ppm[0]>0.0&&ppm[1]>0.0{
        Some((ppm[0]*0.0254,ppm[1]/ppm[0])) }else{None} }
pub fn ppm_from_pixelinfo(x_density_dpi:f64,aspect:f64)->[f64;2]{
    let x=x_density_dpi/0.0254;[x,x*aspect] }
/// framesPerSecond rational; 1.001 base is NTSC 1000/1001.
pub fn fps_rational(frs:i32,frs_base:f32)->Option<(i64,i64)>{
    if frs<=0{return None;}
    if frs_base==1.001{Some((frs as i64*1000,1001))}
    else{
        let v=frs as f64/frs_base as f64;
        // Rational approximation with denominator <= 100000.
        let den=100000i64;
        Some(((v*den as f64).round() as i64,den)) } }
pub fn fps_from_rational(n:i64,d:i64)->Option<(i32,f32)>{
    if n<=0||d==0{None}else{Some((n as i32,d as f32))} }

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Chromaticities{pub red:(f32,f32),pub green:(f32,f32),
    pub blue:(f32,f32),pub white:(f32,f32)}
pub const CHROMATICITIES_XYZ_E:Chromaticities=Chromaticities{
    red:(1.0,0.0),green:(0.0,1.0),blue:(0.0,0.0),
    white:(1.0/3.0,1.0/3.0)};
pub const CHROMATICITIES_ACES_2065_1:Chromaticities=Chromaticities{
    red:(0.7347,0.2653),green:(0.0,1.0),blue:(0.0001,-0.077),
    white:(0.32168,0.33767)};
pub fn chromaticity_matches(a:&Chromaticities,b:&Chromaticities)->bool{
    let tol=0.000001f32;
    [(a.red,b.red),(a.green,b.green),(a.blue,b.blue),(a.white,b.white)]
        .iter().all(|(p,q)|(p.0-q.0).abs()<=tol&&(p.1-q.1).abs()<=tol) }
/// Known colorspace from header: ACES chromaticities / interop ID /
/// XYZ-E chromaticities.
pub fn known_colorspace(chromaticities:Option<&Chromaticities>,
    interop_id:Option<&str>,aces_role_name:Option<&str>,
    xyz_name:Option<&str>)->Option<String>{
    if let (Some(c),Some(aces))=(chromaticities,aces_role_name){
        if chromaticity_matches(c,&CHROMATICITIES_ACES_2065_1){
            return Some(aces.to_string()); } }
    if let Some(id)=interop_id{return Some(id.to_string());}
    if let (Some(c),Some(xyz))=(chromaticities,xyz_name){
        if chromaticity_matches(c,&CHROMATICITIES_XYZ_E){
            return Some(xyz.to_string()); } }
    None }

/// IEEE 754 binary16 conversion (round-to-nearest-even).
pub fn float_to_half(f:f32)->u16{
    let bits=f.to_bits();
    let sign=((bits>>16)&0x8000) as u16;
    let exp=((bits>>23)&0xFF) as i32;
    let frac=bits&0x7F_FFFF;
    if exp==0xFF{
        return sign|0x7C00|if frac!=0{0x200}else{0}; }
    let e=exp-127+15;
    if e>=31{return sign|0x7C00;}
    if e<=0{
        if e<-10{return sign;}
        let m=frac|0x80_0000;
        let shift=(14-e) as u32;
        let mut half=(m>>shift) as u16;
        let rem=m&((1u32<<shift)-1);
        let halfway=1u32<<(shift-1);
        if rem>halfway||(rem==halfway&&half&1==1){half+=1;}
        return sign|half; }
    let mut half=sign|((e as u16)<<10)|((frac>>13) as u16);
    let rem=frac&0x1FFF;
    if rem>0x1000||(rem==0x1000&&half&1==1){half+=1;}
    half }
pub fn half_to_float(h:u16)->f32{
    let sign=((h&0x8000) as u32)<<16;
    let exp=((h>>10)&0x1F) as i32;
    let frac=(h&0x3FF) as u32;
    let bits=if exp==0{
        if frac==0{sign}else{
            // Subnormal: normalize.
            let mut e=-14i32;let mut m=frac;
            while m&0x400==0{m<<=1;e-=1;}
            sign|(((e+127) as u32)<<23)|((m&0x3FF)<<13) }
    } else if exp==31{
        sign|0x7F80_0000|(frac<<13)
    } else {
        sign|(((exp-15+127) as u32)<<23)|(frac<<13) };
    f32::from_bits(bits) }
pub fn float_to_half_clamp(f:f32,min:f32,max:f32)->u16{
    float_to_half(f.clamp(min,max)) }

#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub channels:usize,
    pub float_data:Option<Vec<f32>>,pub byte_data:Option<Vec<u8>>,
    pub foptions_flag:u32,pub foptions_quality:i32,
    pub ppm:[f64;2],pub frs_sec:i32,pub frs_sec_base:f32,
    pub metadata:Vec<(String,String)>,
    pub display_window:[i32;4],pub is_alpha:bool}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool,
    pub metadata_colorspace:String}

/// Convert input to half RGBA. Float path clamps to +/-half_max;
/// byte path uses sRGB->linear table + alpha/255 (0x3C00 = 1.0).
pub fn convert_input_to_half_rgba(ibuf:&ImBuf,half_max:f32,
    srgb_table:&[f32;256])->Vec<[u16;4]>{
    let n=ibuf.x*ibuf.y;
    let mut dst=vec![[0u16;4];n];
    if let Some(f)=&ibuf.float_data{
        let ch=ibuf.channels.max(1);
        for i in 0..n{for c in 0..4{
            let v=if c<ch{f[i*ch+c]}else if c==3{1.0}else{0.0};
            dst[i][c]=float_to_half_clamp(v,-half_max,half_max); } }
    } else if let Some(b)=&ibuf.byte_data{
        for i in 0..n{
            for c in 0..3{
                dst[i][c]=float_to_half(srgb_table[b[i*4+c] as usize]); }
            dst[i][3]=if ibuf.is_alpha{
                float_to_half(b[i*4+3] as f32/255.0)}else{0x3C00}; } }
    dst }
pub fn srgb_table()->[f32;256]{
    let mut t=[0.0f32;256];
    for (i,v) in t.iter_mut().enumerate(){
        let c=i as f32/255.0;
        *v=if c<0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}; }
    t }
pub fn use_half_precision(ibuf:&ImBuf)->bool{
    ibuf.foptions_flag&OPENEXR_HALF!=0||ibuf.float_data.is_none() }

#[derive(Clone,Debug)]
pub struct Header{
    pub compression:ExrCodec,pub dwa_level:Option<i32>,
    pub channels:Vec<(String,bool)>, // name, half?
    pub attributes:Vec<(String,String)>,
    pub data_window:[i32;4],pub display_window:[i32;4],
    pub chromaticities:Option<Chromaticities>,
    pub pixel_aspect_ratio:f64,pub x_density:Option<f64>,
}
impl Default for Header{fn default()->Self{Self{
    compression:ExrCodec::Zip,dwa_level:None,channels:Vec::new(),
    attributes:Vec::new(),data_window:[0;4],display_window:[0;4],
    chromaticities:None,pixel_aspect_ratio:1.0,x_density:None}}}
pub fn save_setup_header(ibuf:&ImBuf,half_precision:bool,
    is_alpha:bool,version:&str)->Header{
    let codec=ExrCodec::from_foptions(ibuf.foptions_flag);
    let mut header=Header{compression:codec,
        dwa_level:if codec.is_dwa(){
            Some(jpg_like_quality_to_dwa_level(ibuf.foptions_quality))}
            else{None},
        data_window:[0,0,ibuf.x as i32-1,ibuf.y as i32-1],
        display_window:[0,0,ibuf.x as i32-1,ibuf.y as i32-1],
        ..Default::default()};
    for name in ["R","G","B"]{
        header.channels.push((name.to_string(),half_precision)); }
    if is_alpha{
        header.channels.push(("A".to_string(),half_precision)); }
    header.attributes=global_metadata(&ibuf.metadata,version);
    if let Some((density,aspect))=pixelinfo_from_ppm(ibuf.ppm){
        header.x_density=Some(density);
        header.pixel_aspect_ratio=aspect; }
    if let Some((n,d))=fps_rational(ibuf.frs_sec,ibuf.frs_sec_base){
        header.attributes.push(("framesPerSecond".into(),
            format!("{n}/{d}"))); }
    header }

/// Split "Layer.Pass.Channel" names.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct SplitChannel{pub layer:String,pub pass:String,
    pub chan_id:char}
pub fn pass_name_from_channel(chan_id:char,channelname:&str,
    has_xyz_channels:bool)->String{
    if chan_id=='Z'&&(!has_xyz_channels
        ||channelname.eq_ignore_ascii_case("depth")){
        "Depth".to_string()
    } else if chan_id=='Y'&&!has_xyz_channels{
        channelname.to_string()
    } else if matches!(chan_id,'R'|'G'|'B'|'A'|'V'|'X'|'Y'|'Z'){
        "Combined".to_string()
    } else { channelname.to_string() } }
pub fn split_channel_name(name:&str,has_xyz_channels:bool)
    ->Option<SplitChannel>{
    if name.len()==1{
        let chan_id=name.chars().next()?.to_ascii_uppercase();
        return Some(SplitChannel{layer:String::new(),
            pass:pass_name_from_channel(chan_id,name,has_xyz_channels),
            chan_id}); }
    let (rest,channelname)=match name.rfind('.'){
        Some(i)=>(&name[..i],&name[i+1..]),
        None=>("",name) };
    if channelname.is_empty(){return None;}
    let chan_id=if channelname.len()==1{
        channelname.chars().next()?.to_ascii_uppercase()
    } else if channelname.len()==2{
        let c=channelname.chars().nth(1)?.to_ascii_uppercase();
        if matches!(c,'X'|'Y'|'Z'|'R'|'G'|'B'|'U'|'V'|'A'){c}else{'X'}
    } else if channelname.eq_ignore_ascii_case("red"){'R'}
    else if channelname.eq_ignore_ascii_case("green"){'G'}
    else if channelname.eq_ignore_ascii_case("blue"){'B'}
    else if channelname.eq_ignore_ascii_case("alpha"){'A'}
    else if channelname.eq_ignore_ascii_case("depth"){'Z'}
    else{'X'};
    if rest.is_empty(){
        return Some(SplitChannel{layer:String::new(),
            pass:channelname.to_string(),chan_id}); }
    let (layer,pass)=match rest.rfind('.'){
        Some(i)=>(rest[..i].to_string(),rest[i+1..].to_string()),
        None=>(String::new(),rest.to_string()) };
    if pass.is_empty(){return None;}
    Some(SplitChannel{layer,pass,chan_id}) }

#[derive(Clone,Debug)]
pub struct ExrChannel{pub name:String,pub part_name:String,
    pub layer:String,pub pass:String,pub chan_id:char,
    pub use_half_float:bool,pub colorspace:String}
#[derive(Clone,Debug)]
pub struct ExrPass{pub name:String,pub channels:Vec<usize>}
#[derive(Clone,Debug)]
pub struct ExrLayer{pub name:String,pub passes:Vec<ExrPass>}
pub fn group_layers(channels:&[ExrChannel])->Vec<ExrLayer>{
    let mut layers:Vec<ExrLayer>=Vec::new();
    for (i,ch) in channels.iter().enumerate(){
        let li=match layers.iter().position(|l|l.name==ch.layer){
            Some(p)=>p,
            None=>{layers.push(ExrLayer{name:ch.layer.clone(),
                passes:Vec::new()});layers.len()-1} };
        let pi=match layers[li].passes.iter()
            .position(|p|p.name==ch.pass){
            Some(p)=>p,
            None=>{layers[li].passes.push(ExrPass{
                name:ch.pass.clone(),channels:Vec::new()});
                layers[li].passes.len()-1} };
        layers[li].passes[pi].channels.push(i); }
    layers }
pub fn has_xyz_channels(names:&[&str])->bool{
    let has=|c:&str|names.iter().any(|n|
        n.rsplit('.').next().map_or(false,
            |t|t.eq_ignore_ascii_case(c)));
    has("X")&&has("Y")&&has("Z") }
/// Single-layer channel selection: RGBA, RGB, Y(+A), XYZ, or first.
pub fn select_rgba_channels(names:&[&str])->[Option<usize>;4]{
    let find=|cands:&[&str]|names.iter().position(|n|
        cands.iter().any(|c|n.eq_ignore_ascii_case(c)));
    let (r,g,b,a)=(find(&["R","red"]),find(&["G","green"]),
        find(&["B","blue"]),find(&["A","alpha"]));
    if r.is_some()||g.is_some()||b.is_some(){return [r,g,b,a];}
    if let Some(y)=find(&["Y"]){return [Some(y),Some(y),Some(y),a];}
    let (x,y,z)=(find(&["X"]),find(&["Y"]),find(&["Z"]));
    if x.is_some()&&y.is_some()&&z.is_some(){return [x,y,z,a];}
    [names.first().map(|_|0),None,None,a] }
pub fn is_multilayer(names:&[&str])->bool{
    names.iter().any(|n|n.contains('.')) }
pub fn views_from_parts(part_views:&[Option<String>])->Vec<String>{
    let mut views:Vec<String>=Vec::new();
    for v in part_views.iter().flatten(){
        if !views.contains(v){views.push(v.clone());} }
    views }
pub fn multiview_id(views:&[String],name:&str)->Option<usize>{
    views.iter().position(|v|v==name) }

/// Memory stream (IMemStream/OMemStream upstream).
#[derive(Debug,Default)]
pub struct MemStream{pub data:Vec<u8>,pub pos:usize}
impl MemStream{
    pub fn read(&mut self,n:usize)->Option<&[u8]>{
        if self.pos+n<=self.data.len(){
            let s=&self.data[self.pos..self.pos+n];
            self.pos+=n;Some(s)
        } else {None} }
    pub fn tellg(&self)->usize{self.pos}
    pub fn seekg(&mut self,pos:usize){self.pos=pos;}
    pub fn write(&mut self,data:&[u8]){
        if self.pos+data.len()>self.data.len(){
            self.data.resize(self.pos+data.len(),0); }
        self.data[self.pos..self.pos+data.len()].copy_from_slice(data);
        self.pos+=data.len(); }
}

#[derive(Clone,Debug)]
pub struct DecodedExr{pub header:Header,pub width:usize,pub height:usize,
    pub channel_names:Vec<String>,
    /// Per-channel float planes, top row first.
    pub planes:Vec<Vec<f32>>,
    pub part_views:Vec<Option<String>>,pub is_half:bool}
pub trait ExrProvider{
    fn init(&mut self);
    fn exit(&mut self);
    fn decode(&mut self,mem:&[u8])->Option<DecodedExr>;
    fn encode(&mut self,header:&Header,planes:&[(String,Vec<f32>)],
        width:usize,height:usize,path:Option<&str>)->Option<Vec<u8>>;
}
pub fn load_openexr(p:&mut dyn ExrProvider,mem:&[u8],
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    if !is_a_openexr(mem){return None;}
    let d=p.decode(mem)?;
    let names:Vec<&str>=d.channel_names.iter()
        .map(|s|s.as_str()).collect();
    let sel=select_rgba_channels(&names);
    let (w,h)=(d.width,d.height);
    let mut float_data=vec![0.0f32;w*h*4];
    for y in 0..h{for x in 0..w{
        let si=y*w+x;let di=((h-1-y)*w+x)*4;
        for c in 0..4{
            float_data[di+c]=match sel[c]{
                Some(ci)=>d.planes[ci][si],
                None=>if c==3{1.0}else{0.0} }; } } }
    let mut ibuf=ImBuf{x:w,y:h,channels:4,
        float_data:Some(float_data),
        display_window:d.header.display_window,
        ..Default::default()};
    if d.is_half{ibuf.foptions_flag|=OPENEXR_HALF;}
    ibuf.foptions_flag|=d.header.compression as u32;
    if let Some(density)=d.header.x_density{
        ibuf.ppm=ppm_from_pixelinfo(density,
            d.header.pixel_aspect_ratio); }
    for (k,v) in &d.header.attributes{
        if !metadata_skip_read(k,is_multilayer(&names)){
            ibuf.metadata.push((k.clone(),v.clone())); } }
    cs.is_hdr_float=true;
    if let Some(name)=known_colorspace(
        d.header.chromaticities.as_ref(),
        d.header.attributes.iter()
            .find(|(k,_)|k=="colorInteropID")
            .map(|(_,v)|v.as_str()),
        Some("ACES2065-1"),Some("XYZ")){
        cs.metadata_colorspace=name; }
    Some(ibuf) }
pub fn save_openexr(p:&mut dyn ExrProvider,ibuf:&ImBuf,path:&str,
    version:&str)->bool{
    save_inner(p,ibuf,Some(path),version).is_some() }
pub fn save_buffer_openexr(p:&mut dyn ExrProvider,ibuf:&ImBuf,
    version:&str)->Vec<u8>{
    save_inner(p,ibuf,None,version).unwrap_or_default() }
fn save_inner(p:&mut dyn ExrProvider,ibuf:&ImBuf,path:Option<&str>,
    version:&str)->Option<Vec<u8>>{
    let half=use_half_precision(ibuf);
    let header=save_setup_header(ibuf,half,ibuf.is_alpha,version);
    let codec=ExrCodec::from_foptions(ibuf.foptions_flag);
    let half_max=compression_half_max(codec,ibuf.foptions_quality);
    let table=srgb_table();
    let rgba=convert_input_to_half_rgba(ibuf,half_max,&table);
    // Planes top-first, clamped floats (half rounding in provider
    // when header channel is half).
    let names=["R","G","B","A"];
    let count=if ibuf.is_alpha{4}else{3};
    let mut planes=Vec::new();
    for c in 0..count{
        let mut plane=vec![0.0f32;ibuf.x*ibuf.y];
        for y in 0..ibuf.y{for x in 0..ibuf.x{
            plane[y*ibuf.x+x]=half_to_float(
                rgba[(ibuf.y-1-y)*ibuf.x+x][c]); } }
        planes.push((names[c].to_string(),plane)); }
    let _=half;
    p.encode(&header,&planes,ibuf.x,ibuf.y,path) }
/// Thumbnail: load, then nearest-neighbor downscale to max size.
pub fn thumbnail_openexr(p:&mut dyn ExrProvider,mem:&[u8],
    max_thumb_size:usize,cs:&mut ImFileColorSpace)
    ->Option<(ImBuf,usize,usize)>{
    let ibuf=load_openexr(p,mem,cs)?;
    let (w,h)=(ibuf.x,ibuf.y);
    if w.max(h)<=max_thumb_size{return Some((ibuf,w,h));}
    let scale=max_thumb_size as f32/w.max(h) as f32;
    let dw=((w as f32*scale) as usize).max(1);
    let dh=((h as f32*scale) as usize).max(1);
    let src=ibuf.float_data.clone()?;
    let mut dst=vec![0.0f32;dw*dh*4];
    for y in 0..dh{for x in 0..dw{
        let sx=x*w/dw;let sy=y*h/dh;
        dst[(y*dw+x)*4..(y*dw+x)*4+4]
            .copy_from_slice(&src[(sy*w+sx)*4..(sy*w+sx)*4+4]); } }
    Some((ImBuf{x:dw,y:dh,channels:4,float_data:Some(dst),
        ..ibuf},w,h)) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn exr(){
        assert!(is_a_openexr(&EXR_MAGIC));
        assert!(!is_a_openexr(&[0x76,0x2F]));
        assert_eq!(jpg_like_quality_to_dwa_level(90),45);
        assert_eq!(jpg_like_quality_to_dwa_level(100),0);
        assert_eq!(compression_half_max(ExrCodec::Zip,90),HALF_MAX);
        assert!(compression_half_max(ExrCodec::Dwaa,90)<HALF_MAX);
        assert_eq!(compression_for_data_colorspace(ExrCodec::Dwab),
            ExrCodec::Zip);
        assert_eq!(float_to_half(1.0),0x3C00);
        assert_eq!(half_to_float(0x3C00),1.0);
        assert!((half_to_float(float_to_half(0.333))-0.333).abs()<0.001);
        assert_eq!(half_to_float(float_to_half(-2.5)),-2.5);
        assert!(chromaticity_matches(&CHROMATICITIES_ACES_2065_1,
            &CHROMATICITIES_ACES_2065_1));
        let s=split_channel_name("ViewLayer.Combined.R",false).unwrap();
        assert_eq!((s.layer.as_str(),s.pass.as_str(),s.chan_id),
            ("ViewLayer","Combined",'R'));
        let s=split_channel_name("Z",false).unwrap();
        assert_eq!(s.pass,"Depth");
        let s=split_channel_name("Depth.depth",false).unwrap();
        assert_eq!(s.chan_id,'Z');
        assert_eq!(select_rgba_channels(&["B","G","R","A"]),
            [Some(2),Some(1),Some(0),Some(3)]);
        assert!(metadata_skip_write("compression",false));
        assert!(metadata_skip_read("view",true));
        assert!(!metadata_skip_read("view",false));} }
