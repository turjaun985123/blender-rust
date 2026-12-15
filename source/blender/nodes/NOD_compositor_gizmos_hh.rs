// Rust mirror of `source/blender/nodes/NOD_compositor_gizmos.hh` (upstream 7d892b4e).
// Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_compositor_gizmos.hh";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: gizmo widget setup/drawing omitted, poll/refresh dispatch kept";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum Space{Node,Image}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum GizmoKind{BoxMask,Crop,Glare,CornerPin,EllipseMask,Split,Viewer,Translate,Transform,Scale}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Node{pub idname:String,pub selected:bool}
#[derive(Clone,Debug,Default,PartialEq,Eq)] pub struct GizmoGroup{pub kind:Option<GizmoKind>,pub refreshed:bool,pub prepared_for:Option<Space>}
pub fn gizmo_kind_for_node(idname:&str)->Option<GizmoKind>{Some(match idname{
 "CompositorNodeBoxMask"=>GizmoKind::BoxMask,"CompositorNodeCrop"=>GizmoKind::Crop,
 "CompositorNodeGlare"=>GizmoKind::Glare,"CompositorNodeCornerPin"=>GizmoKind::CornerPin,
 "CompositorNodeEllipseMask"=>GizmoKind::EllipseMask,"CompositorNodeSplitViewer"=>GizmoKind::Split,
 "CompositorNodeViewer"=>GizmoKind::Viewer,"CompositorNodeTranslate"=>GizmoKind::Translate,
 "CompositorNodeTransform"=>GizmoKind::Transform,"CompositorNodeScale"=>GizmoKind::Scale,_=>return None})}
pub fn node_has_gizmo(node:&Node)->bool{gizmo_kind_for_node(&node.idname).is_some()}
pub fn poll(kind:GizmoKind,space:Space,node:Option<&Node>)->bool{
 let Some(n)=node else{return false}; if gizmo_kind_for_node(&n.idname)!=Some(kind){return false;}
 match kind{GizmoKind::Viewer=>space==Space::Node,_=>true} }
fn setup(g:&mut GizmoGroup,k:GizmoKind){g.kind=Some(k);g.refreshed=false;}
fn refresh(g:&mut GizmoGroup){g.refreshed=true;}
fn prepare(g:&mut GizmoGroup,s:Space){g.prepared_for=Some(s);}
macro_rules! gizmo {($name:ident,$kind:expr)=>{
 pub mod $name{use super::*;
  pub fn setup(g:&mut GizmoGroup){super::setup(g,$kind)}
  pub fn refresh(g:&mut GizmoGroup){super::refresh(g)}
  pub fn poll_space_node(n:Option<&Node>)->bool{poll($kind,Space::Node,n)}
  pub fn poll_space_image(n:Option<&Node>)->bool{poll($kind,Space::Image,n)}
  pub fn draw_prepare_space_node(g:&mut GizmoGroup){prepare(g,Space::Node)}
  pub fn draw_prepare_space_image(g:&mut GizmoGroup){prepare(g,Space::Image)} } } }
gizmo!(box_mask,GizmoKind::BoxMask); gizmo!(crop,GizmoKind::Crop); gizmo!(glare,GizmoKind::Glare);
gizmo!(corner_pin,GizmoKind::CornerPin); gizmo!(ellipse_mask,GizmoKind::EllipseMask);
gizmo!(split,GizmoKind::Split); gizmo!(translate,GizmoKind::Translate);
gizmo!(transform,GizmoKind::Transform); gizmo!(scale,GizmoKind::Scale);
pub mod viewer{use super::*;
 pub fn poll(n:Option<&Node>)->bool{super::poll(GizmoKind::Viewer,Space::Node,n)}
 pub fn setup(g:&mut GizmoGroup){super::setup(g,GizmoKind::Viewer)}
 pub fn refresh(g:&mut GizmoGroup){super::refresh(g)}}
pub fn bbox_draw_prepare_space_node(g:&mut GizmoGroup){prepare(g,Space::Node)}
pub fn bbox_draw_prepare_space_image(g:&mut GizmoGroup){prepare(g,Space::Image)}
#[cfg(test)] mod tests{use super::*;#[test]fn dispatch(){
 let n=Node{idname:"CompositorNodeCrop".into(),selected:true};
 assert!(node_has_gizmo(&n));assert!(crop::poll_space_image(Some(&n)));assert!(!glare::poll_space_node(Some(&n)));
 let mut g=GizmoGroup::default();crop::setup(&mut g);crop::refresh(&mut g);assert!(g.refreshed);}}
