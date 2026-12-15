//! Rust port of upstream Blender file `source/blender/animrig/intern/action.cc` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/action.cc";
pub const ORIGINAL_LINES: u32 = 3154;
pub const STATUS: &str = "written-partial: DNA array allocation, RNA/depsgraph and id-user counting as recorded events";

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

// ---- Array helpers (the grow/shrink/shift utilities of the original) ----
pub fn grow_array<T>(array:&mut Vec<T>,add_num:usize,make:impl Fn()->T){
    for _ in 0..add_num{array.push(make());} }
pub fn grow_array_and_append<T>(array:&mut Vec<T>,item:T){array.push(item);}
pub fn grow_array_and_insert<T>(array:&mut Vec<T>,index:usize,item:T){
    array.insert(index.min(array.len()),item); }
pub fn shrink_array<T>(array:&mut Vec<T>,shrink_num:usize){
    let keep=array.len().saturating_sub(shrink_num); array.truncate(keep); }
pub fn shrink_array_and_remove<T>(array:&mut Vec<T>,index:usize)->Option<T>{
    if index<array.len(){Some(array.remove(index))}else{None} }
pub fn shrink_array_and_swap_remove<T>(array:&mut Vec<T>,index:usize)->Option<T>{
    if index<array.len(){Some(array.swap_remove(index))}else{None} }
pub fn array_shift_range<T:Clone>(array:&mut Vec<T>,from:usize,to:usize){
    if from>=array.len(){return;} let item=array.remove(from);
    array.insert(to.min(array.len()),item); }
// ---- Slot identifier / display-name handling with propagation ----
pub fn slot_display_name_set(action:&mut Action,index:usize,new_name:&str,ids:&mut [Id]){
    action.slot_display_name_define(index,new_name);
    let handle=action.slots[index].handle;
    let identifier=action.slots[index].identifier.clone();
    for id in ids.iter_mut(){ if let Some(adt)=&mut id.adt{
        if adt.action.as_deref()==Some(&action.name)&&adt.slot_handle==handle{
            adt.last_slot_identifier=identifier.clone(); } } }
    action.events.push(Event::SlotUsersInvalidated(action.name.clone())); }
pub fn slot_identifier_set(action:&mut Action,index:usize,new_identifier:&str,ids:&mut [Id]){
    action.slot_identifier_define(index,new_identifier);
    let handle=action.slots[index].handle;
    let identifier=action.slots[index].identifier.clone();
    for id in ids.iter_mut(){ if let Some(adt)=&mut id.adt{
        if adt.action.as_deref()==Some(&action.name)&&adt.slot_handle==handle{
            adt.last_slot_identifier=identifier.clone(); } } } }
pub fn slot_identifier_propagate(action:&Action,index:usize,ids:&mut [Id]){
    let slot=&action.slots[index];
    for id in ids.iter_mut(){ if let Some(adt)=&mut id.adt{
        if adt.action.as_deref()==Some(&action.name)&&adt.slot_handle==slot.handle{
            adt.last_slot_identifier=slot.identifier.clone(); } } } }
pub fn slot_setup_for_id(action:&mut Action,index:usize,id:&Id){
    action.slots[index].idtype=Some(id.code);
    let wanted=match id.adt.as_ref().map(|a|a.last_slot_identifier.clone()){
        Some(last) if last.len()>=Slot::IDENTIFIER_LENGTH_MIN=>last,
        _=>format!("{}{}",String::from_utf8_lossy(&id.code),id.name)};
    action.slot_identifier_define(index,&wanted); }
pub fn slot_users_invalidate(action:&mut Action){
    for s in &mut action.slots{s.users.clear();s.owners.clear();}
    action.events.push(Event::SlotUsersInvalidated(action.name.clone())); }
// ---- Frame range / cyclic ----
pub fn get_frame_range_of_fcurves(fcurves:&[&FCurve],include_modifiers:bool)->(f32,f32){
    let mut range:Option<(f32,f32)>=None;
    for f in fcurves{ if let Some((a,b))=f.frame_range(include_modifiers){
        range=Some(match range{None=>(a,b),Some((x,y))=>(x.min(a),y.max(b))}); } }
    range.unwrap_or((0.0,0.0)) }
