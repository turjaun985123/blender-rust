//! Bone collections: uid assignment/resolution/validation, ControlLayersOption.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/layers.py";
pub const ORIGINAL_LINES: u32 = 396;
pub const STATUS: &str = "written-partial: bpy BoneCollection/RNA/UI layout";
use std::collections::{BTreeMap,BTreeSet};
pub const ROOT_COLLECTION:&str="Root";
pub const DEF_COLLECTION:&str="DEF";
pub const ORG_COLLECTION:&str="ORG";
pub const MCH_COLLECTION:&str="MCH";
pub const SPECIAL_COLLECTIONS:&[&str]=&[ROOT_COLLECTION,DEF_COLLECTION,MCH_COLLECTION,ORG_COLLECTION];
pub const REFS_TOGGLE_SUFFIX:&str="_layers_extra";
pub const REFS_LIST_SUFFIX:&str="_coll_refs";
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct BoneCollection{pub name:String,pub rigify_uid:i64}
impl BoneCollection{ pub fn new(name:&str)->Self{Self{name:name.into(),rigify_uid:-1}} }
pub fn set_bone_layers(current:&mut Vec<String>,layers:&[String],combine:bool){
    if layers.is_empty(){return;}
    if !combine{ current.clear(); }
    for l in layers{ if !current.contains(l){current.push(l.clone());} }
}
pub fn union_layer_lists(lists:&[Option<Vec<String>>])->Vec<String>{
    let mut seen=BTreeSet::new(); let mut out=vec![];
    for lst in lists.iter().flatten(){ for c in lst{
        if seen.insert(c.clone()){out.push(c.clone());} } }
    out
}
pub fn find_used_collections(bone_collections:&[Vec<String>])->BTreeMap<String,String>{
    let mut map=BTreeMap::new();
    for colls in bone_collections{ for c in colls{ map.insert(c.clone(),c.clone()); } } map }
pub fn is_collection_ref_list_prop(prop_name:&str,all_refs:bool)->bool{
    prop_name.ends_with(REFS_LIST_SUFFIX)&&all_refs }
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct CollectionRef{pub uid:i64,pub name:String}
pub fn copy_ref_list(from:&[CollectionRef],mirror:bool)->Vec<CollectionRef>{
    from.iter().map(|r|CollectionRef{uid:r.uid,
        name:if mirror{mirror_fuzzy(&r.name)}else{r.name.clone()}}).collect() }
fn mirror_fuzzy(name:&str)->String{
    // minimal: .L<->.R / _l<->_r suffix swap (full logic in naming module)
    for (a,b) in [(".L",".R"),(".R",".L"),("_l","_r"),("_r","_l")]{
        if let Some(s)=name.strip_suffix(a){ return format!("{}{}",s,b); } }
    name.into()
}
pub fn adler32(data:&[u8])->u32{
    let (mut a,mut b)=(1u32,0u32);
    for &x in data{ a=(a+x as u32)%65521; b=(b+a)%65521; }
    (b<<16)|a
}
fn is_default_bones_name(name:&str)->bool{
    name=="Bones"||(name.starts_with("Bones.")&&name[6..].chars().all(|c|c.is_ascii_digit())&&name.len()>6) }
