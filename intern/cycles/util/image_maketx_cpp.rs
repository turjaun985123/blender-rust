//! Rust equivalent of upstream `intern/cycles/util/image_maketx.cpp` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/image_maketx.cpp";
pub const ORIGINAL_LINES: u32 = 1040;
pub const STATUS: &str = "written-partial: OpenImageIO EXR/TIFF encode-decode, MD5 filename hash and OCIO interop omitted; resize/mipmap/stats/sRGB/resolve logic implemented on in-memory buffers";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageDataType{Float4=0,Byte4=1,Half4=2,Float=3,Byte=4,Half=5,Ushort4=6,Ushort=7,
 NanovdbFloat=8,NanovdbFloat3=9,NanovdbFloat4=10,NanovdbFpn=11,NanovdbFp16=12,NanovdbEmpty=13,
 NumTypes=14}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageAlphaType{Unassociated=0,Associated=1,ChannelPacked=2,Ignore=3,Auto=4,NumTypes=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum ImageFormatType{Plain=0,Equiangular=1}
pub const U_COLORSPACE_DATA:&str="data";
pub const U_COLORSPACE_SCENE_LINEAR:&str="scene_linear";
pub const U_COLORSPACE_SCENE_LINEAR_SRGB:&str="scene_linear_srgb";
pub fn colorspace_is_data(cs:&str)->bool{cs==U_COLORSPACE_DATA}

pub const TX_FILE_FORMAT_VERSION:i32=0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TxFileFormat{OpenExr,Tiff}
#[derive(Clone,Debug,Default)]
pub struct ImageBuf{pub width:usize,pub height:usize,pub nchannels:usize,pub pixels:Vec<f32>}
impl ImageBuf{pub fn new(w:usize,h:usize,c:usize)->Self{Self{width:w,height:h,nchannels:c,
   pixels:vec![0.0;w*h*c]}}
 fn at(&self,x:i64,y:i64)->&[f32]{let x=x.clamp(0,self.width as i64-1) as usize;
  let y=y.clamp(0,self.height as i64-1) as usize;
  let i=(y*self.width+x)*self.nchannels;&self.pixels[i..i+self.nchannels]}}
pub fn datestring_from_parts(y:i32,mo:i32,d:i32,h:i32,mi:i32,s:i32)->String{
 format!("{y:04}:{mo:02}:{d:02} {h:02}:{mi:02}:{s:02}")}
fn interp_ndc(buf:&ImageBuf,x:f32,y:f32,envlatl:bool,out:&mut[f32]){
 let fx=x*buf.width as f32-0.5;let fy=y*buf.height as f32-0.5;
 let x0=fx.floor() as i64;let y0=fy.floor() as i64;
 let xf=fx-x0 as f32;let mut yf=fy-y0 as f32;
 if envlatl{let fh=buf.height as f32;
  let yc=y0.clamp(0,buf.height as i64-1);let yn=(y0+1).clamp(0,buf.height as i64-1);
  let w0=(1.0-yf)*(std::f32::consts::PI*(yc as f32+0.5)/fh).sin();
  let w1=yf*(std::f32::consts::PI*(yn as f32+0.5)/fh).sin();
  if w0+w1!=0.0{yf=w1/(w0+w1);}}
 let p=[buf.at(x0,y0),buf.at(x0+1,y0),buf.at(x0,y0+1),buf.at(x0+1,y0+1)];
 for c in 0..buf.nchannels{out[c]=(p[0][c]*(1.0-xf)+p[1][c]*xf)*(1.0-yf)
  +(p[2][c]*(1.0-xf)+p[3][c]*xf)*yf;}}
pub fn resize_block(dst:&mut ImageBuf,src:&ImageBuf,envlatl:bool)->bool{
 if dst.nchannels!=src.nchannels{return false;}
 // Fast path: exact halving of an even-sized source is a 2x2 average.
 if !envlatl&&src.width==2*dst.width&&src.height==2*dst.height
  &&src.width%2==0&&src.height%2==0{
  for y in 0..dst.height{for x in 0..dst.width{for c in 0..dst.nchannels{
   let mut s=0.0;for dy in 0..2{for dx in 0..2{
    s+=src.at((2*x+dx) as i64,(2*y+dy) as i64)[c];}}
   let i=(y*dst.width+x)*dst.nchannels+c;dst.pixels[i]=s*0.25;}}}
  return true;}
 let mut pel=vec![0.0;dst.nchannels];
 for y in 0..dst.height{for x in 0..dst.width{
  interp_ndc(src,(x as f32+0.5)/dst.width as f32,(y as f32+0.5)/dst.height as f32,
   envlatl,&mut pel);
  let i=(y*dst.width+x)*dst.nchannels;
  dst.pixels[i..i+dst.nchannels].copy_from_slice(&pel);}}
 true}
pub fn fix_latl_edges(buf:&mut ImageBuf){let n=buf.nchannels;if buf.width==0||buf.height==0{return;}
 for &y in &[0,buf.height-1]{let mut avg=vec![0.0;n];
  for x in 0..buf.width{for c in 0..n{avg[c]+=buf.at(x as i64,y as i64)[c];}}
  avg.iter_mut().for_each(|v|*v/=buf.width as f32);
  for x in 0..buf.width{let i=(y*buf.width+x)*n;
   buf.pixels[i..i+n].copy_from_slice(&avg);}}
 for y in 0..buf.height{let l=buf.at(0,y as i64).to_vec();
  let r=buf.at(buf.width as i64-1,y as i64).to_vec();
  let mid:Vec<f32>=l.iter().zip(&r).map(|(a,b)|0.5*(a+b)).collect();
  for &x in &[0,buf.width-1]{let i=(y*buf.width+x)*n;
   buf.pixels[i..i+n].copy_from_slice(&mid);}}}
#[derive(Clone,Debug,Default)] pub struct PixelStats{pub min:Vec<f32>,pub max:Vec<f32>,pub avg:Vec<f32>}
pub fn compute_stats(buf:&ImageBuf)->PixelStats{let n=buf.nchannels;
 let mut st=PixelStats{min:vec![f32::INFINITY;n],max:vec![f32::NEG_INFINITY;n],avg:vec![0.0;n]};
 let count=(buf.width*buf.height).max(1) as f32;
 for px in buf.pixels.chunks_exact(n.max(1)){for c in 0..n{
  st.min[c]=st.min[c].min(px[c]);st.max[c]=st.max[c].max(px[c]);st.avg[c]+=px[c]/count;}}
 st}
pub fn is_constant_color(st:&PixelStats)->bool{st.min==st.max}
pub fn is_monochrome(buf:&ImageBuf)->bool{buf.nchannels>=3&&
 buf.pixels.chunks_exact(buf.nchannels).all(|p|p[0]==p[1]&&p[0]==p[2])}
pub fn clamp_half(buf:&mut ImageBuf){for v in &mut buf.pixels{*v=v.clamp(-65504.0,65504.0);}}
fn srgb_to_linear(v:f32)->f32{if v<=0.04045{v/12.92}else{((v+0.055)/1.055).powf(2.4)}}
fn linear_to_srgb(v:f32)->f32{if v<=0.0031308{v*12.92}else{1.055*v.powf(1.0/2.4)-0.055}}
pub fn convert_srgb(buf:&mut ImageBuf,from_srgb:bool,unassociate_alpha:bool){
 let f=if from_srgb{srgb_to_linear}else{linear_to_srgb};
 if buf.nchannels==1{buf.pixels.iter_mut().for_each(|v|*v=f(*v));return;}
 for px in buf.pixels.chunks_exact_mut(4){let a=px[3];
  let has=unassociate_alpha&&a>0.0&&a!=1.0;
  if has{for c in 0..3{px[c]/=a;}}
  for c in 0..3{px[c]=f(px[c]);}
  if has{for c in 0..3{px[c]*=a;}}}}
pub fn build_mipmaps(mut level:ImageBuf,format:ImageFormatType,
 cancel:Option<&dyn Fn()->bool>)->Option<Vec<ImageBuf>>{
 let env=format==ImageFormatType::Equiangular;let mut levels=Vec::new();
 loop{if env{fix_latl_edges(&mut level);}
  let(w,h)=(level.width,level.height);levels.push(level.clone());
  if w<=1&&h<=1{break;}
  if cancel.map(|c|c()).unwrap_or(false){return None;}
  let mut small=ImageBuf::new((w/2).max(1),(h/2).max(1),level.nchannels);
  if !resize_block(&mut small,&level,env){return None;}
  level=small;}
 Some(levels)}
pub fn alpha_type_string(a:ImageAlphaType)->&'static str{match a{
 ImageAlphaType::Associated=>"associated",ImageAlphaType::Unassociated=>"unassociated",
 ImageAlphaType::ChannelPacked=>"channel_packed",ImageAlphaType::Ignore=>"ignore",
 _=>"auto"}}
