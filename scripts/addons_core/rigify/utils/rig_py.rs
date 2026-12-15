//! Rig type upgrade, layer upgrade, metarig writing plan, bone listing.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/rig.py";
pub const ORIGINAL_LINES: u32 = 747;
pub const STATUS: &str = "written-partial: bpy armature/pose bones, RNA property generation, mode switching";
use std::collections::{BTreeMap,BTreeSet};
pub const RIG_DIR:&str="rigs";
pub const METARIG_DIR:&str="metarigs";
pub const TEMPLATE_DIR:&str="ui_templates";
pub const OUTDATED_TYPES:&[(&str,&str)]=&[
 ("pitchipoy.limbs.super_limb","limbs.super_limb"),
 ("pitchipoy.limbs.super_arm","limbs.super_limb"),
 ("pitchipoy.limbs.super_leg","limbs.super_limb"),
 ("pitchipoy.limbs.super_front_paw","limbs.super_limb"),
 ("pitchipoy.limbs.super_rear_paw","limbs.super_limb"),
 ("pitchipoy.limbs.super_finger","limbs.super_finger"),
 ("pitchipoy.super_torso_turbo","spines.super_spine"),
 ("pitchipoy.simple_tentacle","limbs.simple_tentacle"),
 ("pitchipoy.super_face","faces.super_face"),
 ("pitchipoy.super_palm","limbs.super_palm"),
 ("pitchipoy.super_copy","basic.super_copy"),
 ("pitchipoy.tentacle",""),("palm","limbs.super_palm"),
 ("basic.copy","basic.super_copy"),("biped.arm",""),("biped.leg",""),
 ("finger",""),("neck_short",""),("misc.delta",""),("spine","")];
