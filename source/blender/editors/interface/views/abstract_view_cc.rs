//! Abstract view base: items, filtering, state, scrolling.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/views/abstract_view.cc";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written-partial: uiBlock/button construction, drag-and-drop controllers, notifiers";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Bounds{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Bounds{pub fn width(&self)->i32{self.xmax-self.xmin}pub fn height(&self)->i32{self.ymax-self.ymin}
 pub fn contains(&self,x:i32,y:i32)->bool{x>=self.xmin&&x<=self.xmax&&y>=self.ymin&&y<=self.ymax}}
#[derive(Clone,Debug)] pub struct ViewItem{pub id:String,pub label:String,pub bounds:Bounds,
 pub active:bool,pub selected:bool,pub filtered_visible:bool,pub renaming:bool}
impl ViewItem{pub fn new(id:&str,label:&str)->Self{Self{id:id.into(),label:label.into(),
 bounds:Bounds::default(),active:false,selected:false,filtered_visible:true,renaming:false}}}
#[derive(Clone,Debug,Default)] pub struct PersistentState{pub active_id:Option<String>,
 pub scroll_offset:i32,pub expanded:Vec<String>}
#[derive(Clone,Debug)] pub struct AbstractView{pub idname:String,pub items:Vec<ViewItem>,
 pub bounds:Bounds,pub search_filter:String,pub search_highlight:Option<String>,
 pub context_menu_title:String,pub popup_keep_open:bool,pub allow_multiselect:bool,
 pub scroll_offset:i32,pub content_height:i32,pub reconstructed:bool,
 pub rename_buffer:String,pub delayed_state:Vec<String>}
