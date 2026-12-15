//! Constraint/property/driver specification builders and copy/move plans.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/mechanism.py";
pub const ORIGINAL_LINES: u32 = 669;
pub const STATUS: &str = "written-partial: bpy constraint/driver/custom-property creation";
use std::collections::BTreeMap;
pub const TRACK_AXIS_MAP:&[(&str,&str)]=&[("X","TRACK_X"),("-X","TRACK_NEGATIVE_X"),
 ("Y","TRACK_Y"),("-Y","TRACK_NEGATIVE_Y"),("Z","TRACK_Z"),("-Z","TRACK_NEGATIVE_Z")];
pub fn track_axis(name:&str)->&str{
    TRACK_AXIS_MAP.iter().find(|e|e.0==name).map(|e|e.1).unwrap_or(name) }
pub fn limit_rotation_legacy(version:(u32,u32,u32),has_attr:bool)->bool{
    // returns whether to set use_legacy_behavior=True
    !(version<(4,3,0)&&!has_attr) }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ConstraintSpec{ pub owner:String, pub con_type:String,
    pub target:Option<String>, pub subtarget:Option<String>,
    pub insert_index:Option<i64>, pub options:BTreeMap<String,String>,
    pub armature_targets:Vec<(Option<String>,String,f64)> }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ConstraintArgs{ pub space:Option<String>, pub track_axis:Option<String>,
    pub use_xyz:Option<[bool;3]>, pub use_limit_xyz:Option<[bool;3]>,
    pub invert_xyz:Option<[bool;3]>, pub targets:Option<Vec<TargetInfo>>,
    pub options:BTreeMap<String,String>, pub owner_attrs:Vec<String> }
#[derive(Debug,Clone,PartialEq)]
pub enum TargetInfo{ Name(String), NameWeight(String,f64),
    Full(String,String,f64), Dict(BTreeMap<String,String>) }
pub fn make_constraint(owner:&str,con_type:&str,target:Option<&str>,subtarget:Option<&str>,
    insert_index:Option<i64>,args:ConstraintArgs)->Result<ConstraintSpec,String>{
    let mut spec=ConstraintSpec{owner:owner.into(),con_type:con_type.into(),
        target:target.map(|s|s.into()),subtarget:subtarget.map(|s|s.into()),
        insert_index,..Default::default()};
    if let Some(targets)=&args.targets{
        if con_type!="ARMATURE"{ return Err("targets requires Armature constraint".into()); }
        for t in targets{ match t{
            TargetInfo::Name(n)=>spec.armature_targets.push((None,n.clone(),0.0)),
            TargetInfo::NameWeight(n,w)=>spec.armature_targets.push((None,n.clone(),*w)),
            TargetInfo::Full(o,n,w)=>spec.armature_targets.push((Some(o.clone()),n.clone(),*w)),
            TargetInfo::Dict(d)=>spec.armature_targets.push((
                d.get("target").cloned(),d.get("subtarget").cloned().unwrap_or_default(),
                d.get("weight").and_then(|s|s.parse().ok()).unwrap_or(0.0))),
        } }
    }
    let mut options=args.options.clone();
    let set_default=|options:&mut BTreeMap<String,String>,attr:&str,val:&str|{
        if args.owner_attrs.is_empty()||args.owner_attrs.iter().any(|a|a==attr){
            options.entry(attr.into()).or_insert_with(||val.into()); } };
    if let Some(space)=&args.space{
        set_default(&mut options,"owner_space",space);
        set_default(&mut options,"target_space",space);
    }
    if let Some(t)=&args.track_axis{ options.insert("track_axis".into(),track_axis(t).into()); }
    for (vals,prefix) in [(args.use_xyz,"use"),(args.use_limit_xyz,"use_limit"),(args.invert_xyz,"invert")]{
        if let Some(v)=vals{ for (i,axis) in ["x","y","z"].iter().enumerate(){
            options.insert(format!("{}_{}",prefix,axis),v[i].to_string()); } } }
    for key in ["min_x","max_x","min_y","max_y","min_z","max_z"]{
        if options.contains_key(key){
            set_default(&mut options,&format!("use_{}",key),"true");
            set_default(&mut options,&format!("use_limit_{}",&key[key.len()-1..]),"true");
        } }
    spec.options=options;
    Ok(spec)
}
pub fn constraint_needs_legacy_limit_rotation(spec:&ConstraintSpec)->bool{
    spec.con_type=="LIMIT_ROTATION"&&spec.options.get("owner_space").map(|s|s=="LOCAL").unwrap_or(false) }
