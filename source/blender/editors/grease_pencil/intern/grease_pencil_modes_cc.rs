//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_modes.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_modes.cc";
pub const ORIGINAL_LINES: u32 = 457;
pub const STATUS: &str = "written-partial: RNA operator registration, brush cursor drawing and depsgraph mode switching recorded as actions; poll/toggle logic implemented";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Object,Edit,Paint,Sculpt,WeightPaint,VertexPaint}
impl Mode{pub fn identifier(self)->&'static str{match self{Self::Object=>"OBJECT",Self::Edit=>"EDIT",
  Self::Paint=>"PAINT_GREASE_PENCIL",Self::Sculpt=>"SCULPT_GREASE_PENCIL",
  Self::WeightPaint=>"WEIGHT_GREASE_PENCIL",Self::VertexPaint=>"VERTEX_GREASE_PENCIL"}}
 pub fn is_grease_pencil(self)->bool{!matches!(self,Self::Object)}}
#[derive(Clone,Debug,Default)] pub struct Context{pub has_object:bool,pub is_grease_pencil:bool,
  pub mode:Option<Mode>,pub in_view3d:bool,pub has_brush:bool,pub has_active_layer:bool,
  pub object_locked:bool}
impl Context{pub fn grease_pencil(&self)->bool{self.has_object&&self.is_grease_pencil}}
pub fn brush_cursor_poll(ctx:&Context)->bool{ctx.grease_pencil()&&ctx.in_view3d&&ctx.has_brush
  &&matches!(ctx.mode,Some(Mode::Paint|Mode::Sculpt|Mode::WeightPaint|Mode::VertexPaint))}
pub fn paintmode_toggle_poll(ctx:&Context)->bool{ctx.grease_pencil()&&!ctx.object_locked}
pub fn sculptmode_toggle_poll(ctx:&Context)->bool{ctx.grease_pencil()&&ctx.in_view3d&&!ctx.object_locked}
pub fn weightmode_toggle_poll(ctx:&Context)->bool{ctx.grease_pencil()&&ctx.has_active_layer&&!ctx.object_locked}
pub fn vertexmode_toggle_poll(ctx:&Context)->bool{ctx.grease_pencil()&&ctx.has_active_layer&&!ctx.object_locked}
#[derive(Clone,Debug,PartialEq)] pub enum Action{SetMode(Mode),TagDepsgraph,UndoPush(String),
  ActivateBrushCursor,DeactivateBrushCursor,Report(String)}
pub fn toggle_mode(ctx:&Context,target:Mode)->Vec<Action>{
  let poll=match target{Mode::Paint=>paintmode_toggle_poll(ctx),
    Mode::Sculpt=>sculptmode_toggle_poll(ctx),Mode::WeightPaint=>weightmode_toggle_poll(ctx),
    Mode::VertexPaint=>vertexmode_toggle_poll(ctx),_=>ctx.grease_pencil()};
  if !poll{return vec![Action::Report("Grease Pencil object required".into())];}
  let next=if ctx.mode==Some(target){Mode::Object}else{target};
  let mut actions=vec![Action::SetMode(next),Action::TagDepsgraph];
  if brush_cursor_poll(&Context{mode:Some(next),..ctx.clone()}){
    actions.push(Action::ActivateBrushCursor);}else{actions.push(Action::DeactivateBrushCursor);}
  actions.push(Action::UndoPush(format!("{} Mode Toggle",target.identifier())));actions}
pub fn paintmode_toggle_exec(ctx:&Context)->Vec<Action>{toggle_mode(ctx,Mode::Paint)}
pub fn sculptmode_toggle_exec(ctx:&Context)->Vec<Action>{toggle_mode(ctx,Mode::Sculpt)}
pub fn weightmode_toggle_exec(ctx:&Context)->Vec<Action>{toggle_mode(ctx,Mode::WeightPaint)}
pub fn vertexmode_toggle_exec(ctx:&Context)->Vec<Action>{toggle_mode(ctx,Mode::VertexPaint)}
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub mode:Mode}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_paintmode_toggle",name:"Strokes Paint Mode Toggle",description:"Enter/Exit paint mode for Grease Pencil strokes",mode:Mode::Paint},
 OperatorDef{idname:"GREASE_PENCIL_OT_sculptmode_toggle",name:"Strokes Sculpt Mode Toggle",description:"Enter/Exit sculpt mode for Grease Pencil strokes",mode:Mode::Sculpt},
 OperatorDef{idname:"GREASE_PENCIL_OT_weightmode_toggle",name:"Strokes Weight Mode Toggle",description:"Enter/Exit weight paint mode for Grease Pencil strokes",mode:Mode::WeightPaint},
 OperatorDef{idname:"GREASE_PENCIL_OT_vertexmode_toggle",name:"Strokes Vertex Mode Toggle",description:"Enter/Exit vertex paint mode for Grease Pencil strokes",mode:Mode::VertexPaint}];
#[cfg(test)] mod tests{use super::*;
 fn ctx(mode:Mode)->Context{Context{has_object:true,is_grease_pencil:true,mode:Some(mode),
   in_view3d:true,has_brush:true,has_active_layer:true,object_locked:false}}
 #[test]fn toggle_on_off(){assert!(paintmode_toggle_exec(&ctx(Mode::Object))
     .contains(&Action::SetMode(Mode::Paint)));
   assert!(paintmode_toggle_exec(&ctx(Mode::Paint)).contains(&Action::SetMode(Mode::Object)));}
 #[test]fn poll_rejects_mesh(){let mut c=ctx(Mode::Object);c.is_grease_pencil=false;
   assert!(!paintmode_toggle_poll(&c));}
 #[test]fn sculpt_needs_view3d(){let mut c=ctx(Mode::Object);c.in_view3d=false;
   assert!(!sculptmode_toggle_poll(&c));assert!(paintmode_toggle_poll(&c));}
 #[test]fn cursor_only_paint_modes(){assert!(brush_cursor_poll(&ctx(Mode::Sculpt)));
   assert!(!brush_cursor_poll(&ctx(Mode::Edit)));}}
