//! basic.super_copy: duplicate one bone as control and/or deform, constrain ORG to control, relink constraints.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/basic/super_copy.py";
pub const ORIGINAL_LINES:u32=194;
pub const STATUS:&str="written-partial: bpy bone/widget creation and constraint moving";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseRig","RelinkConstraintsMixin"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"make_control",kind:"BoolProperty",ui_name:"Control",default:"True",description:"Create a control bone for the copy",items:"",min:"''",max:"''"},
    Param{name:"make_widget",kind:"BoolProperty",ui_name:"Widget",default:"True",description:"Choose a widget for the bone control",items:"",min:"''",max:"''"},
    Param{name:"super_copy_widget_type",kind:"StringProperty",ui_name:"Widget Type",default:"'circle'",description:"Choose the type of the widget to create",items:"",min:"''",max:"''"},
    Param{name:"make_deform",kind:"BoolProperty",ui_name:"Deform",default:"True",description:"Create a deform bone for the copy",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("make_control","",""),("make_widget","",""),("super_copy_widget_type","widget_dropdown",""),("make_deform","","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[("add_parameters","cls.add_relink_constraints_params"),("parameters_ui","cls.add_relink_constraints_ui")];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","generate_bones",""),("Rig","parent_bones",""),("Rig","configure_bones",""),("Rig","rig_bones",""),("Rig","generate_widgets",""),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"Bone",head:[0.0,0.0,0.0],tail:[0.0,0.0,0.2],roll:0.0,connect:false,parent:"",rigify_type:"basic.super_copy",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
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


#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct CopyOptions{pub make_control:bool,pub make_widget:bool,pub make_deform:bool}
pub fn org_base(org:&str)->&str{org.strip_prefix("ORG-").unwrap_or(org)}
pub fn control_name(org:&str)->String{org_base(org).to_string()}
pub fn deform_name(org:&str)->String{format!("DEF-{}",org_base(org))}
/// generate_bones(): control copies ORG with parent kept; deform is a
/// b-bone copy parented under ORG (use_connect=false).
pub fn generated_bones(org:&str,opts:CopyOptions)->Vec<(String,&'static str)>{
    let mut out=vec![];
    if opts.make_control{out.push((control_name(org),"ctrl"));}
    if opts.make_deform{out.push((deform_name(org),"deform"));}
    out
}
/// rig_bones(): relink ORG constraints, move them to ctrl with 'CTRL:'
/// prefix and to deform with 'DEF:'; ORG gets COPY_TRANSFORMS from ctrl
/// inserted at index 0.
pub fn constraint_moves(opts:CopyOptions)->Vec<(&'static str,&'static str)>{
    let mut out=vec![];
    if opts.make_control{out.push(("ctrl","CTRL:"));}
    if opts.make_deform{out.push(("deform","DEF:"));}
    out
}
pub fn org_constraint(org:&str,opts:CopyOptions)->Option<(String,&'static str,String,usize)>{
    if opts.make_control{Some((org.to_string(),"COPY_TRANSFORMS",control_name(org),0))}else{None}
}
/// Widget: registered type (default 'circle') when make_widget, else a
/// plain bone widget; none without a control.
pub fn widget_kind(opts:CopyOptions,param:&str)->Option<String>{
    if !opts.make_control{None}
    else if opts.make_widget{Some(if param.is_empty(){"circle".to_string()}else{param.to_string()})}
    else{Some("bone".to_string())}
}
/// parameters_ui info labels shown when relinking is on.
pub fn relink_info_labels(relink:bool,opts:CopyOptions)->Vec<&'static str>{
    let mut out=vec![];
    if relink&&(opts.make_control||opts.make_deform){
        if opts.make_control{out.push("'CTRL:...' constraints are moved to the control bone.");}
        if opts.make_deform{out.push("'DEF:...' constraints are moved to the deform bone.");}
    }
    out
}

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
