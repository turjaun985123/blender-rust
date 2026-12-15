//! Rust port of upstream Blender file `source/blender/animrig/ANIM_keyingsets.hh` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/ANIM_keyingsets.hh";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: Python/context iterators represented as path generators";

// ---- Shared stand-in model (duplicated locally per file, by design) ----
pub type SlotHandle = i32;
pub const SLOT_UNASSIGNED: SlotHandle = 0;
pub const DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE: i32 = 0x37627bf5;
pub const ACT_COLLAPSED: i32 = 1<<0; pub const ACT_SELECTED: i32 = 1<<1;
pub const ACT_MUTED: i32 = 1<<9; pub const ACT_FRAME_RANGE: i32 = 1<<12;
pub const ACT_CYCLIC: i32 = 1<<13;
pub const FCURVE_VISIBLE: i16 = 1<<0; pub const FCURVE_SELECTED: i16 = 1<<1;
pub const FCURVE_ACTIVE: i16 = 1<<2; pub const FCURVE_PROTECTED: i16 = 1<<3;
pub const FCURVE_MUTED: i16 = 1<<4; pub const FCURVE_AUTO_HANDLES: i16 = 1<<5;
pub const FCURVE_MOD_OFF: i16 = 1<<6; pub const FCURVE_DISABLED: i16 = 1<<10;
pub const FCURVE_INT_VALUES: i16 = 1<<11; pub const FCURVE_DISCRETE_VALUES: i16 = 1<<12;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Interpolation { Constant, Linear, Bezier }
#[derive(Clone,Debug,PartialEq)]
pub struct Keyframe { pub frame: f32, pub value: f32, pub interpolation: Interpolation,
    pub selected: bool, pub handle_left: (f32,f32), pub handle_right: (f32,f32) }
impl Keyframe { pub fn new(frame:f32,value:f32)->Self{Self{frame,value,interpolation:Interpolation::Bezier,
    selected:false,handle_left:(frame-1.0,value),handle_right:(frame+1.0,value)}} }
#[derive(Clone,Debug,PartialEq)]
pub struct FCurve { pub rna_path:String, pub array_index:i32, pub group:Option<String>,
    pub keys:Vec<Keyframe>, pub flags:i16, pub extend_linear:bool, pub modifiers:Vec<(f32,f32)> }
