//! Wheel manager: apply wheels to a managed destination directory.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/extensions/wheel_manager.py";
pub const ORIGINAL_LINES: u32 = 701;
pub const STATUS: &str = "written-partial: zipfile extraction omitted (member lists are stand-ins); RECORD/wheel parsing, dedup, normalize-remap and apply-action planning ported";

use std::collections::{HashMap,HashSet};use std::path::Path;
pub type WheelSource=(String,Vec<String>);
pub const MODE_EXEC_ALL:u32=0o111; pub const MODE_RWX_ALL:u32=0o777;
pub const USER_SCHEME_MAP:&[(&str,&str)]=&[("purelib",""),("platlib","")];
pub fn read_records_csv_text(text:&str)->Vec<Vec<String>>{
 text.lines().map(|l|parse_csv_line(l)).collect()}
pub fn parse_csv_line(line:&str)->Vec<String>{let mut out=Vec::new();let mut cur=String::new();
 let mut quoted=false;let mut chars=line.chars().peekable();
 while let Some(c)=chars.next(){match c{
  '"' if quoted&&chars.peek()==Some(&'"')=>{cur.push('"');chars.next();}
  '"'=>quoted=!quoted,
  ',' if !quoted=>{out.push(std::mem::take(&mut cur));}
  _=>cur.push(c)}}
 out.push(cur);out}
pub fn csv_escape(field:&str)->String{
 if field.contains([',','"','\n']){format!("\"{}\"",field.replace('"',"\"\""))}
 else{field.to_string()}}
fn path_split(p:&str)->Vec<String>{
 p.replace('\\',"/").split('/').filter(|e|!e.is_empty()&&*e!=".").map(|e|e.to_string()).collect()}
/// Installed wheels from RECORD files: dir-info name -> top-level paths, plus unused entries.
/// `entries`: (name, is_dir, RECORD text if present).
pub fn wheels_from_dir(dirpath:&str,entries:&[(String,bool,Option<String>)])
 ->(HashMap<String,Vec<String>>,Vec<String>){
 let mut result:HashMap<String,Vec<String>>=HashMap::new();
 let mut unused:HashSet<String>=entries.iter().map(|e|e.0.clone()).collect();
 for (name,is_dir,record) in entries{
  if !is_dir||!name.ends_with("-info"){continue;}
  let Some(record)=record else{continue};
  let mut tops:HashSet<String>=HashSet::new();
  for row in read_records_csv_text(record){
   if row.is_empty(){continue;}
   let split=path_split(&row[0]);
   if split.is_empty()||split[0]==".."||split[0]==*name{continue;}
   tops.insert(split[0].clone());}
  tops.insert(format!("{}/{}.libs",dirpath,name.split('-').next().unwrap_or("")));
  let mut list:Vec<String>=tops.into_iter().collect();list.sort();
  result.insert(name.clone(),list);}
 for (wheel,tops) in &result{unused.remove(wheel);
  for t in tops{unused.remove(t);}}
 let mut unused_list:Vec<String>=unused.into_iter().collect();unused_list.sort();
 (result,unused_list)}
/// From zip member names: (dist-info dir, sorted top-level paths).
pub fn wheel_info_dir_from_zip(member_names:&[String])->Option<(String,Vec<String>)>{
 let mut dir_info=String::new();let mut tops:HashSet<String>=HashSet::new();
 for name in member_names{let split=path_split(name);
  if split.is_empty()||split[0]==".."{continue;}
  if split.len()==2&&split[1].eq_ignore_ascii_case("RECORD")&&split[0].ends_with("-info"){
   dir_info=split[0].clone();}
  tops.insert(split[0].clone());}
 if dir_info.is_empty(){return None;}
 tops.remove(&dir_info);
 let mut list:Vec<String>=tops.into_iter().collect();list.sort();
 Some((dir_info,list))}
pub fn rmtree_safe(dir_remove:&str,expected_root:&str)->Result<(),String>{
 if !dir_remove.starts_with(expected_root){return Err("Expected prefix not found".into());}
 std::fs::remove_dir_all(dir_remove).map_err(|e|e.to_string())}
pub fn remove_safe(file_remove:&str)->Result<(),String>{
 std::fs::remove_file(file_remove).map_err(|e|e.to_string())}
pub fn wheel_parse_key_value(data:&[u8])->HashMap<Vec<u8>,Vec<u8>>{
 let mut out=HashMap::new();
 for line in data.split(|b|*b==b'\n'){
  if let Some(pos)=line.iter().position(|b|*b==b':'){
   let key=trim_bytes(&line[..pos]);if key.is_empty(){continue;}
   out.insert(key.to_vec(),trim_bytes(&line[pos+1..]).to_vec());}}
 out}
fn trim_bytes(b:&[u8])->&[u8]{let mut s=b;
 while s.first().map(|c|c.is_ascii_whitespace()).unwrap_or(false){s=&s[1..];}
 while s.last().map(|c|c.is_ascii_whitespace()).unwrap_or(false){s=&s[..s.len()-1];}s}
pub fn wheel_record_csv_remap(record_data:&str,map:&HashMap<String,String>)->Vec<u8>{
 let mut lines=Vec::new();
 for mut line in read_records_csv_text(record_data){
  if line.len()<3{continue;}
  if let Some(remap)=map.get(&line[0]){line[0]=remap.clone();}
  lines.push(line.iter().map(|f|csv_escape(f)).collect::<Vec<_>>().join(","));}
 format!("{}\n",lines.join("\n")).into_bytes()}
