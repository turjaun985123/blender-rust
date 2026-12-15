//! Mesh paint cursor: radius projection, overlays, symmetry/tiling previews.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_cursor.cc";
pub const ORIGINAL_LINES: u32 = 863;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing emitted as draw-command stand-ins; view projection/raycast as inputs";

pub type Vec3=[f32;3];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}

pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum SculptBrushType{Grab,MultiplaneScrape,Cloth,Pose,Boundary,Layer,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ClothFalloff{Plane,Radial}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ClothArea{Global,Local}
/// Tangent offset point for brush_radius_project: non-ortho view vector
/// (component < 0.1 bumped by 1), ortho = normalize(cross(nonortho, view)).
pub fn brush_tangent_point(view:Vec3,radius:f32,location:Vec3)->Vec3{
 let mut nonortho=view;
 if view[0].abs()<0.1{nonortho[0]=view[0]+1.0;}
 else if view[1].abs()<0.1{nonortho[1]=view[1]+1.0;}
 else{nonortho[2]=view[2]+1.0;}
 add(location,scale(normalize(cross(nonortho,view)),radius))}
/// Projected pixel radius; 0 when projection fails (assert upstream).
pub fn brush_radius_project(view:Vec3,radius:f32,location:Vec3,
 project:impl Fn(Vec3)->Option<[f32;2]>)->i32{
 let offset=brush_tangent_point(view,radius,location);
 match(project(location),project(offset)){
  (Some(p1),Some(p2))=>{let d=[p1[0]-p2[0],p1[1]-p2[1]];(d[0]*d[0]+d[1]*d[1]).sqrt()as i32}
  _=>0}}
#[derive(Clone,Debug,Default)]
pub struct CursorContext{pub is_cursor_over_mesh:bool,pub pixel_radius:i32,
 pub location:Vec3,pub scene_space_location:Vec3,pub normal:Vec3,
 pub outline_col:Vec3,pub outline_alpha:f32,pub radius:f32}
pub fn pixel_radius_update(ctx:&mut CursorContext,projected:i32,brush_radius:i32,scene_loc:Vec3){
 if ctx.is_cursor_over_mesh{ctx.pixel_radius=projected;
  if ctx.pixel_radius==0{ctx.pixel_radius=brush_radius;}
  ctx.scene_space_location=scene_loc;}
 else{ctx.pixel_radius=brush_radius;}}
/// brush_unprojected_size_update: returns new unprojected size (diameter)
/// or None when locked size. Anchored stroke defaults projected radius 8.
pub fn brush_unprojected_size_update(locked_size:bool,draw_anchored:bool,anchored_size:f32,
 anchored_stroke:bool,brush_radius:f32,object_space_radius:f32,
 stroke_active:bool,use_size_pressure:bool,size_pressure:f32)->Option<f32>{
 if locked_size{return None;}
 let _projected=if draw_anchored{anchored_size}else if anchored_stroke{8.0}else{brush_radius};
 let mut unprojected=object_space_radius;
 if stroke_active&&use_size_pressure{unprojected*=size_pressure;}
 Some(unprojected*2.0)}
#[derive(Clone,Debug,PartialEq)]
pub enum DrawCmd{LineWidth(f32),Color([f32;4]),Circle{loc:Vec3,radius:f32,alpha:f32},
 Square{loc:Vec3,radius:f32,roundness:f32,tip_scale_x:f32,alpha:f32},
 Lines(Vec<Vec3>),Point{loc:Vec3,alpha:f32}}
pub fn inactive_cursor_draw(has_cube_tip:bool,tip_roundness:f32,tip_scale_x:f32,
 brush_alpha:f32,outline_col:Vec3,outline_alpha:f32,loc:Vec3,radius:f32)->Vec<DrawCmd>{
 let roundness=if has_cube_tip{tip_roundness}else{1.0};
 let sx=if has_cube_tip{tip_scale_x}else{1.0};
 let alpha=brush_alpha.clamp(0.0,1.0);let _=alpha;
 vec![DrawCmd::LineWidth(1.0),
  DrawCmd::Color([outline_col[0],outline_col[1],outline_col[2],outline_alpha*0.8]),
  DrawCmd::Square{loc,radius,roundness,tip_scale_x:sx,alpha:outline_alpha*0.8},
  DrawCmd::Color([outline_col[0],outline_col[1],outline_col[2],outline_alpha*0.35]),
  DrawCmd::Circle{loc,radius,alpha:outline_alpha*0.35}]}
pub fn main_inactive_cursor_draw(has_cube_tip:bool,tip_roundness:f32,tip_scale_x:f32,
 brush_alpha:f32,outline_col:Vec3,outline_alpha:f32,loc:Vec3,radius:f32)->Vec<DrawCmd>{
 let roundness=if has_cube_tip{tip_roundness}else{1.0};
 let sx=if has_cube_tip{tip_scale_x}else{1.0};
 let _=brush_alpha.clamp(0.0,1.0);
 vec![DrawCmd::LineWidth(2.0),
  DrawCmd::Square{loc,radius,roundness,tip_scale_x:sx,alpha:outline_alpha},
  DrawCmd::LineWidth(1.0),
  DrawCmd::Color([outline_col[0],outline_col[1],outline_col[2],outline_alpha*0.5]),
  DrawCmd::Circle{loc,radius,alpha:outline_alpha*0.5}]}
/// Active-cursor special previews per brush type.
pub fn active_preview(brush:SculptBrushType,cloth_falloff:ClothFalloff,cloth_area:ClothArea,
 cloth_sim_limit:f32,radius:f32,loc:Vec3)->Vec<DrawCmd>{match brush{
 SculptBrushType::Cloth if cloth_falloff==ClothFalloff::Radial&&cloth_area==ClothArea::Local=>
  vec![DrawCmd::Color([1.0,0.2,0.2,0.8]),DrawCmd::LineWidth(2.0),
   DrawCmd::Circle{loc,radius:radius*(1.0+cloth_sim_limit),alpha:0.8}],
 SculptBrushType::Grab|SculptBrushType::MultiplaneScrape=>
  vec![DrawCmd::Circle{loc,radius,alpha:1.0}],
 _=>Vec::new()}}
pub fn geometry_preview_lines(grab_active_vertex:bool,is_mesh:bool,deform_active:bool,
 preview_verts:&[usize],positions:&[Vec3])->Vec<DrawCmd>{
 if !grab_active_vertex||!is_mesh||!deform_active||preview_verts.is_empty(){return Vec::new();}
 vec![DrawCmd::Color([1.0,1.0,1.0,0.6]),DrawCmd::LineWidth(1.0),
  DrawCmd::Lines(preview_verts.iter().map(|v|positions[*v]).collect())]}
pub fn symmetry_flip(mut p:Vec3,symm:u32)->Vec3{for a in 0..3{if symm&(1<<a)!=0{p[a]=-p[a];}}p}
/// point_with_symmetry_draw positions: every valid mirror pass.
pub fn symmetry_points(true_location:Vec3,symm:u32)->Vec<Vec3>{
 (0..=symm).filter(|i|i&!symm==0).map(|i|symmetry_flip(true_location,i)).collect()}
/// tiling_preview_draw offsets (tile flags consecutive from PAINT_TILE_X).
pub fn tiling_offsets(symmetry_flags:u32,tile_x_flag:u32,step:[f32;3],
 bb_min:Vec3,bb_max:Vec3,org:Vec3,radius:f32)->Vec<Vec3>{
 let mut start=[0i32;3];let mut end=[0i32;3];
 for dim in 0..3{if symmetry_flags&(tile_x_flag<<dim)!=0&&step[dim]>0.0{
  start[dim]=((bb_min[dim]-org[dim]-radius)/step[dim])as i32;
  end[dim]=((bb_max[dim]-org[dim]+radius)/step[dim])as i32;}}
 let mut out=Vec::new();
 for x in start[0]..=end[0]{for y in start[1]..=end[1]{for z in start[2]..=end[2]{
  out.push([x as f32*step[0],y as f32*step[1],z as f32*step[2]]);}}}
 out}
pub fn layer_height_preview(loc:Vec3,height:f32,outline_col:Vec3,alpha:f32)->Vec<DrawCmd>{
 vec![DrawCmd::Color([outline_col[0],outline_col[1],outline_col[2],alpha*0.5]),
  DrawCmd::Lines(vec![loc,add(loc,[0.0,0.0,height])])]}
pub fn pose_segments(segments:&[(Vec3,Vec3)])->Vec<DrawCmd>{
 let mut v=vec![DrawCmd::Color([1.0,1.0,1.0,0.8]),DrawCmd::LineWidth(2.0)];
 for(a,b)in segments{v.push(DrawCmd::Lines(vec![*a,*b]));}v}
pub fn boundary_pivot(loc:Vec3)->Vec<DrawCmd>{
 vec![DrawCmd::Color([1.0,1.0,1.0,0.8]),DrawCmd::LineWidth(2.0),DrawCmd::Point{loc,alpha:0.8}]}
/// Screen-space point only when projected z <= 1.
pub fn screen_space_point(projected:Vec3)->Option<DrawCmd>{
 if projected[2]<=1.0{Some(DrawCmd::Point{loc:projected,alpha:1.0})}else{None}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn tangent_offset(){let p=brush_tangent_point([0.0,0.0,1.0],2.0,[0.0;3]);
  assert!((length(p)-2.0).abs()<1e-5);}
 #[test]fn radius_project(){let r=brush_radius_project([0.0,0.0,1.0],1.0,[0.0;3],|p|Some([p[0]*10.0,p[1]*10.0]));
  assert_eq!(r,10);assert_eq!(brush_radius_project([0.0,0.0,1.0],1.0,[0.0;3],|_|None),0);}
 #[test]fn unprojected(){assert_eq!(brush_unprojected_size_update(true,false,0.0,false,10.0,1.0,false,false,1.0),None);
  assert_eq!(brush_unprojected_size_update(false,false,0.0,true,10.0,2.0,true,true,0.5),Some(2.0));}
 #[test]fn symmetry_pts(){assert_eq!(symmetry_points([1.0,2.0,3.0],1).len(),2);
  assert_eq!(symmetry_points([1.0,2.0,3.0],7).len(),8);}
 #[test]fn cloth_preview(){let v=active_preview(SculptBrushType::Cloth,ClothFalloff::Radial,ClothArea::Local,0.5,2.0,[0.0;3]);
  assert!(matches!(v[2],DrawCmd::Circle{radius:3.0,..}));}}
