//! SwitchParentBuilder: parent registration, candidate filtering, selection.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/switch_parent.py";
pub const ORIGINAL_LINES: u32 = 533;
pub const STATUS: &str = "written-partial: bpy constraints/drivers/property/UI script and embedded operator script";
use std::collections::{BTreeMap,BTreeSet};
pub const CHILD_OPTION_TABLE:&[&str]=&[
 "extra_parents","prop_bone","prop_id","prop_name","controls","select_parent",
 "ignore_global","exclude_self","allow_self","context_rig","select_tags",
 "no_implicit","only_selected","ctrl_bone","no_fix_location","no_fix_rotation",
 "no_fix_scale","copy_location","copy_rotation","copy_scale","inherit_scale"];
pub const SCRIPT_REGISTER_OP_SWITCH_PARENT:&[&str]=&[
 "POSE_OT_rigify_switch_parent","POSE_OT_rigify_switch_parent_bake"];
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ParentEntry{pub rig:Option<String>,pub real_rig:Option<String>,
    pub bone:String,pub name:Option<String>,pub tags:BTreeSet<String>,
    pub is_global:bool,pub exclude_self:bool,pub used:bool}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ChildEntry{pub rig:String,pub bone:String,pub mch_bone:String,
    pub is_done:bool,pub is_configured:bool,
    pub extra_parents:Vec<(String,Option<String>)>,
    pub select_parent:Option<String>,pub select_tags:Vec<BTreeSet<String>>,
    pub ignore_global:bool,pub exclude_self:bool,pub allow_self:bool,
    pub context_rig:Option<String>,pub no_implicit:bool,pub only_selected:bool,
    pub prop_bone:Option<String>,pub prop_id:Option<String>,pub prop_name:Option<String>,
    pub controls:Option<Vec<String>>,pub ctrl_bone:Option<String>,
    pub no_fix:[bool;3],pub copy:[Option<String>;3],pub inherit_scale:String,
    pub parents:Vec<ParentEntry>,pub parent_bones:Vec<(String,Option<String>)>}