impl AbstractView{
 pub fn new(idname:&str)->Self{Self{idname:idname.into(),items:Vec::new(),bounds:Bounds::default(),
  search_filter:String::new(),search_highlight:None,context_menu_title:String::new(),
  popup_keep_open:false,allow_multiselect:false,scroll_offset:0,content_height:0,
  reconstructed:false,rename_buffer:String::new(),delayed_state:Vec::new()}}
 pub fn register_item(&mut self,item:ViewItem){self.items.push(item);}
 pub fn is_reconstructed(&self)->bool{self.reconstructed}
 pub fn update_from_old(&mut self,old:&AbstractView){
  // Carry active/selected state across rebuilds by stable id.
  for item in &mut self.items{
   if let Some(o)=old.items.iter().find(|o|o.id==item.id){
    item.active=o.active;item.selected=o.selected;}}
  self.scroll_offset=old.scroll_offset;self.reconstructed=true;}
 pub fn begin_filtering(&mut self,filter:&str){self.search_filter=filter.to_lowercase();self.filter();}
 pub fn filter(&mut self){
  let f=self.search_filter.clone();
  for item in &mut self.items{
   item.filtered_visible=f.is_empty()||item.label.to_lowercase().contains(&f);}}
 pub fn filtered_items(&self)->Vec<&ViewItem>{self.items.iter().filter(|i|i.filtered_visible).collect()}
 pub fn search_highlight_item(&mut self,id:Option<&str>){
  self.search_highlight=id.map(|s|s.to_string());}
 pub fn clear_search_highlight(&mut self){self.search_highlight=None;}
 pub fn change_state_delayed(&mut self,id:&str){self.delayed_state.push(id.to_string());}
 pub fn apply_delayed_state(&mut self)->Vec<String>{std::mem::take(&mut self.delayed_state)}
 pub fn supports_scrolling(&self)->bool{self.content_height>self.bounds.height()}
 pub fn is_fully_visible(&self,item:&ViewItem)->bool{
  item.bounds.ymin>=self.bounds.ymin&&item.bounds.ymax<=self.bounds.ymax}
 pub fn scroll(&mut self,delta:i32){
  let max=(self.content_height-self.bounds.height()).max(0);
  self.scroll_offset=(self.scroll_offset+delta).clamp(0,max);}
 pub fn scroll_to_item(&mut self,id:&str){
  if let Some(item)=self.items.iter().find(|i|i.id==id){
   if item.bounds.ymin<self.bounds.ymin{self.scroll(item.bounds.ymin-self.bounds.ymin);}
   else if item.bounds.ymax>self.bounds.ymax{self.scroll(item.bounds.ymax-self.bounds.ymax);}}}
 pub fn persistent_state(&self)->PersistentState{PersistentState{
  active_id:self.items.iter().find(|i|i.active).map(|i|i.id.clone()),
  scroll_offset:self.scroll_offset,expanded:Vec::new()}}
 pub fn use_persistent_active_item(&mut self,state:&PersistentState){
  if let Some(id)=&state.active_id{
   for item in &mut self.items{item.active=&item.id==id;}}
  self.scroll_offset=state.scroll_offset;}
 pub fn is_renaming(&self)->bool{self.items.iter().any(|i|i.renaming)}
 pub fn begin_renaming(&mut self,id:&str)->bool{
  for item in &mut self.items{item.renaming=item.id==id;
   if item.renaming{self.rename_buffer=item.label.clone();}}
  self.is_renaming()}
 pub fn end_renaming(&mut self,apply:bool){
  for item in &mut self.items{if item.renaming&&apply{item.label=self.rename_buffer.clone();}
   item.renaming=false;}}
 pub fn get_rename_buffer(&self)->&str{&self.rename_buffer}
 pub fn get_bounds(&self)->Bounds{self.bounds}
 pub fn set_context_menu_title(&mut self,t:&str){self.context_menu_title=t.into();}
 pub fn get_context_menu_title(&self)->&str{&self.context_menu_title}
 pub fn set_popup_keep_open(&mut self,v:bool){self.popup_keep_open=v;}
 pub fn get_popup_keep_open(&self)->bool{self.popup_keep_open}
 pub fn allow_multiselect_items(&mut self,v:bool){self.allow_multiselect=v;}
 pub fn is_multiselect_supported(&self)->bool{self.allow_multiselect}
 pub fn set_active(&mut self,id:&str){
  for item in &mut self.items{item.active=item.id==id;
   if item.active&&!self.allow_multiselect{item.selected=true;}
   else if !self.allow_multiselect{item.selected=false;}}}
 pub fn item_at(&self,x:i32,y:i32)->Option<&ViewItem>{
  self.items.iter().filter(|i|i.filtered_visible).find(|i|i.bounds.contains(x,y))}
 pub fn listen(&self,notifier:&str)->bool{matches!(notifier,"NC_SPACE"|"NC_SCENE"|"ND_DRAW")}
 pub fn draw_overlays(&self)->Vec<(Bounds,bool)>{
  self.items.iter().filter(|i|i.active||i.selected)
   .map(|i|(i.bounds,i.active)).collect()}
 pub fn create_drop_target(&self,x:i32,y:i32)->Option<String>{
  self.item_at(x,y).map(|i|i.id.clone())}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn filter_and_state(){let mut v=AbstractView::new("test");
  v.register_item(ViewItem::new("a","Apple"));v.register_item(ViewItem::new("b","Banana"));
  v.begin_filtering("app");assert_eq!(v.filtered_items().len(),1);
  v.set_active("b");let s=v.persistent_state();assert_eq!(s.active_id.as_deref(),Some("b"));}
 #[test] fn rename_flow(){let mut v=AbstractView::new("t");
  v.register_item(ViewItem::new("a","Old"));assert!(v.begin_renaming("a"));
  v.rename_buffer="New".into();v.end_renaming(true);assert_eq!(v.items[0].label,"New");}
 #[test] fn scroll_clamps(){let mut v=AbstractView::new("t");
  v.bounds=Bounds{xmin:0,xmax:10,ymin:0,ymax:100};v.content_height=250;
  v.scroll(999);assert_eq!(v.scroll_offset,150);}}
