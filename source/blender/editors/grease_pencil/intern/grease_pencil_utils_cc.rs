//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_utils.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_utils.cc";
pub const ORIGINAL_LINES: u32 = 2329;
pub const STATUS: &str = "written-partial: viewport depth cache, surface projection raycast and depsgraph object lookup recorded as actions; placement math over stand-in frames/layers";

#[derive(Clone,Copy,Debug,PartialEq)]pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-9{self.scale(1.0/l)}else{Self::ZERO}}
 pub fn distance(self,o:Self)->f32{self.sub(o).length()}}
#[derive(Clone,Copy,Debug)]pub struct Mat4{pub m:[[f32;4];4]}
impl Mat4{pub fn identity()->Self{Self{m:[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]}}
 pub fn translation(t:Vec3)->Self{let mut r=Self::identity();r.m[3]=[t.x,t.y,t.z,1.0];r}
 pub fn transform_point(&self,p:Vec3)->Vec3{Vec3::new(
   p.x*self.m[0][0]+p.y*self.m[1][0]+p.z*self.m[2][0]+self.m[3][0],
   p.x*self.m[0][1]+p.y*self.m[1][1]+p.z*self.m[2][1]+self.m[3][1],
   p.x*self.m[0][2]+p.y*self.m[1][2]+p.z*self.m[2][2]+self.m[3][2])}
 pub fn transform_direction(&self,p:Vec3)->Vec3{Vec3::new(
   p.x*self.m[0][0]+p.y*self.m[1][0]+p.z*self.m[2][0],
   p.x*self.m[0][1]+p.y*self.m[1][1]+p.z*self.m[2][1],
   p.x*self.m[0][2]+p.y*self.m[1][2]+p.z*self.m[2][2])}
 pub fn inverted_translation(&self)->Self{let mut r=Self::identity();r.m[3]=[-self.m[3][0],-self.m[3][1],-self.m[3][2],1.0];r}}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum StrokeVisibilityStatus{Visible,Hidden,Locked,MaterialHidden,MaterialLocked}
#[derive(Clone,Debug)]pub struct Frame{pub frame_number:i32,pub drawing_index:usize,pub selected:bool,pub duration:i32}
#[derive(Clone,Debug)]pub struct Layer{pub name:String,pub frames:Vec<Frame>,pub hidden:bool,pub locked:bool,pub opacity:f32,pub parent_group:Option<usize>}
impl Layer{
 pub fn frame_at(&self,frame:i32)->Option<&Frame>{self.frames.iter().filter(|f|f.frame_number<=frame).max_by_key(|f|f.frame_number)}
 pub fn has_frame_at(&self,frame:i32)->bool{self.frames.iter().any(|f|f.frame_number==frame)}}
