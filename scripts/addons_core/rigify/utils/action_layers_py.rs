//! Action layers: slot factor math, layer spawning, constraint/driver plans.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/action_layers.py";
pub const ORIGINAL_LINES: u32 = 454;
pub const STATUS: &str = "written-partial: bpy Action/ActionSlot, constraints, drivers, shape keys, load handler";
use std::collections::{BTreeMap,BTreeSet};
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum Side{ Left, Middle, Right }
impl Side{ pub fn neg(self)->Self{match self{Side::Left=>Side::Right,Side::Right=>Side::Left,Side::Middle=>Side::Middle}} }
pub fn name_side(name:&str)->Side{
    if name.ends_with(".L")||name.ends_with("_L"){Side::Left}
    else if name.ends_with(".R")||name.ends_with("_R"){Side::Right}
    else{Side::Middle} }
pub fn change_name_side(name:&str,side:Side)->String{
    let base=name.strip_suffix(".L").or_else(||name.strip_suffix(".R"))
        .or_else(||name.strip_suffix("_L")).or_else(||name.strip_suffix("_R")).unwrap_or(name);
    match side{Side::Left=>format!("{}.L",base),Side::Right=>format!("{}.R",base),Side::Middle=>base.into()} }
pub fn mirror_name(name:&str)->String{ change_name_side(name,name_side(name).neg()) }
pub fn clamp(v:f64)->f64{v.clamp(0.0,1.0)}
#[derive(Debug,Clone,PartialEq)]
pub struct ActionSlotBase{
    pub name:String,pub unique_id:String,pub action:Option<String>,
    pub action_slot:Option<String>,pub enabled:bool,pub symmetrical:bool,
    pub subtarget:String,pub transform_channel:String,pub target_space:String,
    pub frame_start:i64,pub frame_end:i64,pub trans_min:f64,pub trans_max:f64,
    pub is_corrective:bool,pub trigger_a:Option<String>,pub trigger_b:Option<String>,
    pub keyed_bone_names:Vec<String>,
}
impl Default for ActionSlotBase{ fn default()->Self{ Self{
    name:String::new(),unique_id:String::new(),action:None,action_slot:None,
    enabled:true,symmetrical:true,subtarget:String::new(),
    transform_channel:"LOCATION_X".into(),target_space:"LOCAL".into(),
    frame_start:0,frame_end:2,trans_min:-0.05,trans_max:0.05,
    is_corrective:false,trigger_a:None,trigger_b:None,keyed_bone_names:vec![] } } }
impl ActionSlotBase{
    pub fn keyed_bones_from_data_paths(paths:&[String])->Vec<String>{
        let mut out:Vec<String>=vec![];
        for p in paths{
            if let Some(rest)=p.strip_prefix("pose.bones[\""){
                if let Some(end)=rest.find("\"]"){
                    let name=&rest[..end];
                    if !out.iter().any(|n|n==name){ out.push(name.into()); } } } }
        out
    }
    pub fn do_symmetry(&self)->bool{ self.symmetrical&&name_side(&self.subtarget)!=Side::Middle }
    pub fn default_side(&self)->Side{ name_side(&self.subtarget) }
    pub fn get_min_max(&self,side:Side)->(f64,f64){
        if side==self.default_side().neg()&&side!=Side::Middle
            &&matches!(self.transform_channel.as_str(),"LOCATION_X"|"ROTATION_Z"|"ROTATION_Y"){
            return (-self.trans_min,-self.trans_max); }
        (self.trans_min,self.trans_max)
    }
    pub fn get_factor_expression(&self,var:&str,side:Side)->Result<String,String>{
        if self.is_corrective{return Err("corrective has no factor expression".into());}
        let (min,max)=self.get_min_max(side);
        let var=if self.transform_channel.contains("ROTATION"){
            format!("({}*180/pi)",var)}else{var.to_string()};
        Ok(format!("clamp(({} - {:.4}) / {:.4})",var,min,max-min))
    }
    pub fn get_trigger_expression(&self,a:&str,b:&str)->Result<String,String>{
        if !self.is_corrective{return Err("not corrective".into());}
        Ok(format!("clamp({} * {})",a,b)) }
    pub fn get_default_channel_value(&self)->f64{
        if self.transform_channel.contains("SCALE"){1.0}else{0.0} }
    pub fn get_default_factor(&self,side:Side,triggers:Option<(&ActionSlotBase,&ActionSlotBase)>)->f64{
        if self.is_corrective{
            match triggers{ None=>0.0,
                Some((a,b))=>clamp(a.get_default_factor(side,None)*b.get_default_factor(side,None)) }
        } else {
            let (min,max)=self.get_min_max(side);
            if min==max{return 0.0;}
            clamp((self.get_default_channel_value()-min)/(max-min))
        }
    }
    pub fn get_default_frame(&self,side:Side,triggers:Option<(&ActionSlotBase,&ActionSlotBase)>)->f64{
        let f=self.get_default_factor(side,triggers);
        self.frame_start as f64*(1.0-f)+self.frame_end as f64*f }
    pub fn is_default_frame_integer(&self)->bool{
        let f=self.get_default_frame(Side::Middle,None);
        (f-f.round()).abs()<0.001 }
}
pub type GeneratedActionSlot=ActionSlotBase;
#[derive(Debug,Clone,PartialEq)]
pub struct ActionLayer{pub slot_name:String,pub side:Side,pub name:String,
    pub bone_name:Option<String>,pub bones:Vec<String>,pub use_trigger:bool,
    pub trigger_a:Option<String>,pub trigger_b:Option<String>,pub is_corrective:bool}
