//! XR action config export/import data conversion.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/action_map_io.py";
pub const ORIGINAL_LINES: u32 = 346;
pub const STATUS: &str = "written-partial: bpy XR actionmap objects, OperatorProperties RNA, file write";
use std::collections::BTreeMap;
pub const EXPORTED:&[&str]=&["actionconfig_export_as_data","actionconfig_import_from_data",
 "actionconfig_init_from_data","actionmap_init_from_data","actionmap_item_init_from_data"];
pub fn indent(levels:usize)->String{ " ".repeat(levels) }
pub fn round_float_32(f:f64)->f64{ (f as f32) as f64 }
pub fn repr_f32(f:f64)->String{
    let rounded=round_float_32(f);
    let full=format!("{}",f);
    if !full.contains('.'){ return full; }
    let frac_len=full.split('.').nth(1).map(|s|s.len()).unwrap_or(0);
    for i in 1..frac_len{
        let factor=10f64.powi(i as i32);
        let test=(f*factor).round()/factor;
        if round_float_32(test)==rounded{
            return format!("{:.*}",i,test); }
    }
    full
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ActionMapItem{pub name:String,pub item_type:String,pub user_paths:Vec<String>,
    pub op:String,pub op_mode:String,pub bimanual:bool,pub haptic_name:String,
    pub haptic_match_user_paths:bool,pub haptic_duration:f64,pub haptic_frequency:f64,
    pub haptic_amplitude:f64,pub haptic_mode:String,
    pub pose_is_controller_grip:bool,pub pose_is_controller_aim:bool,
    pub op_properties:Vec<(String,PropValue)>,pub bindings:Vec<Binding>}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Binding{pub name:String,pub profile:String,pub component_paths:Vec<String>,
    pub threshold:f64,pub axis0_region:String,pub axis1_region:String,
    pub pose_location:[f64;3],pub pose_rotation:[f64;3]}
#[derive(Debug,Clone,PartialEq)]
pub enum PropValue{ Str(String),Bool(bool),Int(i64),Float(f64),
    Tuple(Vec<String>),Nested(Vec<(String,PropValue)>) }
fn bool_str(b:bool)->&'static str{ if b{"True"}else{"False"} }
pub fn ami_args_as_data(ami:&ActionMapItem)->String{
    let mut s=vec![format!("\"type\": '{}'",ami.item_type),
        format!("\"user_paths\": [{}]",ami.user_paths.iter()
            .map(|p|format!("'{}'",p)).collect::<Vec<_>>().join(", "))];
    if ami.item_type=="FLOAT"||ami.item_type=="VECTOR2D"{
        s.push(format!("\"op\": '{}'",ami.op));
        s.push(format!("\"op_mode\": '{}'",ami.op_mode));
        s.push(format!("\"bimanual\": '{}'",bool_str(ami.bimanual)));
        s.push(format!("\"haptic_name\": '{}'",ami.haptic_name));
        s.push(format!("\"haptic_match_user_paths\": '{}'",bool_str(ami.haptic_match_user_paths)));
        s.push(format!("\"haptic_duration\": '{}'",ami.haptic_duration));
        s.push(format!("\"haptic_frequency\": '{}'",ami.haptic_frequency));
        s.push(format!("\"haptic_amplitude\": '{}'",ami.haptic_amplitude));
        s.push(format!("\"haptic_mode\": '{}'",ami.haptic_mode));
    } else if ami.item_type=="POSE"{
        s.push(format!("\"pose_is_controller_grip\": '{}'",bool_str(ami.pose_is_controller_grip)));
        s.push(format!("\"pose_is_controller_aim\": '{}'",bool_str(ami.pose_is_controller_aim)));
    }
    format!("{{{}}}",s.join(", "))
}
pub fn ami_data_from_args(args:&BTreeMap<String,String>,user_paths:&[String])
    ->Result<ActionMapItem,String>{
    let get=|k:&str|args.get(k).cloned().ok_or_else(||format!("missing {}",k));
    let mut ami=ActionMapItem{item_type:get("type")?,user_paths:user_paths.to_vec(),..Default::default()};
    if ami.item_type=="FLOAT"||ami.item_type=="VECTOR2D"{
        ami.op=get("op")?; ami.op_mode=get("op_mode")?;
        ami.bimanual=get("bimanual")?=="True";
        ami.haptic_name=get("haptic_name")?;
        ami.haptic_match_user_paths=get("haptic_match_user_paths")?=="True";
        ami.haptic_duration=get("haptic_duration")?.parse().map_err(|_|"float")?;
        ami.haptic_frequency=get("haptic_frequency")?.parse().map_err(|_|"float")?;
        ami.haptic_amplitude=get("haptic_amplitude")?.parse().map_err(|_|"float")?;
        ami.haptic_mode=get("haptic_mode")?;
    } else if ami.item_type=="POSE"{
        ami.pose_is_controller_grip=get("pose_is_controller_grip")?=="True";
        ami.pose_is_controller_aim=get("pose_is_controller_aim")?=="True";
    }
    Ok(ami)
}
pub fn prop_value_repr(v:&PropValue)->Result<String,String>{
    Ok(match v{
        PropValue::Str(s)=>format!("{:?}",s),
        PropValue::Bool(b)=>bool_str(*b).into(),
        PropValue::Int(i)=>i.to_string(),
        PropValue::Float(f)=>repr_f32(*f),
        PropValue::Tuple(items)=>format!("({})",items.join(", ")),
        PropValue::Nested(_)=>return Err("nested handled by recursion".into()),
    }) }
pub fn ami_properties_to_lines(level:usize,props:&[(String,PropValue)])->Vec<String>{
    let mut lines=vec![];
    for (name,value) in props{
        if name=="rna_type"{continue;}
        match value{
            PropValue::Nested(sub)=>{
                let sub_lines=ami_properties_to_lines(level+2,sub);
                if !sub_lines.is_empty(){
                    lines.push("(".into());
                    lines.push(format!("{:?},\n",name));
                    lines.push(format!("{}[",indent(level+3)));
                    lines.extend(sub_lines);
                    lines.push("],\n".into());
                    lines.push(format!("{}),\n{}",indent(level+3),indent(level+2)));
                }
            }
            _=>if let Ok(repr)=prop_value_repr(value){
                lines.push(format!("({:?}, {}),\n{}",name,repr,indent(level+2))); },
        }
    }
    lines
}
pub fn ami_attrs_or_none(level:usize,ami:&ActionMapItem)->Option<String>{
    if ami.op_properties.is_empty(){return None;}
    let mut lines=vec![format!("\"op_properties\":\n{}[",indent(level+2))];
    lines.extend(ami_properties_to_lines(level+1,&ami.op_properties));
    if lines.len()<=1{return None;}
    lines.push("],\n".into());
    Some(lines.concat())
}
pub fn amb_args_as_data(amb:&Binding,item_type:&str)->String{
    let mut s=vec![format!("\"profile\": '{}'",amb.profile),
        format!("\"component_paths\": [{}]",amb.component_paths.iter()
            .map(|p|format!("'{}'",p)).collect::<Vec<_>>().join(", "))];
    if item_type=="FLOAT"||item_type=="VECTOR2D"{
        s.push(format!("\"threshold\": '{}'",amb.threshold));
        if item_type=="FLOAT"{
            s.push(format!("\"axis_region\": '{}'",amb.axis0_region));
        } else {
            s.push(format!("\"axis0_region\": '{}'",amb.axis0_region));
            s.push(format!("\"axis1_region\": '{}'",amb.axis1_region));
        }
    } else if item_type=="POSE"{
        s.push(format!("\"pose_location\": '({}, {}, {})'",
            amb.pose_location[0],amb.pose_location[1],amb.pose_location[2]));
        s.push(format!("\"pose_rotation\": '({}, {}, {})'",
            amb.pose_rotation[0],amb.pose_rotation[1],amb.pose_rotation[2]));
    }
    format!("{{{}}}",s.join(", "))
}
fn parse_vec3(s:&str)->Result<[f64;3],String>{
    let parts:Vec<&str>=s.trim_matches(|c|c=='('||c==')').split(", ").collect();
    if parts.len()!=3{return Err(format!("bad vec3 {}",s));}
    Ok([parts[0].parse().map_err(|_|"float")?,
        parts[1].parse().map_err(|_|"float")?,
        parts[2].parse().map_err(|_|"float")?]) }
pub fn amb_data_from_args(args:&BTreeMap<String,String>,component_paths:&[String],
    item_type:&str)->Result<Binding,String>{
    let get=|k:&str|args.get(k).cloned().ok_or_else(||format!("missing {}",k));
    let mut amb=Binding{profile:get("profile")?,
        component_paths:component_paths.to_vec(),..Default::default()};
    if item_type=="FLOAT"||item_type=="VECTOR2D"{
        amb.threshold=get("threshold")?.parse().map_err(|_|"float")?;
        if item_type=="FLOAT"{ amb.axis0_region=get("axis_region")?; }
        else{ amb.axis0_region=get("axis0_region")?; amb.axis1_region=get("axis1_region")?; }
    } else if item_type=="POSE"{
        amb.pose_location=parse_vec3(&get("pose_location")?)?;
        amb.pose_rotation=parse_vec3(&get("pose_rotation")?)?;
    }
    Ok(amb)
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ActionMap{pub name:String,pub items:Vec<ActionMapItem>}
/// Export structure as data lines (header/footer semantics preserved as plan).
pub fn actionconfig_export_lines(maps:&[ActionMap],version_file:&str,sort:bool)->Vec<String>{
    let mut export:Vec<&ActionMap>=maps.iter().collect();
    if sort{ export.sort_by(|a,b|a.name.cmp(&b.name)); }
    let mut lines=vec![format!("actionconfig_version = {}",version_file),
        "actionconfig_data = [".into()];
    for am in export{
        lines.push(format!("({:?},",am.name));
        lines.push(format!("{}{{",indent(2)));
        lines.push("\"items\":".into());
        lines.push(format!("{}[",indent(3)));
        for ami in &am.items{
            lines.push(format!("({:?}, {},",ami.name,ami_args_as_data(ami)));
            match ami_attrs_or_none(4,ami){
                None=>lines.push("None,".into()),
                Some(data)=>lines.push(format!("{{{}}},",data)),
            }
            lines.push("{\"bindings\": [".into());
            for amb in &ami.bindings{
                lines.push(format!("({:?}, {}),",amb.name,amb_args_as_data(amb,&ami.item_type)));
            }
            lines.push("]},".into());
            lines.push("),".into());
        }
        lines.push("]},".into());
        lines.push("),".into());
    }
    lines.push("]".into());
    lines.push("main: import actionconfig_import_from_data if blender >= (3,0,0) with version".into());
    lines
}
pub fn ami_props_setattr_plan(ami_name:&str,props:&[(String,PropValue)],
    known_attrs:&[String])->Vec<String>{
    let mut ops=vec![];
    for (attr,value) in props{
        match value{
            PropValue::Nested(sub)=>{
                ops.extend(ami_props_setattr_plan(ami_name,sub,known_attrs)); }
            _=>{
                if known_attrs.contains(attr){ ops.push(format!("set:{}={:?}",attr,value)); }
                else{ ops.push(format!(
                    "Warning: property '{}' not found in action map item '{}'",attr,ami_name)); }
            }
        }
    }
    ops
}
pub fn actionconfig_init_plan(map_names:&[String],version:Option<&str>)->Vec<String>{
    let mut ops=vec![];
    if version.is_some(){ ops.push("versioning:actionconfig_update".into()); }
    for name in map_names{ ops.push(format!("actionmaps.new:{}",name)); }
    ops
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn io(){
  assert_eq!(indent(3),"   ");
  assert_eq!(round_float_32(1.5),1.5);
  let ami=ActionMapItem{item_type:"POSE".into(),user_paths:vec!["/user/hand/left".into()],
      pose_is_controller_grip:true,..Default::default()};
  assert!(ami_args_as_data(&ami).contains("pose_is_controller_grip"));
  let amb=Binding{profile:"/interaction_profiles/khr/simple_controller".into(),
      pose_location:[1.0,2.0,3.0],..Default::default()};
  assert!(amb_args_as_data(&amb,"POSE").contains("pose_location"));
  assert_eq!(parse_vec3("(1, 2, 3)").unwrap(),[1.0,2.0,3.0]);
 } }
