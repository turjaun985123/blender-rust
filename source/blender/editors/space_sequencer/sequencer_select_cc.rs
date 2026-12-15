//! Sequencer strip selection: picking, handles, box/lasso/circle,
//! grouped/by-type selection and all selection operators.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_select.cc";
pub const ORIGINAL_LINES: u32 = 2862;
pub const STATUS: &str = "written-partial: preview image-transform picking, gesture modal handling and notifier/outliner sync are stand-ins; selection logic and operator definitions complete";
pub const SEQ_SELECT: i32 = 1<<0; pub const SEQ_LEFTSEL: i32 = 1<<1; pub const SEQ_RIGHTSEL: i32 = 1<<2;
pub const STRIP_ALLSEL: i32 = SEQ_SELECT|SEQ_LEFTSEL|SEQ_RIGHTSEL;
pub const MAX_CHANNELS: usize = 128;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum StripType { Image=0, Meta=1, Scene=2, Movie=3, Sound=4, SoundHd=5, MovieClip=6, Mask=7, Cross=8, Add=9, Sub=10, AlphaOver=11, AlphaUnder=12, GammaCross=13, Mul=14, Compositor=16, Wipe=25, Glow=26, TransformLegacy=27, Color=28, Speed=29, Multicam=30, Adjustment=31, GaussianBlur=40, Text=41, ColorMix=42 }
impl StripType { pub fn is_effect(self) -> bool { !matches!(self, StripType::Image|StripType::Meta|StripType::Scene|StripType::Movie|StripType::Sound|StripType::SoundHd|StripType::MovieClip|StripType::Mask) } }
#[derive(Debug, Clone, PartialEq)]
pub struct Strip { pub name: String, pub strip_type: StripType, pub channel: i32, pub left: f32, pub right: f32,
    pub flag: i32, pub data_key: String, pub effect_inputs: Vec<String>, pub connected: Vec<String>, pub image_quad: Option<[(f32,f32);4]> }