#[derive(Clone,Debug,Default)]
pub struct GreasePencil{pub layers:Vec<Layer>,pub active_layer:Option<usize>,pub materials:Vec<Material>}
#[derive(Clone,Debug)]pub struct Material{pub name:String,pub hidden:bool,pub locked:bool,pub stroke_color:[f32;4],pub fill_color:[f32;4]}
#[derive(Clone,Copy,Debug,PartialEq)]pub enum PlacementMode{Origin,Cursor,Surface,Stroke,View}
#[derive(Clone,Debug)]
pub struct DrawingPlacement{pub mode:PlacementMode,pub origin:Vec3,pub normal:Vec3,pub matrix:Mat4,pub offset:f32,pub use_project_to_surface:bool,pub use_project_to_stroke:bool}
impl DrawingPlacement{
 pub fn new(mode:PlacementMode,origin:Vec3)->Self{Self{mode,origin,normal:Vec3::new(0.0,0.0,1.0),matrix:Mat4::translation(origin),offset:0.0,
   use_project_to_surface:mode==PlacementMode::Surface,use_project_to_stroke:mode==PlacementMode::Stroke}}
 pub fn use_project_to_surface(&self)->bool{self.use_project_to_surface}
 pub fn use_project_to_stroke(&self)->bool{self.use_project_to_stroke}
 /// Project a view ray onto placement plane (origin, normal).
 pub fn project(&self,ray_origin:Vec3,ray_dir:Vec3)->Option<Vec3>{
  let den=ray_dir.dot(self.normal);if den.abs()<1e-9{return None;}
  let t=self.origin.sub(ray_origin).dot(self.normal)/den;if t<0.0{return None;}
  Some(ray_origin.add(ray_dir.scale(t)).add(self.normal.scale(self.offset)))}
 pub fn project_with_shift(&self,ray_origin:Vec3,ray_dir:Vec3,shift:Vec3)->Option<Vec3>{self.project(ray_origin.add(shift),ray_dir)}
 pub fn place(&self,local:Vec3)->Vec3{self.matrix.transform_point(local)}
 pub fn reproject(&self,world:Vec3)->Vec3{self.matrix.inverted_translation().transform_point(world)}
 pub fn project_depth(&self,depth:f32,ray_origin:Vec3,ray_dir:Vec3)->Vec3{ray_origin.add(ray_dir.normalized().scale(depth))}
 pub fn get_depth(&self,point:Vec3,view_origin:Vec3)->f32{point.distance(view_origin)}
 pub fn try_project_depth(&self,depth:Option<f32>,ray_origin:Vec3,ray_dir:Vec3)->Option<Vec3>{depth.map(|d|self.project_depth(d,ray_origin,ray_dir))}}
#[derive(Clone,Debug,Default)]pub struct DepthCache{pub depths:Vec<f32>,pub width:usize,pub height:usize}
impl DepthCache{
 pub fn cache_viewport_depths(&mut self,width:usize,height:usize,depths:Vec<f32>)->Vec<Action>{
  self.width=width;self.height=height;self.depths=depths;vec![Action::ReadViewportDepth]}
 pub fn get_depth(&self,x:usize,y:usize)->Option<f32>{if x<self.width&&y<self.height{self.depths.get(y*self.width+x).copied()}else{None}}
 pub fn nearest_depth(&self,x:usize,y:usize,radius:usize)->Option<f32>{
  let mut best:Option<f32>=None;
  for yy in y.saturating_sub(radius)..=(y+radius).min(self.height.saturating_sub(1)){
   for xx in x.saturating_sub(radius)..=(x+radius).min(self.width.saturating_sub(1)){
    if let Some(d)=self.get_depth(xx,yy){if d>0.0&&d<1.0{best=Some(best.map_or(d,|b|b.min(d)));}}}}
  best}}
#[derive(Clone,Debug,PartialEq)]pub enum Action{ReadViewportDepth,RaycastSurface,TagDepsgraph,Notifier(&'static str)}
pub fn get_frame_falloff(frame:i32,active:i32,falloff_frames:i32)->f32{
 if falloff_frames<=0{return if frame==active{1.0}else{0.0};}
 let d=(frame-active).abs()as f32;let f=falloff_frames as f32;
 if d>=f{0.0}else{1.0-d/f}}
pub fn get_selected_frame_number_bounds(layer:&Layer)->Option<(i32,i32)>{
 let sel:Vec<i32>=layer.frames.iter().filter(|f|f.selected).map(|f|f.frame_number).collect();
 match (sel.iter().min(),sel.iter().max()){(Some(&a),Some(&b))=>Some((a,b)),_=>None}}
pub fn get_active_frame_for_falloff(layer:&Layer,current:i32)->Option<i32>{layer.frame_at(current).map(|f|f.frame_number)}
pub fn get_frame_id(layer:&Layer,frame:i32)->Option<usize>{layer.frames.iter().position(|f|f.frame_number==frame)}
#[derive(Clone,Debug)]pub struct EditableDrawing{pub layer:usize,pub frame:i32,pub drawing_index:usize,pub falloff:f32}
pub fn get_editable_frames_for_layer(layer:&Layer,current:i32,multiframe:bool)->Vec<Frame>{
 if multiframe{layer.frames.iter().filter(|f|f.selected).cloned().collect()}
 else{layer.frame_at(current).cloned().into_iter().collect()}}
