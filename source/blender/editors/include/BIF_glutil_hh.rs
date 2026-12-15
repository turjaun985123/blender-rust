//! Rust conversion of `source/blender/editors/include/BIF_glutil.hh` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/include/BIF_glutil.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: GPU shader/texture execution recorded as draw actions; quad geometry and border-corner layout computed over stand-ins";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct Rcti{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Rcti{pub fn width(&self)->i32{self.xmax-self.xmin}pub fn height(&self)->i32{self.ymax-self.ymin}}
#[derive(Clone,Debug,Default)]pub struct ColorManagedViewSettings{pub view_transform:String,pub look:String,pub exposure:f32,pub gamma:f32}
#[derive(Clone,Debug,Default)]pub struct ColorManagedDisplaySettings{pub display_device:String}
#[derive(Clone,Debug)]pub struct ImBuf{pub width:i32,pub height:i32,pub channels:i32,pub rect_float:bool}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum GpuBuiltinShader{ImageColor,ImageColorSceneLinear,ImageShuffledColor}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum TextureFormat{Rgba8,Rgba16f,Rgba32f,Depth32f}
#[derive(Clone,Debug,PartialEq)]
pub enum DrawAction{
 BindShader(GpuBuiltinShader),UploadTexture{width:i32,height:i32,format:TextureFormat,use_filter:bool},
 SetUniformColor([f32;4]),DrawQuad{positions:[[f32;2];4],texcoords:[[f32;2];4]},
 DrawBorderCorners{segments:Vec<([f32;2],[f32;2])>},ApplyDisplayTransform{view:String,display:String}}
#[derive(Clone,Debug)]
pub struct PixelBitmapDrawer{pub shader:Option<GpuBuiltinShader>,pub pos_attr:u32,pub texco_attr:u32,pub caller_shader:bool}
impl PixelBitmapDrawer{
 pub fn new_builtin(shader:GpuBuiltinShader)->Self{let mut d=Self{shader:Some(shader),pos_attr:0,texco_attr:1,caller_shader:false};d.init_vertex_attributes();d}
 pub fn new_caller_shader()->Self{let mut d=Self{shader:None,pos_attr:0,texco_attr:1,caller_shader:true};d.init_vertex_attributes();d}
 pub fn shader_get(&self)->Option<GpuBuiltinShader>{self.shader}
 fn init_vertex_attributes(&mut self){self.pos_attr=0;self.texco_attr=1;}
 #[allow(clippy::too_many_arguments)]
 pub fn draw(&self,x:f32,y:f32,img_w:i32,img_h:i32,format:TextureFormat,use_filter:bool,has_rect:bool,scale_x:f32,scale_y:f32,color:Option<[f32;4]>)->Vec<DrawAction>{
  if !has_rect||img_w<=0||img_h<=0{return vec![];}
  let w=img_w as f32*scale_x;let h=img_h as f32*scale_y;
  let mut actions=Vec::new();
  if let Some(s)=self.shader{actions.push(DrawAction::BindShader(s));}
  actions.push(DrawAction::UploadTexture{width:img_w,height:img_h,format,use_filter});
  actions.push(DrawAction::SetUniformColor(color.unwrap_or([1.0,1.0,1.0,1.0])));
  actions.push(DrawAction::DrawQuad{
    positions:[[x,y],[x+w,y],[x+w,y+h],[x,y+h]],
    texcoords:[[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]]});
  actions}}
pub fn ed_draw_imbuf(ibuf:Option<&ImBuf>,x:f32,y:f32,use_filter:bool,view:Option<&ColorManagedViewSettings>,display:Option<&ColorManagedDisplaySettings>,zoom_x:f32,zoom_y:f32)->Vec<DrawAction>{
 let Some(ibuf)=ibuf else{return vec![]};
 let drawer=PixelBitmapDrawer::new_builtin(GpuBuiltinShader::ImageColorSceneLinear);
 let format=if ibuf.rect_float{TextureFormat::Rgba32f}else{TextureFormat::Rgba8};
 let mut actions=vec![DrawAction::ApplyDisplayTransform{
   view:view.map(|v|v.view_transform.clone()).unwrap_or_default(),
   display:display.map(|d|d.display_device.clone()).unwrap_or_default()}];
 actions.extend(drawer.draw(x,y,ibuf.width,ibuf.height,format,use_filter,true,zoom_x,zoom_y,None));
 actions}
pub fn ed_draw_imbuf_ctx(has_context:bool,ibuf:Option<&ImBuf>,x:f32,y:f32,use_filter:bool,zoom_x:f32,zoom_y:f32)->Vec<DrawAction>{
 if !has_context{return vec![];}
 ed_draw_imbuf(ibuf,x,y,use_filter,Some(&ColorManagedViewSettings::default()),Some(&ColorManagedDisplaySettings::default()),zoom_x,zoom_y)}
/// Corner bracket segments (L shapes) scaled by zoom, user-pref length factor.
pub fn imm_draw_border_corners(_pos:u32,border:&Rcti,zoomx:f32,zoomy:f32)->Vec<DrawAction>{
 let len_x=(border.width()as f32*0.25).min(20.0*zoomx.max(0.01));
 let len_y=(border.height()as f32*0.25).min(20.0*zoomy.max(0.01));
 let (x0,x1,y0,y1)=(border.xmin as f32,border.xmax as f32,border.ymin as f32,border.ymax as f32);
 let corners=[(x0,y0,1.0,1.0),(x1,y0,-1.0,1.0),(x1,y1,-1.0,-1.0),(x0,y1,1.0,-1.0)];
 let mut segments=Vec::new();
 for (cx,cy,sx,sy) in corners{
  segments.push(([cx,cy],[cx+sx*len_x,cy]));
  segments.push(([cx,cy],[cx,cy+sy*len_y]));}
 vec![DrawAction::DrawBorderCorners{segments}]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn quad_and_corners(){let d=PixelBitmapDrawer::new_builtin(GpuBuiltinShader::ImageColor);
  let a=d.draw(10.0,20.0,100,50,TextureFormat::Rgba8,true,true,2.0,2.0,None);
  assert!(matches!(a.last(),Some(DrawAction::DrawQuad{positions,..})if positions[2]==[210.0,120.0]));
  let c=imm_draw_border_corners(0,&Rcti{xmin:0,xmax:100,ymin:0,ymax:100},1.0,1.0);
  assert!(matches!(&c[0],DrawAction::DrawBorderCorners{segments}if segments.len()==8));}}
