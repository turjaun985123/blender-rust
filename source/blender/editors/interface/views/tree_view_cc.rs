//! Tree view: hierarchy, sorting, navigation, persistent state.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/views/tree_view.cc";
pub const ORIGINAL_LINES: u32 = 1418;
pub const STATUS: &str = "written-partial: uiBlock row/chevron buttons, drag-and-drop, hierarchy-line GPU drawing";

pub const MIN_ROWS:i32=4;
pub fn ui_treeview_indent(unit_x:f32)->i32{(0.7*unit_x) as i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SortOrder{None,Alpha,Invert}
#[derive(Clone,Debug)] pub struct TreeItem{pub id:String,pub label:String,
 pub children:Vec<TreeItem>,pub collapsed:bool,pub active:bool,pub selected:bool,
 pub filtered_visible:bool,pub sortable:bool,pub row_index:Option<usize>}
impl TreeItem{
 pub fn new(id:&str,label:&str)->Self{Self{id:id.into(),label:label.into(),children:Vec::new(),
  collapsed:false,active:false,selected:false,filtered_visible:true,sortable:true,row_index:None}}
 pub fn add_tree_item(&mut self,item:TreeItem){self.children.push(item);}
 pub fn is_collapsed(&self)->bool{self.collapsed}
 pub fn set_collapsed(&mut self,v:bool){self.collapsed=v;}
 pub fn count_visible_descendants(&self)->usize{
  if self.collapsed{return 0;}
  self.children.iter().filter(|c|c.filtered_visible)
   .map(|c|1+c.count_visible_descendants()).sum()}
 pub fn sort_alpha(&mut self){
  if self.sortable{self.children.sort_by(|a,b|a.label.to_lowercase().cmp(&b.label.to_lowercase()));}
  for c in &mut self.children{c.sort_alpha();}}
 pub fn foreach_sort_invert(&mut self){
  if self.sortable{self.children.reverse();}
  for c in &mut self.children{c.foreach_sort_invert();}}
 pub fn find_mut(&mut self,id:&str)->Option<&mut TreeItem>{
  if self.id==id{return Some(self);}
  for c in &mut self.children{if let Some(f)=c.find_mut(id){return Some(f);}}
  None}
 pub fn find(&self,id:&str)->Option<&TreeItem>{
  if self.id==id{return Some(self);}
  self.children.iter().find_map(|c|c.find(id))}
}
#[derive(Clone,Debug,Default)] pub struct TreePersistentState{pub active_id:Option<String>,
 pub collapsed_ids:Vec<String>,pub sort_alpha:bool,pub invert_sort_type:u8,pub custom_height:i32}
#[derive(Clone,Debug)] pub struct TreeView{pub idname:String,pub roots:Vec<TreeItem>,
 pub row_height_val:i32,pub row_scale_y:f32,pub row_padding:i32,pub indent_scale_val:f32,
 pub sort_alpha_flag:bool,pub invert_sort:SortOrder,pub custom_height:Option<i32>,
 pub scroll_offset:i32,pub bounds_height:i32}
