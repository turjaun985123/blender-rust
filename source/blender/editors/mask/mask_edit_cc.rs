//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/mask/mask_edit.cc";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written-partial: space-clip/image/sequencer poll internals and depsgraph evaluation on view-lock restore";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HandleType{Free,Auto,Vector,Aligned,AutoClamped}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MaskPoint{pub co:Vec2,pub handle_left:Vec2,pub handle_right:Vec2,
 pub feather_offset:Vec2,pub feather_weight:f32,pub selected:bool,pub handle_type:HandleType}
impl Default for MaskPoint{fn default()->Self{Self{co:Vec2::default(),
 handle_left:Vec2::default(),handle_right:Vec2::default(),feather_offset:Vec2::default(),
 feather_weight:1.0,selected:false,handle_type:HandleType::Free}}}
#[derive(Clone,Debug,Default)]
pub struct MaskSpline{pub points:Vec<MaskPoint>,pub cyclic:bool,pub hidden:bool,
 pub no_fill:bool,pub selected:bool}
#[derive(Clone,Debug,Default)]
pub struct MaskLayer{pub name:String,pub splines:Vec<MaskSpline>,pub hide_view:bool,
 pub hide_select:bool,pub alpha:f32}
#[derive(Clone,Debug,Default)]
pub struct Mask{pub name:String,pub layers:Vec<MaskLayer>,pub active_layer:usize}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub poll:&'static str,pub exec:&'static str,pub invoke:&'static str,
 pub props:&'static [&'static str]}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SpaceKind{Clip,Sequencer,Image,Other}
#[derive(Clone,Copy,Debug,Default)]
pub struct SpaceState{pub maskedit:bool,pub has_mask:bool,pub visible_splines:bool}
#[derive(Clone,Copy,Debug,Default)]
pub struct Context{pub space:Option<SpaceKind>,pub clip:SpaceState,
 pub sequencer:SpaceState,pub image:SpaceState}
impl Context{fn state(&self)->Option<SpaceState>{
  match self.space{Some(SpaceKind::Clip)=>Some(self.clip),
   Some(SpaceKind::Sequencer)=>Some(self.sequencer),
   Some(SpaceKind::Image)=>Some(self.image),_=>None}}}
/// ED_maskedit_poll and friends dispatch on the area space type.
pub fn ed_maskedit_poll(c:&Context)->bool{c.state().map_or(false,|s|s.maskedit)}
pub fn ed_maskedit_visible_splines_poll(c:&Context)->bool{
 // Sequencer reuses the plain maskedit poll upstream.
 match c.space{Some(SpaceKind::Sequencer)=>c.sequencer.maskedit,
  _=>c.state().map_or(false,|s|s.visible_splines)}}
pub fn ed_maskedit_mask_poll(c:&Context)->bool{
 c.state().map_or(false,|s|s.maskedit&&s.has_mask)}
pub fn ed_maskedit_mask_visible_splines_poll(c:&Context)->bool{
 match c.space{Some(SpaceKind::Sequencer)=>c.sequencer.maskedit&&c.sequencer.has_mask,
  _=>c.state().map_or(false,|s|s.has_mask&&s.visible_splines)}}
