//! Drop-to-import: file-handler matching and operator dispatch.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_drop_import_file.cc";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: WM drag/drop-box registration, RNA property writing, menu popup";

pub const OPFLAG_INTERNAL:u32=1<<0;
#[derive(Clone,Debug)] pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub flag:u32,pub props:&'static [(&'static str,&'static str,&'static str)]}
pub fn drop_import_operator()->OperatorDef{OperatorDef{
 idname:"WM_OT_drop_import_file",name:"Drop to Import File",
 description:"Operator that allows file handlers to receive file drops",
 flag:OPFLAG_INTERNAL,
 props:&[("directory","Directory","Directory of the file"),
         ("files","Files","OperatorFileListElement collection")]}}
#[derive(Clone,Debug)] pub struct FileHandler{pub label:String,pub extensions:Vec<String>,
 pub import_operator:String,pub operator_name:String,
 pub has_filepath:bool,pub has_directory:bool,pub has_files:bool}
impl FileHandler{
 pub fn supports(&self,path:&str)->bool{
  let lower=path.to_lowercase();
  self.extensions.iter().any(|e|lower.ends_with(&e.to_lowercase()))}
 pub fn supported_paths<'a>(&self,paths:&'a [String])->Vec<&'a String>{
  paths.iter().filter(|p|self.supports(p)).collect()}}
pub fn drop_import_file_poll_file_handlers<'a>(
 handlers:&'a [FileHandler],paths:&[String],_check_all:bool)->Vec<&'a FileHandler>{
 handlers.iter().filter(|h|!h.supported_paths(paths).is_empty()).collect()}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ImportProps{pub filepath:Option<String>,
 pub directory:Option<String>,pub files:Vec<String>}
pub fn file_handler_import_operator_write_ptr(
 handler:&FileHandler,paths:&[String])->Result<ImportProps,String>{
 let supported=handler.supported_paths(paths);
 if supported.is_empty(){return Err("No supported paths".into());}
 let mut props=ImportProps::default();
 if handler.has_filepath{props.filepath=Some(supported[0].clone());}
 if handler.has_directory{
  let first=supported[0];
  props.directory=Some(match first.rfind('/'){
   Some(i)=>first[..=i].to_string(),None=>String::new()});}
 if handler.has_files{
  let dir_len=props.directory.as_ref().map(|d|d.len()).unwrap_or(0);
  props.files=supported.iter().map(|p|{
   let name=&p[dir_len.min(p.len())..];
   // Upstream strips a leading "./" via file + 2.
   name.strip_prefix("./").unwrap_or(name).to_string()}).collect();}
 if !handler.has_filepath&&!handler.has_directory&&!handler.has_files{
  return Err(format!("File handler '{}' import operator has no filepath properties.",handler.label));}
 if handler.has_directory&&!handler.has_files{
  return Err(format!("The '{}' file handler import operator ('{}') is missing the 'files' operator property.",
   handler.label,handler.import_operator));}
 if !handler.has_directory&&handler.has_files{
  return Err(format!("The '{}' file handler import operator ('{}') is missing the 'directory' operator property.",
   handler.label,handler.import_operator));}
 Ok(props)}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum DropOutcome{
 InvokeSingle(String),PickFromMenu(Vec<String>),Cancelled}
pub fn wm_drop_import_file_exec(handlers:&[FileHandler],paths:&[String])->DropOutcome{
 let matched=drop_import_file_poll_file_handlers(handlers,paths,true);
 match matched.len(){0=>DropOutcome::Cancelled,
  1=>DropOutcome::InvokeSingle(matched[0].import_operator.clone()),
  _=>DropOutcome::PickFromMenu(matched.iter().map(|h|h.import_operator.clone()).collect())}}
pub fn wm_drop_import_file_invoke(handlers:&[FileHandler],paths:&[String])->DropOutcome{
 wm_drop_import_file_exec(handlers,paths)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum DragType{Path,Other}
pub fn drop_import_file_poll(drag:DragType,handlers:&[FileHandler],paths:&[String])->bool{
 drag==DragType::Path&&!drop_import_file_poll_file_handlers(handlers,paths,true).is_empty()}
pub fn drop_import_file_tooltip(handlers:&[FileHandler],paths:&[String])->String{
 let matched=drop_import_file_poll_file_handlers(handlers,paths,true);
 if matched.len()==1{matched[0].operator_name.clone()}
 else{"Multiple file handlers can be used, drop to pick which to use".to_string()}}
#[derive(Clone,Debug)] pub struct DropBox{pub map:&'static str,pub operator:&'static str}
pub fn ed_dropbox_drop_import_file()->DropBox{
 DropBox{map:"Window",operator:"WM_OT_drop_import_file"}}
pub fn paths_to_operator_properties(paths:&[String])->ImportProps{
 let mut props=ImportProps::default();
 if let Some(first)=paths.first(){
  if let Some(i)=first.rfind('/'){props.directory=Some(first[..=i].to_string());}}
 let dir_len=props.directory.as_ref().map(|d|d.len()).unwrap_or(0);
 props.files=paths.iter().map(|p|p[dir_len.min(p.len())..].to_string()).collect();
 props}
#[cfg(test)] mod tests{use super::*;
 fn handler(ext:&str,op:&str)->FileHandler{FileHandler{label:op.into(),
  extensions:vec![ext.into()],import_operator:op.into(),operator_name:op.into(),
  has_filepath:true,has_directory:true,has_files:true}}
 #[test] fn single_match_invokes(){let h=vec![handler(".abc","WM_OT_alembic_import")];
  let paths=vec!["/tmp/a.abc".to_string()];
  assert_eq!(wm_drop_import_file_exec(&h,&paths),
   DropOutcome::InvokeSingle("WM_OT_alembic_import".into()));
  assert!(drop_import_file_poll(DragType::Path,&h,&paths));
  assert!(!drop_import_file_poll(DragType::Other,&h,&paths));}
 #[test] fn props_written(){let h=handler(".fbx","WM_OT_fbx_import");
  let paths=vec!["/tmp/a.fbx".to_string(),"/tmp/b.fbx".into(),"/tmp/c.txt".into()];
  let p=file_handler_import_operator_write_ptr(&h,&paths).unwrap();
  assert_eq!(p.directory.as_deref(),Some("/tmp/"));assert_eq!(p.files,vec!["a.fbx","b.fbx"]);}
 #[test] fn missing_files_prop_errors(){let mut h=handler(".abc","op");h.has_files=false;
  assert!(file_handler_import_operator_write_ptr(&h,&["/a.abc".into()]).is_err());}
 #[test] fn tooltip_multi(){let h=vec![handler(".abc","A"),handler(".abc","B")];
  assert!(drop_import_file_tooltip(&h,&["/a.abc".into()]).starts_with("Multiple"));}}