impl TreeView{
 pub fn new(idname:&str)->Self{Self{idname:idname.into(),roots:Vec::new(),row_height_val:20,
  row_scale_y:1.0,row_padding:2,indent_scale_val:1.0,sort_alpha_flag:false,
  invert_sort:SortOrder::None,custom_height:None,scroll_offset:0,bounds_height:200}}
 pub fn add_root(&mut self,item:TreeItem){self.roots.push(item);}
 pub fn set_row_height(&mut self,h:i32){self.row_height_val=h.max(1);}
 pub fn row_height(&self)->i32{self.row_height_val}
 pub fn set_row_scale_y(&mut self,s:f32){self.row_scale_y=s.max(0.01);}
 pub fn row_scale_y(&self)->f32{self.row_scale_y}
 pub fn set_row_padding(&mut self,p:i32){self.row_padding=p.max(0);}
 pub fn set_indent_scale(&mut self,s:f32){self.indent_scale_val=s.max(0.0);}
 pub fn indent_scale(&self)->f32{self.indent_scale_val}
 pub fn unpadded_item_height(&self)->i32{(self.row_height_val as f32*self.row_scale_y) as i32}
 pub fn padded_item_height(&self)->i32{self.unpadded_item_height()+self.row_padding*2}
 pub fn set_default_rows(&mut self,rows:i32){
  debug_assert!(rows>=MIN_ROWS);
  self.custom_height=Some(rows.max(MIN_ROWS)*self.padded_item_height());}
 pub fn indent_width(&self,depth:usize,unit_x:f32)->i32{
  (depth as f32*ui_treeview_indent(unit_x) as f32*self.indent_scale_val) as i32}
 /// Flatten visible rows: (id, depth).
 pub fn visible_rows(&self)->Vec<(String,usize)>{
  fn walk(item:&TreeItem,depth:usize,out:&mut Vec<(String,usize)>){
   if !item.filtered_visible{return;}
   out.push((item.id.clone(),depth));
   if !item.collapsed{for c in &item.children{walk(c,depth+1,out);}}}
  let mut out=Vec::new();for r in &self.roots{walk(r,0,&mut out);}out}
 pub fn foreach_item_recursive<F:FnMut(&TreeItem,usize)>(&self,mut f:F){
  fn walk<F:FnMut(&TreeItem,usize)>(item:&TreeItem,d:usize,f:&mut F){
   f(item,d);for c in &item.children{walk(c,d+1,f);}}
  for r in &self.roots{walk(r,0,&mut f);}}
 pub fn foreach_root_item<F:FnMut(&TreeItem)>(&self,mut f:F){for r in &self.roots{f(r);}}
 pub fn sort_alpha(&mut self){self.sort_alpha_flag=true;
  for r in &mut self.roots{r.sort_alpha();}}
 pub fn sort_inverted(&mut self){
  if self.invert_sort==SortOrder::None{return;}
  for r in &mut self.roots{r.foreach_sort_invert();}}
 pub fn find_active_or_visible_item(&self)->Option<String>{
  let rows=self.visible_rows();
  rows.iter().find(|(id,_)|self.find_item(id).map(|i|i.active).unwrap_or(false))
   .or_else(||rows.first()).map(|(id,_)|id.clone())}
 pub fn find_item(&self,id:&str)->Option<&TreeItem>{self.roots.iter().find_map(|r|r.find(id))}
 pub fn find_item_mut(&mut self,id:&str)->Option<&mut TreeItem>{
  self.roots.iter_mut().find_map(|r|r.find_mut(id))}
 pub fn set_active(&mut self,id:&str){
  fn clear(item:&mut TreeItem){item.active=false;for c in &mut item.children{clear(c);}}
  for r in &mut self.roots{clear(r);}
  if let Some(i)=self.find_item_mut(id){i.active=true;}}
 fn navigate(&mut self,delta:isize)->bool{
  let rows=self.visible_rows();if rows.is_empty(){return false;}
  let cur=rows.iter().position(|(id,_)|self.find_item(id).map(|i|i.active).unwrap_or(false))
   .unwrap_or(0) as isize;
  let next=(cur+delta).clamp(0,rows.len() as isize-1) as usize;
  let id=rows[next].0.clone();self.set_active(&id);true}
 pub fn navigate_down(&mut self)->bool{self.navigate(1)}
 pub fn navigate_up(&mut self)->bool{self.navigate(-1)}
 pub fn navigate_right(&mut self)->bool{
  // Expand collapsed item, else move to first child.
  let Some(id)=self.find_active_or_visible_item() else{return false};
  let (collapsed,first_child)=match self.find_item(&id){
   Some(i)=>(i.collapsed,i.children.first().map(|c|c.id.clone())),None=>return false};
  if collapsed{if let Some(i)=self.find_item_mut(&id){i.collapsed=false;}return true;}
  if let Some(child)=first_child{self.set_active(&child);true}else{false}}
 pub fn navigate_left(&mut self)->bool{
  // Collapse expanded item, else move to parent.
  let rows=self.visible_rows();
  let Some(pos)=rows.iter().position(|(id,_)|self.find_item(id).map(|i|i.active).unwrap_or(false))
   else{return false};
  let (id,depth)=rows[pos].clone();
  let expanded=self.find_item(&id).map(|i|!i.collapsed&&!i.children.is_empty()).unwrap_or(false);
  if expanded{if let Some(i)=self.find_item_mut(&id){i.collapsed=true;}return true;}
  if depth==0{return false;}
  if let Some((parent,_))=rows[..pos].iter().rev().find(|(_,d)|*d<depth){
   let p=parent.clone();self.set_active(&p);true}else{false}}
 pub fn page_scroll(&mut self,dir:i32){
  let rows=(self.bounds_height/self.padded_item_height().max(1)).max(1);
  self.navigate(dir as isize*rows as isize);}
 pub fn persistent_state(&self)->TreePersistentState{
  let mut collapsed=Vec::new();
  self.foreach_item_recursive(|i,_|if i.collapsed{collapsed.push(i.id.clone());});
  TreePersistentState{active_id:self.find_active_or_visible_item(),collapsed_ids:collapsed,
   sort_alpha:self.sort_alpha_flag,
   invert_sort_type:match self.invert_sort{SortOrder::None=>0,SortOrder::Alpha=>1,SortOrder::Invert=>2},
   custom_height:self.custom_height.unwrap_or(0)}}
 pub fn persistent_state_apply(&mut self,state:&TreePersistentState){
  self.sort_alpha_flag=state.sort_alpha;
  self.invert_sort=match state.invert_sort_type{1=>SortOrder::Alpha,2=>SortOrder::Invert,_=>SortOrder::None};
  for id in &state.collapsed_ids{if let Some(i)=self.find_item_mut(id){i.collapsed=true;}}
  if let Some(id)=&state.active_id{self.set_active(id);}
  if state.custom_height>0{
   let rows=(state.custom_height/self.padded_item_height().max(1)).max(MIN_ROWS);
   self.set_default_rows(rows);}}
 /// Hierarchy guide lines: (depth, row) segments for visible rows with siblings below.
 pub fn get_hierarchy_lines(&self)->Vec<(usize,usize)>{
  let rows=self.visible_rows();let mut out=Vec::new();
  for (idx,(_,depth)) in rows.iter().enumerate(){
   for d in 0..*depth{
    if rows[idx+1..].iter().any(|(_,dd)|*dd>d){out.push((d,idx));}}}
  out}
 pub fn apply_filter(&mut self,filter:&str){
  fn walk(item:&mut TreeItem,f:&str)->bool{
   let self_match=f.is_empty()||item.label.to_lowercase().contains(f);
   let mut child_match=false;
   for c in &mut item.children{child_match|=walk(c,f);}
   item.filtered_visible=self_match||child_match;item.filtered_visible}
  let f=filter.to_lowercase();
  for r in &mut self.roots{walk(r,&f);}}
}
/// Layout builder assigning row indices in visible order.
pub struct TreeViewLayoutBuilder;
impl TreeViewLayoutBuilder{
 pub fn build(view:&mut TreeView)->usize{
  let rows=view.visible_rows();
  for (idx,(id,_)) in rows.iter().enumerate(){
   if let Some(i)=view.find_item_mut(id){i.row_index=Some(idx);}}
  rows.len()}}
