//! Chain rig bases: SimpleChainRig (FK/org/deform), TweakChainRig (+tweaks), ConnectingChainRig (bbone connect to parent).
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/chain_rigs.py";
pub const ORIGINAL_LINES:u32=388;
pub const STATUS:&str="written-partial: bpy bone creation, flipping, b-bone handle connection and widgets";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("SimpleChainRig",&["BaseRig"]),("TweakChainRig",&["SimpleChainRig"]),("ConnectingChainRig",&["TweakChainRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"connect_chain",kind:"BoolProperty",ui_name:"Connect chain",default:"False",description:"Connect the B-Bone chain to the parent rig",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("connect_chain","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("SimpleChainRig","find_org_bones",""),("SimpleChainRig","initialize",""),("SimpleChainRig","parent_bones",""),("SimpleChainRig","make_control_chain","stage.generate_bones"),("SimpleChainRig","make_control_bone",""),("SimpleChainRig","parent_control_chain","stage.parent_bones"),("SimpleChainRig","configure_control_chain","stage.configure_bones"),("SimpleChainRig","configure_control_bone",""),("SimpleChainRig","make_control_widgets","stage.generate_widgets"),("SimpleChainRig","make_control_widget",""),("SimpleChainRig","parent_org_chain","stage.parent_bones"),("SimpleChainRig","rig_org_chain","stage.rig_bones"),("SimpleChainRig","rig_org_bone",""),("SimpleChainRig","make_deform_chain","stage.generate_bones"),("SimpleChainRig","make_deform_bone",""),("SimpleChainRig","parent_deform_chain","stage.parent_bones"),("SimpleChainRig","rig_deform_chain","stage.rig_bones"),("SimpleChainRig","rig_deform_bone",""),("TweakChainRig","make_tweak_chain","stage.generate_bones"),("TweakChainRig","make_tweak_bone",""),("TweakChainRig","parent_tweak_chain","stage.parent_bones"),("TweakChainRig","configure_tweak_chain","stage.configure_bones"),("TweakChainRig","configure_tweak_bone",""),("TweakChainRig","make_tweak_widgets","stage.generate_widgets"),("TweakChainRig","make_tweak_widget",""),("TweakChainRig","rig_org_chain","stage.rig_bones"),("TweakChainRig","rig_org_bone",""),("ConnectingChainRig","initialize",""),("ConnectingChainRig","prepare_bones",""),("ConnectingChainRig","parent_bones",""),("ConnectingChainRig","parent_control_chain","stage.parent_bones"),("ConnectingChainRig","check_connect_tweak",""),("ConnectingChainRig","make_tweak_bone",""),("ConnectingChainRig","parent_tweak_chain","stage.parent_bones"),("ConnectingChainRig","configure_tweak_bone",""),("ConnectingChainRig","parent_org_chain","stage.parent_bones"),("ConnectingChainRig","rig_org_bone",""),("ConnectingChainRig","make_deform_bone",""),("ConnectingChainRig","parent_deform_chain","stage.parent_bones"),("ConnectingChainRig","add_parameters",""),("ConnectingChainRig","parameters_ui","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[];

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Param{pub name:&'static str,pub kind:&'static str,pub ui_name:&'static str,pub default:&'static str,pub description:&'static str,pub items:&'static str,pub min:&'static str,pub max:&'static str}
pub fn parameter(name:&str)->Option<&'static Param>{PARAMETERS.iter().find(|p|p.name==name)}
/// (property, label override, index) rows in parameters_ui order.
pub const UI_ROWS:&[(&str,&str,&str)]=UI_ROWS_TABLE;
/// Delegated parameter/UI registration: (enclosing fn, callee).
pub const DELEGATED:&[(&str,&str)]=DELEGATED_TABLE;
/// (class, method, stage decorator or "") in source order.
pub const PLAN:&[(&str,&str,&str)]=PLAN_TABLE;
pub fn methods_in_stage(stage:&str)->Vec<&'static str>{PLAN.iter().filter(|p|p.2==stage).map(|p|p.1).collect()}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SampleBone{pub name:&'static str,pub head:[f64;3],pub tail:[f64;3],pub roll:f64,pub connect:bool,pub parent:&'static str,pub rigify_type:&'static str,pub rotation_mode:&'static str,pub lock_location:[bool;3],pub lock_rotation:[bool;3],pub lock_scale:[bool;3],pub lock_rotation_w:bool}
impl SampleBone{pub fn length(&self)->f64{let d=[self.tail[0]-self.head[0],self.tail[1]-self.head[1],self.tail[2]-self.head[2]];(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt()}}
pub fn sample_bone(name:&str)->Option<&'static SampleBone>{SAMPLE_BONES.iter().find(|b|b.name==name)}
pub fn sample_roots()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent.is_empty()).collect()}
pub fn sample_children(name:&str)->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|b.parent==name).collect()}
pub fn typed_sample_bones()->Vec<&'static SampleBone>{SAMPLE_BONES.iter().filter(|b|!b.rigify_type.is_empty()).collect()}
pub fn chain_to_root(name:&str)->Vec<&'static str>{let mut out=vec![];let mut cur=sample_bone(name);while let Some(b)=cur{out.push(b.name);if b.parent.is_empty(){break;}cur=sample_bone(b.parent);}out}
/// Structural checks mirroring create_sample invariants.
pub fn validate_sample()->Result<(),String>{
    for (i,b) in SAMPLE_BONES.iter().enumerate(){
        if SAMPLE_BONES[..i].iter().any(|o|o.name==b.name){return Err(format!("duplicate sample bone {}",b.name));}
        if b.length()<=0.0{return Err(format!("zero-length sample bone {}",b.name));}
        if !b.parent.is_empty()&&sample_bone(b.parent).is_none(){return Err(format!("{} parent {} missing",b.name,b.parent));}
        if b.connect&&b.parent.is_empty(){return Err(format!("{} connected without parent",b.name));}
    }
    Ok(())
}
/// Extra pose/edit-bone assignments in create_sample: (bone, attribute, value repr).
pub const SAMPLE_ASSIGNMENTS:&[(&str,&str,&str)]=SAMPLE_ASSIGNMENTS_TABLE;


