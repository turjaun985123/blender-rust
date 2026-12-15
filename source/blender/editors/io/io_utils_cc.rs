//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_utils.cc";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: RNA property access and WM dialog/file-select calls replaced by stand-in inputs";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InvokeResult{FileSelect,Dialog{width:u32},RunningModal}
/// filesel_drop_import_invoke: dialog (350px, titled) if a path was supplied,
/// otherwise open the file selector.
pub fn filesel_drop_import_invoke(filepath_set:bool,directory_set:bool,
 paths:&[String],filepath:&str)->(InvokeResult,String){
 if filepath_set||directory_set{
  let title=if directory_set&&paths.len()==1{paths[0].clone()}
   else if directory_set{format!("Import {} files",paths.len())}
   else{filepath.to_string()};
  (InvokeResult::Dialog{width:350},title)}
 else{(InvokeResult::FileSelect,String::new())}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SpaceKind{View3d,OutlinerViewLayer,OutlinerOther,Other}
/// poll_file_object_drop: window region of a 3D view, or view-layer outliner.
pub fn poll_file_object_drop(space:SpaceKind,is_window_region:bool)->bool{
 if !is_window_region{return false;}
 matches!(space,SpaceKind::View3d|SpaceKind::OutlinerViewLayer)}
fn normalize(path:&str)->String{
 let mut out:Vec<&str>=Vec::new();
 for part in path.split('/'){match part{""|"." if !out.is_empty()=>{},
  ".."=>{out.pop();},p=>out.push(p)}}
 let prefix=if path.starts_with('/') {"/"}else{""};
 format!("{prefix}{}",out.join("/"))}
fn join(dir:&str,name:&str)->String{
 if dir.is_empty(){name.to_string()}
 else{format!("{}/{}",dir.trim_end_matches('/'),name.trim_start_matches('/'))}}
fn append_unique(v:&mut Vec<String>,s:String){if !v.contains(&s){v.push(s);}}
/// paths_from_operator_properties: directory+files first, filepath fallback,
/// duplicates removed, `//` relative prefix applied when requested.
pub fn paths_from_operator_properties(directory:Option<&str>,files:&[&str],
 filepath:Option<&str>,relative_path:bool)->Vec<String>{
 let mut paths=Vec::new();
 if let Some(dir)=directory{
  let dir=if relative_path&&!dir.starts_with("//"){format!("//{dir}")}else{dir.to_string()};
  for f in files{append_unique(&mut paths,normalize(&join(&dir,f)));}}
 if let Some(fp)=filepath{
  let fp=if relative_path&&!fp.starts_with("//"){format!("//{fp}")}else{fp.to_string()};
  append_unique(&mut paths,fp);}
 paths}
/// paths_to_operator_properties: split first path's directory, store the rest
/// relative to it (upstream asserts the `//` relative form).
pub fn paths_to_operator_properties(paths:&[String])->(String,Vec<String>){
 if paths.is_empty(){return (String::new(),Vec::new());}
 let first=&paths[0];
 let dir=match first.rfind('/'){Some(i)=>first[..=i].to_string(),None=>String::new()};
 let names=paths.iter().map(|p|{
  p.strip_prefix(&dir).unwrap_or(p).trim_start_matches('/').to_string()}).collect();
 (dir,names)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn paths(){let v=paths_from_operator_properties(Some("/tmp"),&["a.obj","a.obj"],
   Some("/tmp/a.obj"),false);
  assert_eq!(v,vec!["/tmp/a.obj".to_string()]);
  let (d,n)=paths_to_operator_properties(&["/x/y/a.obj".into(),"/x/y/b.obj".into()]);
  assert_eq!(d,"/x/y/");assert_eq!(n,vec!["a.obj","b.obj"]);
  assert!(!poll_file_object_drop(SpaceKind::View3d,false));
  assert!(poll_file_object_drop(SpaceKind::OutlinerViewLayer,true));}}
