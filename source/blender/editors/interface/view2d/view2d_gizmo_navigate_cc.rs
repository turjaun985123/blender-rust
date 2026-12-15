//! View2D navigate gizmo group definition and layout.
//! Stand-ins replace DNA/WM/GPU types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/view2d/view2d_gizmo_navigate.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written-partial: WM gizmo/button drawing and operator invocation";

pub const GIZMO_SIZE:f32=80.0;
pub const GIZMO_MINI_FAC:f32=0.35;
pub const GIZMO_MINI_OFFSET_FAC:f32=0.38;
pub const GZ_INDEX_MOVE:usize=0;
pub const GZ_INDEX_ZOOM:usize=1;
pub const GZ_INDEX_TOTAL:usize=2;
pub const DRAW_SHOW_OUTLINE:u32=1<<0;
pub const DRAW_SHOW_BACKDROP:u32=1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SpaceType{Image,Clip,Sequence,Node,Other}
#[derive(Clone,Copy,Debug)] pub struct NavigateGizmoInfo{pub opname:&'static str,pub icon:&'static str}
pub const PARAMS_IMAGE:[NavigateGizmoInfo;GZ_INDEX_TOTAL]=[
 NavigateGizmoInfo{opname:"IMAGE_OT_view_pan",icon:"VIEW_PAN"},
 NavigateGizmoInfo{opname:"IMAGE_OT_view_zoom",icon:"VIEW_ZOOM"}];
pub const PARAMS_CLIP:[NavigateGizmoInfo;GZ_INDEX_TOTAL]=[
 NavigateGizmoInfo{opname:"CLIP_OT_view_pan",icon:"VIEW_PAN"},
 NavigateGizmoInfo{opname:"CLIP_OT_view_zoom",icon:"VIEW_ZOOM"}];
pub const PARAMS_VIEW2D:[NavigateGizmoInfo;GZ_INDEX_TOTAL]=[
 NavigateGizmoInfo{opname:"VIEW2D_OT_pan",icon:"VIEW_PAN"},
 NavigateGizmoInfo{opname:"VIEW2D_OT_zoom",icon:"VIEW_ZOOM"}];
pub fn navigate_params_from_space_type(space:SpaceType)->&'static [NavigateGizmoInfo;GZ_INDEX_TOTAL]{
 match space{SpaceType::Image=>&PARAMS_IMAGE,SpaceType::Clip=>&PARAMS_CLIP,_=>&PARAMS_VIEW2D}}
#[derive(Clone,Copy,Debug,Default)] pub struct SpaceFlags{pub show_gizmo:bool,pub show_navigate:bool,pub has_region:bool}
pub fn widgetgroup_navigate_poll(space:SpaceType,flags:SpaceFlags)->bool{
 if !flags.has_region||!flags.show_gizmo{return false;}
 match space{SpaceType::Image|SpaceType::Clip|SpaceType::Sequence=>flags.show_navigate,
  _=>false}}
#[derive(Clone,Debug)] pub struct Gizmo{pub index:usize,pub opname:String,pub icon:String,
 pub scale_basis:f32,pub draw_options:u32,pub position:(f32,f32),pub visible:bool}
#[derive(Clone,Debug)] pub struct NavigateWidgetGroup{pub gz_array:Vec<Gizmo>,pub space:SpaceType}
pub fn widgetgroup_navigate_setup(space:SpaceType)->NavigateWidgetGroup{
 let params=navigate_params_from_space_type(space);
 let gz_array=params.iter().enumerate().map(|(i,info)|Gizmo{index:i,
  opname:info.opname.to_string(),icon:info.icon.to_string(),
  scale_basis:(GIZMO_SIZE*GIZMO_MINI_FAC)/2.0,
  draw_options:DRAW_SHOW_OUTLINE|DRAW_SHOW_BACKDROP,position:(0.0,0.0),visible:true}).collect();
 NavigateWidgetGroup{gz_array,space}}
#[derive(Clone,Copy,Debug)] pub struct Rect{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
pub fn widgetgroup_navigate_draw_prepare(group:&mut NavigateWidgetGroup,visible:Rect,ui_scale:f32){
 let icon_size=GIZMO_SIZE*GIZMO_MINI_FAC*ui_scale;
 let offset=icon_size*GIZMO_MINI_OFFSET_FAC*ui_scale;
 let co=((visible.xmax-offset*0.75).round(),(visible.ymax-offset*0.75).round());
 let mut slot=0f32;
 // Zoom above move, stacked downward from the top-right corner.
 for index in [GZ_INDEX_ZOOM,GZ_INDEX_MOVE]{
  if let Some(gz)=group.gz_array.iter_mut().find(|g|g.index==index){
   gz.position=(co.0,(co.1-offset*slot).round());slot+=1.0;}}}
#[derive(Clone,Debug)] pub struct GizmoGroupType{pub name:&'static str,pub idname:String,
 pub poll:fn(SpaceType,SpaceFlags)->bool,pub draw_background:&'static str}
pub fn view2d_ggt_navigate_impl(idname:&str)->GizmoGroupType{
 GizmoGroupType{name:"View2D Navigate",idname:idname.to_string(),
  poll:widgetgroup_navigate_poll,draw_background:"ED_gizmo_button2d_group_background"}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn params_per_space(){assert_eq!(navigate_params_from_space_type(SpaceType::Image)[0].opname,"IMAGE_OT_view_pan");
  assert_eq!(navigate_params_from_space_type(SpaceType::Node)[1].opname,"VIEW2D_OT_zoom");}
 #[test] fn poll_gates(){let f=SpaceFlags{show_gizmo:true,show_navigate:true,has_region:true};
  assert!(widgetgroup_navigate_poll(SpaceType::Clip,f));
  assert!(!widgetgroup_navigate_poll(SpaceType::Other,f));}
 #[test] fn layout_stacks(){let mut g=widgetgroup_navigate_setup(SpaceType::Image);
  widgetgroup_navigate_draw_prepare(&mut g,Rect{xmin:0.0,xmax:800.0,ymin:0.0,ymax:600.0},1.0);
  assert!(g.gz_array[GZ_INDEX_ZOOM].position.1>g.gz_array[GZ_INDEX_MOVE].position.1);}}