pub fn cyclic_keying_ensure_modifier(fcurve:&mut FCurve,cycle_range:(f32,f32)){
    if fcurve.modifiers.iter().any(|m|m.0==cycle_range.0&&m.1==cycle_range.1){return;}
    fcurve.modifiers.push(cycle_range); }
pub fn cyclic_keying_ensure_cycle_range_exists(fcurve:&mut FCurve,cycle_range:(f32,f32)){
    // Keys at both cycle bounds make the cycle modifier well-defined.
    for frame in [cycle_range.0,cycle_range.1]{
        if fcurve.key_at(frame).is_none(){
            let v=fcurve.evaluate(frame);
            fcurve.insert_key(Keyframe::new(frame,v)); } }
    cyclic_keying_ensure_modifier(fcurve,cycle_range); }
// ---- Keyframe insertion into strip data ----
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SingleKeyingResult{Success,NoValidSlot,CannotResolvePath,FcurveNotKeyframeable}
pub fn strip_keyframe_insert(action:&mut Action,handle:SlotHandle,path:&str,index:i32,
    frame:f32,value:f32,group:Option<&str>,cycle_aware:bool)->SingleKeyingResult{
    if action.slot_for_handle(handle).is_none(){return SingleKeyingResult::NoValidSlot;}
    action.layer_keystrip_ensure();
    let cycle_range=if cycle_aware&&action.is_cyclic(){
        Some((action.frame_start,action.frame_end))}else{None};
    let di=action.layers[0].strips[0].data_index as usize;
    let existed={let cb=action.strip_keyframe_data[di].channelbag_for_slot_ensure(handle);
        let existed=cb.fcurve_find(path,index).is_some();
        let f=cb.fcurve_ensure(path,index,group);
        if f.flags&FCURVE_PROTECTED!=0{return SingleKeyingResult::FcurveNotKeyframeable;}
        f.insert_key(Keyframe::new(frame,value));
        if let Some(range)=cycle_range{cyclic_keying_ensure_cycle_range_exists(f,range);}
        existed};
    if !existed{action.events.push(Event::DepsgraphRelationRebuild);}
    SingleKeyingResult::Success }
// ---- Channelbag creation variants ----
pub fn fcurve_create_unique(cb:&mut Channelbag,path:&str,index:i32,
    group:Option<&str>)->Option<usize>{
    if cb.fcurve_find(path,index).is_some(){return None;}
    cb.fcurve_ensure(path,index,group);
    cb.fcurves.iter().position(|f|f.matches(path,index)) }
pub fn fcurve_create_many(cb:&mut Channelbag,descriptors:&[(String,i32,Option<String>)])
    ->Vec<usize>{
    // Create missing curves (grouped ones first so group order is stable),
    // return indices in descriptor order.
    for (path,index,group) in descriptors{
        if cb.fcurve_find(path,*index).is_none(){
            cb.fcurve_ensure(path,*index,group.as_deref()); } }
    descriptors.iter().map(|(p,i,_)|cb.fcurves.iter()
        .position(|f|f.matches(p,*i)).unwrap()).collect() }
pub fn fcurve_clone(cb:&mut Channelbag,source:&FCurve,new_path:&str,new_index:i32)->usize{
    let mut clone=source.clone(); clone.rna_path=new_path.into();
    clone.array_index=new_index;
    if let Some(g)=clone.group.clone(){cb.channel_group_ensure(&g);}
    cb.fcurves.push(clone); cb.restore_channel_group_invariants();
    cb.fcurves.iter().position(|f|f.matches(new_path,new_index)).unwrap() }
pub fn fcurve_append(cb:&mut Channelbag,fcurve:FCurve){
    if let Some(g)=fcurve.group.clone(){cb.channel_group_ensure(&g);}
    cb.fcurves.push(fcurve); cb.restore_channel_group_invariants(); }
pub fn channel_group_remove_raw(cb:&mut Channelbag,group_index:usize){
    if group_index<cb.groups.len(){let g=cb.groups.remove(group_index);
        for f in &mut cb.fcurves{if f.group.as_deref()==Some(&g.name){f.group=None;}}} }