/// ensure_collection_uid with caller-supplied randomness for collisions/default names.
pub fn ensure_collection_uid(coll:&mut BoneCollection,used:&BTreeSet<i64>,
    random:&mut dyn FnMut()->i64)->i64{
    if coll.rigify_uid>=0{ return coll.rigify_uid; }
    let max_uid=0x7fffffffi64;
    let mut uid=if is_default_bones_name(&coll.name){ random().rem_euclid(max_uid+1) }
        else{ (adler32(coll.name.as_bytes()) as i64)&max_uid };
    let mut guard=0;
    while used.contains(&uid)&&guard<10000{ uid=random().rem_euclid(max_uid+1); guard+=1; }
    coll.rigify_uid=uid; uid
}
/// Resolve by exact name+uid, then uid (update name), then name (update uid).
pub fn resolve_collection_reference(colls:&mut [BoneCollection],reference:&mut CollectionRef,
    update:bool,raise_error:bool,random:&mut dyn FnMut()->i64)->Result<Option<String>,String>{
    if reference.uid<0{ return Ok(None); }
    let name=reference.name.clone();
    if let Some(c)=colls.iter().find(|c|c.name==name&&c.rigify_uid==reference.uid){
        return Ok(Some(c.name.clone())); }
    if let Some(c)=colls.iter().find(|c|c.rigify_uid==reference.uid){
        let found=c.name.clone();
        if update{ reference.name=found.clone(); }
        return Ok(Some(found)); }
    if let Some(idx)=colls.iter().position(|c|c.name==name){
        if update{ let used: BTreeSet<i64>=colls.iter().map(|c|c.rigify_uid).collect();
            let mut coll=colls[idx].clone();
            reference.uid=ensure_collection_uid(&mut coll,&used,random);
            colls[idx]=coll; }
        return Ok(Some(name)); }
    if raise_error{ return Err(format!("Broken bone collection reference: {} #{}",name,reference.uid)); }
    Ok(None)
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct RefEntry{pub bone:String,pub prop_name:String,pub reference:CollectionRef}
/// Validate refs + duplicate uids; returns warnings, mutates refs/uids like original.
pub fn validate_collection_references(colls:&mut Vec<BoneCollection>,entries:&mut [RefEntry],
    random:&mut dyn FnMut()->i64)->Vec<String>{
    let mut warnings=vec![];
    let mut refs_by_coll:BTreeMap<String,Vec<usize>>=BTreeMap::new();
    for i in 0..entries.len(){
        if !entries[i].prop_name.ends_with(REFS_LIST_SUFFIX){continue;}
        if entries[i].reference.name.is_empty()||entries[i].reference.uid<0{continue;}
        let mut reference=entries[i].reference.clone();
        match resolve_collection_reference(colls,&mut reference,true,false,random){
            Ok(Some(found))=>{ entries[i].reference=reference;
                refs_by_coll.entry(found).or_default().push(i); }
            _=>{ let stem=entries[i].prop_name[..entries[i].prop_name.len()-REFS_LIST_SUFFIX.len()]
                    .replace('_'," ");
                let stem=title_case(&stem);
                warnings.push(format!("Bone {} has a broken reference to {} collection '{}'",
                    entries[i].bone,stem,entries[i].reference.name)); }
        }
    }
    let mut known:BTreeMap<i64,String>=BTreeMap::new();
    for ci in 0..colls.len(){
        let uid=colls[ci].rigify_uid;
        if uid<0{continue;}
        if let Some(prev)=known.get(&uid).cloned(){
            warnings.push(format!("Collection {} has the same uid {} as {}",colls[ci].name,uid,prev));
            colls[ci].rigify_uid=-1;
            let used:BTreeSet<i64>=colls.iter().map(|c|c.rigify_uid).collect();
            let mut coll=colls[ci].clone();
            let new_uid=ensure_collection_uid(&mut coll,&used,random);
            colls[ci]=coll;
            if let Some(idxs)=refs_by_coll.get(&colls[ci].name).cloned(){
                for i in idxs{ entries[i].reference.uid=new_uid; } }
            known.insert(new_uid,colls[ci].name.clone());
        } else { known.insert(uid,colls[ci].name.clone()); }
    }
    warnings
}
fn title_case(s:&str)->String{ s.split(' ').map(|w|{
    let mut c=w.chars(); match c.next(){Some(f)=>f.to_uppercase().collect::<String>()+c.as_str(),None=>String::new()}
}).collect::<Vec<_>>().join(" ") }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ControlLayersOption{pub name:String,pub toggle_name:String,pub toggle_default:bool,
    pub description:String,pub toggle_option:String,pub refs_option:String}
impl ControlLayersOption{
    pub fn new(name:&str,toggle_name:Option<&str>,toggle_default:bool,description:&str)->Self{
        Self{name:name.into(),
            toggle_name:toggle_name.map(|s|s.into())
                .unwrap_or_else(||format!("Assign {} Collections",title_case(name))),
            toggle_default,description:description.into(),
            toggle_option:format!("{}{}",name,REFS_TOGGLE_SUFFIX),
            refs_option:format!("{}{}",name,REFS_LIST_SUFFIX)} }
    pub fn fk()->Self{Self::new("fk",None,true,"Layers for the FK controls to be on")}
    pub fn tweak()->Self{Self::new("tweak",None,true,"Layers for the tweak controls to be on")}
    pub fn extra_ik()->Self{Self::new("extra_ik",Some("Extra IK Layers"),false,"Layers for the optional IK controls to be on")}
    pub fn face_primary()->Self{Self::new("primary",None,true,"Layers for the primary controls to be on")}
    pub fn face_secondary()->Self{Self::new("secondary",None,true,"Layers for the secondary controls to be on")}
    pub fn skin_primary()->Self{Self::new("skin_primary",Some("Primary Control Layers"),false,"Layers for the primary controls to be on")}
    pub fn skin_secondary()->Self{Self::new("skin_secondary",Some("Secondary Control Layers"),false,"Layers for the secondary controls to be on")}
    pub fn all_presets()->Vec<Self>{vec![Self::fk(),Self::tweak(),Self::extra_ik(),
        Self::face_primary(),Self::face_secondary(),Self::skin_primary(),Self::skin_secondary()]}
    /// get(): None if toggle off; resolved names (may be empty -> caller warns).
    pub fn get(&self,toggle:bool,resolved:&[Option<String>])->Option<Vec<String>>{
        if !toggle{return None;}
        Some(resolved.iter().flatten().cloned().collect()) }
    pub fn set_plan(&self,layers:Option<&[String]>)->(bool,Vec<String>){
        (layers.is_some(),layers.map(|l|l.to_vec()).unwrap_or_default()) }
    pub fn parameters(&self)->Vec<(String,String,String)>{
        vec![(self.toggle_option.clone(),"BoolProperty".into(),self.toggle_name.clone()),
             (self.refs_option.clone(),"CollectionProperty<RigifyBoneCollectionReference>".into(),self.description.clone())] }
    pub fn ui_plan(&self,active:bool,ref_count:usize)->Vec<String>{
        let mut ops=vec![format!("box:prop {}",self.toggle_option),
            format!("copy_parameter_button:{} mirror_bone=True",self.refs_option)];
        if !active{return ops;}
        ops.push("operator:pose.rigify_collection_ref_add icon=ADD".into());
        if ref_count>0{ for i in 0..ref_count{
            ops.push(format!("row:ref[{}].name alert_if_broken",i));
            ops.push(format!("operator:pose.rigify_collection_ref_remove index={} icon=REMOVE",i)); } }
        else{ ops.push("label:Use the plus button to add list entries icon=STATUS_INFO".into()); }
        ops }
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn layers(){
  assert_eq!(union_layer_lists(&[Some(vec!["A".into()]),None,Some(vec!["A".into(),"B".into()])]),vec!["A","B"]);
  let mut c=BoneCollection::new("FK");
  let uid=ensure_collection_uid(&mut c,&BTreeSet::new(),&mut || 42);
  assert_eq!(uid,(adler32(b"FK") as i64)&0x7fffffff);
  assert_eq!(ControlLayersOption::all_presets().len(),7);
  assert_eq!(ControlLayersOption::extra_ik().toggle_option,"extra_ik_layers_extra");
 } }
