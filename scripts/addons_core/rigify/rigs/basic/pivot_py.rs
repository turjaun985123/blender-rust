//! basic.pivot: movable rotation-pivot control, optional master control, parent switch and deform bone.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/basic/pivot.py";
pub const ORIGINAL_LINES:u32=242;
pub const STATUS:&str="written-partial: bpy bone/widget creation and SwitchParentBuilder execution";
/// Classes and their bases, in source order.
pub const CLASSES:&[(&str,&[&str])]=&[("Rig",&["BaseRig"])];
pub const PARAMETERS:&[Param]=&[
    Param{name:"make_control",kind:"BoolProperty",ui_name:"Control",default:"True",description:"Create a control bone for the copy",items:"",min:"''",max:"''"},
    Param{name:"pivot_master_widget_type",kind:"StringProperty",ui_name:"Widget Type",default:"'cube'",description:"Choose the type of the widget to create",items:"",min:"''",max:"''"},
    Param{name:"make_parent_switch",kind:"BoolProperty",ui_name:"Switchable Parent",default:"False",description:"Allow switching the parent of the master control",items:"",min:"''",max:"''"},
    Param{name:"register_parent",kind:"BoolProperty",ui_name:"Register Parent",default:"False",description:"Register the control as a switchable parent candidate",items:"",min:"''",max:"''"},
    Param{name:"register_parent_tags",kind:"StringProperty",ui_name:"Parent Tags",default:"''",description:"Comma-separated tags to use for the registered parent",items:"",min:"''",max:"''"},
    Param{name:"make_extra_control",kind:"BoolProperty",ui_name:"Extra Control",default:"False",description:"Create an optional control",items:"",min:"''",max:"''"},
    Param{name:"make_extra_deform",kind:"BoolProperty",ui_name:"Extra Deform",default:"False",description:"Create an optional deform bone",items:"",min:"''",max:"''"},
];
const UI_ROWS_TABLE:&[(&str,&str,&str)]=&[("make_extra_control","Master Control",""),("make_extra_deform","Deform Bone",""),("pivot_master_widget_type","widget_dropdown",""),("make_parent_switch","",""),("register_parent","",""),("register_parent_tags","Tags",""),("make_control","Pivot Control","")];
const DELEGATED_TABLE:&[(&str,&str)]=&[];
const PLAN_TABLE:&[(&str,&str,&str)]=&[("Rig","find_org_bones",""),("Rig","initialize",""),("Rig","generate_bones",""),("Rig","build_parent_switch",""),("Rig","get_parent_tags",""),("Rig","register_parent",""),("Rig","parent_bones",""),("Rig","configure_bones",""),("Rig","rig_bones",""),("Rig","generate_widgets",""),("Rig","add_parameters",""),("Rig","parameters_ui",""),("","create_sample","")];
pub const SAMPLE_BONES:&[SampleBone]=&[
    SampleBone{name:"pivot",head:[0.0,0.0,0.0],tail:[0.0,0.5,0.0],roll:0.0,connect:false,parent:"",rigify_type:"basic.pivot",rotation_mode:"QUATERNION",lock_location:[false,false,false],lock_rotation:[false,false,false],lock_scale:[false,false,false],lock_rotation_w:false},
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
pub struct PivotOptions{pub make_control:bool,pub make_pivot:bool,pub make_deform:bool}
/// initialize(): master from make_extra_control; pivot from make_control,
/// forced on when there is no master; deform from make_extra_deform.
pub fn resolve_options(make_extra_control:bool,make_control_param:bool,make_extra_deform:bool)->PivotOptions{
    PivotOptions{make_control:make_extra_control,make_pivot:make_control_param||!make_extra_control,make_deform:make_extra_deform}
}
/// Bone names: master is the plain control name, pivot gets _pivot only
/// when a master also exists; deform swaps in DEF-.
pub fn bone_names(org:&str,opts:PivotOptions)->(Option<String>,String,Option<String>){
    let base=org.strip_prefix("ORG-").unwrap_or(org);
    let master=if opts.make_control{Some(base.to_string())}else{None};
    let pivot=if opts.make_control{format!("{}_pivot",base)}else{base.to_string()};
    let deform=if opts.make_deform{Some(format!("DEF-{}",base))}else{None};
    (master,pivot,deform)
}
/// Parenting: pivot under master, ORG under pivot (or master when no
/// pivot), deform under ORG; all use_connect=false.
pub fn parent_pairs(org:&str,opts:PivotOptions)->Vec<(String,String)>{
    let (master,pivot,deform)=bone_names(org,opts);let mut out=vec![];
    if opts.make_pivot{
        if let Some(m)=&master{out.push((pivot.clone(),m.clone()));}
        out.push((org.to_string(),pivot));
    }else if let Some(m)=master{out.push((org.to_string(),m));}
    if let Some(d)=deform{out.push((d,org.to_string()));}
    out
}
/// rig_bones(): ORG gets COPY_LOCATION from pivot, LOCAL space, all axes
/// inverted -- only when a pivot exists.
pub fn org_constraint(org:&str,opts:PivotOptions)->Option<(String,&'static str,String,[bool;3])>{
    if !opts.make_pivot{return None;}
    let (_,pivot,_)=bone_names(org,opts);
    Some((org.to_string(),"COPY_LOCATION",pivot,[true,true,true]))
}
/// get_parent_tags(): comma list trimmed, 'child' added for parent
/// switch, empty tag discarded.
pub fn parent_tags(tags_param:&str,make_parent_switch:bool)->Vec<String>{
    let mut tags:Vec<String>=tags_param.split(',').map(|t|t.trim().to_string()).filter(|t|!t.is_empty()).collect();
    if make_parent_switch&&!tags.iter().any(|t|t=="child"){tags.push("child".to_string());}
    tags
}
/// Widget choice: pivot gets square pivot widget (axis_size 2.0);
/// master gets registered widget, default 'cube'.
pub fn master_widget(param:&str)->&str{if param.is_empty(){"cube"}else{param}}
pub const PIVOT_WIDGET_AXIS_SIZE:f64=2.0;

#[cfg(test)]
mod tests{use super::*;#[test]fn sample_and_params_valid(){assert!(validate_sample().is_ok());for(i,p)in PARAMETERS.iter().enumerate(){assert!(!PARAMETERS[..i].iter().any(|o|o.name==p.name));}assert!(!PLAN.is_empty());}}