// ---- Assignment (generic + concrete) ----
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ActionSlotAssignmentResult{Ok=0,SlotNotFromAction=1,SlotNotSuitable=2,MissingAction=3}
pub fn action_add(actions:&mut Vec<Action>,name:&str)->usize{
    let mut candidate=name.to_string(); let mut n=1;
    while actions.iter().any(|a|a.name==candidate){candidate=format!("{name}.{n:03}");n+=1;}
    actions.push(Action::new(&candidate)); actions.len()-1 }
pub fn generic_slot_for_autoassign(id:&Id,action:&Action,last_identifier:&str)
    ->Option<SlotHandle>{
    if let Some(s)=action.slot_find_by_identifier(last_identifier){
        if s.is_suitable_for(&id.code){return Some(s.handle);} }
    // Untyped slots wildcard-match any ID type.
    let by_name:Vec<&Slot>=action.slots.iter()
        .filter(|s|s.is_suitable_for(&id.code)
            &&s.identifier_without_prefix()==id.name).collect();
    if by_name.len()==1{return Some(by_name[0].handle);}
    let suitable:Vec<&Slot>=action.slots.iter()
        .filter(|s|s.is_suitable_for(&id.code)).collect();
    if suitable.len()==1{return Some(suitable[0].handle);}
    None }
pub fn generic_assign_action(id:&Id,action:Option<&Action>,
    action_ref:&mut Option<String>,handle_ref:&mut SlotHandle,
    last_identifier:&mut String)->bool{
    if !id.animatable{return false;}
    match action{None=>{*action_ref=None;*handle_ref=SLOT_UNASSIGNED;true}
        Some(act)=>{*action_ref=Some(act.name.clone());
            *handle_ref=generic_slot_for_autoassign(id,act,last_identifier)
                .unwrap_or(SLOT_UNASSIGNED);
            if let Some(s)=act.slot_for_handle(*handle_ref){
                *last_identifier=s.identifier.clone(); } true}} }
pub fn generic_assign_action_slot(slot:Option<&Slot>,id:&Id,action:Option<&Action>,
    handle_ref:&mut SlotHandle,last_identifier:&mut String)->ActionSlotAssignmentResult{
    let Some(act)=action else{return ActionSlotAssignmentResult::MissingAction};
    match slot{None=>{*handle_ref=SLOT_UNASSIGNED;ActionSlotAssignmentResult::Ok}
        Some(s)=>{if act.slot_for_handle(s.handle).is_none(){
                return ActionSlotAssignmentResult::SlotNotFromAction;}
            if !s.is_suitable_for(&id.code){
                return ActionSlotAssignmentResult::SlotNotSuitable;}
            *handle_ref=s.handle;*last_identifier=s.identifier.clone();
            ActionSlotAssignmentResult::Ok}} }
pub fn generic_assign_action_slot_handle(handle:SlotHandle,id:&Id,action:Option<&Action>,
    handle_ref:&mut SlotHandle,last_identifier:&mut String)->ActionSlotAssignmentResult{
    let Some(act)=action else{return ActionSlotAssignmentResult::MissingAction};
    if handle==SLOT_UNASSIGNED{*handle_ref=SLOT_UNASSIGNED;
        return ActionSlotAssignmentResult::Ok;}
    match act.slot_for_handle(handle){Some(s)=>{let s=s.clone();
            generic_assign_action_slot(Some(&s),id,action,handle_ref,last_identifier)}
        None=>ActionSlotAssignmentResult::SlotNotFromAction} }
pub fn assign_action(action:Option<&Action>,id:&mut Id)->bool{
    if id.adt.as_ref().map(|a|a.flag&ADT_NLA_EDIT_ON!=0).unwrap_or(false){return false;}
    let mut aref=id.adt.as_ref().and_then(|a|a.action.clone());
    let mut h=id.adt.as_ref().map(|a|a.slot_handle).unwrap_or(0);
    let mut last=id.adt.as_ref().map(|a|a.last_slot_identifier.clone()).unwrap_or_default();
    if !generic_assign_action(id,action,&mut aref,&mut h,&mut last){return false;}
    let adt=id.ensure_animdata(); adt.action=aref; adt.slot_handle=h;
    adt.last_slot_identifier=last; true }
