//! limbs.front_paw: front paw with second IK system pre-driving the heel via damped-track heel tracking.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/limbs/front_paw.py";
pub const ORIGINAL_LINES:u32=270;
pub const STATUS:&str="written-partial: bpy paw/limb generation, IK setup and apply-stage matrix negation";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["pawRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"front_paw_heel_influence",kind:"FloatProperty",ui_name:"Heel IK Influence",default:"0.8",description:"Influence of the secondary IK on the heel control rotation",items:"",min:"0",max:"1"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("front_paw_heel_influence","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","super().add_parameters"),("parameters_ui","super().parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","get_middle_ik_controls",""),("Rig","get_ik_fk_position_chains",""),("Rig","get_extra_ik_controls",""),("Rig","get_ik_pole_parents",""),("Rig","get_ik2_target_bone",""),("Rig","make_ik2_mch_chain","stage.generate_bones"),("Rig","make_ik2_mch_target_bone",""),("Rig","make_ik2_mch_bone",""),("Rig","parent_ik2_mch_chain","stage.parent_bones"),("Rig","configure_ik2_mch_chain","stage.configure_bones"),("Rig","configure_ik2_mch_bone",""),("Rig","rig_ik2_mch_chain","stage.rig_bones"),("Rig","make_heel_track_bones","stage.generate_bones"),("Rig","parent_heel_control_bone","stage.parent_bones"),("Rig","parent_heel_track_bones","stage.parent_bones"),("Rig","prerig_heel_track_bones","stage.configure_bones"),("Rig","preapply_heel_track_bones","stage.preapply_bones"),("Rig","apply_heel_track_bones","stage.apply_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"front_thigh.L",head:[0.0,0.0,0.6902],tail:[0.0,0.0916,0.4418],roll:0.0,connect:false,parent:"",rigify_type:"limbs.front_paw",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"front_shin.L",head:[0.0,0.0916,0.4418],tail:[0.0,0.1014,0.1698],roll:0.0,connect:true,parent:"front_thigh.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"front_foot.L",head:[0.0,0.1014,0.1698],tail:[0.0,0.0699,0.0411],roll:0.0,connect:true,parent:"front_shin.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"front_toe.L",head:[0.0,0.0699,0.0411],tail:[0.0,-0.054,0.0],roll:3.1416,connect:true,parent:"front_foot.L",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
];
const SAMPLE_ASSIGNMENTS_TABLE:&[(&str,&str,&str)]=&[("front_thigh.L","rigify_parameters.limb_type","'paw'"),("front_toe.L","rigify_parameters.limb_type","'paw'")];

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


pub const USE_MCH_IK_BASE:bool=true;
pub fn ik2_name(org:&str)->String{format!("MCH-{}_ik2",org.strip_prefix("ORG-").unwrap_or(org))}
pub fn ik2_target_name(first_org:&str)->String{
    format!("MCH-{}_ik2_target",first_org.strip_prefix("ORG-").unwrap_or(first_org))
}
pub fn heel_track_name(org:&str)->String{format!("MCH-{}_track",org.strip_prefix("ORG-").unwrap_or(org))}
pub fn heel_parent_name(org:&str)->String{format!("MCH-{}_parent",org.strip_prefix("ORG-").unwrap_or(org))}
/// IK2 chain covers the first two org bones; its end tail is moved to
/// the third org tail. Target (heel2 only) copies org[3] at 1/2 scale.
pub const IK2_CHAIN_LENGTH:usize=2;
pub const IK2_TARGET_SCALE:f64=0.5;
/// configure_ik2_mch_bone: ik_stretch 0.1; second bone locks all IK
/// axes except the main axis.
pub const IK2_STRETCH:f64=0.1;
pub fn ik2_lock_ik(index:usize,main_axis:&str)->[bool;3]{
    if index!=1{return [false,false,false];}
    let mut locks=[true,true,true];
    match main_axis{"x"=>locks[0]=false,"y"=>locks[1]=false,_=>locks[2]=false}
    locks
}
/// get_ik_fk_position_chains: without heel2 the last IK/FK entries are
/// duplicated and tail chain must be empty.
pub fn ik_fk_chains(ik:&[&str],fk:&[&str],use_heel2:bool)->(Vec<String>,Vec<String>){
    let mut ik_out:Vec<String>=ik.iter().map(|s|s.to_string()).collect();
    let mut fk_out:Vec<String>=fk.iter().map(|s|s.to_string()).collect();
    if !use_heel2{
        if let Some(l)=ik.last(){ik_out.push(l.to_string());}
        if let Some(l)=fk.last(){fk_out.push(l.to_string());}
    }
    (ik_out,fk_out)
}
/// Heel track placement scales: track 1/3 at org[2] tail, parent copy
/// at 3/4 of track; damped-track influence from the parameter.
pub const HEEL_TRACK_SCALE:f64=1.0/3.0;
pub const HEEL_PARENT_SCALE:f64=0.75;
pub fn heel_influence(param:f64)->f64{param.clamp(0.0,1.0)}
/// Extra IK controls: heel2 ctrl only when use_heel2; middle IK
/// control is always the heel ctrl; pole parent is (ik2 target, ik).
pub fn extra_ik_controls(use_heel2:bool,heel2:&str)->Vec<String>{
    if use_heel2{vec![heel2.to_string()]}else{vec![]}
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