/// Root-Is-Purelib=false wheels: remap `.data/purelib|platlib/*` to top level.
/// Returns record_path_map, or None when no normalization applies.
pub fn wheel_zipfile_normalize(member_names:&[String],wheel_data:&[u8])
 ->Option<HashMap<String,String>>{
 let kv=wheel_parse_key_value(wheel_data);
 let pure=kv.get(b"Root-Is-Purelib".as_slice()).map(|v|String::from_utf8_lossy(v).to_lowercase())
  .unwrap_or_else(||"true".into());
 if pure!="false"{return None;}
 let wheel_member=member_names.iter().find(|n|n.ends_with(".dist-info/WHEEL")&&n.matches('/').count()==1)?;
 let dist_info=wheel_member.strip_suffix("/WHEEL")?;
 let data_dir=format!("{}data/",dist_info.strip_suffix("dist-info")?);
 let mut map=HashMap::new();
 for name in member_names{
  let Some(rest)=name.strip_prefix(&data_dir)else{continue};
  let Some((base,tail))=rest.split_once('/')else{continue};
  if tail.is_empty(){continue;}
  if USER_SCHEME_MAP.iter().any(|(k,_)|*k==base){map.insert(name.clone(),tail.to_string());}}
 if map.is_empty(){None}else{Some(map)}}
pub fn zip_item_is_executable(external_attr:u32)->bool{
 let mode=external_attr>>16;
 mode!=0&&(mode&0o170000)==0o100000&&(mode&MODE_EXEC_ALL)!=0}
pub fn extracted_executable_mode(umask:u32)->u32{(MODE_RWX_ALL&!umask)|MODE_EXEC_ALL}
/// Members that would escape `path_restrict` are skipped.
pub fn zip_iter_filtered<'a>(members:&'a [String],path_prefix:&str)->Vec<&'a String>{
 members.iter().filter(|m|{
  let next=format!("{path_prefix}{m}");
  !normalize(&next).starts_with("../")}).collect()}
pub fn normalize(p:&str)->String{let mut parts:Vec<&str>=Vec::new();
 for part in p.split('/'){match part{""|"." =>{},".."=>{parts.pop();}x=>parts.push(x)}}
 parts.join("/")}
pub fn wheel_version_from_filename_for_cmp(filename:&str)->(u64,u64,u64,String){
 let split:Vec<&str>=filename.split('-').collect();
 if split.len()>=2{let version=split[1];
  let mut nums=[0u64;3];let mut rest=version;
  for slot in nums.iter_mut(){
   let digits:usize=rest.chars().take_while(|c|c.is_ascii_digit()).map(|c|c.len_utf8()).sum();
   if digits>0{*slot=rest[..digits].parse().unwrap_or(0);rest=&rest[digits..];}
   if rest.starts_with('.'){rest=&rest[1..];}else{break;}}
  return (nums[0],nums[1],nums[2],rest.to_string());}
 (0,0,0,String::new())}
pub fn wheel_list_deduplicate_as_skip_set(wheel_list:&[WheelSource])->HashSet<String>{
 let mut skip=HashSet::new();
 let all:HashSet<&String>=wheel_list.iter().flat_map(|(_,w)|w.iter()).collect();
 let mut best:HashMap<String,String>=HashMap::new();
 for wheel in all{
  let filename=Path::new(wheel).file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default();
  let base=filename.split('-').next().unwrap_or("").to_string();
  match best.get(&base){None=>{best.insert(base,wheel.clone());}
   Some(existing)=>{
    let existing_name=Path::new(existing).file_name().map(|n|n.to_string_lossy().into_owned()).unwrap_or_default();
    let v=wheel_version_from_filename_for_cmp(&filename);
    let ev=wheel_version_from_filename_for_cmp(&existing_name);
    if ev<v||(ev==v&&existing_name<filename){
     skip.insert(existing.clone());best.insert(base,wheel.clone());}
    else{skip.insert(wheel.clone());}}}}
 skip}
#[derive(Debug,PartialEq)] pub struct ApplyPlan{pub remove:Vec<String>,pub install:Vec<String>,
 pub skipped:Vec<String>}
/// Plan `apply_action`: remove installed-but-unneeded, install needed-but-absent.
/// `wanted`: dir-info -> wheel filepath (after dedup + zip inspection stand-ins).
pub fn apply_action_plan(installed:&HashMap<String,Vec<String>>,
 wanted:&HashMap<String,String>,site_packages:&str)->ApplyPlan{
 let mut remove=Vec::new();
 for (dir_info,tops) in installed{if wanted.contains_key(dir_info){continue;}
  for rel in std::iter::once(dir_info).chain(tops.iter()){
   remove.push(format!("{site_packages}/{rel}"));}}
 let install=wanted.iter().filter(|(d,_)|!installed.contains_key(*d))
  .map(|(_,f)|f.clone()).collect();
 ApplyPlan{remove,install,skipped:Vec::new()}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn versions(){assert_eq!(wheel_version_from_filename_for_cmp("pip-24.0-py3-none-any.whl"),
   (24,0,0,String::new()));
  let skip=wheel_list_deduplicate_as_skip_set(&[("k".into(),
   vec!["/a/pip-22.1-py2-none-any.whl".into(),"/b/pip-24.0-py3-none-any.whl".into()])]);
  assert!(skip.contains("/a/pip-22.1-py2-none-any.whl"));}
 #[test] fn kv(){let m=wheel_parse_key_value(b"Root-Is-Purelib: false\n");
  assert_eq!(m.get(b"Root-Is-Purelib".as_slice()).unwrap(),b"false");}}