#[cfg(test)] mod tests{use super::*;
 fn tree()->TreeView{let mut t=TreeView::new("t");
  let mut a=TreeItem::new("a","Alpha");
  a.add_tree_item(TreeItem::new("a1","Child"));a.add_tree_item(TreeItem::new("a2","Beta"));
  t.add_root(a);t.add_root(TreeItem::new("z","Zulu"));t.set_active("a");t}
 #[test] fn visible_and_collapse(){let mut t=tree();assert_eq!(t.visible_rows().len(),4);
  t.find_item_mut("a").unwrap().collapsed=true;assert_eq!(t.visible_rows().len(),2);}
 #[test] fn navigate_left_right(){let mut t=tree();
  assert!(t.navigate_right());assert!(t.find_item("a1").unwrap().active);
  assert!(t.navigate_left());assert!(t.find_item("a").unwrap().active);
  assert!(t.navigate_left());assert!(t.find_item("a").unwrap().collapsed);}
 #[test] fn sort_and_filter(){let mut t=tree();t.sort_alpha();
  assert_eq!(t.roots[0].children[1].label,"Child");
  t.apply_filter("zulu");assert_eq!(t.visible_rows().len(),1);}
 #[test] fn persistent(){let mut t=tree();t.find_item_mut("a").unwrap().collapsed=true;
  let s=t.persistent_state();let mut t2=tree();t2.persistent_state_apply(&s);
  assert!(t2.find_item("a").unwrap().collapsed);}}