pub fn get_rigify_type(raw:&str)->String{ raw.replace(' ',"") }
pub fn is_rig_base_bone(rigify_type:&str)->bool{ !get_rigify_type(rigify_type).is_empty() }
pub fn metarig_needs_upgrade(has_rigify_layers:bool)->bool{ has_rigify_layers }
pub fn is_valid_metarig(has_object:bool,obj_type:&str,has_rig_id:bool,
    needs_upgrade:bool,allow_needs_upgrade:bool)->bool{
    if !has_object{return false;}
    if obj_type!="ARMATURE"||has_rig_id{return false;}
    allow_needs_upgrade||!needs_upgrade
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct PoseBoneInfo{pub name:String,pub rigify_type:String,
    pub limb_type:Option<String>,pub make_widget:Option<bool>}
pub fn upgrade_metarig_types(bones:&mut [PoseBoneInfo],revert:bool){
    let rig_defs:BTreeMap<&str,&str>=if revert{
        OUTDATED_TYPES.iter().filter(|(_,v)|{
            OUTDATED_TYPES.iter().filter(|(_,v2)|v2==v).count()==1})
            .map(|(k,v)|(*v,*k)).collect()
    } else { OUTDATED_TYPES.iter().copied().collect() };
    for bone in bones.iter_mut(){
        let rig_type=bone.rigify_type.clone();
        if let Some(new)=rig_defs.get(rig_type.as_str()){
            bone.rigify_type=new.to_string();
            if rig_type.contains("leg"){ bone.limb_type=Some("leg".into()); }
            if rig_type.contains("arm"){ bone.limb_type=Some("arm".into()); }
            if rig_type.contains("paw"){ bone.limb_type=Some("paw".into()); }
            if rig_type=="basic.copy"{ bone.make_widget=Some(false); }
        }
    }
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct LegacyLayer{pub name:String,pub row:i64,pub selset:bool,pub group_prop:i64}
fn clean_stem(name:&str)->String{
    // strip trailing \s*\(.*\)$
    if name.ends_with(')'){
        if let Some(i)=name.rfind('('){ return name[..i].trim_end().to_string(); } }
    name.to_string()
}
pub fn resolve_layer_names(layers:&[LegacyLayer])->Vec<String>{
    let mut ui_rows:BTreeMap<i64,Vec<String>>=BTreeMap::new();
    let mut counts:BTreeMap<String,usize>=BTreeMap::new();
    for layer in layers{
        let name=layer.name.trim();
        if !name.is_empty(){ *counts.entry(name.into()).or_insert(0)+=1;
            ui_rows.entry(layer.row).or_default().push(name.into()); }
    }
    let needs=|n:&str|counts.get(n).copied().unwrap_or(0)>1||n.starts_with('(');
    let mut names=vec![];
    for layer in layers{
        let mut name=layer.name.trim().to_string();
        if !name.is_empty()&&needs(&name){
            let row=layer.row;
            let cur=ui_rows.get(&row).cloned().unwrap_or_default();
            let col=cur.iter().position(|n|n==&name).unwrap_or(0);
            let mut stem=None;
            let mut c=col;
            while c>0{ c-=1; if !needs(&cur[c]){ stem=Some(clean_stem(&cur[c])); break; } }
            if stem.is_none(){
                let mut r=row;
                while r>1{ r-=1;
                    let prev=ui_rows.get(&r).cloned().unwrap_or_default();
                    if prev.len()!=cur.len(){ break; }
                    if !needs(&prev[col]){ stem=Some(clean_stem(&prev[col])); break; } }
            }
            if let Some(s)=stem{ name=format!("{} {}",s,name); }
        }
        names.push(name);
    }
    names
}
pub const SPECIAL_LAYER_INDICES:&[(usize,&str)]=&[(28,"Root"),(29,"DEF"),(30,"MCH"),(31,"ORG")];
pub const DEFAULT_LAYER_MAP:&[(&str,&[&str])]=&[
 ("faces.super_face",&["primary","secondary"]),("limbs.arm",&["fk","tweak"]),
 ("limbs.front_paw",&["fk","tweak"]),("limbs.leg",&["fk","tweak"]),
 ("limbs.paw",&["fk","tweak"]),("limbs.rear_paw",&["fk","tweak"]),
 ("limbs.simple_tentacle",&["tweak"]),("limbs.super_finger",&["tweak"]),
 ("limbs.super_limb",&["fk","tweak"]),("spines.basic_spine",&["fk","tweak"])];
/// Row compaction: used rows renumbered from 1, root at len+3.
pub fn compact_ui_rows(rows:&[(String,i64)],root_name:&str)->BTreeMap<String,i64>{
    let used:BTreeSet<i64>=rows.iter().filter(|(n,r)|n!=root_name&&*r>0).map(|(_,r)|*r).collect();
    let mut row_map:BTreeMap<i64,i64>=BTreeMap::new();
    if let Some(&max)=used.iter().max(){
        for i in 1..=max{ if used.contains(&i){
            let v=row_map.len() as i64+1; row_map.insert(i,v); } } }
    rows.iter().map(|(n,r)|{
        let v=if n==root_name{ row_map.len() as i64+3 }
            else if *r>0{ row_map[r] } else { *r };
        (n.clone(),v)}).collect()
}
pub fn rig_is_child(rig_chain:&[String],parent:Option<&str>,strict:bool)->bool{
    let parent=match parent{None=>return true,Some(p)=>p};
    let start=if strict{1}else{0};
    rig_chain.iter().skip(start).any(|r|r==parent)
}
pub fn get_parent_rigs(chain:&[String])->Vec<String>{ chain.to_vec() }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct BoneNode{pub name:String,pub parent:Option<String>,pub use_connect:bool,
    pub children:Vec<String>}
pub fn connected_children_names(bones:&BTreeMap<String,BoneNode>,bone_name:&str)->Vec<String>{
    let mut names=vec![]; let mut cur=bone_name.to_string();
    loop{
        let bone=match bones.get(&cur){Some(b)=>b,None=>break};
        let connects:Vec<&String>=bone.children.iter()
            .filter(|c|bones.get(*c).map(|b|b.use_connect).unwrap_or(false)).collect();
        if connects.len()==1{ names.push(connects[0].clone()); cur=connects[0].clone(); }
        else{ break; }
    }
    names
}
pub fn has_connected_children(bones:&BTreeMap<String,BoneNode>,bone:&BoneNode)->bool{
    bone.children.iter().any(|c|bones.get(c).map(|b|b.use_connect).unwrap_or(false)) }
pub fn list_bone_names_depth_first_sorted(bones:&BTreeMap<String,BoneNode>)->Vec<String>{
    fn rec(bones:&BTreeMap<String,BoneNode>,name:&str,out:&mut Vec<String>){
        out.push(name.into());
        if let Some(b)=bones.get(name){
            let mut children=b.children.clone(); children.sort();
            for c in children{ rec(bones,&c,out); } }
    }
    let mut roots:Vec<String>=bones.values().filter(|b|b.parent.is_none())
        .map(|b|b.name.clone()).collect();
    roots.sort();
    let mut out=vec![]; for r in roots{ rec(bones,&r,&mut out); } out
}
pub fn format_property_value(prefix:&str,value:&str,is_tuple:bool,is_list:bool)->Vec<String>{
    // value is pre-repr'd items joined; wrapping handled by misc::wrap_list_to_lines upstream
    if is_tuple{ vec![format!("{}({})",prefix,value)] }
    else if is_list{ vec![format!("{}[{}]",prefix,value)] }
    else{ vec![format!("{}{}",prefix,value)] }
}
pub fn widget_identifier(name:&str,taken:&BTreeSet<String>)->String{
    let ident:String=name.chars().map(|c|if c.is_ascii_alphanumeric()||c=='_'{c}else{'_'}).collect();
    // collapse runs of _ like re.sub [^0-9a-zA-Z_]+ -> _
    let mut collapsed=String::new(); let mut prev_us=false;
    for c in ident.chars(){ if c=='_'{ if prev_us{continue;} prev_us=true; } else {prev_us=false;}
        collapsed.push(c); }
    if !taken.contains(&collapsed){ return collapsed; }
    for i in 1..{ let cand=format!("{}_{}",collapsed,i);
        if !taken.contains(&cand){ return cand; } }
    unreachable!()
}
pub const EXTRA_BONE_PROPS:&[(&str,&str)]=&[
 ("bbone_segments","1"),("bbone_mapping_mode","'STRAIGHT'"),
 ("bbone_easein","1"),("bbone_easeout","1"),("bbone_rollin","0"),("bbone_rollout","0"),
 ("bbone_curveinx","0"),("bbone_curveinz","0"),("bbone_curveoutx","0"),("bbone_curveoutz","0"),
 ("bbone_scalein","Vector((1, 1, 1))"),("bbone_scaleout","Vector((1, 1, 1))")];
pub const COLLECTION_ATTRS:&[(&str,&str)]=&[
 ("ui_row","0"),("ui_title","''"),("sel_set","False"),("color_set_id","0")];
#[derive(Debug,Clone,PartialEq)]
pub struct WriteMetarigOptions{pub layers:bool,pub func_name:String,pub groups:bool,pub widgets:bool}
impl Default for WriteMetarigOptions{ fn default()->Self{
    Self{layers:false,func_name:"create".into(),groups:false,widgets:false} } }
/// Section plan of write_metarig in emission order.
pub fn write_metarig_plan(opts:&WriteMetarigOptions,has_colors:bool,has_widgets:bool)->Vec<String>{
    let mut plan=vec!["imports".to_string()];
    if opts.widgets&&has_widgets{ plan.push("widget_functions".into()); }
    plan.push(format!("def {}(obj)",opts.func_name));
    plan.push("mode:EDIT".into());
    if opts.groups&&has_colors{ plan.push("rigify_colors".into()); }
    if opts.layers{ plan.push("bone_collections".into()); }
    plan.push("edit_bones:parents_first".into());
    plan.push("mode:OBJECT".into());
    plan.push("pose_bones:rigify_type+locks+params+custom_props+constraints".into());
    if opts.widgets&&has_widgets{ plan.push("custom_widgets".into()); }
    plan.push("mode:EDIT:select_all:bbone_xy_5pct".into());
    if !opts.layers{ plan.push("assign_active_collection".into()); }
    else{ plan.push("collections.active_index=0".into()); }
    plan.push("return bones".into());
    plan.push("main_guard".into());
    plan
}
/// Bones sorted parents-first by ancestor count.
pub fn bones_parents_first(depths:&[(String,usize)])->Vec<String>{
    let mut v=depths.to_vec(); v.sort_by_key(|e|e.1);
    v.into_iter().map(|e|e.0).collect() }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn rig(){
  assert_eq!(OUTDATED_TYPES.len(),20);
  let mut bones=vec![PoseBoneInfo{name:"a".into(),rigify_type:"pitchipoy.limbs.super_arm".into(),..Default::default()}];
  upgrade_metarig_types(&mut bones,false);
  assert_eq!(bones[0].rigify_type,"limbs.super_limb");
  assert_eq!(bones[0].limb_type.as_deref(),Some("arm"));
  let layers=vec![LegacyLayer{name:"FK".into(),row:1,..Default::default()},
    LegacyLayer{name:"(L)".into(),row:1,..Default::default()}];
  assert_eq!(resolve_layer_names(&layers)[1],"FK (L)");
  assert_eq!(widget_identifier("WGT-arm.L",&BTreeSet::new()),"WGT_arm_L");
 } }