pub fn format_type_string(f:ImageFormatType)->&'static str{match f{
 ImageFormatType::Plain=>"plain",ImageFormatType::Equiangular=>"equiangular"}}
fn fnv1a(data:&[u8])->u64{data.iter().fold(0xcbf29ce484222325u64,
 |h,b|(h^*b as u64).wrapping_mul(0x100000001b3))}
pub fn unique_filename_tx(filepath:&str,colorspace:&str,alpha:ImageAlphaType,
 format:ImageFormatType,absolute_cache:bool,cache_path:&str)->String{
 let cs=if colorspace_is_data(colorspace){U_COLORSPACE_DATA}else{colorspace};
 let mut key=format!("colorspace:{cs}alpha:{}format:{}",
  alpha_type_string(alpha),format_type_string(format));
 if absolute_cache{key.push_str(&format!("filepath:{filepath}@{cache_path}"));}
 let name=filepath.rsplit('/').next().unwrap_or(filepath);
 format!("{name}.{}-{:016x}.tx",TX_FILE_FORMAT_VERSION,fnv1a(key.as_bytes()))}
pub fn texture_cache_file_outdated(src:&std::path::Path,tx:&std::path::Path)->bool{
 let Ok(tx_meta)=std::fs::metadata(tx)else{return true};
 match(std::fs::metadata(src).and_then(|m|m.modified()),tx_meta.modified()){
  (Ok(a),Ok(b))=>a!=b,_=>true}}