impl FCurve {
    pub fn new(rna_path:&str,array_index:i32)->Self{Self{rna_path:rna_path.into(),array_index,
        group:None,keys:Vec::new(),flags:FCURVE_VISIBLE,extend_linear:false,modifiers:Vec::new()}}
    pub fn is_empty(&self)->bool{self.keys.is_empty()}
    pub fn insert_key(&mut self,mut key:Keyframe)->usize{
        if let Some(i)=self.keys.iter().position(|k|(k.frame-key.frame).abs()<1e-4){
            key.selected=self.keys[i].selected||key.selected; self.keys[i]=key; return i; }
        let i=self.keys.partition_point(|k|k.frame<key.frame); self.keys.insert(i,key); i }
    pub fn key_at(&self,frame:f32)->Option<&Keyframe>{self.keys.iter().find(|k|(k.frame-frame).abs()<0.01)}
    pub fn delete_key_at(&mut self,frame:f32)->bool{
        if let Some(i)=self.keys.iter().position(|k|(k.frame-frame).abs()<0.01){self.keys.remove(i);true}else{false}}
    pub fn frame_range(&self,include_modifiers:bool)->Option<(f32,f32)>{
        let mut r=self.keys.first().map(|k|(k.frame,self.keys.last().unwrap().frame));
        if include_modifiers { for &(a,b) in &self.modifiers { r=Some(match r{None=>(a,b),
            Some((x,y))=>(x.min(a),y.max(b))}); } } r }
    pub fn evaluate(&self,frame:f32)->f32{
        if self.keys.is_empty(){return 0.0;}
        let first=&self.keys[0]; let last=self.keys.last().unwrap();
        if frame<=first.frame { if self.extend_linear && self.keys.len()>1 {
            let n=&self.keys[1]; let d=n.frame-first.frame;
            if d.abs()>1e-6 { return first.value+(n.value-first.value)/d*(frame-first.frame); } }
            return first.value; }
        if frame>=last.frame { if self.extend_linear && self.keys.len()>1 {
            let p=&self.keys[self.keys.len()-2]; let d=last.frame-p.frame;
            if d.abs()>1e-6 { return last.value+(last.value-p.value)/d*(frame-last.frame); } }
            return last.value; }
        let i=self.keys.partition_point(|k|k.frame<=frame)-1;
        let (a,b)=(&self.keys[i],&self.keys[i+1]); let t=(frame-a.frame)/(b.frame-a.frame);
        match a.interpolation { Interpolation::Constant=>a.value,
            Interpolation::Linear=>a.value+(b.value-a.value)*t,
            Interpolation::Bezier=>{ // cubic Bezier through the two handles, x solved by bisection
                let (x0,x1,x2,x3)=(a.frame,a.handle_right.0,b.handle_left.0,b.frame);
                let (mut lo,mut hi)=(0.0f32,1.0f32);
                for _ in 0..24 { let m=(lo+hi)/2.0; let u=1.0-m;
                    let x=u*u*u*x0+3.0*u*u*m*x1+3.0*u*m*m*x2+m*m*m*x3;
                    if x<frame{lo=m}else{hi=m} }
                let m=(lo+hi)/2.0; let u=1.0-m;
                u*u*u*a.value+3.0*u*u*m*a.handle_right.1+3.0*u*m*m*b.handle_left.1+m*m*m*b.value } } }
    pub fn deselect_keys(&mut self){for k in &mut self.keys{k.selected=false;}}
    pub fn matches(&self,path:&str,index:i32)->bool{self.rna_path==path&&self.array_index==index}
}
#[derive(Clone,Debug,PartialEq)] pub struct ChannelGroup{pub name:String,pub flags:i32}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Channelbag{pub slot_handle:SlotHandle,pub fcurves:Vec<FCurve>,pub groups:Vec<ChannelGroup>}
impl Channelbag{
    pub fn new(slot_handle:SlotHandle)->Self{Self{slot_handle,fcurves:Vec::new(),groups:Vec::new()}}
    pub fn fcurve_find(&self,path:&str,index:i32)->Option<&FCurve>{
        self.fcurves.iter().find(|f|f.matches(path,index))}
    pub fn fcurve_ensure(&mut self,path:&str,index:i32,group:Option<&str>)->&mut FCurve{
        if let Some(i)=self.fcurves.iter().position(|f|f.matches(path,index)){return &mut self.fcurves[i];}
        let mut f=FCurve::new(path,index);
        if let Some(g)=group{self.channel_group_ensure(g); f.group=Some(g.into());}
        self.fcurves.push(f); self.restore_channel_group_invariants();
        let i=self.fcurves.iter().position(|f|f.matches(path,index)).unwrap();
        &mut self.fcurves[i] }
    pub fn channel_group_find(&self,name:&str)->Option<usize>{self.groups.iter().position(|g|g.name==name)}
    pub fn channel_group_create(&mut self,name:&str)->usize{
        // Unique-ify like Blender: "Name", "Name.001", ...
        let mut candidate=name.to_string(); let mut n=1;
        while self.channel_group_find(&candidate).is_some(){candidate=format!("{name}.{n:03}");n+=1;}
        self.groups.push(ChannelGroup{name:candidate,flags:0}); self.groups.len()-1 }
    pub fn channel_group_ensure(&mut self,name:&str)->usize{
        self.channel_group_find(name).unwrap_or_else(||self.channel_group_create(name)) }
    pub fn channel_group_remove(&mut self,name:&str)->bool{
        if let Some(i)=self.channel_group_find(name){self.groups.remove(i);
            for f in &mut self.fcurves{if f.group.as_deref()==Some(name){f.group=None;}} true}else{false}}
    pub fn channel_group_containing_index(&self,fcurve_index:usize)->i32{
        match self.fcurves.get(fcurve_index).and_then(|f|f.group.as_ref()){
            Some(g)=>self.channel_group_find(g).map(|i|i as i32).unwrap_or(-1),None=>-1}}
    pub fn fcurve_assign_to_channel_group(&mut self,fcurve_index:usize,group:&str)->bool{
        if fcurve_index>=self.fcurves.len(){return false;}
        self.channel_group_ensure(group); self.fcurves[fcurve_index].group=Some(group.into());
        self.restore_channel_group_invariants(); true }
    pub fn fcurve_ungroup(&mut self,fcurve_index:usize)->bool{
        if fcurve_index>=self.fcurves.len(){return false;}
        self.fcurves[fcurve_index].group=None; self.restore_channel_group_invariants(); true }
    pub fn fcurve_remove_by_index(&mut self,i:usize)->Option<FCurve>{
        if i<self.fcurves.len(){Some(self.fcurves.remove(i))}else{None}}
    pub fn fcurve_move_to_index(&mut self,from:usize,to:usize){
        if from>=self.fcurves.len(){return;} let f=self.fcurves.remove(from);
        let to=to.min(self.fcurves.len()); self.fcurves.insert(to,f);
        self.restore_channel_group_invariants(); }
    pub fn channel_group_move_to_index(&mut self,from:usize,to:usize){
        if from>=self.groups.len(){return;} let g=self.groups.remove(from);
        let to=to.min(self.groups.len()); self.groups.insert(to,g);
        self.restore_channel_group_invariants(); }
    /// Invariant: curves of one group are contiguous, groups in group order,
    /// ungrouped curves last (stable within each bucket).
    pub fn restore_channel_group_invariants(&mut self){
        let order:Vec<Option<String>>=self.groups.iter().map(|g|Some(g.name.clone()))
            .chain(std::iter::once(None)).collect();
        let mut out=Vec::with_capacity(self.fcurves.len());
        for bucket in &order{ for f in self.fcurves.iter().filter(|f|&f.group==bucket){out.push(f.clone());} }
        // Curves naming a non-existent group keep their place at the end.
        for f in &self.fcurves{ if f.group.is_some()&&!order.contains(&f.group){out.push(f.clone());} }
        self.fcurves=out; }
}
#[derive(Clone,Debug,PartialEq)]
pub struct StripKeyframeData{pub channelbags:Vec<Channelbag>}
impl StripKeyframeData{
    pub fn channelbag_for_slot(&self,h:SlotHandle)->Option<&Channelbag>{
        self.channelbags.iter().find(|c|c.slot_handle==h)}
    pub fn channelbag_for_slot_mut(&mut self,h:SlotHandle)->Option<&mut Channelbag>{
        self.channelbags.iter_mut().find(|c|c.slot_handle==h)}
    pub fn channelbag_index_for_slot(&self,h:SlotHandle)->i64{
        self.channelbags.iter().position(|c|c.slot_handle==h).map(|i|i as i64).unwrap_or(-1)}
    pub fn channelbag_for_slot_ensure(&mut self,h:SlotHandle)->&mut Channelbag{
        if let Some(i)=self.channelbags.iter().position(|c|c.slot_handle==h){return &mut self.channelbags[i];}
        self.channelbags.push(Channelbag::new(h)); self.channelbags.last_mut().unwrap() }
    pub fn slot_data_remove(&mut self,h:SlotHandle){self.channelbags.retain(|c|c.slot_handle!=h);}
    pub fn slot_data_duplicate(&mut self,src:SlotHandle,dst:SlotHandle){
        if let Some(cb)=self.channelbag_for_slot(src).cloned(){self.slot_data_remove(dst);
            let mut cb=cb; cb.slot_handle=dst; self.channelbags.push(cb);} }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum StripType{Keyframe=0}
#[derive(Clone,Debug,PartialEq)]
pub struct Strip{pub strip_type:StripType,pub frame_start:f32,pub frame_end:f32,
    pub time_offset:f32,pub data_index:i32}
impl Strip{
    pub fn new_infinite(data_index:i32)->Self{Self{strip_type:StripType::Keyframe,
        frame_start:f32::NEG_INFINITY,frame_end:f32::INFINITY,time_offset:0.0,data_index}}
    pub fn is_infinite(&self)->bool{self.frame_start==f32::NEG_INFINITY&&self.frame_end==f32::INFINITY}
    pub fn contains_frame(&self,f:f32)->bool{f>=self.frame_start&&f<=self.frame_end}
    pub fn is_last_frame(&self,f:f32)->bool{(f-self.frame_end).abs()<1e-6}
    pub fn resize(&mut self,start:f32,end:f32){debug_assert!(start<=end);
        self.frame_start=start;self.frame_end=end;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LayerMixMode{Replace=0,Offset=1,Add=2,Subtract=3,Multiply=4}
pub const LAYER_FLAG_ENABLED:u8=1<<0;
#[derive(Clone,Debug,PartialEq)]
pub struct Layer{pub name:String,pub flags:u8,pub mix_mode:LayerMixMode,pub influence:f32,pub strips:Vec<Strip>}
impl Layer{
    pub fn new(name:&str)->Self{Self{name:name.into(),flags:LAYER_FLAG_ENABLED,
        mix_mode:LayerMixMode::Replace,influence:1.0,strips:Vec::new()}}
    pub fn is_enabled(&self)->bool{self.flags&LAYER_FLAG_ENABLED!=0}
    pub fn strip_remove(&mut self,index:usize)->bool{
        if index<self.strips.len(){self.strips.remove(index);true}else{false}}
}
pub const SLOT_FLAG_EXPANDED:u8=1<<0; pub const SLOT_FLAG_SELECTED:u8=1<<1;
pub const SLOT_FLAG_ACTIVE:u8=1<<2;
#[derive(Clone,Debug,PartialEq)]
pub struct Slot{pub handle:SlotHandle,pub identifier:String,pub idtype:Option<[u8;2]>,
    pub flags:u8,pub users:Vec<String>,pub owners:Vec<String>}
impl Slot{
    pub const UNASSIGNED:SlotHandle=0;
    pub const IDENTIFIER_LENGTH_MIN:usize=3;
    pub fn new(handle:SlotHandle)->Self{Self{handle,identifier:String::new(),idtype:None,
        flags:SLOT_FLAG_EXPANDED,users:Vec::new(),owners:Vec::new()}}
    pub fn has_idtype(&self)->bool{self.idtype.is_some()}
    pub fn idtype_string(&self)->String{match self.idtype{
        Some([a,b])=>String::from_utf8_lossy(&[a,b]).into_owned(),None=>String::new()}}
    pub fn identifier_prefix(&self)->&str{&self.identifier[..self.identifier.len().min(2)]}
    pub fn identifier_without_prefix(&self)->&str{
        if self.identifier.len()>2{&self.identifier[2..]}else{""}}
    pub fn is_suitable_for(&self,id_code:&[u8;2])->bool{
        self.idtype.is_none()||self.idtype==Some(*id_code)}
    pub fn is_expanded(&self)->bool{self.flags&SLOT_FLAG_EXPANDED!=0}
    pub fn set_expanded(&mut self,v:bool){if v{self.flags|=SLOT_FLAG_EXPANDED}else{self.flags&=!SLOT_FLAG_EXPANDED}}
    pub fn is_selected(&self)->bool{self.flags&SLOT_FLAG_SELECTED!=0}
    pub fn set_selected(&mut self,v:bool){if v{self.flags|=SLOT_FLAG_SELECTED}else{self.flags&=!SLOT_FLAG_SELECTED}}
    pub fn is_active(&self)->bool{self.flags&SLOT_FLAG_ACTIVE!=0}
    pub fn users_add(&mut self,id:&str,owner:&str){
        if !self.users.iter().any(|u|u==id){self.users.push(id.into());self.owners.push(owner.into());}}
    pub fn users_remove(&mut self,id:&str){
        if let Some(i)=self.users.iter().position(|u|u==id){self.users.remove(i);self.owners.remove(i);}}
    pub fn identifier_ensure_prefix(&mut self){
        if let Some(code)=self.idtype{let prefix=self.idtype_string();
            if !self.identifier.starts_with(&prefix){
                let rest=self.identifier_without_prefix().to_string();
                let rest=if rest.is_empty(){self.identifier.clone()}else{rest};
                self.identifier=format!("{prefix}{rest}"); let _=code; } } }
}
#[derive(Clone,Debug,PartialEq)]
pub enum Event{DepsgraphRelationRebuild,SlotUsersInvalidated(String),TagUpdate(String),
    Report(String),ActionAssigned(String),SlotAssigned(SlotHandle)}
#[derive(Clone,Debug,PartialEq)]
pub struct Action{pub name:String,pub flags:i32,pub frame_start:f32,pub frame_end:f32,
    pub layers:Vec<Layer>,pub slots:Vec<Slot>,pub strip_keyframe_data:Vec<StripKeyframeData>,
    pub legacy_fcurves:Vec<FCurve>,pub legacy_groups:Vec<ChannelGroup>,
    pub last_slot_handle:i32,pub id_root:Option<[u8;2]>,pub events:Vec<Event>}
impl Default for Action{fn default()->Self{Self::new("")}}
impl Action{
    pub fn new(name:&str)->Self{Self{name:name.into(),flags:0,frame_start:0.0,frame_end:0.0,
        layers:Vec::new(),slots:Vec::new(),strip_keyframe_data:Vec::new(),legacy_fcurves:Vec::new(),
        legacy_groups:Vec::new(),last_slot_handle:DNA_DEFAULT_ACTION_LAST_SLOT_HANDLE,
        id_root:None,events:Vec::new()}}
    pub fn is_layered(&self)->bool{!self.layers.is_empty()||!self.slots.is_empty()}
    pub fn is_empty(&self)->bool{self.layers.iter().all(|l|l.strips.is_empty())
        &&self.strip_keyframe_data.iter().all(|d|d.channelbags.iter().all(|c|c.fcurves.is_empty()))
        &&self.legacy_fcurves.is_empty()}
    pub fn layer_add(&mut self,name:Option<&str>)->usize{
        let n=name.map(|s|s.to_string()).unwrap_or_else(||format!("Layer {}",self.layers.len()+1));
        self.layers.push(Layer::new(&n)); self.id_root=None; self.layers.len()-1 }
    pub fn layer_remove(&mut self,index:usize)->bool{
        if index>=self.layers.len(){return false;}
        let layer=self.layers.remove(index);
        for strip in &layer.strips{self.strip_keyframe_data_remove_if_unused(strip.data_index);}
        true }
    pub fn strip_keyframe_data_append(&mut self,data:StripKeyframeData)->i32{
        self.strip_keyframe_data.push(data); (self.strip_keyframe_data.len()-1) as i32 }
    pub fn strip_keyframe_data_remove_if_unused(&mut self,index:i32){
        if index<0||index as usize>=self.strip_keyframe_data.len(){return;}
        let used=self.layers.iter().flat_map(|l|&l.strips).any(|s|s.data_index==index);
        if !used{self.strip_keyframe_data.remove(index as usize);
            for l in &mut self.layers{for s in &mut l.strips{if s.data_index>index{s.data_index-=1;}}}} }
    pub fn layer_keystrip_ensure(&mut self){
        if self.layers.is_empty(){self.layer_add(Some("Layer"));}
        if self.layers[0].strips.is_empty(){
            let idx=self.strip_keyframe_data_append(StripKeyframeData{channelbags:Vec::new()});
            self.layers[0].strips.push(Strip::new_infinite(idx)); } }
    pub fn get_layer_for_keyframing(&mut self)->Option<usize>{
        if self.layers.is_empty(){None}else{Some(0)} }
    pub fn slot_for_handle(&self,h:SlotHandle)->Option<&Slot>{
        if h==SLOT_UNASSIGNED{None}else{self.slots.iter().find(|s|s.handle==h)} }
    pub fn slot_for_handle_mut(&mut self,h:SlotHandle)->Option<&mut Slot>{
        if h==SLOT_UNASSIGNED{None}else{self.slots.iter_mut().find(|s|s.handle==h)} }
    pub fn find_slot_index(&self,h:SlotHandle)->i64{
        self.slots.iter().position(|s|s.handle==h).map(|i|i as i64).unwrap_or(-1)}
    pub fn slot_find_by_identifier(&self,id:&str)->Option<&Slot>{
        self.slots.iter().find(|s|s.identifier==id)}
    fn next_handle(&mut self)->SlotHandle{self.last_slot_handle+=1;self.last_slot_handle}
    pub fn slot_add(&mut self)->SlotHandle{
        let h=self.next_handle(); self.slots.push(Slot::new(h)); self.id_root=None; h }
    pub fn slot_add_for_id_type(&mut self,code:[u8;2])->SlotHandle{
        let h=self.slot_add(); let i=self.slots.len()-1;
        self.slots[i].idtype=Some(code);
        let base=format!("{}Slot",String::from_utf8_lossy(&code));
        self.slot_identifier_define(i,&base); h }
    pub fn slot_add_for_id(&mut self,code:[u8;2],id_name:&str,last_identifier:&str)->SlotHandle{
        let h=self.slot_add(); let i=self.slots.len()-1; self.slots[i].idtype=Some(code);
        let wanted=if last_identifier.len()>=Slot::IDENTIFIER_LENGTH_MIN
            &&last_identifier.starts_with(&String::from_utf8_lossy(&code).into_owned()){
            last_identifier.to_string()}else{format!("{}{}",String::from_utf8_lossy(&code),id_name)};
        self.slot_identifier_define(i,&wanted); h }
    pub fn slot_identifier_define(&mut self,index:usize,identifier:&str){
        // Make unique against the other slots with numeric suffixes.
        let mut candidate=identifier.to_string(); let mut n=1;
        while self.slots.iter().enumerate().any(|(i,s)|i!=index&&s.identifier==candidate){
            candidate=format!("{identifier}.{n:03}"); n+=1; }
        self.slots[index].identifier=candidate; }
    pub fn slot_display_name_define(&mut self,index:usize,display:&str){
        let prefix=self.slots[index].idtype_string();
        self.slot_identifier_define(index,&format!("{prefix}{display}")); }
    pub fn slot_idtype_define(&mut self,index:usize,code:[u8;2]){
        self.slots[index].idtype=Some(code); self.slots[index].identifier_ensure_prefix();
        let id=self.slots[index].identifier.clone(); self.slot_identifier_define(index,&id); }
    pub fn slot_remove(&mut self,handle:SlotHandle)->bool{
        let Some(i)=self.slots.iter().position(|s|s.handle==handle)else{return false};
        self.slots.remove(i);
        for d in &mut self.strip_keyframe_data{d.slot_data_remove(handle);}
        true }
    pub fn slot_move_to_index(&mut self,handle:SlotHandle,to:usize){
        if let Some(i)=self.slots.iter().position(|s|s.handle==handle){
            let s=self.slots.remove(i); let to=to.min(self.slots.len()); self.slots.insert(to,s);} }
    pub fn slot_active_set(&mut self,handle:SlotHandle){
        for s in &mut self.slots{
            if s.handle==handle{s.flags|=SLOT_FLAG_ACTIVE}else{s.flags&=!SLOT_FLAG_ACTIVE}} }
    pub fn slot_active_get(&self)->Option<&Slot>{self.slots.iter().find(|s|s.is_active())}
    pub fn channelbags_for_slot(&self,h:SlotHandle)->Vec<&Channelbag>{
        self.strip_keyframe_data.iter().filter_map(|d|d.channelbag_for_slot(h)).collect()}
    pub fn is_slot_animated(&self,h:SlotHandle)->bool{
        self.channelbags_for_slot(h).iter().any(|c|!c.fcurves.is_empty())}
    pub fn has_keyframes(&self,h:SlotHandle)->bool{
        self.channelbags_for_slot(h).iter()
            .any(|c|c.fcurves.iter().any(|f|!f.keys.is_empty()))}
    pub fn all_fcurves(&self)->Vec<&FCurve>{
        let mut v:Vec<&FCurve>=self.legacy_fcurves.iter().collect();
        for d in &self.strip_keyframe_data{for c in &d.channelbags{v.extend(c.fcurves.iter());}} v }
    pub fn get_frame_range_of_keys(&self,include_modifiers:bool)->(f32,f32){
        if self.flags&ACT_FRAME_RANGE!=0{return (self.frame_start,self.frame_end);}
        let mut range:Option<(f32,f32)>=None;
        for f in self.all_fcurves(){if let Some((a,b))=f.frame_range(include_modifiers){
            range=Some(match range{None=>(a,b),Some((x,y))=>(x.min(a),y.max(b))});}}
        range.unwrap_or((0.0,0.0)) }
    pub fn get_frame_range(&self)->(f32,f32){self.get_frame_range_of_keys(true)}
    pub fn get_frame_range_of_slot(&self,h:SlotHandle)->(f32,f32){
        let mut range:Option<(f32,f32)>=None;
        for c in self.channelbags_for_slot(h){for f in &c.fcurves{
            if let Some((a,b))=f.frame_range(true){
                range=Some(match range{None=>(a,b),Some((x,y))=>(x.min(a),y.max(b))});}}}
        range.unwrap_or((0.0,0.0)) }
    pub fn has_single_frame(&self)->bool{
        let (a,b)=self.get_frame_range_of_keys(false); (a-b).abs()<1e-6&&self.has_any_keys() }
    pub fn has_any_keys(&self)->bool{self.all_fcurves().iter().any(|f|!f.keys.is_empty())}
    pub fn is_cyclic(&self)->bool{self.flags&ACT_CYCLIC!=0&&self.flags&ACT_FRAME_RANGE!=0}
    pub fn first_slot_handle(&self)->SlotHandle{
        self.slots.first().map(|s|s.handle).unwrap_or(SLOT_UNASSIGNED)}
    pub fn deselect_keys(&mut self){
        for f in &mut self.legacy_fcurves{f.deselect_keys();}
        for d in &mut self.strip_keyframe_data{for c in &mut d.channelbags{
            for f in &mut c.fcurves{f.deselect_keys();}}} }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct AnimData{pub action:Option<String>,pub slot_handle:SlotHandle,
    pub last_slot_identifier:String,pub tmp_action:Option<String>,pub tmp_slot_handle:SlotHandle,
    pub drivers:Vec<FCurve>,pub nla_tracks:Vec<NlaTrack>,pub flag:i32}
pub const ADT_NLA_EDIT_ON:i32=1<<8;
#[derive(Clone,Debug,PartialEq)]
pub struct NlaStrip{pub name:String,pub action:Option<String>,pub slot_handle:SlotHandle,
    pub last_slot_identifier:String,pub frame_start:f32,pub frame_end:f32,
    pub action_frame_start:f32,pub action_frame_end:f32,pub influence:f32,pub blend_mode:i32,
    pub repeat:f32,pub muted:bool}
impl NlaStrip{pub fn new(name:&str)->Self{Self{name:name.into(),action:None,slot_handle:0,
    last_slot_identifier:String::new(),frame_start:0.0,frame_end:0.0,action_frame_start:0.0,
    action_frame_end:0.0,influence:1.0,blend_mode:0,repeat:1.0,muted:false}}
    pub fn map_frame(&self,scene_frame:f32)->f32{
        let span=(self.frame_end-self.frame_start).max(1e-6);
        let t=((scene_frame-self.frame_start)/span*self.repeat).fract();
        self.action_frame_start+t*(self.action_frame_end-self.action_frame_start)} }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NlaTrack{pub name:String,pub strips:Vec<NlaStrip>,pub muted:bool,pub solo:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct Id{pub name:String,pub code:[u8;2],pub animatable:bool,pub adt:Option<AnimData>,
    pub data_name:Option<String>}
impl Id{pub fn new(name:&str,code:[u8;2])->Self{Self{name:name.into(),code,animatable:true,
    adt:None,data_name:None}}
    pub fn ensure_animdata(&mut self)->&mut AnimData{self.adt.get_or_insert_with(Default::default)} }

pub const ANIM_KS_LOCATION_ID:&str="Location";
pub const ANIM_KS_ROTATION_ID:&str="Rotation";
pub const ANIM_KS_SCALING_ID:&str="Scaling";
pub const ANIM_KS_LOC_ROT_SCALE_ID:&str="LocRotScale";
pub const ANIM_KS_LOC_ROT_SCALE_CPROP_ID:&str="LocRotScaleCProp";
pub const ANIM_KS_AVAILABLE_ID:&str="Available";
pub const ANIM_KS_WHOLE_CHARACTER_ID:&str="WholeCharacter";
pub const ANIM_KS_WHOLE_CHARACTER_SELECTED_ID:&str="WholeCharacterSelected";
#[derive(Clone,Debug,PartialEq)]
pub struct KeyingSetPath{pub id_name:String,pub rna_path:String,pub array_index:i32,
    pub group:Option<String>}
#[derive(Clone,Debug,PartialEq)]
pub struct KeyingSet{pub idname:String,pub name:String,pub paths:Vec<KeyingSetPath>,
    pub keying_flag:i16,pub is_builtin:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct KeyingSetInfo{pub idname:String,pub name:String,pub description:String,
    pub keying_flag:i16,pub paths:Vec<(String,i32)>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifyKeyMode{Insert=0,DeleteKey=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ModifyKeyReturn{Success=0,InvalidContext=-1,MissingTypeinfo=-2}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct KeyingSetRegistry{pub infos:Vec<KeyingSetInfo>,pub builtins:Vec<KeyingSet>}
impl KeyingSetRegistry{
    pub fn keyingset_info_register(&mut self,info:KeyingSetInfo){
        if self.infos.iter().any(|i|i.idname==info.idname){return;}
        self.builtins.push(KeyingSet{idname:info.idname.clone(),name:info.name.clone(),
            paths:info.paths.iter().map(|(p,i)|KeyingSetPath{id_name:String::new(),
                rna_path:p.clone(),array_index:*i,group:None}).collect(),
            keying_flag:info.keying_flag,is_builtin:true});
        self.infos.push(info); }
    pub fn keyingset_info_unregister(&mut self,idname:&str){
        self.infos.retain(|i|i.idname!=idname);
        self.builtins.retain(|k|k.idname!=idname); }
    pub fn keyingset_infos_exit(&mut self){self.infos.clear();self.builtins.clear();}
    pub fn builtin_keyingset_get_named(&self,name:&str)->Option<&KeyingSet>{
        self.builtins.iter().find(|k|k.name==name||k.idname==name) }
    pub fn keyingset_info_find_name(&self,name:&str)->Option<&KeyingSetInfo>{
        self.infos.iter().find(|i|i.name==name||i.idname==name) }
}
pub fn builtin_keyingset_paths(idname:&str,rotation_path:&str)->Vec<(String,i32)>{
    let loc:Vec<(String,i32)>=(0..3).map(|i|("location".into(),i)).collect();
    let rot:Vec<(String,i32)>=(0..if rotation_path.contains("quaternion"){4}else{3})
        .map(|i|(rotation_path.into(),i)).collect();
    let scale:Vec<(String,i32)>=(0..3).map(|i|("scale".into(),i)).collect();
    match idname{ANIM_KS_LOCATION_ID=>loc,ANIM_KS_ROTATION_ID=>rot,
        ANIM_KS_SCALING_ID=>scale,
        ANIM_KS_LOC_ROT_SCALE_ID|ANIM_KS_LOC_ROT_SCALE_CPROP_ID=>
            [loc,rot,scale].concat(),
        _=>Vec::new()} }
pub fn validate_keyingset(sources:Option<&[String]>,keyingset:&KeyingSet,
    registry:&KeyingSetRegistry)->ModifyKeyReturn{
    if keyingset.is_builtin&&registry.keyingset_info_find_name(&keyingset.idname).is_none()
        &&builtin_keyingset_paths(&keyingset.idname,"rotation_euler").is_empty()
        &&keyingset.paths.is_empty(){return ModifyKeyReturn::MissingTypeinfo;}
    if sources.map(|s|s.is_empty()).unwrap_or(false)&&keyingset.paths.is_empty(){
        return ModifyKeyReturn::InvalidContext; }
    ModifyKeyReturn::Success }
pub fn keyingset_find_id(keyingset:&KeyingSet,id_name:&str)->bool{
    keyingset.paths.iter().any(|p|p.id_name==id_name) }
/// Apply insert/delete over an action slot; values supplied per path.
pub fn apply_keyingset(action:&mut Action,handle:SlotHandle,keyingset:&KeyingSet,
    mode:ModifyKeyMode,cfra:f32,values:&dyn Fn(&str,i32)->f32)->i32{
    action.layer_keystrip_ensure();
    let di=action.layers[0].strips[0].data_index as usize;
    let cb=action.strip_keyframe_data[di].channelbag_for_slot_ensure(handle);
    let mut count=0;
    for path in &keyingset.paths{
        match mode{ModifyKeyMode::Insert=>{
                let v=values(&path.rna_path,path.array_index);
                cb.fcurve_ensure(&path.rna_path,path.array_index,path.group.as_deref())
                    .insert_key(Keyframe::new(cfra,v)); count+=1; }
            ModifyKeyMode::DeleteKey=>{
                if let Some(f)=cb.fcurves.iter_mut()
                    .find(|f|f.matches(&path.rna_path,path.array_index)){
                    if f.delete_key_at(cfra){count+=1;} } } } }
    count }
pub fn get_keyingset_for_autokeying<'a>(registry:&'a KeyingSetRegistry,
    transform_name:&str)->Option<&'a KeyingSet>{
    registry.builtin_keyingset_get_named(transform_name) }
pub fn scene_get_active_keyingset<'a>(registry:&'a KeyingSetRegistry,
    active_name:Option<&str>)->Option<&'a KeyingSet>{
    active_name.and_then(|n|registry.builtin_keyingset_get_named(n)) }
pub fn relative_keyingset_add_source(sources:&mut Vec<String>,id_name:&str){
    if !sources.iter().any(|s|s==id_name){sources.push(id_name.into());} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn register_and_apply(){let mut reg=KeyingSetRegistry::default();
        reg.keyingset_info_register(KeyingSetInfo{idname:"Location".into(),
            name:"Location".into(),description:String::new(),keying_flag:0,
            paths:builtin_keyingset_paths("Location","rotation_euler")});
        let ks=reg.builtin_keyingset_get_named("Location").unwrap().clone();
        let mut a=Action::new("A"); let h=a.slot_add_for_id(*b"OB","Cube","");
        assert_eq!(apply_keyingset(&mut a,h,&ks,ModifyKeyMode::Insert,1.0,&|_,i|i as f32),3);
        assert_eq!(apply_keyingset(&mut a,h,&ks,ModifyKeyMode::DeleteKey,1.0,&|_,_|0.0),3);}
}