impl Strip {
    pub fn new(name:&str, strip_type:StripType, channel:i32, left:f32, right:f32) -> Self {
        Self{name:name.into(),strip_type,channel,left,right,flag:0,data_key:String::new(),effect_inputs:Vec::new(),connected:Vec::new(),image_quad:None}
    }
    pub fn selected(&self)->bool{self.flag&SEQ_SELECT!=0}
    pub fn uses_data(&self)->bool{!self.data_key.is_empty()}
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene { pub strips: Vec<Strip>, pub active: Option<String>, pub current_frame: i32, pub updates: Vec<String> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum OperatorStatus { Finished, Cancelled }
#[derive(Debug, Clone, PartialEq)]
pub struct OperatorDef { pub name:&'static str, pub idname:&'static str, pub description:&'static str, pub flag:u32, pub poll:&'static str, pub properties:&'static [&'static str] }
pub const OPTYPE_REGISTER:u32=1; pub const OPTYPE_UNDO:u32=2; pub const OPTYPE_DEPENDS_ON_CURSOR:u32=4;
macro_rules! op { ($n:expr,$i:expr,$d:expr,$f:expr,$p:expr,$pr:expr) => { OperatorDef{name:$n,idname:$i,description:$d,flag:$f,poll:$p,properties:$pr} } }
pub const SELECT_HANDLES_SIDE_ITEMS:&[(i32,&str,&str)]=&[(0,"LEFT","Left"),(1,"RIGHT","Right"),(2,"BOTH","Both"),(3,"LEFT_NEIGHBOR","Left Neighbor"),(4,"RIGHT_NEIGHBOR","Right Neighbor"),(5,"BOTH_NEIGHBORS","Both Neighbors")];
pub const SELECT_SIDE_OF_FRAME_ITEMS:&[(i32,&str,&str)]=&[(-1,"LEFT","Left"),(1,"RIGHT","Right"),(2,"CURRENT","Current Frame")];
pub const SELECT_GROUPED_ITEMS:&[(i32,&str,&str)]=&[(0,"TYPE","Type"),(1,"DATA","Data"),(2,"STRIPS_UNDER_EFFECT","Strips Under Effect"),(3,"TIME_OVERLAP","Time Overlap"),(4,"VISUAL_OVERLAP","Visual Overlap")];
pub const SELECT_BY_TYPE_ITEMS:&[(i32,&str,&str)]=&[(2,"SCENE","Scene"),(6,"MOVIECLIP","Clip"),(7,"MASK","Mask"),(3,"MOVIE","Movie"),(4,"SOUND","Sound"),(0,"IMAGE","Image"),(28,"COLOR","Color"),(41,"TEXT","Text"),(31,"ADJUSTMENT","Adjustment Layer"),(16,"COMPOSITOR","Compositor"),(1000,"EFFECT","Effect"),(1001,"VISUAL","Visual")];
pub const OPERATORS:&[OperatorDef]=&[
    op!("(De)select All","SEQUENCER_OT_select_all","Select or deselect all strips",OPTYPE_UNDO,"sequencer_edit_poll",&["action:enum select_all"]),
    op!("Select","SEQUENCER_OT_select","Select a strip (last selected becomes the \"active strip\")",OPTYPE_UNDO,"ED_operator_sequencer_active",&["generic_select","mouse_select","center:bool","linked_handle:bool","linked_time:bool","side_of_frame:bool","ignore_connections:bool"]),
    op!("Select Handle","SEQUENCER_OT_select_handle","Select strip handle",OPTYPE_UNDO,"ED_operator_sequencer_active",&["generic_select","ignore_connections:bool"]),
    op!("Select More","SEQUENCER_OT_select_more","Select more strips adjacent to the current selection",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&[]),
    op!("Select Less","SEQUENCER_OT_select_less","Shrink the current selection of adjacent selected strips",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&[]),
    op!("Select Pick Linked","SEQUENCER_OT_select_linked_pick","Select a chain of linked strips nearest to the mouse pointer",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&[]),
    op!("Select Linked","SEQUENCER_OT_select_linked","Select all strips adjacent to the current selection",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&[]),
    op!("Select Handles","SEQUENCER_OT_select_handles","Select gizmo handles on the sides of the selected strip",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&["side:enum=BOTH"]),
    op!("Select Side of Frame","SEQUENCER_OT_select_side_of_frame","Select strips relative to the current frame",OPTYPE_UNDO,"ED_operator_sequencer_active",&["extend:bool skip_save","side:enum"]),
    op!("Select Side","SEQUENCER_OT_select_side","Select strips on the nominated side of the selected strips",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&["side:enum=BOTH"]),
    op!("Box Select","SEQUENCER_OT_select_box","Select strips using box selection",OPTYPE_UNDO,"ED_operator_sequencer_active",&["gesture_box","mode:enum select_operation","tweak:bool skip_save","include_handles:bool skip_save","ignore_connections:bool skip_save"]),
    op!("Lasso Select","SEQUENCER_OT_select_lasso","Select strips using lasso selection",OPTYPE_UNDO|OPTYPE_DEPENDS_ON_CURSOR,"ED_operator_sequencer_active",&["gesture_lasso","mode:enum select_operation"]),
    op!("Circle Select","SEQUENCER_OT_select_circle","Select strips using circle selection",OPTYPE_UNDO,"ED_operator_sequencer_active",&["gesture_circle","mode:enum select_operation","ignore_connections:bool"]),
    op!("Select Grouped","SEQUENCER_OT_select_grouped","Select all strips grouped by various properties",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&["type:enum","extend:bool","use_active_channel:bool"]),
    op!("Select by Type","SEQUENCER_OT_select_by_type","Select all strips that are of a type",OPTYPE_REGISTER|OPTYPE_UNDO,"sequencer_edit_poll",&["type:enum","extend:bool","use_active_channel:bool"]),
];
#[derive(Debug, Clone, Copy, PartialEq)] pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl RectF{ pub fn contains(&self,x:f32,y:f32)->bool{x>=self.xmin&&x<=self.xmax&&y>=self.ymin&&y<=self.ymax}
    pub fn intersects(&self,o:&RectF)->bool{self.xmin<=o.xmax&&self.xmax>=o.xmin&&self.ymin<=o.ymax&&self.ymax>=o.ymin} }
