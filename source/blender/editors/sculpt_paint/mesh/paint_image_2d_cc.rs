//! 2D image paint: brush painter cache, stroke, bucket and gradient fill.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_image_2d.cc";
pub const ORIGINAL_LINES: u32 = 2206;
pub const STATUS: &str = "written-partial: ImBuf/OCIO/texture sampling, undo tiles and threading as stand-in buffers";

pub type Rgba=[f32;4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImageBrushType{Draw,Soften,Smear,Clone}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlendMode{Mix,EraseAlpha,Interpolate,CopyAlpha,CopyRgb,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ImagePaintTileState{Uninitialized=0,Missing,Ready}
pub const PAINT_TILE_X:i32=1<<4;pub const PAINT_TILE_Y:i32=1<<5;
#[derive(Clone,Debug,Default)]
pub struct BrushPainterCache{pub is_float:bool,pub is_data:bool,pub is_srgb:bool,
 pub invert:bool,pub is_texbrush:bool,pub is_maskbrush:bool,pub lastdiameter:i32,
 pub last_tex_rotation:f32,pub last_mask_rotation:f32,pub last_pressure:f32,
 pub ibuf:Option<ImageBuf>,pub texibuf:Option<ImageBuf>,
 pub tex_mask:Vec<u16>,pub tex_mask_old:Vec<u16>}
#[derive(Clone,Debug,PartialEq)]
pub struct ImageBuf{pub x:i32,pub y:i32,pub float_data:Option<Vec<f32>>,pub byte_data:Option<Vec<u8>>}
impl ImageBuf{pub fn new(x:i32,y:i32,float:bool)->Self{let n=(x*y).max(0)as usize;
 Self{x,y,float_data:if float{Some(vec![0.0;n*4])}else{None},
  byte_data:if float{None}else{Some(vec![0;n*4])}}}
 pub fn get(&self,x:i32,y:i32)->Rgba{if x<0||y<0||x>=self.x||y>=self.y{return[0.0;4];}
  let i=((y*self.x+x)*4)as usize;
  if let Some(f)=&self.float_data{[f[i],f[i+1],f[i+2],f[i+3]]}
  else{let b=self.byte_data.as_ref().unwrap();
   [b[i]as f32/255.0,b[i+1]as f32/255.0,b[i+2]as f32/255.0,b[i+3]as f32/255.0]}}
 pub fn set(&mut self,x:i32,y:i32,c:Rgba){if x<0||y<0||x>=self.x||y>=self.y{return;}
  let i=((y*self.x+x)*4)as usize;
  if let Some(f)=&mut self.float_data{f[i..i+4].copy_from_slice(&c);}
  else{let b=self.byte_data.as_mut().unwrap();
   for k in 0..4{b[i+k]=(c[k].clamp(0.0,1.0)*255.0)as u8;}}}}
#[derive(Clone,Debug,Default)]
pub struct ImagePaintRegion{pub destx:i32,pub desty:i32,pub srcx:i32,pub srcy:i32,
 pub width:i32,pub height:i32}
#[derive(Clone,Debug)]
pub struct ImagePaintTile{pub canvas:Option<ImageBuf>,pub radius_fac:f32,
 pub size:[i32;2],pub uv_origin:[f32;2],pub need_redraw:bool,
 pub cache:BrushPainterCache,pub state:ImagePaintTileState,
 pub last_paintpos:[f32;2],pub start_paintpos:[f32;2]}
impl Default for ImagePaintTile{fn default()->Self{Self{canvas:None,radius_fac:0.0,
 size:[0;2],uv_origin:[0.0;2],need_redraw:false,cache:BrushPainterCache::default(),
 state:ImagePaintTileState::Uninitialized,last_paintpos:[0.0;2],start_paintpos:[0.0;2]}}}
#[derive(Clone,Debug,Default)]
pub struct ImagePaintState{pub brush_type:Option<ImageBrushType>,pub blend:Option<BlendMode>,
 pub do_masking:bool,pub symmetry:i32,pub tiles:Vec<ImagePaintTile>,pub firsttouch:bool}
/// brush_painter_2d_require_imbuf: float-ness change frees buffers and
/// forces recreate (lastdiameter=-1).
pub fn require_imbuf(cache:&mut BrushPainterCache,brush_type:ImageBrushType,
 has_tex:bool,has_mask_tex:bool,is_float:bool,is_data:bool,is_srgb:bool,invert:bool){
 if cache.is_float!=is_float{cache.ibuf=None;cache.tex_mask.clear();
  cache.tex_mask_old.clear();cache.lastdiameter=-1;}
 cache.is_float=is_float;cache.is_data=is_data;cache.is_srgb=is_srgb;
 cache.invert=invert;
 cache.is_texbrush=has_tex&&brush_type==ImageBrushType::Draw;
 cache.is_maskbrush=has_mask_tex;}
/// brush_imbuf_tex_co mapping: texco z=0.
pub fn brush_imbuf_tex_co(mapping:[f32;4],x:i32,y:i32)->[f32;3]{
 [mapping[0]+(mapping[2]-mapping[0])*x as f32,
  mapping[1]+(mapping[3]-mapping[1])*y as f32,0.0]}
pub fn tex_mapping_2d(start:[f32;2],size:[i32;2],mouse:[f32;2],diameter:f32,
 view_aligned:bool)->[f32;4]{if view_aligned{
  [2.0*(start[0]/size[0]as f32-0.5),2.0*(start[1]/size[1]as f32-0.5),0.0,0.0]}
 else{[mouse[0]-diameter*0.5+0.5,mouse[1]-diameter*0.5+0.5,0.0,0.0]}}
pub fn paint_2d_ibuf_tile_convert(x:&mut i32,y:&mut i32,size:[i32;2],paint_tile:i32){
 if paint_tile&PAINT_TILE_X!=0{*x=x.rem_euclid(size[0].max(1));}
 if paint_tile&PAINT_TILE_Y!=0{*y=y.rem_euclid(size[1].max(1));}}
pub fn set_region(r:&mut ImagePaintRegion,dx:i32,dy:i32,sx:i32,sy:i32,w:i32,h:i32){
 *r=ImagePaintRegion{destx:dx,desty:dy,srcx:sx,srcy:sy,width:w,height:h};}
/// Torus split: wrapped brush region splits into up to 4 regions.
pub fn torus_split_region(region:&mut[ImagePaintRegion;4],canvas:[i32;2],
 brush:[i32;2],paint_tile:i32)->usize{
 let base=region[0].clone();let mut tot=1usize;
 let wrap_x=paint_tile&PAINT_TILE_X!=0&&(base.destx<0||base.destx+brush[0]>canvas[0]);
 let wrap_y=paint_tile&PAINT_TILE_Y!=0&&(base.desty<0||base.desty+brush[1]>canvas[1]);
 if wrap_x&&tot<4{let mut r=base.clone();
  r.destx=if base.destx<0{base.destx+canvas[0]}else{base.destx-canvas[0]};
  region[tot]=r;tot+=1;}
 if wrap_y&&tot<4{let mut r=base.clone();
  r.desty=if base.desty<0{base.desty+canvas[1]}else{base.desty-canvas[1]};
  region[tot]=r;tot+=1;}
 if wrap_x&&wrap_y&&tot<4{let mut r=region[1].clone();
  r.desty=region[2].desty;region[tot]=r;tot+=1;}
 tot}
pub fn is_inside_tile(size:[i32;2],pos:[f32;2],brush:[f32;2])->bool{
 pos[0]+brush[0]>=0.0&&pos[1]+brush[1]>=0.0
  &&pos[0]-brush[0]<=size[0]as f32&&pos[1]-brush[1]<=size[1]as f32}
pub fn uv_to_coord(tile:&ImagePaintTile,uv:[f32;2])->[f32;2]{
 [(uv[0]-tile.uv_origin[0])*tile.size[0]as f32,
  (uv[1]-tile.uv_origin[1])*tile.size[1]as f32]}
pub fn blend_mix(dst:Rgba,src:Rgba)->Rgba{let a=src[3].clamp(0.0,1.0);
 [dst[0]*(1.0-a)+src[0],dst[1]*(1.0-a)+src[1],dst[2]*(1.0-a)+src[2],
  dst[3]*(1.0-a)+src[3]]}
/// paint_2d_op core: soften/smear/clone lift, torus regions, blend with
/// curve mask (u16 weights) scaled by mask_max. Smear with no movement
/// returns false (0 upstream).
pub fn paint_2d_op(canvas:&mut ImageBuf,brush_buf:&ImageBuf,curve_mask:&[u16],
 brush_type:ImageBrushType,lastpos:[f32;2],pos:[f32;2],paint_tile:i32,
 mask_max:f32)->bool{
 if brush_type==ImageBrushType::Smear&&lastpos==pos{return false;}
 let mut regions:[ImagePaintRegion;4]=Default::default();
 set_region(&mut regions[0],pos[0]as i32,pos[1]as i32,0,0,brush_buf.x,brush_buf.y);
 let tot=if paint_tile!=0{torus_split_region(&mut regions,[canvas.x,canvas.y],
  [brush_buf.x,brush_buf.y],paint_tile)}else{1};
 for r in &regions[..tot]{for y in 0..r.height{for x in 0..r.width{
  let mut dx=r.destx+x;let mut dy=r.desty+y;
  paint_2d_ibuf_tile_convert(&mut dx,&mut dy,[canvas.x,canvas.y],paint_tile);
  if dx<0||dy<0||dx>=canvas.x||dy>=canvas.y{continue;}
  let w=curve_mask.get((y*brush_buf.x+x)as usize).copied().unwrap_or(65535)as f32/65535.0;
  let mut src=brush_buf.get(r.srcx+x,r.srcy+y);src[3]*=w*mask_max;
  for k in 0..3{src[k]*=w*mask_max;}
  let dst=canvas.get(dx,dy);canvas.set(dx,dy,blend_mix(dst,src));}}}
 true}
/// Stroke: eraser forces EraseAlpha; first touch paints exactly once.
pub fn stroke_blend(brush_blend:BlendMode,eraser:bool)->BlendMode{
 if eraser{BlendMode::EraseAlpha}else{brush_blend}}
pub const PACKED_MULTILAYER_WARNING:&str="Packed MultiLayer files cannot be painted";
pub const CHANNELS_WARNING:&str="Image requires 4 color channels to paint";
/// Bucket fill: whole image when no mouse/br, else 8-neighbor flood fill
/// within threshold_sq = fill_threshold^2 * 3 of seed color.
pub fn bucket_fill(canvas:&mut ImageBuf,color:[f32;3],strength:f32,
 seed:Option<[i32;2]>,fill_threshold:f32){
 let fill=[color[0]*strength,color[1]*strength,color[2]*strength,strength];
 let Some([sx,sy])=seed else{
  for y in 0..canvas.y{for x in 0..canvas.x{
   let d=canvas.get(x,y);canvas.set(x,y,blend_mix(d,fill));}}return;};
 if sx<0||sy<0||sx>=canvas.x||sy>=canvas.y{return;}
 let threshold_sq=fill_threshold*fill_threshold*3.0;
 let seed_color=canvas.get(sx,sy);
 let mut touched=vec![false;(canvas.x*canvas.y).max(0)as usize];
 let mut stack=vec![(sx,sy)];touched[(sy*canvas.x+sx)as usize]=true;
 while let Some((x,y))=stack.pop(){
  let d=canvas.get(x,y);canvas.set(x,y,blend_mix(d,fill));
  for dy in -1..=1{for dx in -1..=1{if dx==0&&dy==0{continue;}
   let(nx,ny)=(x+dx,y+dy);
   if nx<0||ny<0||nx>=canvas.x||ny>=canvas.y{continue;}
   let idx=(ny*canvas.x+nx)as usize;if touched[idx]{continue;}
   let c=canvas.get(nx,ny);
   let dist=(0..3).map(|k|(c[k]-seed_color[k]).powi(2)).sum::<f32>();
   if dist<=threshold_sq{touched[idx]=true;stack.push((nx,ny));}}}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum GradientMode{Linear,Radial}
pub fn gradient_factor(mode:GradientMode,p:[f32;2],tangent:[f32;2])->f32{
 let len_sq=tangent[0]*tangent[0]+tangent[1]*tangent[1];
 match mode{GradientMode::Linear=>(p[0]*tangent[0]+p[1]*tangent[1])/len_sq,
  GradientMode::Radial=>(p[0]*p[0]+p[1]*p[1]).sqrt()/len_sq.sqrt()}}
pub fn gradient_fill(canvas:&mut ImageBuf,init:[f32;2],final_pos:[f32;2],
 mode:GradientMode,brush_alpha:f32,colorband:impl Fn(f32)->Rgba){
 let tangent=[final_pos[0]-init[0],final_pos[1]-init[1]];
 for y in 0..canvas.y{for x in 0..canvas.x{
  let f=gradient_factor(mode,[x as f32-init[0],y as f32-init[1]],tangent);
  let mut c=colorband(f);for k in 0..3{c[k]*=c[3];}c[3]*=brush_alpha;
  let d=canvas.get(x,y);canvas.set(x,y,blend_mix(d,c));}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn require_imbuf_forces_recreate(){let mut c=BrushPainterCache{lastdiameter:10,..Default::default()};
  require_imbuf(&mut c,ImageBrushType::Draw,true,false,true,false,false,false);
  assert_eq!(c.lastdiameter,-1);assert!(c.is_texbrush);}
 #[test]fn smear_no_move(){let mut canvas=ImageBuf::new(4,4,true);
  let brush=ImageBuf::new(2,2,true);
  assert!(!paint_2d_op(&mut canvas,&brush,&[],ImageBrushType::Smear,[1.0,1.0],[1.0,1.0],0,1.0));}
 #[test]fn bucket_flood(){let mut canvas=ImageBuf::new(3,1,true);
  canvas.set(0,0,[1.0,0.0,0.0,1.0]);canvas.set(1,0,[1.0,0.0,0.0,1.0]);
  canvas.set(2,0,[0.0,0.0,1.0,1.0]);
  bucket_fill(&mut canvas,[0.0,1.0,0.0],1.0,Some([0,0]),0.1);
  assert!(canvas.get(1,0)[1]>0.9);assert_eq!(canvas.get(2,0),[0.0,0.0,1.0,1.0]);}
 #[test]fn gradient_linear(){assert!((gradient_factor(GradientMode::Linear,[5.0,0.0],[10.0,0.0])-0.5).abs()<1e-6);
  assert!((gradient_factor(GradientMode::Radial,[3.0,4.0],[10.0,0.0])-0.5).abs()<1e-6);}
 #[test]fn torus_wrap(){let mut r:[ImagePaintRegion;4]=Default::default();
  set_region(&mut r[0],-1,0,0,0,4,4);
  assert_eq!(torus_split_region(&mut r,[8,8],[4,4],PAINT_TILE_X),2);}}
