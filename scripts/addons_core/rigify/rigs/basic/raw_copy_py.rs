//! basic.raw_copy: preserve the metarig bone as-is (no ORG prefix) plus RelinkConstraintsMixin.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/basic/raw_copy.py";
pub const ORIGINAL_LINES:u32=228;
pub const STATUS:&str="written-partial: bpy constraint/parent mutation and choose_derived_bone lookup";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("RelinkConstraintsMixin",&["BaseRigMixin"]),("Rig",&["BaseRig","RelinkConstraintsMixin"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"relink_constraints",kind:"BoolProperty",ui_name:"Relink Constraints",default:"False",description:"For constraints with names formed like 'base@bonename', use the part after '@' as the new subtarget after all bones are created. Use '@CTRL', '@DEF' or '@MCH' to simply replace the prefix",items:"",min:"''",max:"''"},
    Param{name:"parent_bone",kind:"StringProperty",ui_name:"Parent",default:"''",description:"Replace the parent with a different bone after all bones are created. Using simply CTRL, DEF or MCH will replace the prefix instead",items:"",min:"''",max:"''"},
    Param{name:"optional_widget_type",kind:"StringProperty",ui_name:"Widget Type",default:"''",description:"Choose the type of the widget to create",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("relink_constraints","",""),("parent_bone","",""),("optional_widget_type","widget_dropdown","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","cls.add_relink_constraints_params"),("parameters_ui","cls.add_relink_constraints_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("RelinkConstraintsMixin","relink_bone_constraints",""),("RelinkConstraintsMixin","relink_single_constraint",""),("RelinkConstraintsMixin","relink_move_constraints",""),("RelinkConstraintsMixin","relink_bone_parent",""),("RelinkConstraintsMixin","relink_constraint",""),("RelinkConstraintsMixin","find_relink_target",""),("RelinkConstraintsMixin","add_relink_constraints_params",""),("RelinkConstraintsMixin","add_relink_constraints_ui",""),("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","parent_bones",""),("Rig","configure_bones",""),("Rig","rig_bones",""),("Rig","generate_widgets",""),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"DEF-bone",head:[0.0,0.0,0.0],tail:[0.0,0.0,0.2],roll:0.0,connect:false,parent:"",rigify_type:"basic.raw_copy",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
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


/// Constraint relink spec: name split on '@'; parts after the first are
/// target specs. Unmarked constraints relink only if the rig opts in
/// (relink_unmarked_constraints, default false here).
pub fn relink_specs(constraint_name:&str,relink_unmarked:bool)->Option<Vec<String>>{
    let parts:Vec<&str>=constraint_name.split('@').collect();
    if parts.len()>1{Some(parts[1..].iter().map(|s|s.to_string()).collect())}
    else if relink_unmarked{Some(vec![String::new()])}else{None}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum RelinkTarget{KeepOld,Derived(&'static str),Named(String)}
/// find_relink_target() classification: '' keeps old, CTRL/DEF/MCH picks
/// the derived bone (owner first, then any owner), else a literal name
/// that must exist.
pub fn classify_spec(spec:&str)->RelinkTarget{
    match spec{""=>RelinkTarget::KeepOld,"CTRL"=>RelinkTarget::Derived("ctrl"),
        "DEF"=>RelinkTarget::Derived("def"),"MCH"=>RelinkTarget::Derived("mch"),
        other=>RelinkTarget::Named(other.to_string())}
}
pub fn resolve_target(spec:&str,old_target:&str,derived:Option<&str>,bone_exists:bool)->Result<String,String>{
    match classify_spec(spec){
        RelinkTarget::KeepOld=>Ok(old_target.to_string()),
        RelinkTarget::Derived(kind)=>derived.map(|s|s.to_string())
            .ok_or_else(||format!("Cannot find derived {} bone of bone '{}' for relinking",kind.to_uppercase(),old_target)),
        RelinkTarget::Named(name)=>if bone_exists{Ok(name.clone())}
            else{Err(format!("Cannot find bone '{}' for relinking",name))},
    }
}
/// Armature constraints: one spec repeats for all targets; otherwise the
/// spec count must match the target count exactly. Other constraints
/// accept at most one spec.
pub fn expand_specs(specs:&[String],target_count:usize,is_armature:bool,name:&str)->Result<Vec<String>,String>{
    if is_armature{
        if specs.len()==1{Ok(vec![specs[0].clone();target_count])}
        else if specs.len()!=target_count{Err(format!("Constraint {} actually has {} targets",name,target_count))}
        else{Ok(specs.to_vec())}
    }else if specs.len()>1{
        Err(format!("Only the Armature constraint can have multiple '@' targets: {}",name))
    }else{Ok(specs.to_vec())}
}
/// is_control_bone gate for custom-property UI copy and optional widget:
/// no ORG-/MCH-/DEF- prefix.
pub fn is_control_bone(name:&str)->bool{!["ORG-","MCH-","DEF-"].iter().any(|p|name.starts_with(p))}
pub fn widget_to_create(param:&str,org:&str)->Option<&str>{
    if !param.is_empty()&&is_control_bone(org){Some(param)}else{None}
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