#[derive(Clone,Debug,Default)]
pub struct TxMeta{pub is_tx_file:bool,pub colorspace:String,pub is_compressible_as_srgb:bool}
pub fn make_tx_get_file_colorspace(m:&TxMeta)->&'static str{
 if colorspace_is_data(&m.colorspace){U_COLORSPACE_DATA}
 else if m.is_compressible_as_srgb{U_COLORSPACE_SCENE_LINEAR_SRGB}
 else{U_COLORSPACE_SCENE_LINEAR}}
pub fn resolve_tx(filepath:&str,cache_path:&str,colorspace:&str,alpha:ImageAlphaType,
 format:ImageFormatType)->Option<String>{
 let src=std::path::Path::new(filepath);
 if !src.is_file(){return None;}
 let dir=src.parent().map(|p|p.to_path_buf()).unwrap_or_default();
 let mut candidates:Vec<std::path::PathBuf>=Vec::new();
 if !cache_path.is_empty(){let abs=std::path::Path::new(cache_path).is_absolute();
  let base=if abs{std::path::PathBuf::from(cache_path)}else{dir.join(cache_path)};
  candidates.push(base.join(unique_filename_tx(filepath,colorspace,alpha,format,abs,cache_path)));}
 if cache_path!="blender_tx"{
  candidates.push(dir.join("blender_tx").join(
   unique_filename_tx(filepath,colorspace,alpha,format,false,cache_path)));}
 for cand in &candidates{
  if !texture_cache_file_outdated(src,cand){return Some(cand.to_string_lossy().into_owned());}}
 if filepath.ends_with(".tx"){return Some(filepath.to_string());}
 candidates.into_iter().next().map(|p|p.to_string_lossy().into_owned())}
pub fn estimated_memory(width:usize,height:usize,rgba:bool,channels:usize)->usize{
 let n=width*height;let mut e=n*(if rgba{4}else{1})*4*2;
 if channels>4{e+=n*channels*4;}e}
#[cfg(test)] mod tests{use super::*;
 #[test] fn halving_and_stats(){let mut src=ImageBuf::new(2,2,1);
  src.pixels=vec![0.0,1.0,1.0,0.0];let mut dst=ImageBuf::new(1,1,1);
  assert!(resize_block(&mut dst,&src,false));assert_eq!(dst.pixels,vec![0.5]);
  let st=compute_stats(&src);assert_eq!(st.avg,vec![0.5]);assert!(!is_constant_color(&st));}
 #[test] fn mips_and_names(){let levels=build_mipmaps(ImageBuf::new(4,2,1),
   ImageFormatType::Plain,None).unwrap();
  assert_eq!(levels.len(),3);
  assert!(unique_filename_tx("/a/b.png","scene_linear",ImageAlphaType::Auto,
   ImageFormatType::Plain,false,"").starts_with("b.png.0-"));}
 #[test] fn srgb_roundtrip(){let mut b=ImageBuf::new(1,1,1);b.pixels=vec![0.5];
  convert_srgb(&mut b,true,false);convert_srgb(&mut b,false,false);
  assert!((b.pixels[0]-0.5).abs()<1e-5);}}