impl ActionLayer{
    pub fn layer_name(slot:&str,side:Side)->String{
        match side{Side::Left=>format!("{}.L",slot),Side::Right=>format!("{}.R",slot),
            Side::Middle=>slot.into()} }
    pub fn use_property(&self)->bool{ self.is_corrective||self.use_trigger }
    pub fn influence(&self,bone:&str)->f64{
        if self.side!=Side::Middle&&name_side(bone)==Side::Middle{0.5}else{1.0} }
    pub fn constraint_plan(&self,slot:&ActionSlotBase,bone:&str)->String{
        format!("ACTION bone={} name='Action {}' insert=0 eval_time action={:?} slot={:?} frames={}..{} mix=BEFORE_SPLIT influence={}",
            bone,self.name,slot.action,slot.action_slot,slot.frame_start,slot.frame_end,self.influence(bone)) }
}
pub fn filter_bones(slot:&ActionSlotBase,side:Side,controls:&BTreeSet<String>)->Vec<String>{
    slot.keyed_bone_names.iter().filter(|b|!controls.contains(*b))
        .filter(|b|side==Side::Middle||matches!(name_side(b),s if s==side||s==Side::Middle))
        .cloned().collect() }
pub fn control_bones(slot:&ActionSlotBase,bone_name:Option<&str>,
    trigger_controls:Option<(BTreeSet<String>,BTreeSet<String>)>)->BTreeSet<String>{
    if slot.is_corrective{
        match trigger_controls{Some((a,b))=>a.union(&b).cloned().collect(),None=>BTreeSet::new()}
    } else if slot.do_symmetry(){
        let b=bone_name.unwrap_or(&slot.subtarget);
        BTreeSet::from([b.to_string(),mirror_name(b)])
    } else { BTreeSet::from([bone_name.unwrap_or(&slot.subtarget).to_string()]) }
}
#[derive(Debug,Default)]
pub struct ActionLayerBuilder{pub slot_list:Vec<ActionSlotBase>,
    pub layers:Vec<ActionLayer>,pub action_map:BTreeMap<String,BTreeMap<Side,String>>,
    pub property_bone:Option<String>,pub child_meshes:Vec<String>}