pub fn unassign_action(id:&mut Id)->bool{assign_action(None,id)}
pub fn assign_action_slot(slot:Option<&Slot>,action:Option<&Action>,id:&mut Id)
    ->ActionSlotAssignmentResult{
    let mut h=id.adt.as_ref().map(|a|a.slot_handle).unwrap_or(0);
    let mut last=id.adt.as_ref().map(|a|a.last_slot_identifier.clone()).unwrap_or_default();
    let r=generic_assign_action_slot(slot,id,action,&mut h,&mut last);
    if r==ActionSlotAssignmentResult::Ok{let adt=id.ensure_animdata();
        adt.slot_handle=h; adt.last_slot_identifier=last;}
    r }
pub fn assign_action_and_slot(action:Option<&Action>,slot:Option<&Slot>,id:&mut Id)
    ->ActionSlotAssignmentResult{
    if !assign_action(action,id){return ActionSlotAssignmentResult::MissingAction;}
    assign_action_slot(slot,action,id) }
pub fn assign_action_ensure_slot_for_keying(action:&mut Action,id:&mut Id)
    ->Option<SlotHandle>{
    let already=id.adt.as_ref().map(|a|a.action.as_deref()==Some(&action.name)
        &&a.slot_handle!=SLOT_UNASSIGNED).unwrap_or(false);
    if already{return id.adt.as_ref().map(|a|a.slot_handle);}
    if !assign_action(Some(action),id){return None;}
    let h=id.adt.as_ref().map(|a|a.slot_handle).unwrap_or(0);
    if h!=SLOT_UNASSIGNED{return Some(h);}
    let last=id.adt.as_ref().map(|a|a.last_slot_identifier.clone()).unwrap_or_default();
    let h=action.slot_add_for_id(id.code,&id.name,&last);
    let identifier=action.slot_for_handle(h).unwrap().identifier.clone();
    let adt=id.ensure_animdata(); adt.slot_handle=h; adt.last_slot_identifier=identifier;
    Some(h) }
pub fn get_action<'a>(id:&Id,actions:&'a [Action])->Option<&'a Action>{
    actions.iter().find(|a|Some(&a.name)==id.adt.as_ref().and_then(|x|x.action.as_ref())) }
pub fn get_action_slot_pair<'a>(id:&Id,actions:&'a [Action])
    ->Option<(&'a Action,&'a Slot)>{
    let act=get_action(id,actions)?;
    act.slot_for_handle(id.adt.as_ref()?.slot_handle).map(|s|(act,s)) }
pub fn channelbags_for_action_slot<'a>(action:&'a Action,h:SlotHandle)
    ->Vec<&'a Channelbag>{action.channelbags_for_slot(h)}
pub fn fcurves_for_action_slot<'a>(action:&'a Action,h:SlotHandle)->Vec<&'a FCurve>{
    action.channelbags_for_slot(h).iter().flat_map(|c|c.fcurves.iter()).collect() }
pub fn fcurve_find_in_action<'a>(action:&'a Action,path:&str,index:i32)->Option<&'a FCurve>{
    action.all_fcurves().into_iter().find(|f|f.matches(path,index)) }
pub fn fcurve_find_in_action_slot<'a>(action:&'a Action,h:SlotHandle,path:&str,index:i32)
    ->Option<&'a FCurve>{
    action.channelbags_for_slot(h).iter().find_map(|c|c.fcurve_find(path,index)) }
pub fn fcurve_find_in_assigned_slot<'a>(adt:&AnimData,actions:&'a [Action],
    path:&str,index:i32)->Option<&'a FCurve>{
    let act=actions.iter().find(|a|Some(&a.name)==adt.action.as_ref())?;
    fcurve_find_in_action_slot(act,adt.slot_handle,path,index) }
pub fn fcurve_matches_collection_path(fcurve:&FCurve,collection:&str,data_name:&str)->bool{
    let escaped=data_name.replace('\\',"\\\\").replace('"',"\\\"");
    fcurve.rna_path.starts_with(&format!("{collection}{escaped}\"]")) }