pub fn retrieve_editable_drawings(gp:&GreasePencil,current:i32,multiframe:bool)->Vec<EditableDrawing>{
 let mut out=Vec::new();for (li,l) in gp.layers.iter().enumerate(){if l.hidden||l.locked{continue;}
  for f in get_editable_frames_for_layer(l,current,multiframe){out.push(EditableDrawing{layer:li,frame:f.frame_number,drawing_index:f.drawing_index,falloff:1.0});}}out}
pub fn retrieve_editable_drawings_with_falloff(gp:&GreasePencil,current:i32,falloff_frames:i32)->Vec<EditableDrawing>{
 let mut out=Vec::new();for (li,l) in gp.layers.iter().enumerate(){if l.hidden||l.locked{continue;}
  for f in &l.frames{let w=get_frame_falloff(f.frame_number,current,falloff_frames);
   if w>0.0{out.push(EditableDrawing{layer:li,frame:f.frame_number,drawing_index:f.drawing_index,falloff:w});}}}out}
pub fn retrieve_editable_drawings_grouped_per_frame(gp:&GreasePencil,current:i32,multiframe:bool)->Vec<(i32,Vec<EditableDrawing>)>{
 let mut groups:Vec<(i32,Vec<EditableDrawing>)>=Vec::new();
 for d in retrieve_editable_drawings(gp,current,multiframe){
  if let Some(g)=groups.iter_mut().find(|g|g.0==d.frame){g.1.push(d);}else{groups.push((d.frame,vec![d]));}}
 groups.sort_by_key(|g|g.0);groups}
pub fn retrieve_editable_drawings_from_layer(gp:&GreasePencil,layer:usize,current:i32,multiframe:bool)->Vec<EditableDrawing>{
 retrieve_editable_drawings(gp,current,multiframe).into_iter().filter(|d|d.layer==layer).collect()}
pub fn retrieve_editable_drawings_from_layer_with_falloff(gp:&GreasePencil,layer:usize,current:i32,falloff:i32)->Vec<EditableDrawing>{
 retrieve_editable_drawings_with_falloff(gp,current,falloff).into_iter().filter(|d|d.layer==layer).collect()}
pub fn retrieve_visible_drawings(gp:&GreasePencil,current:i32)->Vec<EditableDrawing>{
 let mut out=Vec::new();for (li,l) in gp.layers.iter().enumerate(){if l.hidden{continue;}
  if let Some(f)=l.frame_at(current){out.push(EditableDrawing{layer:li,frame:f.frame_number,drawing_index:f.drawing_index,falloff:l.opacity});}}out}
pub fn get_locked_material_indices(gp:&GreasePencil)->Vec<usize>{gp.materials.iter().enumerate().filter(|(_,m)|m.locked).map(|(i,_)|i).collect()}
pub fn get_hidden_material_indices(gp:&GreasePencil)->Vec<usize>{gp.materials.iter().enumerate().filter(|(_,m)|m.hidden).map(|(i,_)|i).collect()}
#[derive(Clone,Debug)]pub struct StrokeInfo{pub layer:usize,pub material:usize,pub is_fill:bool,pub is_bezier:bool,pub selected:bool,pub points:usize,pub has_handles:bool}
pub fn stroke_visibility(gp:&GreasePencil,s:&StrokeInfo)->StrokeVisibilityStatus{
 if gp.layers.get(s.layer).map_or(true,|l|l.hidden){return StrokeVisibilityStatus::Hidden;}
 if gp.layers[s.layer].locked{return StrokeVisibilityStatus::Locked;}
 if let Some(m)=gp.materials.get(s.material){if m.hidden{return StrokeVisibilityStatus::MaterialHidden;}if m.locked{return StrokeVisibilityStatus::MaterialLocked;}}
 StrokeVisibilityStatus::Visible}