/// ED_operatortypes_mask, grouped as upstream.
pub const OPERATOR_GROUPS:&[(&str,&[&str])]=&[
 ("mask",&["MASK_OT_new"]),
 ("layers",&["MASK_OT_layer_new","MASK_OT_layer_remove"]),
 ("add",&["MASK_OT_add_vertex","MASK_OT_add_feather_vertex",
   "MASK_OT_primitive_circle_add","MASK_OT_primitive_square_add"]),
 ("geometry",&["MASK_OT_switch_direction","MASK_OT_normals_make_consistent","MASK_OT_delete"]),
 ("select",&["MASK_OT_select","MASK_OT_select_all","MASK_OT_select_box","MASK_OT_select_lasso",
   "MASK_OT_select_circle","MASK_OT_select_linked_pick","MASK_OT_select_linked",
   "MASK_OT_select_more","MASK_OT_select_less"]),
 ("hide",&["MASK_OT_hide_view_clear","MASK_OT_hide_view_set"]),
 ("feather",&["MASK_OT_feather_weight_clear"]),
 ("shape",&["MASK_OT_slide_point","MASK_OT_slide_spline_curvature","MASK_OT_cyclic_toggle",
   "MASK_OT_handle_type_set"]),
 ("relationships",&["MASK_OT_parent_set","MASK_OT_parent_clear"]),
 ("shape_keys",&["MASK_OT_shape_key_insert","MASK_OT_shape_key_clear",
   "MASK_OT_shape_key_feather_reset","MASK_OT_shape_key_rekey"]),
 ("layer_ops",&["MASK_OT_layer_move","MASK_OT_move_to_layer"]),
 ("duplicate",&["MASK_OT_duplicate"]),
 ("clipboard",&["MASK_OT_copy_splines","MASK_OT_paste_splines"]),
];
pub fn ed_operatortypes_mask()->Vec<&'static str>{
 OPERATOR_GROUPS.iter().flat_map(|(_,ops)|ops.iter().copied()).collect()}
#[derive(Clone,Copy,Debug)]
pub struct KeymapDef{pub name:&'static str,pub space:&'static str,pub region:&'static str,
 pub poll:&'static str}
pub const KEYMAP:KeymapDef=KeymapDef{name:"Mask Editing",space:"SPACE_EMPTY",
 region:"RGN_TYPE_WINDOW",poll:"ED_maskedit_poll"};
pub fn ed_keymap_mask()->KeymapDef{KEYMAP}
#[derive(Clone,Copy,Debug)]
pub struct MacroDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub steps:&'static [(&'static str,&'static [(&'static str,bool)])]}
pub const MACROS:&[MacroDef]=&[
 MacroDef{idname:"MASK_OT_add_vertex_slide",name:"Add Vertex and Slide",
  flags:"OPTYPE_UNDO|OPTYPE_REGISTER",
  steps:&[("MASK_OT_add_vertex",&[]),("MASK_OT_slide_point",&[("is_new_point",true)])]},
 MacroDef{idname:"MASK_OT_add_feather_vertex_slide",name:"Add Feather Vertex and Slide",
  flags:"OPTYPE_UNDO|OPTYPE_REGISTER",
  steps:&[("MASK_OT_add_feather_vertex",&[]),
   ("MASK_OT_slide_point",&[("slide_feather",true)])]},
 MacroDef{idname:"MASK_OT_duplicate_move",name:"Add Duplicate",
  flags:"OPTYPE_UNDO|OPTYPE_REGISTER",
  steps:&[("MASK_OT_duplicate",&[]),
   ("TRANSFORM_OT_translate",&[("use_proportional_edit",false),("mirror",false)])]},
];
pub fn ed_operatormacros_mask()->&'static [MacroDef]{MACROS}
/// View-lock state: only clip space participates; restore is a no-op when
/// lock-to-selection is off.
#[derive(Clone,Copy,Debug,Default)]
pub struct ViewLockState{pub stored:bool,pub lock_selection:bool}
pub fn view_lock_store(is_clip_space:bool)->ViewLockState{
 ViewLockState{stored:is_clip_space,lock_selection:false}}
pub fn view_lock_restore_no_jump(is_clip_space:bool,lock_selection:bool)->bool{
 is_clip_space&&lock_selection}
#[cfg(test)] mod tests{use super::*;
 #[test] fn polls_and_registry(){
  let c=Context{space:Some(SpaceKind::Image),
   image:SpaceState{maskedit:true,has_mask:true,visible_splines:false},..Default::default()};
  assert!(ed_maskedit_mask_poll(&c));assert!(!ed_maskedit_visible_splines_poll(&c));
  assert_eq!(ed_operatortypes_mask().len(),37);assert_eq!(MACROS.len(),3);}}