#[derive(Debug,Clone,PartialEq)]
pub struct PropertySpec{pub owner:String,pub name:String,pub default:String,
    pub min:f64,pub max:f64,pub soft_min:Option<f64>,pub soft_max:Option<f64>,
    pub description:String,pub overridable:bool,pub subtype:Option<String>}
pub fn make_property(owner:&str,name:&str,default:&str,min:f64,max:f64,
    soft_min:Option<f64>,soft_max:Option<f64>,description:Option<&str>,
    overridable:bool,subtype:Option<&str>)->PropertySpec{
    PropertySpec{owner:owner.into(),name:name.into(),default:default.into(),min,max,
        soft_min,soft_max,description:description.unwrap_or(name).into(),
        overridable,subtype:subtype.map(|s|s.into())} }
pub fn quote_property(name:&str)->String{
    format!("[\"{}\"]",name.replace('\\',"\\\\").replace('"',"\\\"")) }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct DriverTargetSpec{pub id:Option<String>,pub data_path:String,
    pub bone_target:Option<String>,pub transform_type:Option<String>,
    pub transform_space:Option<String>,pub rotation_mode:Option<String>}
#[derive(Debug,Clone,PartialEq)]
pub struct DriverVariable{pub name:String,pub var_type:String,pub targets:Vec<DriverTargetSpec>}
#[derive(Debug,Clone,PartialEq)]
pub struct DriverSpec{pub owner:String,pub prop:String,pub index:i64,pub driver_type:String,
    pub expression:Option<String>,pub variables:Vec<DriverVariable>,pub polynomial:Option<Vec<f64>>}
/// Tuple spec: (subtarget, refs...) with optional leading target id flag.
pub fn driver_target_from_tuple(target_id:Option<&str>,subtarget:&str,refs:&[String],
    subtarget_path:Option<&str>)->DriverTargetSpec{
    let path=if refs.is_empty(){ subtarget.to_string() }
    else{
        let mut p=if subtarget_path==Some(""){String::new()}
            else{subtarget_path.map(|s|s.to_string())
                .unwrap_or_else(||format!("pose.bones{}",quote_property(subtarget)))};
        for item in refs{
            if item.starts_with('.'){ p.push_str(item); }
            else{ p.push_str(&quote_property(item)); } }
        p.strip_prefix('.').map(|s|s.to_string()).unwrap_or(p)
    };
    DriverTargetSpec{id:target_id.map(|s|s.into()),data_path:path,..Default::default()}
}
pub fn make_driver(owner:&str,prop:&str,index:i64,driver_type:&str,
    expression:Option<&str>,variables:Vec<DriverVariable>,polynomial:Option<Vec<f64>>)->DriverSpec{
    DriverSpec{owner:owner.into(),prop:prop.into(),index,
        driver_type:if expression.is_some(){"SCRIPTED".into()}else{driver_type.into()},
        expression:expression.map(|s|s.into()),variables,polynomial} }
pub fn variable_names(count:usize)->Vec<String>{
    (0..count).map(|i|if i==0{"var".into()}else{format!("var{}",i)}).collect() }
pub fn driver_var_transform(target:&str,bone:Option<&str>,typ:&str,space:&str,
    rotation_mode:&str)->Result<DriverVariable,String>{
    if !matches!(space,"WORLD"|"TRANSFORM"|"LOCAL"){return Err(format!("bad space {}",space));}
    Ok(DriverVariable{name:String::new(),var_type:"TRANSFORMS".into(),
        targets:vec![DriverTargetSpec{id:Some(target.into()),data_path:String::new(),
            bone_target:bone.map(|s|s.into()),transform_type:Some(typ.into()),
            transform_space:Some(format!("{}_SPACE",space)),
            rotation_mode:Some(rotation_mode.into())}]}) }