#[derive(Debug,Default)]
pub struct SwitchParentBuilder{
    pub global_parents:Vec<ParentEntry>,
    pub local_parents:BTreeMap<String,Vec<ParentEntry>>,
    pub parent_list:Vec<ParentEntry>,
    pub child_list:Vec<ChildEntry>, pub frozen:bool,
    /// rig -> parent rig chain (including self first)
    pub rig_parents:BTreeMap<String,Vec<String>>,
}
impl SwitchParentBuilder{
    pub fn new()->Self{
        let mut b=Self::default();
        b.register_parent(None,"root",Some("Root"),true,false,None,BTreeSet::new()).unwrap();
        b
    }
    pub fn rig_is_child(&self,rig:&str,parent:Option<&str>)->bool{
        match parent{None=>true,Some(p)=>{
            rig==p||self.rig_parents.get(rig).map(|c|c.iter().any(|r|r==p)).unwrap_or(false)}} }
    #[allow(clippy::too_many_arguments)]
    pub fn register_parent(&mut self,rig:Option<&str>,bone:&str,name:Option<&str>,
        is_global:bool,exclude_self:bool,inject_into:Option<&str>,
        mut tags:BTreeSet<String>)->Result<(),String>{
        if self.frozen{return Err("frozen".into());}
        if !is_global&&rig.is_none(){return Err("rig required unless global".into());}
        let real_rig=rig.map(|s|s.into());
        let mut effective_rig=real_rig.clone();
        if let Some(inject)=inject_into{
            if Some(inject)!=rig{ effective_rig=Some(inject.into()); tags.insert("injected".into()); }
        }
        let entry=ParentEntry{rig:effective_rig.clone(),real_rig,bone:bone.into(),
            name:name.map(|s|s.into()),tags,is_global,exclude_self,used:false};
        if is_global{ self.global_parents.push(entry); }
        else{ self.local_parents.entry(effective_rig.unwrap_or_default()).or_default().push(entry); }
        Ok(())
    }
    pub fn build_child(&mut self,stage:&str,rig:&str,bone:&str,use_parent_mch:bool,
        mut child:ChildEntry)->Result<String,String>{
        if stage!="generate_bones"||self.frozen{return Err("stage/frozen".into());}
        if self.child_list.iter().any(|c|c.bone==bone){return Err("duplicate child".into());}
        let mch_bone=if use_parent_mch{
            let strip=["ORG-","MCH-","DEF-"].iter().find_map(|p|bone.strip_prefix(p)).unwrap_or(bone);
            // make_derived_name(bone,'mch','.parent') suffix before side
            let (stem,side)=match strip.rfind('.'){
                Some(i) if matches!(&strip[i+1..],"L"|"R")=>(&strip[..i],&strip[i..]),
                _=>(strip,"")};
            format!("MCH-{}.parent{}",stem,side)
        } else { bone.to_string() };
        child.rig=rig.into(); child.bone=bone.into(); child.mch_bone=mch_bone.clone();
        if child.inherit_scale.is_empty(){ child.inherit_scale="AVERAGE".into(); }
        self.child_list.push(child);
        Ok(mch_bone)
    }
    pub fn amend_child(&mut self,stage:&str,rig:&str,bone:&str,
        option_names:&[&str])->Result<(),String>{
        if stage!="generate_bones"||self.frozen{return Err("stage/frozen".into());}
        let child=self.child_list.iter_mut().find(|c|c.bone==bone)
            .ok_or_else(||format!("unknown child {}",bone))?;
        if child.rig!=rig{return Err("rig mismatch".into());}
        for n in option_names{
            if !CHILD_OPTION_TABLE.contains(n){
                return Err(format!("invalid child option: {}",n)); } }
        Ok(())
    }
    pub fn get_rig_parent_candidates(&self,rig:&str)->Vec<ParentEntry>{
        let mut chain=vec![rig.to_string()];
        if let Some(parents)=self.rig_parents.get(rig){
            for p in parents{ if p!=rig{chain.push(p.clone());} } }
        let mut groups:Vec<Vec<ParentEntry>>=chain.iter()
            .map(|r|self.local_parents.get(r).cloned().unwrap_or_default()).collect();
        groups.push(self.global_parents.clone());
        groups.reverse();
        groups.into_iter().flatten().collect()
    }
    /// generate_bones stage: freeze, link children to candidate parents.
    pub fn generate_bones(&mut self){
        self.frozen=true;
        self.parent_list=self.global_parents.clone();
        for v in self.local_parents.values(){ self.parent_list.extend(v.clone()); }
        let child_rigs:Vec<String>=self.child_list.iter()
            .map(|c|c.context_rig.clone().unwrap_or_else(||c.rig.clone())).collect();
        for (idx,child_rig) in child_rigs.iter().enumerate(){
            let candidates=self.get_rig_parent_candidates(child_rig);
            let (ignore_global,exclude_self_c,allow_self)={
                let c=&self.child_list[idx];
                (c.ignore_global,c.exclude_self,c.allow_self)};
            let mut parents=vec![];
            for mut parent in candidates{
                let parent_rig=parent.rig.clone().unwrap_or_default();
                if parent.real_rig!=parent.rig
                    &&self.rig_is_child(&parent_rig,Some(child_rig)){ continue; }
                if parent.rig.as_deref()==Some(child_rig.as_str()){
                    if (parent.exclude_self&&!allow_self)||exclude_self_c{ continue; }
                } else if parent.is_global&&!ignore_global{
                    if self.rig_is_child(&parent_rig,Some(child_rig)){ continue; }
                } else if !self.rig_is_child(child_rig,parent.rig.as_deref()){
                    continue;
                }
                parent.used=true;
                parents.push(parent);
            }
            self.child_list[idx].parents=parents;
        }
    }
    pub fn parent_bones_plan(&self)->Vec<String>{
        let mut ops=vec![];
        for child in &self.child_list{
            ops.push(format!("unparent:{}",child.mch_bone));
            ops.push(format!("disable_auto_parent:{}",child.mch_bone));
            if child.mch_bone!=child.bone{
                ops.push(format!("parent:{}->{} inherit_scale={}",
                    child.bone,child.mch_bone,child.inherit_scale)); }
        } ops
    }
    /// configure_bones for one child: parent list, selection, property spec.
    pub fn configure_child(&mut self,bone:&str)->Result<ConfiguredChild,String>{
        let idx=self.child_list.iter().position(|c|c.bone==bone)
            .ok_or_else(||format!("unknown child {}",bone))?;
        if self.child_list[idx].is_configured{
            return Ok(self.configured_view(idx)); }
        self.child_list[idx].is_configured=true;
        let child=self.child_list[idx].clone();
        let mut parent_map:Vec<(String,Option<String>)>=vec![];
        let mut parent_tags:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
        for parent in &child.parents{
            if !parent_map.iter().any(|(b,_)|b==&parent.bone){
                parent_map.push((parent.bone.clone(),parent.name.clone())); }
            parent_tags.entry(parent.bone.clone()).or_default().extend(parent.tags.clone());
        }
        let mut last_main=child.parents.last().map(|p|p.bone.clone()).unwrap_or_default();
        let mut extra_set=BTreeSet::new();
        for (b,n) in &child.extra_parents{
            extra_set.insert(b.clone());
            if !parent_map.iter().any(|(x,_)|x==b){ parent_map.push((b.clone(),n.clone())); }
        }
        for (b,_) in &parent_map{
            if self.child_list.iter().any(|c|&c.bone==b){
                parent_tags.entry(b.clone()).or_default().insert("child".into()); } }
        let mut parent_bones=parent_map.clone();
        let mut select_bone=child.select_parent.clone().unwrap_or_else(||last_main.clone());
        if child.no_implicit{
            if extra_set.is_empty(){return Err("no_implicit needs extra_parents".into());}
            parent_bones.retain(|(b,_)|extra_set.contains(b));
            if !extra_set.contains(&last_main){
                last_main=parent_bones.last().map(|p|p.0.clone()).unwrap_or_default(); }
        }
        for tag_set in &child.select_tags{
            let matching:Vec<&(String,Option<String>)>=parent_bones.iter()
                .filter(|(b,_)|parent_tags.get(b).map(|t|!t.is_disjoint(tag_set)).unwrap_or(false))
                .collect();
            if let Some(m)=matching.last(){ select_bone=m.0.clone(); break; }
        }
        let mut warnings=vec![];
        if !parent_map.iter().any(|(b,_)|b==&select_bone){
            warnings.push(format!("Can't find bone '{}' to select as default parent of '{}'",
                select_bone,bone));
            select_bone=last_main.clone();
        }
        if child.only_selected{
            let filter:BTreeSet<String>=extra_set.iter().cloned()
                .chain(std::iter::once(select_bone.clone())).collect();
            parent_bones.retain(|(b,_)|filter.contains(b));
        }
        let select_index=match parent_bones.iter().position(|(b,_)|b==&select_bone){
            Some(i)=>i+1,
            None=>{ warnings.push(format!("Invalid default parent '{}' of '{}'",select_bone,bone));
                parent_bones.len() } };
        self.child_list[idx].parent_bones=parent_bones.clone();
        let prop_bone=child.prop_bone.clone().unwrap_or_else(||bone.into());
        let prop_id=child.prop_id.clone().unwrap_or_else(||"parent_switch".into());
        let prop_name=child.prop_name.clone().or_else(||child.prop_id.clone())
            .unwrap_or_else(||"Parent Switch".into());
        let mut parent_names=vec!["None".to_string()];
        for (b,n) in &parent_bones{
            parent_names.push(n.clone().unwrap_or_else(||strip_prefix(b))); }
        let parent_items:Vec<(String,String,String)>=parent_names.iter().enumerate()
            .map(|(i,n)|(format!("P{}",i),n.clone(),String::new())).collect();
        let locks=[child.no_fix[0]||child.copy[0].is_some(),
                   child.no_fix[1]||child.copy[1].is_some(),
                   child.no_fix[2]||child.copy[2].is_some()];
        Ok(ConfiguredChild{parent_bones,select_index,prop_bone,prop_id,prop_name,
            parent_names,parent_items,locks,warnings,
            ctrl_bone:child.ctrl_bone.clone().unwrap_or_else(||bone.into())})
    }
    fn configured_view(&self,idx:usize)->ConfiguredChild{
        let c=&self.child_list[idx];
        ConfiguredChild{parent_bones:c.parent_bones.clone(),select_index:0,
            prop_bone:c.prop_bone.clone().unwrap_or_else(||c.bone.clone()),
            prop_id:c.prop_id.clone().unwrap_or_else(||"parent_switch".into()),
            prop_name:c.prop_name.clone().unwrap_or_else(||"Parent Switch".into()),
            parent_names:vec![],parent_items:vec![],locks:[false;3],warnings:vec![],
            ctrl_bone:c.ctrl_bone.clone().unwrap_or_else(||c.bone.clone())}
    }
    /// rig_bones plan: ARMATURE constraint + weight drivers + copy constraints.
    pub fn rig_child_plan(&mut self,bone:&str)->Result<Vec<String>,String>{
        let idx=self.child_list.iter().position(|c|c.bone==bone)
            .ok_or_else(||format!("unknown child {}",bone))?;
        if self.child_list[idx].is_done{ return Ok(vec![]); }
        self.child_list[idx].is_done=true;
        let child=self.child_list[idx].clone();
        let mut ops=vec![format!("constraint:{}:ARMATURE name=SWITCH_PARENT targets={:?}",
            child.mch_bone,child.parent_bones.iter().map(|p|p.0.clone()).collect::<Vec<_>>())];
        for i in 0..child.parent_bones.len(){
            ops.push(format!("driver:targets[{}].weight expr='var == {}'",i,i+1)); }
        for (copy,typ) in child.copy.iter().zip(["COPY_LOCATION","COPY_ROTATION","COPY_SCALE"]){
            if let Some(src)=copy{ ops.push(format!("constraint:{}:{} target={}",child.mch_bone,typ,src)); } }
        Ok(ops)
    }
}
fn strip_prefix(name:&str)->String{
    for p in ["ORG-","MCH-","DEF-"]{ if let Some(s)=name.strip_prefix(p){return s.into();} }
    name.into() }
#[derive(Debug,Clone,PartialEq)]
pub struct ConfiguredChild{pub parent_bones:Vec<(String,Option<String>)>,
    pub select_index:usize,pub prop_bone:String,pub prop_id:String,pub prop_name:String,
    pub parent_names:Vec<String>,pub parent_items:Vec<(String,String,String)>,
    pub locks:[bool;3],pub warnings:Vec<String>,pub ctrl_bone:String}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn switch_parent(){
  let mut b=SwitchParentBuilder::new();
  b.rig_parents.insert("child".into(),vec!["child".into(),"parent".into()]);
  b.register_parent(Some("parent"),"hips",Some("Hips"),false,false,None,BTreeSet::new()).unwrap();
  let mch=b.build_child("generate_bones","child","arm.L",true,ChildEntry::default()).unwrap();
  assert_eq!(mch,"MCH-arm.parent.L");
  b.generate_bones();
  let cfg=b.configure_child("arm.L").unwrap();
  assert_eq!(cfg.parent_names,vec!["None","Root","Hips"]);
  assert_eq!(cfg.select_index,2);
 } }
