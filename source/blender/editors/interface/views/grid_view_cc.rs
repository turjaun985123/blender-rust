//! Grid view layout, navigation and visibility.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/views/grid_view.cc";
pub const ORIGINAL_LINES: u32 = 721;
pub const STATUS: &str = "written-partial: uiBlock tile buttons, preview icons, drag-and-drop";

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)] pub struct Bounds{pub xmin:i32,pub xmax:i32,pub ymin:i32,pub ymax:i32}
impl Bounds{pub fn width(&self)->i32{self.xmax-self.xmin}pub fn height(&self)->i32{self.ymax-self.ymin}}
#[derive(Clone,Debug)] pub struct GridItem{pub id:String,pub label:String,pub bounds:Bounds,
 pub active:bool,pub selected:bool,pub filtered_visible:bool}
impl GridItem{pub fn new(id:&str,label:&str)->Self{Self{id:id.into(),label:label.into(),
 bounds:Bounds::default(),active:false,selected:false,filtered_visible:true}}}
#[derive(Clone,Copy,Debug)] pub struct GridStyle{pub tile_w:i32,pub tile_h:i32,pub gap:i32,pub columns:usize}
impl Default for GridStyle{fn default()->Self{Self{tile_w:64,tile_h:64,gap:4,columns:4}}}
#[derive(Clone,Debug)] pub struct GridView{pub idname:String,pub items:Vec<GridItem>,
 pub style:GridStyle,pub bounds:Bounds,pub scroll_offset:i32}