pub fn driver_var_distance(target:&str,bone1:Option<&str>,target2:Option<&str>,
    bone2:Option<&str>,space1:&str,space2:&str)->Result<DriverVariable,String>{
    for s in [space1,space2]{ if !matches!(s,"WORLD"|"TRANSFORM"|"LOCAL"){
        return Err(format!("bad space {}",s)); } }
    let mk=|id:&str,bone:Option<&str>,space:&str|DriverTargetSpec{
        id:Some(id.into()),data_path:String::new(),bone_target:bone.map(|s|s.into()),
        transform_space:Some(format!("{}_SPACE",space)),..Default::default()};
    Ok(DriverVariable{name:String::new(),var_type:"LOC_DIFF".into(),
        targets:vec![mk(target,bone1,space1),mk(target2.unwrap_or(target),bone2,space2)]}) }
/// move_constraint driver path rewrite.
pub fn rewrite_driver_path(path:&str,old_prefix:&str,new_prefix:&str)->String{
    match path.strip_prefix(old_prefix){
        Some(rest)=>format!("{}{}",new_prefix,rest), None=>path.into() } }
pub fn move_all_constraints_plan(names:&[String],prefix:&str)->Vec<String>{
    names.iter().filter(|n|n.starts_with(prefix)).cloned().collect() }
pub fn custom_prop_prefix(owner_path:Option<&str>)->String{
    match owner_path{ Some(p)=>format!("{}[\"",p), None=>"[\"".into() } }
pub fn deactivate_plan(driver_paths:&[String],prefix:&str,props:&[(String,String,Option<f64>)],
    reset:bool)->(Vec<String>,Vec<(String,f64)>){
    let muted=driver_paths.iter().filter(|p|p.starts_with(prefix)).cloned().collect();
    let resets=if reset{ props.iter().filter(|(_,t,_)|t=="int"||t=="float")
        .map(|(k,_,d)|(k.clone(),d.unwrap_or(0.0))).collect() } else {vec![]};
    (muted,resets) }
#[derive(Debug,Clone,PartialEq)]
pub struct CopiedProp{pub key:String,pub new_key:String,pub value:String}
pub fn copy_custom_properties(src:&[(String,String)],exclude:&[String],prefix:&str,
    dest_prefix:&str,link_driver:bool,overridable:bool)->Vec<CopiedProp>{
    let _=(link_driver,overridable);
    src.iter().filter(|(k,_)|k.starts_with(prefix)&&!exclude.contains(k))
        .map(|(k,v)|CopiedProp{key:k.clone(),
            new_key:format!("{}{}",dest_prefix,&k[prefix.len()..]),value:v.clone()}).collect() }
pub fn ui_prop_display_name(new_key:&str)->String{
    let mut name=new_key.to_string();
    if !name.contains(' '){ name=name.chars().map(|c|if matches!(c,'_'|'.'|'-'){' '}else{c}).collect(); }
    if !name.contains(' '){
        let mut out=String::new(); let chars:Vec<char>=name.chars().collect();
        for i in 0..chars.len(){ if i>0&&chars[i-1].is_lowercase()&&chars[i].is_uppercase(){out.push(' ');}
            out.push(chars[i]); }
        name=out;
    }
    if name.to_lowercase()==name{
        name=name.split(' ').map(|w|{let mut c=w.chars();
            match c.next(){Some(f)=>f.to_uppercase().collect::<String>()+c.as_str(),None=>String::new()}})
            .collect::<Vec<_>>().join(" ");
    }
    name
}
pub fn is_slider(is_float:bool,min:Option<f64>,max:Option<f64>)->bool{
    is_float&&min==Some(0.0)&&max==Some(1.0) }
pub fn refresh_drivers_plan(is_material:bool,has_node_tree:bool)->Vec<&'static str>{
    let mut v=vec!["drivers:type=self-assign"];
    if is_material&&has_node_tree{ v.push("node_tree:recurse"); } v }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn mech(){
  assert_eq!(track_axis("-X"),"TRACK_NEGATIVE_X");
  let mut opts=BTreeMap::new(); opts.insert("min_x".into(),"0".into());
  let s=make_constraint("bone","LIMIT_LOCATION",None,None,None,
    ConstraintArgs{space:Some("LOCAL".into()),options:opts,..Default::default()}).unwrap();
  assert_eq!(s.options["use_min_x"],"true"); assert_eq!(s.options["use_limit_x"],"true");
  assert_eq!(variable_names(3),vec!["var","var1","var2"]);
  assert_eq!(ui_prop_display_name("ik_stretch"),"Ik Stretch");
  assert_eq!(quote_property("a"),"[\"a\"]");
 } }