impl ActionLayerBuilder{
    pub fn sort_action_setups(slots:&[ActionSlotBase])->Vec<ActionSlotBase>{
        let indices:BTreeMap<&str,usize>=slots.iter().enumerate()
            .map(|(i,s)|(s.unique_id.as_str(),i)).collect();
        let key=|s:&ActionSlotBase|->f64{
            let base=indices.get(s.unique_id.as_str()).copied().unwrap_or(0) as f64;
            if s.is_corrective{
                let ka=s.trigger_a.as_ref()
                    .and_then(|t|slots.iter().find(|x|&x.name==t))
                    .map(|t|indices.get(t.unique_id.as_str()).copied().unwrap_or(0) as f64+0.5)
                    .unwrap_or(0.0);
                let kb=s.trigger_b.as_ref()
                    .and_then(|t|slots.iter().find(|x|&x.name==t))
                    .map(|t|indices.get(t.unique_id.as_str()).copied().unwrap_or(0) as f64+0.5)
                    .unwrap_or(0.0);
                base.max(ka).max(kb)
            } else { base }
        };
        let mut sorted=slots.to_vec();
        sorted.sort_by(|a,b|key(a).partial_cmp(&key(b)).unwrap());
        sorted
    }
    pub fn initialize(&mut self)->Result<(),String>{
        if self.slot_list.is_empty(){return Ok(());}
        let active:Vec<ActionSlotBase>=self.slot_list.iter()
            .filter(|s|s.enabled&&s.action.is_some()).cloned().collect();
        for slot in Self::sort_action_setups(&active){ self.spawn_slot_layers(&slot)?; }
        Ok(())
    }
    pub fn spawn_slot_layers(&mut self,slot:&ActionSlotBase)->Result<(),String>{
        let symmetry=if slot.is_corrective{
            let (ta,tb)=match (&slot.trigger_a,&slot.trigger_b){
                (Some(a),Some(b))=>(a,b),
                _=>return Err(format!("Action slot has missing triggers: {}",slot.name)) };
            let ma=self.action_map.get(ta); let mb=self.action_map.get(tb);
            if ma.is_none()||mb.is_none(){
                return Err(format!("Action slot references missing trigger slot(s): {}",slot.name)); }
            ma.map(|m|m.contains_key(&Side::Left)).unwrap_or(false)
                ||mb.map(|m|m.contains_key(&Side::Left)).unwrap_or(false)
        } else { slot.do_symmetry() };
        let sides=if symmetry{vec![Side::Left,Side::Right]}else{vec![Side::Middle]};
        let mut map=BTreeMap::new();
        for side in sides{
            let layer=self.make_layer(slot,side);
            map.insert(side,layer.name.clone());
            self.layers.push(layer);
        }
        // mark triggers used
        if slot.is_corrective{
            for trigger in [&slot.trigger_a,&slot.trigger_b].into_iter().flatten(){
                for layer in self.layers.iter_mut(){
                    if &layer.slot_name==trigger{ layer.use_trigger=true; } } }
        }
        self.action_map.insert(slot.name.clone(),map);
        Ok(())
    }
    fn make_layer(&self,slot:&ActionSlotBase,side:Side)->ActionLayer{
        let bone_name=if slot.is_corrective{None}
            else{Some(change_name_side(&slot.subtarget,side))};
        let controls=control_bones(slot,bone_name.as_deref(),None);
        ActionLayer{slot_name:slot.name.clone(),side,
            name:ActionLayer::layer_name(&slot.name,side),
            bone_name,bones:filter_bones(slot,side,&controls),
            use_trigger:false,trigger_a:slot.trigger_a.clone(),
            trigger_b:slot.trigger_b.clone(),is_corrective:slot.is_corrective}
    }
    pub fn generate_bones(&mut self){
        if self.layers.iter().any(|l|l.use_property()){
            self.property_bone=Some("MCH-action-props".into()); } }
    pub fn rig_bones_check(&self)->Result<(),String>{
        for layer in &self.layers{
            if layer.is_corrective&&layer.use_trigger{
                return Err(format!("Corrective action used as trigger: {}",layer.slot_name)); } }
        Ok(()) }
    pub fn factor_driver_channel(slot:&ActionSlotBase)->String{
        slot.transform_channel.replace("LOCATION","LOC").replace("ROTATION","ROT") }
}
/// versioning_5_0 plan: pick OBJECT/UNSPECIFIED slot, migrate trigger props.
pub fn versioning_slot_choice(slot_types:&[&str])->Option<usize>{
    slot_types.iter().position(|t|matches!(*t,"UNSPECIFIED"|"OBJECT")) }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn action_layers(){
  let mut slot=ActionSlotBase{name:"smile".into(),unique_id:"1".into(),
      action:Some("Smile".into()),subtarget:"mouth.L".into(),..Default::default()};
  slot.keyed_bone_names=vec!["mouth.L".into(),"cheek.L".into(),"nose".into()];
  assert!(slot.do_symmetry());
  assert!((slot.get_default_factor(Side::Middle,None)-0.5).abs()<1e-9);
  assert!(slot.is_default_frame_integer());
  let mut b=ActionLayerBuilder{slot_list:vec![slot],..Default::default()};
  b.initialize().unwrap();
  assert_eq!(b.layers.len(),2);
  assert_eq!(b.layers[0].name,"smile.L");
  assert_eq!(ActionSlotBase::keyed_bones_from_data_paths(
      &["pose.bones[\"arm.L\"].location".into()]),vec!["arm.L"]);
 } }