pub const SIMPLE_MIN_CHAIN_LENGTH:usize=2;
pub const CONNECTING_BBONE_SEGMENTS:u32=8;
pub fn strip_org(name:&str)->&str{name.strip_prefix("ORG-").unwrap_or(name)}
pub fn control_name(org:&str)->String{strip_org(org).to_string()}
pub fn deform_name(org:&str)->String{format!("DEF-{}",strip_org(org))}
pub fn tweak_name(org:&str)->String{format!("tweak_{}",strip_org(org))}
/// Tweak chain has one extra bone at the tail of the last ORG.
pub fn tweak_chain(orgs:&[&str])->Vec<String>{
    let mut out:Vec<String>=orgs.iter().map(|o|tweak_name(o)).collect();
    if let Some(last)=orgs.last(){out.push(tweak_name(last));}
    out
}
/// configure_tweak_bone locks: ZXY rotation; tail tweak locks rotation
/// and scale fully, others lock X/Z rotation and Y scale. Connecting
/// reversed tail tweak uses the non-tail lock set.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct TweakLocks{pub rotation_mode:&'static str,pub lock_w:bool,pub lock_rotation:[bool;3],pub lock_scale:[bool;3]}
pub fn tweak_locks(index:usize,org_count:usize,connect_reverse:bool)->TweakLocks{
    let tail=index==org_count&&!connect_reverse;
    if tail{TweakLocks{rotation_mode:"ZXY",lock_w:true,lock_rotation:[true,true,true],lock_scale:[true,true,true]}}
    else{TweakLocks{rotation_mode:"ZXY",lock_w:false,lock_rotation:[true,false,true],lock_scale:[false,true,false]}}
}
/// Simple ORG rigging: COPY_TRANSFORMS from FK. Tweak ORG rigging adds
/// STRETCH_TO next tweak (SWING_Y). Reversed connecting chain uses only
/// STRETCH_TO to its own tweak.
pub fn org_constraints(index:usize,org_count:usize,tweak:bool,connect_reverse:bool)->Vec<&'static str>{
    if connect_reverse{return vec!["STRETCH_TO"];}
    let mut out=vec!["COPY_TRANSFORMS"];
    if tweak&&index<org_count{out.push("STRETCH_TO");}
    out
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum ConnectDecision{NotConnected,Direct,Reverse}
/// ConnectingChainRig.initialize() decision: reverse when parent head
/// coincides and direct connection does not, unless preset; errors for
/// non-chain parent, disjoint position, or reversed parent.
pub fn connect_decision(use_connect:bool,parent_is_chain:bool,ok_reverse:bool,ok_direct:bool,
    preset_reverse:Option<bool>,parent_reversed:bool)->Result<ConnectDecision,String>{
    if !use_connect{return Ok(ConnectDecision::NotConnected);}
    if !parent_is_chain{return Err("Cannot connect to non-chain parent rig.".to_string());}
    let reverse=preset_reverse.unwrap_or(ok_reverse&&!ok_direct);
    if !(if reverse{ok_reverse}else{ok_direct}){return Err("Cannot connect chain - bone position is disjoint.".to_string());}
    if parent_reversed{return Err("Cannot connect chain - parent is reversed.".to_string());}
    Ok(if reverse{ConnectDecision::Reverse}else{ConnectDecision::Direct})
}
/// Shared tweak index in parent chain: first when reversed, last direct.
pub fn shared_tweak_index(reverse:bool,parent_tweak_count:usize)->usize{
    if reverse{0}else{parent_tweak_count.saturating_sub(1)}
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
