//! face.basic_tongue: tweak chain with flipped master control and partial-follow MCH chain.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/face/basic_tongue.py";
pub const ORIGINAL_LINES:u32=196;
pub const STATUS:&str="written-partial: bpy bone flipping/copying, layers and jaw widget";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["TweakChainRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"bbones",kind:"IntProperty",ui_name:"B-Bone Segments",default:"10",description:"Number of B-Bone segments",items:"",min:"1",max:"32"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("bbones","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","ControlLayersOption.SKIN_PRIMARY.add_parameters"),("parameters_ui","ControlLayersOption.SKIN_PRIMARY.parameters_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","initialize",""),("Rig","make_control_chain","stage.generate_bones"),("Rig","parent_control_chain","stage.parent_bones"),("Rig","configure_control_chain","stage.configure_bones"),("Rig","make_control_widgets","stage.generate_widgets"),("Rig","make_follow_chain","stage.generate_bones"),("Rig","make_mch_follow_bone",""),("Rig","parent_follow_chain","stage.parent_bones"),("Rig","rig_follow_chain","stage.rig_bones"),("Rig","parent_tweak_chain","stage.parent_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"tongue",head:[0.0,0.0,0.0],tail:[0.0,0.0161,0.0074],roll:0.0,connect:false,parent:"",rigify_type:"face.basic_tongue",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"tongue.001",head:[0.0,0.0161,0.0074],tail:[0.0,0.0375,0.0091],roll:0.0,connect:true,parent:"tongue",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"tongue.002",head:[0.0,0.0375,0.0091],tail:[0.0,0.0605,-0.0029],roll:0.0,connect:true,parent:"tongue.001",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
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


pub const MIN_CHAIN_LENGTH:usize=3;
pub fn validate_org_chain(orgs:&[&str])->Result<(),String>{
    if orgs.len()<MIN_CHAIN_LENGTH{return Err(format!("Input to rig type must be a chain of {} or more bones.",MIN_CHAIN_LENGTH));}
    Ok(())
}
pub fn master_name(org:&str)->String{org.strip_prefix("ORG-").unwrap_or(org).to_string()}
pub fn follow_name(org:&str)->String{format!("MCH-{}",org.strip_prefix("ORG-").unwrap_or(org))}
/// Follow chain covers orgs[1..], each copied from the base bone
/// position and flipped, parented to the rig parent.
pub fn follow_chain(orgs:&[&str])->Vec<String>{orgs.iter().skip(1).map(|o|follow_name(o)).collect()}
/// rig_follow_chain influence: 1 - (1+i)/num_orgs for follow index i.
pub fn follow_influence(index:usize,num_orgs:usize)->f64{1.0-(1+index)as f64/num_orgs as f64}
pub fn follow_influences(num_orgs:usize)->Vec<f64>{
    (0..num_orgs.saturating_sub(1)).map(|i|follow_influence(i,num_orgs)).collect()
}
/// Tweak parents: master, then follow bones, then rig parent for the
/// extra tail tweak.
pub fn tweak_parents(orgs:&[&str],rig_parent:&str)->Vec<String>{
    let mut out=vec![master_name(orgs[0])];
    out.extend(follow_chain(orgs));
    out.push(rig_parent.to_string());
    out
}
/// bbones parameter becomes the deform b-bone segment count.
pub fn bbone_segments(param:i64)->i64{param.clamp(1,32)}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