impl GridView{
 pub fn new(idname:&str)->Self{Self{idname:idname.into(),items:Vec::new(),
  style:GridStyle::default(),bounds:Bounds::default(),scroll_offset:0}}
 pub fn add_item(&mut self,item:GridItem){self.items.push(item);}
 pub fn get_style(&self)->GridStyle{self.style}
 pub fn set_tile_size(&mut self,w:i32,h:i32){self.style.tile_w=w.max(1);self.style.tile_h=h.max(1);}
 pub fn get_item_count(&self)->usize{self.items.len()}
 pub fn get_item_count_filtered(&self)->usize{self.items.iter().filter(|i|i.filtered_visible).count()}
 pub fn foreach_item<F:FnMut(&GridItem)>(&self,mut f:F){for i in &self.items{f(i);}}
 pub fn foreach_filtered_item<F:FnMut(&GridItem)>(&self,mut f:F){
  for i in self.items.iter().filter(|i|i.filtered_visible){f(i);}}
 pub fn find_matching_item(&self,id:&str)->Option<&GridItem>{self.items.iter().find(|i|i.id==id)}
 pub fn find_filtered_item_index(&self,id:&str)->Option<usize>{
  self.items.iter().filter(|i|i.filtered_visible).position(|i|i.id==id)}
 pub fn columns_for_width(&self,width:i32)->usize{
  let cell=self.style.tile_w+self.style.gap;
  ((width+self.style.gap)/cell.max(1)).max(1) as usize}
 pub fn layout(&mut self){
  self.style.columns=self.columns_for_width(self.bounds.width());
  let mut idx=0usize;
  for item in &mut self.items{
   if !item.filtered_visible{continue;}
   let col=(idx%self.style.columns) as i32;let row=(idx/self.style.columns) as i32;
   let x=self.bounds.xmin+col*(self.style.tile_w+self.style.gap);
   let y=self.bounds.ymax-(row+1)*self.style.tile_h-row*self.style.gap+self.scroll_offset;
   item.bounds=Bounds{xmin:x,xmax:x+self.style.tile_w,ymin:y,ymax:y+self.style.tile_h};
   idx+=1;}}
 pub fn content_height(&self)->i32{
  let n=self.get_item_count_filtered();if n==0{return 0;}
  let rows=n.div_ceil(self.style.columns.max(1)) as i32;
  rows*self.style.tile_h+(rows-1)*self.style.gap}
 pub fn get_visible_range(&self)->(usize,usize){
  let visible:Vec<usize>=self.items.iter().enumerate()
   .filter(|(_,i)|i.filtered_visible&&i.bounds.ymax>=self.bounds.ymin&&i.bounds.ymin<=self.bounds.ymax)
   .map(|(idx,_)|idx).collect();
  match (visible.first(),visible.last()){(Some(a),Some(b))=>(*a,*b+1),_=> (0,0)}}
 pub fn is_item_visible(&self,id:&str)->bool{
  self.find_matching_item(id).map(|i|i.filtered_visible
   &&i.bounds.ymax>=self.bounds.ymin&&i.bounds.ymin<=self.bounds.ymax).unwrap_or(false)}
 pub fn find_active_or_visible_item(&self)->Option<usize>{
  self.items.iter().position(|i|i.active&&i.filtered_visible)
   .or_else(||self.items.iter().position(|i|i.filtered_visible))}
 fn navigate(&mut self,delta:isize)->bool{
  let filtered:Vec<usize>=self.items.iter().enumerate()
   .filter(|(_,i)|i.filtered_visible).map(|(idx,_)|idx).collect();
  if filtered.is_empty(){return false;}
  let cur=filtered.iter().position(|&idx|self.items[idx].active).unwrap_or(0) as isize;
  let next=(cur+delta).clamp(0,filtered.len() as isize-1) as usize;
  for item in &mut self.items{item.active=false;}
  self.items[filtered[next]].active=true;self.scroll_active_into_view();true}
 pub fn navigate_left(&mut self)->bool{self.navigate(-1)}
 pub fn navigate_right(&mut self)->bool{self.navigate(1)}
 pub fn navigate_up(&mut self)->bool{self.navigate(-(self.style.columns as isize))}
 pub fn navigate_down(&mut self)->bool{self.navigate(self.style.columns as isize)}
 pub fn page_scroll(&mut self,dir:i32){
  let page=self.bounds.height().max(self.style.tile_h);
  let max=(self.content_height()-self.bounds.height()).max(0);
  self.scroll_offset=(self.scroll_offset+dir*page).clamp(0,max);self.layout();}
 pub fn scroll_active_into_view(&mut self){
  if let Some(item)=self.items.iter().find(|i|i.active){
   if item.bounds.ymin<self.bounds.ymin{self.scroll_offset+=self.bounds.ymin-item.bounds.ymin;}
   else if item.bounds.ymax>self.bounds.ymax{self.scroll_offset-=item.bounds.ymax-self.bounds.ymax;}
   self.layout();}}
 pub fn update_children_from_old(&mut self,old:&GridView){
  for item in &mut self.items{
   if let Some(o)=old.items.iter().find(|o|o.id==item.id){
    item.active=o.active;item.selected=o.selected;}}}
 pub fn create_drop_target(&self,x:i32,y:i32)->Option<String>{
  self.items.iter().filter(|i|i.filtered_visible)
   .find(|i|x>=i.bounds.xmin&&x<=i.bounds.xmax&&y>=i.bounds.ymin&&y<=i.bounds.ymax)
   .map(|i|i.id.clone())}
}
/// Helper that only materialises buttons for visible tiles.
pub struct BuildOnlyVisibleButtonsHelper<'a>{pub view:&'a GridView}
impl<'a> BuildOnlyVisibleButtonsHelper<'a>{
 pub fn visible_ids(&self)->Vec<String>{
  let (a,b)=self.view.get_visible_range();
  self.view.items[a..b].iter().filter(|i|i.filtered_visible).map(|i|i.id.clone()).collect()}
 pub fn fill_layout_before_visible(&self)->i32{
  // Height consumed by rows above the visible range, for scroll spacers.
  let (a,_)=self.view.get_visible_range();
  let rows=(a/self.view.style.columns.max(1)) as i32;
  rows*(self.view.style.tile_h+self.view.style.gap)}}
#[cfg(test)] mod tests{use super::*;
 fn grid(n:usize)->GridView{let mut g=GridView::new("g");
  g.bounds=Bounds{xmin:0,xmax:200,ymin:0,ymax:200};
  for i in 0..n{g.add_item(GridItem::new(&format!("i{i}"),"x"));}
  g.items[0].active=true;g.layout();g}
 #[test] fn layout_columns(){let g=grid(10);assert!(g.style.columns>=2);
  assert!(g.items[1].bounds.xmin>g.items[0].bounds.xmin);}
 #[test] fn navigate_down_moves_row(){let mut g=grid(20);let cols=g.style.columns;
  assert!(g.navigate_down());assert!(g.items[cols].active);}
 #[test] fn filtered_count(){let mut g=grid(5);g.items[0].filtered_visible=false;
  assert_eq!(g.get_item_count_filtered(),4);}}
