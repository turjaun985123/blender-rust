//! VR action map creation, load/save, Scene property registration.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/action_map.py";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: bpy XR session state/OpenXR action creation, Python file loading";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SceneProp{pub identifier:&'static str,pub name:&'static str,
    pub description:&'static str,pub default:bool,pub update:&'static str}
pub const SCENE_PROPS:&[SceneProp]=&[
 SceneProp{identifier:"vr_actions_enable",name:"Use Controller Actions",
  description:"Enable default VR controller actions, including controller poses and haptics",
  default:true,update:""},
 SceneProp{identifier:"vr_actions_use_gamepad",name:"",
  description:"Use input from gamepad (Microsoft Xbox Controller) instead of motion controllers",
  default:false,update:"vr_actions_use_gamepad_update"},
 SceneProp{identifier:"vr_actions_enable_huawei",name:"",
  description:"Enable bindings for the Huawei controllers. Note that this may not be supported by all OpenXR runtimes",
  default:false,update:""},
 SceneProp{identifier:"vr_actions_enable_reverb_g2",name:"",
  description:"Enable bindings for the HP Reverb G2 controllers. Note that this may not be supported by all OpenXR runtimes",
  default:false,update:""},
 SceneProp{identifier:"vr_actions_enable_vive_cosmos",name:"",
  description:"Enable bindings for the HTC Vive Cosmos controllers. Note that this may not be supported by all OpenXR runtimes",
  default:false,update:""},
 SceneProp{identifier:"vr_actions_enable_vive_focus",name:"",
  description:"Enable bindings for the HTC Vive Focus 3 controllers. Note that this may not be supported by all OpenXR runtimes",
  default:false,update:""},
];
pub fn active_action_set(actionmaps:&[String],use_gamepad:bool,gamepad_name:&str)->Option<String>{
    if actionmaps.is_empty(){return None;}
    if use_gamepad&&actionmaps.iter().any(|a|a==gamepad_name){
        Some(gamepad_name.into()) }
    else{ Some(actionmaps[0].clone()) } }
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct Binding{pub name:String}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ActionMapItem{pub name:String,pub item_type:String,
    pub pose_is_controller_grip:bool,pub pose_is_controller_aim:bool,
    pub bindings:Vec<Binding>}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ActionMap{pub name:String,pub items:Vec<ActionMapItem>}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ExtensionFlags{pub reverb_g2:bool,pub vive_cosmos:bool,
    pub vive_focus:bool,pub huawei:bool}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct DefaultBindingNames{pub reverb_g2:String,pub vive_cosmos:String,
    pub vive_focus:String,pub huawei:String}
pub fn binding_enabled(name:&str,defaults:&DefaultBindingNames,flags:&ExtensionFlags)->bool{
    if name==defaults.reverb_g2{flags.reverb_g2}
    else if name==defaults.vive_cosmos{flags.vive_cosmos}
    else if name==defaults.vive_focus{flags.vive_focus}
    else if name==defaults.huawei{flags.huawei}
    else{true} }
/// vr_create_actions plan; stops at first failure point encoded by caller checks.
pub fn create_actions_plan(has_session:bool,actions_enable:bool,defaults_ok:bool,
    maps:&[ActionMap],defaults:&DefaultBindingNames,flags:&ExtensionFlags)->Vec<String>{
    if !has_session||!actions_enable||!defaults_ok{return vec![];}
    let mut ops=vec![];
    for am in maps{
        if am.items.is_empty(){continue;}
        ops.push(format!("action_set_create:{}",am.name));
        let mut grip=""; let mut aim="";
        for ami in &am.items{
            if ami.bindings.is_empty(){continue;}
            ops.push(format!("action_create:{}/{}",am.name,ami.name));
            if ami.item_type=="POSE"{
                if ami.pose_is_controller_grip{grip=&ami.name;}
                if ami.pose_is_controller_aim{aim=&ami.name;}
            }
            for amb in &ami.bindings{
                if !binding_enabled(&amb.name,defaults,flags){continue;}
                ops.push(format!("action_binding_create:{}/{}/{}",am.name,ami.name,amb.name));
            }
        }
        if !grip.is_empty()&&!aim.is_empty(){
            ops.push(format!("controller_pose_actions_set:{} grip={} aim={}",am.name,grip,aim)); }
    }
    ops.push("vr_actionset_active_update".into());
    ops
}
pub fn load_actionmaps_plan(filepath_exists:bool,filepath:&str)->Option<Vec<String>>{
    if !filepath_exists{return None;}
    Some(vec![format!("exec_module:{}",filepath),
        "actionconfig_init_from_data".into()]) }
pub fn save_actionmaps_plan(filepath:&str,sort:bool)->Vec<String>{
    vec![format!("actionconfig_export_as_data:{} sort={}",filepath,sort),
        format!("print:Saved XR actionmaps: {}",filepath)] }
pub fn register_plan()->Vec<String>{
    let mut v:Vec<String>=SCENE_PROPS.iter()
        .map(|p|format!("Scene.{}=BoolProperty default={}",p.identifier,p.default)).collect();
    v.push("handlers.xr_session_start_pre.append:vr_create_actions".into()); v }
pub fn unregister_plan()->Vec<String>{
    let mut v:Vec<String>=SCENE_PROPS.iter().map(|p|format!("del Scene.{}",p.identifier)).collect();
    v.push("handlers.xr_session_start_pre.remove:vr_create_actions".into()); v }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn action_map(){
  assert_eq!(SCENE_PROPS.len(),6);
  assert_eq!(active_action_set(&["a".into(),"gamepad".into()],true,"gamepad").as_deref(),Some("gamepad"));
  assert_eq!(active_action_set(&["a".into()],true,"gamepad").as_deref(),Some("a"));
  assert!(create_actions_plan(false,true,true,&[],&Default::default(),&Default::default()).is_empty());
 } }
