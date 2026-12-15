//! View registry inside blocks/regions, persistent state restore.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/views/interface_view.cc";
pub const ORIGINAL_LINES: u32 = 511;
pub const STATUS: &str = "written-partial: uiBlock/region integration, button lookup, drop handling";

pub const TREE_VIEW_DRAG_SCROLL_SPEED:f32=0.1;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Bounds{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Bounds{pub fn contains(&self,x:i32,y:i32)->bool{x>=self.xmin&&x<=self.xmax&&y>=self.ymin&&y<=self.ymax}
 pub fn union(&self,o:&Bounds)->Bounds{Bounds{xmin:self.xmin.min(o.xmin),xmax:self.xmax.max(o.xmax),
  ymin:self.ymin.min(o.ymin),ymax:self.ymax.max(o.ymax)}}}
#[derive(Clone,Debug)] pub struct ViewItemState{pub id:String,pub bounds:Bounds,pub active:bool}
#[derive(Clone,Debug)] pub struct View{pub idname:String,pub bounds:Bounds,
 pub items:Vec<ViewItemState>,pub scroll_offset:i32,pub search_highlight:Option<String>}
impl View{pub fn new(idname:&str)->Self{Self{idname:idname.into(),bounds:Bounds::default(),
 items:Vec::new(),scroll_offset:0,search_highlight:None}}}
/// Wrapper storing a view addressable by identifier (ListBase stand-in).
#[derive(Clone,Debug)] pub struct ViewLink{pub idname:String,pub view:View}
#[derive(Clone,Debug,Default)] pub struct BlockViews{pub links:Vec<ViewLink>}
#[derive(Clone,Debug,Default)] pub struct PersistentViewState{pub active_item_id:Option<String>,
 pub scroll_offset:i32}
impl BlockViews{
 pub fn block_add_view_impl(&mut self,view:View){
  let idname=view.idname.clone();
  if let Some(link)=self.links.iter_mut().find(|l|l.idname==idname){link.view=view;}
  else{self.links.push(ViewLink{idname,view});}}
 pub fn block_add_view(&mut self,idname:&str)->&mut View{
  if !self.links.iter().any(|l|l.idname==idname){
   self.block_add_view_impl(View::new(idname));}
  &mut self.links.iter_mut().find(|l|l.idname==idname).unwrap().view}
 pub fn block_free_views(&mut self){self.links.clear();}
 pub fn views_bounds_calc(&self)->Option<Bounds>{
  self.links.iter().map(|l|l.view.bounds).reduce(|a,b|a.union(&b))}
 pub fn block_view_find_idname(&self,idname:&str)->Option<&View>{
  self.links.iter().find(|l|l.idname==idname).map(|l|&l.view)}
 pub fn block_view_find_matching_in_old_block<'a>(&self,old:&'a BlockViews,idname:&str)->Option<&'a View>{
  let _=self;old.block_view_find_idname(idname)}
 pub fn block_views_listen(&self,notifier:&str)->usize{
  if matches!(notifier,"NC_SPACE"|"NC_SCENE"){self.links.len()}else{0}}
 pub fn block_views_draw_overlays(&self)->Vec<Bounds>{
  self.links.iter().flat_map(|l|l.view.items.iter().filter(|i|i.active).map(|i|i.bounds)).collect()}
 pub fn block_views_end(&mut self){for l in &mut self.links{l.view.search_highlight=None;}}
}
pub fn region_view_find_at(views:&BlockViews,x:i32,y:i32)->Option<&View>{
 views.links.iter().map(|l|&l.view).find(|v|v.bounds.contains(x,y))}
pub fn region_views_find_item_at(views:&BlockViews,x:i32,y:i32)->Option<(&View,&ViewItemState)>{
 for link in &views.links{
  if let Some(item)=link.view.items.iter().find(|i|i.bounds.contains(x,y)){
   return Some((&link.view,item));}}
 None}
pub fn region_views_find_active_item(views:&BlockViews)->Option<(&View,&ViewItemState)>{
 for link in &views.links{
  if let Some(item)=link.view.items.iter().find(|i|i.active){
   return Some((&link.view,item));}}
 None}
pub fn region_views_clear_search_highlight(views:&mut BlockViews){
 for l in &mut views.links{l.view.search_highlight=None;}}
pub fn region_views_find_drop_target_at(views:&BlockViews,x:i32,y:i32)->Option<String>{
 region_views_find_item_at(views,x,y).map(|(_,i)|i.id.clone())
  .or_else(||region_view_find_at(views,x,y).map(|v|v.idname.clone()))}
/// Drag-scroll amount when hovering near region borders.
pub fn region_view_scroll_at_borders(bounds:Bounds,x:i32,y:i32,margin:i32)->(i32,i32){
 let speed=(TREE_VIEW_DRAG_SCROLL_SPEED*100.0) as i32;
 let dx=if x<bounds.xmin+margin{-speed}else if x>bounds.xmax-margin{speed}else{0};
 let dy=if y<bounds.ymin+margin{-speed}else if y>bounds.ymax-margin{speed}else{0};
 (dx,dy)}
pub fn ensure_view_state(view:&View)->PersistentViewState{PersistentViewState{
 active_item_id:view.items.iter().find(|i|i.active).map(|i|i.id.clone()),
 scroll_offset:view.scroll_offset}}
pub fn block_view_persistent_state_restore(view:&mut View,state:&PersistentViewState){
 view.scroll_offset=state.scroll_offset;
 if let Some(id)=&state.active_item_id{
  for item in &mut view.items{item.active=&item.id==id;}}}
pub fn block_view_persistent_active_item_apply(view:&mut View,state:&PersistentViewState){
 block_view_persistent_state_restore(view,state)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn add_and_find(){let mut b=BlockViews::default();
  b.block_add_view("tree").bounds=Bounds{xmin:0,xmax:100,ymin:0,ymax:100};
  assert!(region_view_find_at(&b,50,50).is_some());
  assert!(region_view_find_at(&b,500,50).is_none());}
 #[test] fn persistent_roundtrip(){let mut v=View::new("t");
  v.items.push(ViewItemState{id:"a".into(),bounds:Bounds::default(),active:true});
  v.scroll_offset=42;let s=ensure_view_state(&v);
  let mut v2=View::new("t");v2.items.push(ViewItemState{id:"a".into(),bounds:Bounds::default(),active:false});
  block_view_persistent_state_restore(&mut v2,&s);
  assert!(v2.items[0].active&&v2.scroll_offset==42);}
 #[test] fn border_scroll(){let b=Bounds{xmin:0,xmax:100,ymin:0,ymax:100};
  assert_eq!(region_view_scroll_at_borders(b,2,50,10).0,-10);
  assert_eq!(region_view_scroll_at_borders(b,50,50,10),(0,0));}}