#[derive(Debug, Clone, Copy, PartialEq)] pub struct MouseCoords{pub region:(f32,f32),pub view:(f32,f32)}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Side{Left,Right,Both}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum StripHandle{None,Left,Right,Both}
#[derive(Debug, Clone, PartialEq)] pub struct StripSelection{pub strip:Option<String>,pub handle:StripHandle}
#[derive(Debug, Clone, PartialEq)] pub struct SeqSelectCandidate{pub name:String,pub distance:f32}
pub fn deselect_all_strips(scene:&mut Scene)->bool{let mut changed=false;for s in &mut scene.strips{if s.flag&STRIP_ALLSEL!=0{s.flag&=!STRIP_ALLSEL;changed=true;}}changed}
pub fn all_strips_from_context(scene:&Scene)->Vec<String>{scene.strips.iter().map(|s|s.name.clone()).collect()}
pub fn selected_strips_from_context(scene:&Scene)->Vec<String>{scene.strips.iter().filter(|s|s.selected()).map(|s|s.name.clone()).collect()}
pub fn strip_bounds_get(strip:&Strip)->RectF{RectF{xmin:strip.left,xmax:strip.right,ymin:strip.channel as f32,ymax:strip.channel as f32+1.0}}
pub fn strip_under_mouse_get(scene:&Scene,mouse:(f32,f32))->Option<String>{
    scene.strips.iter().filter(|s|strip_bounds_get(s).contains(mouse.0,mouse.1)).max_by_key(|s|s.channel).map(|s|s.name.clone())
}
pub fn find_neighboring_strip(scene:&Scene,name:&str,side:Side,selected_only:i32)->Option<String>{
    let test=scene.strips.iter().find(|s|s.name==name)?;
    let mut best:Option<&Strip>=None;
    for s in &scene.strips{ if s.channel!=test.channel||s.name==name{continue;}
        if selected_only==1&&!s.selected(){continue;} if selected_only==0&&s.selected(){continue;}
        let ok=match side{Side::Left=>s.right<=test.left+0.001,Side::Right=>s.left>=test.right-0.001,Side::Both=>true};
        if !ok{continue;}
        best=match(best,side){(None,_)=>Some(s),(Some(b),Side::Left)=>Some(if s.right>b.right{s}else{b}),(Some(b),_)=>Some(if s.left<b.left{s}else{b})};
    } best.map(|s|s.name.clone())
}
pub fn strips_are_adjacent(a:&Strip,b:&Strip)->bool{a.channel==b.channel&&((a.right-b.left).abs()<0.001||(b.right-a.left).abs()<0.001)}
pub fn select_strip_single(scene:&mut Scene,name:&str,deselect_all:bool){
    if deselect_all{deselect_all_strips(scene);}
    if let Some(s)=scene.strips.iter_mut().find(|s|s.name==name){s.flag|=SEQ_SELECT;}
    scene.active=Some(name.to_owned());
}
pub fn sequencer_select_set_active(scene:&mut Scene,name:&str){scene.active=Some(name.to_owned());}
pub fn sequencer_select_do_updates(scene:&mut Scene){scene.updates.push("NC_SCENE|ND_SEQUENCER|NA_SELECTED".into());}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum SelectAllAction{Select,Deselect,Invert}
pub fn sequencer_de_select_all_exec(scene:&mut Scene,action:SelectAllAction)->OperatorStatus{
    for s in &mut scene.strips{match action{SelectAllAction::Select=>s.flag|=SEQ_SELECT,SelectAllAction::Deselect=>s.flag&=!STRIP_ALLSEL,SelectAllAction::Invert=>s.flag^=SEQ_SELECT}}
    sequencer_select_do_updates(scene);OperatorStatus::Finished
}
pub fn select_active_side(scene:&mut Scene,side:Side,frame:f32){
    for s in &mut scene.strips{let hit=match side{Side::Left=>s.right<=frame,Side::Right=>s.left>=frame,Side::Both=>s.left<=frame&&s.right>=frame};if hit{s.flag|=SEQ_SELECT;}}
}
pub fn select_active_side_range(scene:&mut Scene,side:Side,ranges:&[i32;MAX_CHANNELS],frame_init:i32){
    for s in &mut scene.strips{ if s.channel<0||s.channel as usize>=MAX_CHANNELS{continue;}
        let limit=ranges[s.channel as usize]; if limit==frame_init{continue;}
        let hit=match side{Side::Left=>s.left<limit as f32,Side::Right=>s.left>limit as f32,Side::Both=>false};
        if hit{s.flag|=SEQ_SELECT;} }
}
pub fn sequencer_select_side_exec(scene:&mut Scene,side:Side)->OperatorStatus{
    let init=if side==Side::Left{i32::MIN}else{i32::MAX};let mut ranges=[init;MAX_CHANNELS];let mut any=false;
    for s in &scene.strips{if s.selected()&&s.channel>=0&&(s.channel as usize)<MAX_CHANNELS{any=true;let e=&mut ranges[s.channel as usize];
        if side==Side::Left{*e=(*e).max(s.left as i32);}else{*e=(*e).min(s.left as i32);}}}
    if !any{return OperatorStatus::Cancelled;}
    select_active_side_range(scene,side,&ranges,init);sequencer_select_do_updates(scene);OperatorStatus::Finished
}
pub fn sequencer_select_side_of_frame(scene:&mut Scene,side:i32,extend:bool){
    if !extend{deselect_all_strips(scene);}let f=scene.current_frame as f32;
    for s in &mut scene.strips{let hit=match side{-1=>s.right<=f,1=>s.left>=f,2=>s.left<=f&&s.right>f,_=>false};if hit{s.flag|=SEQ_SELECT;}}
}
pub fn sequencer_select_side_of_frame_exec(scene:&mut Scene,side:i32,extend:bool)->OperatorStatus{sequencer_select_side_of_frame(scene,side,extend);sequencer_select_do_updates(scene);OperatorStatus::Finished}
pub fn handle_is_selected(strip:&Strip,handle:StripHandle)->bool{match handle{StripHandle::Left=>strip.flag&SEQ_LEFTSEL!=0,StripHandle::Right=>strip.flag&SEQ_RIGHTSEL!=0,StripHandle::Both=>strip.flag&(SEQ_LEFTSEL|SEQ_RIGHTSEL)==(SEQ_LEFTSEL|SEQ_RIGHTSEL),StripHandle::None=>false}}
pub fn can_select_handle(strip:&Strip,pixelx:f32)->bool{(strip.right-strip.left)/pixelx>8.0}
pub fn inner_clickable_handle_size_get(strip:&Strip,pixelx:f32)->f32{(10.0*pixelx).min((strip.right-strip.left)/2.0)}
pub fn strip_clickable_areas_get(strip:&Strip,pixelx:f32)->(RectF,RectF,RectF){
    let h=inner_clickable_handle_size_get(strip,pixelx);let b=strip_bounds_get(strip);
    (RectF{xmax:strip.left+h,..b},RectF{xmin:strip.left+h,xmax:strip.right-h,..b},RectF{xmin:strip.right-h,..b})
}
pub fn pick_strip_and_handle(scene:&Scene,mouse:(f32,f32),pixelx:f32)->StripSelection{
    let Some(name)=strip_under_mouse_get(scene,mouse)else{return StripSelection{strip:None,handle:StripHandle::None}};
    let s=scene.strips.iter().find(|s|s.name==name).unwrap();let (l,_,r)=strip_clickable_areas_get(s,pixelx);
    let handle=if can_select_handle(s,pixelx)&&l.contains(mouse.0,mouse.1){StripHandle::Left}
        else if can_select_handle(s,pixelx)&&r.contains(mouse.0,mouse.1){StripHandle::Right}else{StripHandle::None};
    StripSelection{strip:Some(name),handle}
}
pub fn element_already_selected(scene:&Scene,sel:&StripSelection)->bool{
    let Some(name)=&sel.strip else{return false};
    scene.strips.iter().find(|s|&s.name==name).map(|s|s.selected()&&(sel.handle==StripHandle::None||handle_is_selected(s,sel.handle))).unwrap_or(false)
}
pub fn sequencer_select_connected_strips(scene:&mut Scene,name:&str){
    let mut queue=vec![name.to_owned()];let mut seen:Vec<String>=Vec::new();
    while let Some(n)=queue.pop(){if seen.contains(&n){continue;}seen.push(n.clone());
        if let Some(s)=scene.strips.iter().find(|s|s.name==n){for c in &s.connected{queue.push(c.clone());}}}
    for s in &mut scene.strips{if seen.contains(&s.name){s.flag|=SEQ_SELECT;}}
}
pub fn sequencer_copy_handles_to_selected_strips(scene:&mut Scene,handle:StripHandle){
    for s in &mut scene.strips{if s.selected(){match handle{StripHandle::Left=>s.flag|=SEQ_LEFTSEL,StripHandle::Right=>s.flag|=SEQ_RIGHTSEL,StripHandle::Both=>s.flag|=SEQ_LEFTSEL|SEQ_RIGHTSEL,StripHandle::None=>{}}}}
}
pub fn sequencer_select_linked_handle(scene:&mut Scene,name:&str,handle:StripHandle){
    let neighbor=match handle{StripHandle::Left=>find_neighboring_strip(scene,name,Side::Left,-1),StripHandle::Right=>find_neighboring_strip(scene,name,Side::Right,-1),_=>None};
    if let Some(n)=neighbor{if let Some(s)=scene.strips.iter_mut().find(|s|s.name==n){
        s.flag|=SEQ_SELECT|if handle==StripHandle::Left{SEQ_RIGHTSEL}else{SEQ_LEFTSEL};}}
}
pub fn select_linked_time_strip(scene:&mut Scene,name:&str){
    let Some(t)=scene.strips.iter().find(|s|s.name==name).cloned()else{return};
    for s in &mut scene.strips{if (s.left-t.left).abs()<0.001||(s.right-t.right).abs()<0.001{s.flag|=SEQ_SELECT;}}
}
pub fn select_linked_time(scene:&mut Scene){let sel=selected_strips_from_context(scene);for n in sel{select_linked_time_strip(scene,&n);}}
fn adjacent_names(scene:&Scene)->Vec<String>{
    let mut out=Vec::new();
    for s in &scene.strips{if s.selected(){for side in[Side::Left,Side::Right]{if let Some(n)=find_neighboring_strip(scene,&s.name,side,-1){
        if let Some(t)=scene.strips.iter().find(|x|x.name==n){if strips_are_adjacent(s,t)&&!out.contains(&n){out.push(n);}}}}}}
    out
}
pub fn select_linked_internal(scene:&mut Scene)->bool{
    let mut changed=false;loop{let before=selected_strips_from_context(scene).len();
        for n in adjacent_names(scene){if let Some(s)=scene.strips.iter_mut().find(|s|s.name==n){s.flag|=SEQ_SELECT;}}
        if selected_strips_from_context(scene).len()==before{break;}changed=true;}changed
}
pub fn sequencer_select_linked_exec(scene:&mut Scene)->OperatorStatus{if select_linked_internal(scene){sequencer_select_do_updates(scene);OperatorStatus::Finished}else{OperatorStatus::Cancelled}}
pub fn select_more_less_impl(scene:&mut Scene,more:bool)->bool{
    if more{let mut changed=false;for n in adjacent_names(scene){if let Some(s)=scene.strips.iter_mut().find(|s|s.name==n){if !s.selected(){s.flag|=SEQ_SELECT;changed=true;}}}changed}
    else{let edge:Vec<String>=scene.strips.iter().filter(|s|s.selected()).filter(|s|{
        [Side::Left,Side::Right].iter().any(|side|match find_neighboring_strip(scene,&s.name,*side,-1){
            Some(n)=>scene.strips.iter().find(|x|x.name==n).map(|t|!t.selected()&&strips_are_adjacent(s,t)).unwrap_or(true),None=>true})})
        .map(|s|s.name.clone()).collect();
        let changed=!edge.is_empty();for s in &mut scene.strips{if edge.contains(&s.name){s.flag&=!STRIP_ALLSEL;}}changed}
}
pub fn sequencer_select_more_exec(scene:&mut Scene)->OperatorStatus{if select_more_less_impl(scene,true){OperatorStatus::Finished}else{OperatorStatus::Cancelled}}
pub fn sequencer_select_less_exec(scene:&mut Scene)->OperatorStatus{if select_more_less_impl(scene,false){OperatorStatus::Finished}else{OperatorStatus::Cancelled}}
pub fn sequencer_select_linked_pick_exec(scene:&mut Scene,mouse:(f32,f32))->OperatorStatus{
    let Some(name)=strip_under_mouse_get(scene,mouse)else{return OperatorStatus::Cancelled};
    deselect_all_strips(scene);select_strip_single(scene,&name,false);select_linked_internal(scene);OperatorStatus::Finished
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum SelectHandlesSide{Left,Right,Both,LeftNeighbor,RightNeighbor,BothNeighbors}
pub fn sequencer_select_handles_exec(scene:&mut Scene,side:SelectHandlesSide)->OperatorStatus{
    let selected=selected_strips_from_context(scene);
    for name in &selected{
        let l=find_neighboring_strip(scene,name,Side::Left,-1);let r=find_neighboring_strip(scene,name,Side::Right,-1);
        match side{
            SelectHandlesSide::Left|SelectHandlesSide::Right|SelectHandlesSide::Both=>{
                if let Some(s)=scene.strips.iter_mut().find(|s|&s.name==name){match side{
                    SelectHandlesSide::Left=>{s.flag&=!SEQ_RIGHTSEL;s.flag|=SEQ_LEFTSEL;}
                    SelectHandlesSide::Right=>{s.flag&=!SEQ_LEFTSEL;s.flag|=SEQ_RIGHTSEL;}
                    _=>s.flag|=SEQ_LEFTSEL|SEQ_RIGHTSEL}}}
            SelectHandlesSide::LeftNeighbor|SelectHandlesSide::BothNeighbors=>{
                if let Some(n)=&l{if let Some(s)=scene.strips.iter_mut().find(|s|&s.name==n){if !s.selected(){s.flag|=SEQ_RIGHTSEL;}}}
                if side==SelectHandlesSide::BothNeighbors{if let Some(n)=&r{if let Some(s)=scene.strips.iter_mut().find(|s|&s.name==n){if !s.selected(){s.flag|=SEQ_LEFTSEL;}}}}}
            SelectHandlesSide::RightNeighbor=>{
                if let Some(n)=&r{if let Some(s)=scene.strips.iter_mut().find(|s|&s.name==n){if !s.selected(){s.flag|=SEQ_LEFTSEL;}}}}
        }
    }
    for s in &mut scene.strips{if s.flag&(SEQ_LEFTSEL|SEQ_RIGHTSEL)!=0{s.flag|=SEQ_SELECT;}}
    sequencer_select_do_updates(scene);OperatorStatus::Finished
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum SelectOp{Set,Extend,Subtract,Invert}
fn apply_op(s:&mut Strip,hit:bool,op:SelectOp,include_handles:bool){
    if !hit{if op==SelectOp::Set{s.flag&=!STRIP_ALLSEL;}return;}
    match op{SelectOp::Set|SelectOp::Extend=>{s.flag|=SEQ_SELECT;if include_handles{s.flag|=SEQ_LEFTSEL|SEQ_RIGHTSEL;}}
        SelectOp::Subtract=>s.flag&=!STRIP_ALLSEL,SelectOp::Invert=>s.flag^=SEQ_SELECT}
}
pub fn sequencer_box_select_exec(scene:&mut Scene,rect:RectF,op:SelectOp,include_handles:bool)->OperatorStatus{
    for s in &mut scene.strips{let hit=strip_bounds_get(s).intersects(&rect);apply_op(s,hit,op,include_handles);}
    sequencer_select_do_updates(scene);OperatorStatus::Finished
}
pub fn point_in_polygon(p:(f32,f32),poly:&[(f32,f32)])->bool{
    let mut inside=false;let mut j=poly.len().saturating_sub(1);
    for i in 0..poly.len(){let (xi,yi)=poly[i];let (xj,yj)=poly[j];
        if (yi>p.1)!=(yj>p.1)&&p.0<(xj-xi)*(p.1-yi)/(yj-yi)+xi{inside=!inside;}j=i;}inside
}
pub fn vse_lasso_select_exec(scene:&mut Scene,poly:&[(f32,f32)],op:SelectOp)->OperatorStatus{
    if poly.len()<3{return OperatorStatus::Cancelled;}
    for s in &mut scene.strips{let b=strip_bounds_get(s);let hit=[(b.xmin,b.ymin),(b.xmax,b.ymin),(b.xmin,b.ymax),(b.xmax,b.ymax),((b.xmin+b.xmax)/2.0,(b.ymin+b.ymax)/2.0)].iter().any(|p|point_in_polygon(*p,poly));
        apply_op(s,hit,op,false);}
    OperatorStatus::Finished
}
pub fn vse_circle_select_exec(scene:&mut Scene,center:(f32,f32),radius:f32,op:SelectOp)->OperatorStatus{
    for s in &mut scene.strips{let b=strip_bounds_get(s);
        let cx=center.0.clamp(b.xmin,b.xmax);let cy=center.1.clamp(b.ymin,b.ymax);
        let hit=(cx-center.0).powi(2)+(cy-center.1).powi(2)<=radius*radius;apply_op(s,hit,op,false);}
    OperatorStatus::Finished
}
pub fn strip_point_image_isect(strip:&Strip,point:(f32,f32))->bool{
    match strip.image_quad{Some(q)=>point_in_polygon(point,&q),None=>false}
}
pub fn strip_select_from_preview(scene:&Scene,point:(f32,f32))->Option<String>{
    scene.strips.iter().filter(|s|strip_point_image_isect(s,point)).max_by_key(|s|s.channel).map(|s|s.name.clone())
}
#[derive(Debug,Clone,Copy,Default,PartialEq)]
pub struct SelectOptions{pub extend:bool,pub center:bool,pub linked_handle:bool,pub linked_time:bool,pub side_of_frame:bool,pub ignore_connections:bool}
pub fn sequencer_select_strip_impl(scene:&mut Scene,sel:&StripSelection,opts:SelectOptions)->bool{
    let Some(name)=sel.strip.clone()else{if !opts.extend{deselect_all_strips(scene);}return false};
    if !opts.extend{deselect_all_strips(scene);}
    if let Some(s)=scene.strips.iter_mut().find(|s|s.name==name){s.flag|=SEQ_SELECT;
        match sel.handle{StripHandle::Left=>s.flag|=SEQ_LEFTSEL,StripHandle::Right=>s.flag|=SEQ_RIGHTSEL,StripHandle::Both=>s.flag|=SEQ_LEFTSEL|SEQ_RIGHTSEL,StripHandle::None=>{}}}
    scene.active=Some(name.clone());
    if !opts.ignore_connections{sequencer_select_connected_strips(scene,&name);}
    if opts.linked_handle&&sel.handle!=StripHandle::None{sequencer_select_linked_handle(scene,&name,sel.handle);}
    if opts.linked_time{select_linked_time_strip(scene,&name);}
    if opts.side_of_frame{let side=if scene.strips.iter().find(|s|s.name==name).map(|s|s.left).unwrap_or(0.0)<scene.current_frame as f32{-1}else{1};
        sequencer_select_side_of_frame(scene,side,true);}
    true
}
pub fn sequencer_select_exec(scene:&mut Scene,mouse:(f32,f32),pixelx:f32,opts:SelectOptions)->OperatorStatus{
    let sel=pick_strip_and_handle(scene,mouse,pixelx);
    if sequencer_select_strip_impl(scene,&sel,opts){sequencer_select_do_updates(scene);OperatorStatus::Finished}else{OperatorStatus::Cancelled}
}
pub fn sequencer_select_handle_exec(scene:&mut Scene,mouse:(f32,f32),pixelx:f32,ignore_connections:bool)->OperatorStatus{
    let sel=pick_strip_and_handle(scene,mouse,pixelx);
    if sel.handle==StripHandle::None{return OperatorStatus::Cancelled;}
    sequencer_select_strip_impl(scene,&sel,SelectOptions{ignore_connections,..Default::default()});
    OperatorStatus::Finished
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum GroupedType{Type,Data,StripsUnderEffect,TimeOverlap,VisualOverlap}
pub fn sequencer_select_grouped_exec(scene:&mut Scene,kind:GroupedType,extend:bool,use_active_channel:bool)->OperatorStatus{
    let Some(active_name)=scene.active.clone()else{return OperatorStatus::Cancelled};
    let Some(active)=scene.strips.iter().find(|s|s.name==active_name).cloned()else{return OperatorStatus::Cancelled};
    if !extend{deselect_all_strips(scene);}
    let mut changed=false;
    for s in &mut scene.strips{
        if use_active_channel&&s.channel!=active.channel{continue;}
        let hit=match kind{
            GroupedType::Type=>s.strip_type==active.strip_type,
            GroupedType::Data=>active.uses_data()&&s.data_key==active.data_key,
            GroupedType::StripsUnderEffect=>s.effect_inputs.contains(&active.name)||active.effect_inputs.contains(&s.name)||s.name==active.name,
            GroupedType::TimeOverlap=>s.left<active.right&&s.right>active.left,
            GroupedType::VisualOverlap=>s.channel<=active.channel&&s.left<active.right&&s.right>active.left,
        };
        if hit{s.flag|=SEQ_SELECT;changed=true;}
    }
    if changed{sequencer_select_do_updates(scene);OperatorStatus::Finished}else{OperatorStatus::Cancelled}
}
pub fn sequencer_select_by_type_exec(scene:&mut Scene,type_value:i32,extend:bool,use_active_channel:bool)->OperatorStatus{
    let active_channel=scene.active.as_ref().and_then(|n|scene.strips.iter().find(|s|&s.name==n)).map(|s|s.channel);
    let mut changed=false;if !extend{changed|=deselect_all_strips(scene);}
    for s in &mut scene.strips{
        if use_active_channel{if let Some(ch)=active_channel{if s.channel!=ch{continue;}}}
        let hit=if type_value==1000{s.strip_type.is_effect()&&!matches!(s.strip_type,StripType::Color|StripType::Text)}
            else if type_value==1001{s.strip_type!=StripType::Sound}
            else{s.strip_type as i32==type_value};
        if hit{s.flag|=SEQ_SELECT;changed=true;}
    }
    if changed{sequencer_select_do_updates(scene);OperatorStatus::Finished}else{OperatorStatus::Cancelled}
}
#[cfg(test)]
mod tests{use super::*;#[test]fn selection_flows(){
    let mut scene=Scene{strips:vec![Strip::new("A",StripType::Movie,1,0.0,50.0),Strip::new("B",StripType::Movie,1,50.0,100.0),Strip::new("C",StripType::Sound,2,0.0,100.0)],active:Some("A".into()),current_frame:60,updates:vec![]};
    assert_eq!(strip_under_mouse_get(&scene,(75.0,1.5)).as_deref(),Some("B"));
    sequencer_select_exec(&mut scene,(10.0,1.5),0.5,SelectOptions::default());
    assert_eq!(selected_strips_from_context(&scene),vec!["A".to_string()]);
    sequencer_select_more_exec(&mut scene);assert!(selected_strips_from_context(&scene).contains(&"B".to_string()));
    sequencer_select_by_type_exec(&mut scene,1001,false,false);
    assert_eq!(selected_strips_from_context(&scene).len(),2);
    assert_eq!(OPERATORS.len(),15);
}}