pub fn fcurves_in_action_slot_filtered<'a>(action:&'a Action,h:SlotHandle,
    pred:impl Fn(&FCurve)->bool)->Vec<&'a FCurve>{
    fcurves_for_action_slot(action,h).into_iter().filter(|f|pred(f)).collect() }
pub fn action_channelbag_ensure<'a>(action:&'a mut Action,id:&mut Id)
    ->Option<&'a mut Channelbag>{
    let h=assign_action_ensure_slot_for_keying(action,id)?;
    action.layer_keystrip_ensure();
    let di=action.layers[0].strips[0].data_index as usize;
    Some(action.strip_keyframe_data[di].channelbag_for_slot_ensure(h)) }
pub fn action_fcurve_ensure<'a>(action:&'a mut Action,id:&mut Id,path:&str,index:i32,
    group:Option<&str>)->Option<&'a mut FCurve>{
    action_channelbag_ensure(action,id).map(|cb|cb.fcurve_ensure(path,index,group)) }
pub fn action_fcurve_remove(action:&mut Action,path:&str,index:i32)->bool{
    for d in &mut action.strip_keyframe_data{for c in &mut d.channelbags{
        if let Some(i)=c.fcurves.iter().position(|f|f.matches(path,index)){
            c.fcurves.remove(i);return true;}}}
    if let Some(i)=action.legacy_fcurves.iter().position(|f|f.matches(path,index)){
        action.legacy_fcurves.remove(i);return true;} false }
pub fn action_fcurve_detach(action:&mut Action,path:&str,index:i32)->Option<FCurve>{
    for d in &mut action.strip_keyframe_data{for c in &mut d.channelbags{
        if let Some(i)=c.fcurves.iter().position(|f|f.matches(path,index)){
            return Some(c.fcurves.remove(i));}}}
    action.legacy_fcurves.iter().position(|f|f.matches(path,index))
        .map(|i|action.legacy_fcurves.remove(i)) }
pub fn action_fcurve_attach(action:&mut Action,h:SlotHandle,mut fcurve:FCurve,
    group:Option<&str>){
    action.layer_keystrip_ensure();
    if let Some(g)=group{fcurve.group=Some(g.into());}
    let di=action.layers[0].strips[0].data_index as usize;
    let cb=action.strip_keyframe_data[di].channelbag_for_slot_ensure(h);
    fcurve_append(cb,fcurve); }
pub fn action_fcurve_move(dst:&mut Action,dst_handle:SlotHandle,src:&mut Action,
    path:&str,index:i32)->bool{
    let Some(f)=action_fcurve_detach(src,path,index)else{return false};
    let group=f.group.clone();
    action_fcurve_attach(dst,dst_handle,f,group.as_deref()); true }
pub fn channelbag_fcurves_move(dst:&mut Channelbag,src:&mut Channelbag){
    for g in &src.groups{if dst.channel_group_find(&g.name).is_none(){
        dst.groups.push(g.clone());}}
    dst.fcurves.append(&mut src.fcurves);
    dst.restore_channel_group_invariants(); }
pub fn action_slot_get_id_for_keying<'a>(ids:&'a [Id],action:&Action,h:SlotHandle,
    primary:Option<&str>)->Option<&'a Id>{
    let users:Vec<&Id>=ids.iter().filter(|id|id.adt.as_ref()
        .map(|a|a.action.as_deref()==Some(&action.name)&&a.slot_handle==h)
        .unwrap_or(false)).collect();
    if let Some(p)=primary{if let Some(id)=users.iter().find(|i|i.name==p){
        return Some(id);}}
    if users.len()==1{Some(users[0])}else{None} }
pub fn action_slot_get_id_best_guess<'a>(ids:&'a [Id],action:&Action,slot:&Slot,
    primary:Option<&str>)->Option<&'a Id>{
    action_slot_get_id_for_keying(ids,action,slot.handle,primary)
        .or_else(||ids.iter().find(|id|slot.users.contains(&id.name))) }
pub fn first_slot_handle(action:&Action)->SlotHandle{action.first_slot_handle()}
pub fn baklava_phase1_violations(action:&Action)->Vec<String>{
    let mut v=Vec::new();
    if action.layers.len()>1{v.push("more than one layer".into());}
    for l in &action.layers{if l.strips.len()>1{
            v.push("more than one strip on layer".into());}
        for s in &l.strips{if !s.is_infinite(){v.push("strip not infinite".into());}
            if s.time_offset!=0.0{v.push("strip time offset".into());}}}
    v }