pub fn retrieve_editable_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 strokes.iter().enumerate().filter(|(_,s)|stroke_visibility(gp,s)==StrokeVisibilityStatus::Visible).map(|(i,_)|i).collect()}
pub fn retrieve_editable_fill_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_editable_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].is_fill).collect()}
pub fn retrieve_editable_strokes_by_material(gp:&GreasePencil,strokes:&[StrokeInfo],material:usize)->Vec<usize>{
 retrieve_editable_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].material==material).collect()}
pub fn retrieve_visible_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 strokes.iter().enumerate().filter(|(_,s)|!matches!(stroke_visibility(gp,s),StrokeVisibilityStatus::Hidden|StrokeVisibilityStatus::MaterialHidden)).map(|(i,_)|i).collect()}
pub fn retrieve_visible_bezier_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_visible_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].is_bezier).collect()}
pub fn retrieve_visible_fills(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_visible_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].is_fill).collect()}
pub fn retrieve_editable_and_selected_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_editable_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].selected).collect()}
pub fn retrieve_editable_and_selected_fill_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_editable_and_selected_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].is_fill).collect()}
/// Point indices (global) for given strokes.
pub fn retrieve_editable_points(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 let mut offsets=vec![0];for s in strokes{offsets.push(offsets.last().unwrap()+s.points);}
 retrieve_editable_strokes(gp,strokes).into_iter().flat_map(|i|offsets[i]..offsets[i+1]).collect()}
pub fn retrieve_visible_points(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 let mut offsets=vec![0];for s in strokes{offsets.push(offsets.last().unwrap()+s.points);}
 retrieve_visible_strokes(gp,strokes).into_iter().flat_map(|i|offsets[i]..offsets[i+1]).collect()}
pub fn retrieve_visible_bezier_points(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 let mut offsets=vec![0];for s in strokes{offsets.push(offsets.last().unwrap()+s.points);}
 retrieve_visible_bezier_strokes(gp,strokes).into_iter().flat_map(|i|offsets[i]..offsets[i+1]).collect()}
pub fn retrieve_visible_bezier_handle_strokes(gp:&GreasePencil,strokes:&[StrokeInfo])->Vec<usize>{
 retrieve_visible_bezier_strokes(gp,strokes).into_iter().filter(|&i|strokes[i].has_handles).collect()}
pub fn view3d_handle_type_or_default(handle_type:Option<&str>)->&str{handle_type.unwrap_or("AUTO")}
pub fn has_editable_layer(gp:&GreasePencil)->bool{gp.layers.iter().any(|l|!l.hidden&&!l.locked)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum TopologyChange{None,Points,Curves,Both}
pub fn compute_topology_change(old_points:usize,new_points:usize,old_curves:usize,new_curves:usize)->TopologyChange{
 match (old_points!=new_points,old_curves!=new_curves){(false,false)=>TopologyChange::None,(true,false)=>TopologyChange::Points,(false,true)=>TopologyChange::Curves,(true,true)=>TopologyChange::Both}}
pub fn pixel_radius_to_world_space_radius(pixel_radius:f32,depth:f32,fov_y:f32,viewport_height:f32)->f32{
 if viewport_height<=0.0{return 0.0;}2.0*depth*(fov_y*0.5).tan()*pixel_radius/viewport_height}
#[cfg(test)]mod tests{use super::*;
 #[test]fn falloff_and_retrieve(){assert_eq!(get_frame_falloff(10,10,5),1.0);assert!((get_frame_falloff(12,10,4)-0.5).abs()<1e-6);
  let gp=GreasePencil{layers:vec![Layer{name:"L".into(),frames:vec![Frame{frame_number:1,drawing_index:0,selected:true,duration:1}],hidden:false,locked:false,opacity:1.0,parent_group:None}],active_layer:Some(0),materials:vec![]};
  assert_eq!(retrieve_editable_drawings(&gp,5,false).len(),1);}
 #[test]fn placement_project(){let p=DrawingPlacement::new(PlacementMode::Origin,Vec3::ZERO);
  assert_eq!(p.project(Vec3::new(1.0,2.0,5.0),Vec3::new(0.0,0.0,-1.0)),Some(Vec3::new(1.0,2.0,0.0)));}}
