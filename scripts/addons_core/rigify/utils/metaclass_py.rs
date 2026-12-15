//! Staged-class registry: stage definitions, inheritance, validation, invoke order.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/metaclass.py";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: Python metaclass/decorator mechanics modelled as explicit registry";
use std::collections::{BTreeMap,BTreeSet,HashMap};
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct MethodDef{ pub name:String, pub stage:Option<String>, pub is_function:bool }
impl MethodDef{ pub fn new(name:&str,stage:Option<&str>)->Self{
    Self{name:name.into(),stage:stage.map(|s|s.into()),is_function:true} } }
pub fn rigify_stage(stage:&str,method:&mut MethodDef)->Result<(),String>{
    if !method.is_function{ return Err("Stage decorator must be applied to a method definition".into()); }
    method.stage=Some(stage.into()); Ok(())
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct StagedClass{
    pub name:String, pub module:String,
    pub own_stages:BTreeSet<String>, pub stages:BTreeSet<String>,
    /// stage -> ordered (method, defining class)
    pub stage_map:BTreeMap<String,Vec<(String,String)>>,
    pub own_stage_map:BTreeMap<String,Vec<(String,String)>>,
    pub warnings:Vec<String>,
}
impl StagedClass{
    /// define_stages: None/empty, explicit list, or All (non-underscore functions).
    pub fn new(name:&str,module:&str,bases:&[StagedClass],methods:&[MethodDef],
        define_stages:Option<DefineStages>)->Result<Self,String>{
        let own_stages:BTreeSet<String>=match define_stages{
            None=>BTreeSet::new(),
            Some(DefineStages::List(l))=>l.into_iter().collect(),
            Some(DefineStages::All)=>methods.iter()
                .filter(|m|m.is_function&&!m.name.starts_with('_'))
                .map(|m|m.name.clone()).collect(),
        };
        let mut stages=own_stages.clone();
        for b in bases{ stages.extend(b.own_stages.iter().cloned()); }
        let mut stage_map:BTreeMap<String,Vec<(String,String)>>=BTreeMap::new();
        let mut own_stage_map:BTreeMap<String,Vec<(String,String)>>=BTreeMap::new();
        let mut method_map:HashMap<String,String>=HashMap::new();
        let mut warnings=vec![];
        // staged_bases in MRO-reversed order: caller passes bases root-first
        for base in bases{
            for (stage_name,methods2) in &base.own_stage_map{
                for (method_name,method_class) in methods2{
                    if stages.contains(method_name){
                        return Err(format!("Stage method '{}' inherited @stage.{} in class {} ({})",
                            method_name,stage_name,name,module));
                    }
                    match method_map.get(method_name){
                        Some(prev) if prev!=stage_name=>warnings.push(format!(
                            "RIGIFY CLASS {} ({}): method '{}' has inherited both @stage.{} and @stage.{}\n",
                            name,module,method_name,prev,stage_name)),
                        None=>{ method_map.insert(method_name.clone(),stage_name.clone()); }
                        _=>{}
                    }
                    let entry=stage_map.entry(stage_name.clone()).or_default();
                    if let Some(slot)=entry.iter_mut().find(|e|e.0==*method_name){ slot.1=method_class.clone(); }
                    else{ entry.push((method_name.clone(),method_class.clone())); }
                }
            }
        }
        for m in methods{
            if !m.is_function{ continue; }
            let mut stage=m.stage.clone();
            if let Some(s)=&stage{
                if stages.contains(&m.name){
                    warnings.push(format!("RIGIFY CLASS {} ({}): cannot use stage decorator on the stage method '{}' (@stage.{} ignored)",
                        name,module,m.name,s));
                    continue;
                }
            }
            if let Some(prev)=method_map.get(&m.name){
                match &stage{
                    None=>{ warnings.push(format!("RIGIFY CLASS {} ({}): missing stage decorator on method '{}' (should be @stage.{})",
                        name,module,m.name,prev)); stage=Some(prev.clone()); }
                    Some(s) if s!=prev=>warnings.push(format!(
                        "RIGIFY CLASS {} ({}): method '{}' has decorator @stage.{}, but inherited base has @stage.{}",
                        name,module,m.name,s,prev)),
                    _=>{}
                }
            }
            if let Some(s)=stage{
                if !stages.contains(&s){
                    return Err(format!("Invalid stage name '{}' for method '{}' in class {} ({})",s,m.name,name,module));
                }
                let e=stage_map.entry(s.clone()).or_default();
                if let Some(slot)=e.iter_mut().find(|x|x.0==m.name){ slot.1=name.into(); }
                else{ e.push((m.name.clone(),name.into())); }
                own_stage_map.entry(s).or_default().push((m.name.clone(),name.into()));
            }
        }
        Ok(Self{name:name.into(),module:module.into(),own_stages,stages,stage_map,own_stage_map,warnings})
    }
    pub fn make_stage_decorators(&self)->Vec<String>{ self.stages.iter().cloned().collect() }
}
#[derive(Debug,Clone)] pub enum DefineStages{ List(Vec<String>), All }
/// Invocation plan: stage method, early subs, stage methods, late subs (recursive).
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct StagedObject{ pub class_name:String, pub sub_objects:Vec<StagedObject>, pub run_late:bool }
pub fn invoke_stage_plan(cls:&StagedClass,obj:&StagedObject,stage:&str,
    class_of:&dyn Fn(&str)->Option<StagedClass>)->Result<Vec<String>,String>{
    if !cls.stages.contains(stage){ return Err(format!("invalid stage {}",stage)); }
    let mut out=vec![format!("{}::{}",obj.class_name,stage)];
    for sub in &obj.sub_objects{ if !sub.run_late{
        if let Some(sc)=class_of(&sub.class_name){ out.extend(invoke_stage_plan(&sc,sub,stage,class_of)?); } } }
    if let Some(methods)=cls.stage_map.get(stage){
        for (m,_) in methods{ out.push(format!("{}::{}",obj.class_name,m)); } }
    for sub in &obj.sub_objects{ if sub.run_late{
        if let Some(sc)=class_of(&sub.class_name){ out.extend(invoke_stage_plan(&sc,sub,stage,class_of)?); } } }
    Ok(out)
}
/// SingletonPluginMetaclass: one instance per (class,args) per owner, priority-sorted list.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PluginInstance{ pub class_name:String, pub args:Vec<String>, pub priority:i64, pub id:usize }
#[derive(Debug,Default)]
pub struct PluginOwner{ pub plugin_map:HashMap<(String,Vec<String>),usize>,
    pub plugin_list:Vec<PluginInstance>, next_id:usize }
impl PluginOwner{
    pub fn get_or_create(&mut self,class_name:&str,args:Vec<String>,priority:i64)->usize{
        let key=(class_name.to_string(),args.clone());
        if let Some(id)=self.plugin_map.get(&key){ return *id; }
        let id=self.next_id; self.next_id+=1;
        self.plugin_map.insert(key,id);
        self.plugin_list.push(PluginInstance{class_name:class_name.into(),args,priority,id});
        self.plugin_list.sort_by(|a,b|b.priority.cmp(&a.priority));
        id
    }
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn staged(){
  let base=StagedClass::new("Base","m",&[],&[MethodDef::new("generate_bones",None),
    MethodDef::new("rig_bones",None)],Some(DefineStages::All)).unwrap();
  let sub=StagedClass::new("Sub","m",&[base],&[MethodDef::new("make",Some("generate_bones"))],None).unwrap();
  assert_eq!(sub.stage_map["generate_bones"][0].0,"make");
  assert!(StagedClass::new("Bad","m",&[],&[MethodDef::new("x",Some("nope"))],None).is_err());
  let mut o=PluginOwner::default();
  assert_eq!(o.get_or_create("P",vec![],1),o.get_or_create("P",vec![],9));
 } }
