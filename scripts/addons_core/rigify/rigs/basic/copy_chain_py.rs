//! basic.copy_chain: duplicate a bone chain as FK controls and/or deform chain (SimpleChainRig).
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/basic/copy_chain.py";
pub const ORIGINAL_LINES:u32=167;
pub const STATUS:&str="written-partial: bpy bone creation/constraints/widgets via SimpleChainRig";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["SimpleChainRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"make_controls",kind:"BoolProperty",ui_name:"Controls",default:"True",description:"Create control bones for the copy",items:"",min:"''",max:"''"},
    Param{name:"make_deforms",kind:"BoolProperty",ui_name:"Deform",default:"True",description:"Create deform bones for the copy",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("make_controls","",""),("make_deforms","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","initialize",""),("Rig","make_control_chain","stage.generate_bones"),("Rig","parent_control_chain","stage.parent_bones"),("Rig","configure_control_chain","stage.configure_bones"),("Rig","make_control_widgets","stage.generate_widgets"),("Rig","rig_org_chain","stage.rig_bones"),("Rig","make_deform_chain","stage.generate_bones"),("Rig","parent_deform_chain","stage.parent_bones"),("Rig","rig_deform_chain","stage.rig_bones"),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"bone.01",head:[0.0,0.0,0.0],tail:[0.0,0.0,0.3333],roll:0.0,connect:false,parent:"",rigify_type:"basic.copy_chain",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"bone.02",head:[0.0,0.0,0.3333],tail:[0.0,0.0,0.6667],roll:3.1416,connect:true,parent:"bone.01",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
    SampleBone{name:"bone.03",head:[0.0,0.0,0.6667],tail:[0.0,0.0,1.0],roll:3.1416,connect:true,parent:"bone.02",rigify_type:"",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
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


/// Stage gates: each inherited stage runs only when its toggle is on.
/// Returns (stage, method) pairs that execute, in PLAN order.
pub fn enabled_steps(make_controls:bool,make_deforms:bool)->Vec<(&'static str,&'static str)>{
    PLAN.iter().filter(|(_,m,_)| match *m{
        "make_control_chain"|"parent_control_chain"|"configure_control_chain"|"make_control_widgets"|"rig_org_chain"=>make_controls,
        "make_deform_chain"|"parent_deform_chain"|"rig_deform_chain"=>make_deforms,
        _=>true,
    }).map(|p|(p.2,p.1)).collect()
}
/// ORG chain is the connected descendants of the base bone; min length 2
/// is inherited from SimpleChainRig.
pub const MIN_CHAIN_LENGTH:usize=2;
pub fn validate_org_chain(orgs:&[&str])->Result<(),String>{
    if orgs.len()<MIN_CHAIN_LENGTH{return Err(format!("Input to rig type must be a chain of {} or more bones.",MIN_CHAIN_LENGTH));}
    Ok(())
}
/// Derived names: control strips ORG-, deform swaps ORG- for DEF-.
pub fn control_name(org:&str)->String{org.strip_prefix("ORG-").unwrap_or(org).to_string()}
pub fn deform_name(org:&str)->String{format!("DEF-{}",control_name(org))}
/// Constraint wiring per index: ORG copies FK control, DEF copies ORG.
pub fn constraint_pairs(orgs:&[&str],make_controls:bool,make_deforms:bool)->Vec<(String,&'static str,String)>{
    let mut out=vec![];
    if make_controls{for o in orgs{out.push((o.to_string(),"COPY_TRANSFORMS",control_name(o)));}}
    if make_deforms{for o in orgs{out.push((deform_name(o),"COPY_TRANSFORMS",o.to_string()));}}
    out
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