pub fn clone_slot(from:&Slot,to:&mut Slot){
    to.identifier=from.identifier.clone(); to.idtype=from.idtype;
    to.flags=from.flags&!SLOT_FLAG_ACTIVE; }
pub fn duplicate_slot(action:&mut Action,handle:SlotHandle)->Option<SlotHandle>{
    let src=action.slot_for_handle(handle)?.clone();
    let new_handle=action.slot_add(); let i=action.slots.len()-1;
    clone_slot(&src,&mut action.slots[i]);
    let wanted=src.identifier.clone(); action.slot_identifier_define(i,&wanted);
    for d in &mut action.strip_keyframe_data{
        d.slot_data_duplicate(handle,new_handle);}
    Some(new_handle) }
pub fn move_slot(from:&mut Action,to:&mut Action,handle:SlotHandle,ids:&mut [Id])
    ->Option<SlotHandle>{
    let src=from.slot_for_handle(handle)?.clone();
    let new_handle=to.slot_add(); let i=to.slots.len()-1;
    clone_slot(&src,&mut to.slots[i]);
    to.slots[i].users=src.users.clone(); to.slots[i].owners=src.owners.clone();
    to.slot_identifier_define(i,&src.identifier);
    let new_identifier=to.slots[i].identifier.clone();
    let mut moved=Vec::new();
    for d in &mut from.strip_keyframe_data{
        if let Some(pos)=d.channelbags.iter().position(|c|c.slot_handle==handle){
            let mut cb=d.channelbags.remove(pos);
            cb.slot_handle=new_handle; moved.push(cb);}}
    if !moved.is_empty(){to.layer_keystrip_ensure();
        let di=to.layers[0].strips[0].data_index as usize;
        to.strip_keyframe_data[di].channelbags.extend(moved);}
    from.slot_remove(handle);
    for id in ids.iter_mut(){if let Some(adt)=&mut id.adt{
        if adt.action.as_deref()==Some(&from.name)&&adt.slot_handle==handle{
            adt.action=Some(to.name.clone()); adt.slot_handle=new_handle;
            adt.last_slot_identifier=new_identifier.clone();}}}
    Some(new_handle) }
#[cfg(test)] mod tests{use super::*;
    #[test] fn array_helpers(){let mut v=vec![1,2,3];
        grow_array_and_insert(&mut v,1,9); assert_eq!(v,vec![1,9,2,3]);
        array_shift_range(&mut v,0,2); assert_eq!(v,vec![9,2,1,3]);
        assert_eq!(shrink_array_and_swap_remove(&mut v,0),Some(9));}
    #[test] fn keyframe_insert_and_range(){let mut a=Action::new("A");
        let h=a.slot_add_for_id(*b"OB","Cube","");
        assert_eq!(strip_keyframe_insert(&mut a,h,"location",0,1.0,0.0,None,false),
            SingleKeyingResult::Success);
        strip_keyframe_insert(&mut a,h,"location",0,11.0,10.0,None,false);
        assert_eq!(a.get_frame_range_of_slot(h),(1.0,11.0));
        assert!(a.has_keyframes(h));}
    #[test] fn create_many_and_groups(){let mut cb=Channelbag::new(7);
        let idx=fcurve_create_many(&mut cb,&[
            ("location".into(),0,Some("Object Transforms".into())),
            ("location".into(),1,Some("Object Transforms".into())),
            ("scale".into(),0,None)]);
        assert_eq!(idx.len(),3);
        assert_eq!(cb.channel_group_containing_index(idx[0]),0);
        assert!(cb.fcurve_ungroup(idx[0]));}
    #[test] fn assign_autoassign(){let mut a=Action::new("A");
        a.slot_add_for_id(*b"OB","Cube",""); a.slot_add_for_id(*b"CA","Cam","");
        let mut id=Id::new("Cube",*b"OB");
        assert!(assign_action(Some(&a),&mut id));
        assert_eq!(id.adt.as_ref().unwrap().last_slot_identifier,"OBCube");}
}

