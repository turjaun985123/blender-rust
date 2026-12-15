//! Freedesktop registration (desktop file, mime, icon, thumbnailer, bin links).
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/platform/freedesktop.py";
pub const ORIGINAL_LINES: u32 = 598;
pub const STATUS: &str = "written-partial: bpy portable/binary-path queries and pkexec escalation omitted (stand-in config); handlers, paths, templates, rollback and CLI table ported";

use std::path::{Path,PathBuf};
pub const ALL_EXPORTS:&[&str]=&["register","unregister"];
pub const BLENDER_DESKTOP:&str="blender.desktop";
pub const BLENDER_FILENAME:&str="blender";
pub const BLENDER_THUMBNAILER_FILENAME:&str="blender-thumbnailer";
pub const BLENDER_MIME:&str="application/x-blender";
pub const SYSTEM_PREFIX:&str="/usr/local";
pub const REGISTER_ACTIONS:&[(&str,bool,bool)]=&[
 ("register",true,false),("unregister",false,false),
 ("register-allusers",true,true),("unregister-allusers",false,true)];
pub const HANDLER_ORDER:&[&str]=&["handle_bin","handle_icon","handle_desktop_file",
 "handle_mime_association_xml","handle_mime_association_default (user only)",
 "handle_thumbnailer (all-users only)"];
#[derive(Clone,Debug)] pub struct Config{pub home_dir:String,pub xdg_data_home:String,
 pub blender_bin:String,pub blender_dir:String,pub xdg_mime_prog:String,
 pub blender_env:bool,pub portable:bool,pub snap:bool,pub verbose:bool,
 pub path_env:String,pub has_bwrap:bool}
impl Config{
 pub fn homedir_local_bin(&self)->String{format!("{}/.local/bin",self.home_dir)}
 pub fn base_dir(&self,all_users:bool)->String{
  if all_users{format!("{SYSTEM_PREFIX}/share")}else{self.xdg_data_home.clone()}}}
pub fn filepath_repr(cfg:&Config,filepath:&str)->String{
 if let Some(rest)=filepath.strip_prefix(&cfg.home_dir){format!("~{rest}")}
 else{filepath.to_string()}}
pub fn system_path_contains(cfg:&Config,dirpath:&str)->bool{
 let target=normalize(dirpath);
 cfg.path_env.split(':').any(|p|normalize(p)==target)}
pub fn normalize(p:&str)->String{let absolute=p.starts_with('/');
 let mut parts:Vec<&str>=Vec::new();
 for part in p.split('/'){match part{""|"." =>{},".."=>{parts.pop();}x=>parts.push(x)}}
 format!("{}{}",if absolute{"/"}else{""},parts.join("/"))}
pub fn filepath_ensure_removed(path:&Path)->bool{
 if path.symlink_metadata().is_ok(){let _=std::fs::remove_file(path);true}else{false}}
fn ensure_dir(p:&str){let _=std::fs::create_dir_all(p);}
pub fn handle_bin(cfg:&Config,do_register:bool,all_users:bool)->Option<String>{
 let dirpath_dst=if all_users{format!("{SYSTEM_PREFIX}/bin")}else{cfg.homedir_local_bin()};
 if do_register{
  if !all_users&&!system_path_contains(cfg,&dirpath_dst){
   // Not an error: PATH lacks ~/.local/bin, skip links.
   return None;}
  ensure_dir(&dirpath_dst);}
 let mut files=vec![(cfg.blender_bin.clone(),BLENDER_FILENAME.to_string(),false)];
 let thumb_src=format!("{}/{}",cfg.blender_dir,BLENDER_THUMBNAILER_FILENAME);
 if Path::new(&thumb_src).exists(){
  files.push((thumb_src,BLENDER_THUMBNAILER_FILENAME.into(),true));}
 for (src,name,full_copy) in files{
  let dst=Path::new(&dirpath_dst).join(&name);
  filepath_ensure_removed(&dst);
  if !do_register{continue;}
  if full_copy{
   if std::fs::copy(&src,&dst).is_ok(){
    #[cfg(unix)]{use std::os::unix::fs::PermissionsExt;
     let _=std::fs::set_permissions(&dst,std::fs::Permissions::from_mode(0o755));}}}
  else{
   #[cfg(unix)]{let _=std::os::unix::fs::symlink(&src,&dst);}
   #[cfg(not(unix))]{let _=std::fs::copy(&src,&dst);}}}
 None}
pub fn desktop_file_content(data:&str,blender_bin:&str)->String{
 data.replace("\nExec=blender %f\n",&format!("\nExec={blender_bin} %f\n"))}
pub fn handle_desktop_file(cfg:&Config,do_register:bool,all_users:bool)->Option<String>{
 let dirpath_dst=format!("{}/applications",cfg.base_dir(all_users));
 let src=format!("{}/{}",cfg.blender_dir,BLENDER_DESKTOP);
 let dst=Path::new(&dirpath_dst).join(BLENDER_DESKTOP);
 filepath_ensure_removed(&dst);
 if !do_register{return None;}
 let Ok(data)=std::fs::read_to_string(&src)else{
  return Some(format!("Error: desktop file not found: {src}"));};
 ensure_dir(&dirpath_dst);
 let _=std::fs::write(&dst,desktop_file_content(&data,&cfg.blender_bin));None}
pub fn thumbnailer_content(command:&str)->String{
 format!("[Thumbnailer Entry]\nTryExec={command}\nExec={command} %i %o\nMimeType={BLENDER_MIME};\n")}
pub fn handle_thumbnailer(cfg:&Config,do_register:bool,all_users:bool)->Option<String>{
 let dirpath_dst=format!("{}/thumbnailers",cfg.base_dir(all_users));
 let dst=Path::new(&dirpath_dst).join("blender.thumbnailer");
 filepath_ensure_removed(&dst);
 if !do_register{return None;}
 let thumb_bin=format!("{}/{}",cfg.blender_dir,BLENDER_THUMBNAILER_FILENAME);
 if !Path::new(&thumb_bin).exists(){return None;} // not portable, not an error
 ensure_dir(&dirpath_dst);
 let command=if cfg.has_bwrap{BLENDER_THUMBNAILER_FILENAME.to_string()}else{thumb_bin};
 let _=std::fs::write(&dst,thumbnailer_content(&command));None}
pub fn mime_xml_content()->String{
 format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n  <mime-type type=\"{BLENDER_MIME}\">\n    <comment>Blender scene</comment>\n    <glob pattern=\"*.blend\"/>\n  </mime-type>\n</mime-info>\n")}
pub fn xdg_mime_command(cfg:&Config,action:&str,all_users:bool,target:&str)->Vec<String>{
 vec![cfg.xdg_mime_prog.clone(),action.into(),"--mode".into(),
  if all_users{"system".into()}else{"user".into()},target.into()]}
/// Returns the xdg-mime command to run (execution is the stand-in boundary).
pub fn handle_mime_association_xml(cfg:&Config,do_register:bool,all_users:bool)
 ->(Option<String>,Option<Vec<String>>){
 let base=cfg.base_dir(all_users);
 ensure_dir(&format!("{base}/mime/application"));
 ensure_dir(&format!("{base}/mime/packages"));
 let package_dst=format!("{base}/mime/application/x-blender.xml");
 if !do_register{
  if !Path::new(&package_dst).exists(){return (None,None);}
  return (None,Some(xdg_mime_command(cfg,"uninstall",all_users,&package_dst)));}
 (None,Some(xdg_mime_command(cfg,"install",all_users,"x-blender.xml")))}
pub fn handle_mime_association_default(cfg:&Config,do_register:bool,_all_users:bool)
 ->Option<Vec<String>>{
 if !do_register{return None;} // no way to reverse
 Some(vec![cfg.xdg_mime_prog.clone(),"default".into(),BLENDER_DESKTOP.into(),BLENDER_MIME.into()])}
pub fn handle_icon(cfg:&Config,do_register:bool,all_users:bool)->Option<String>{
 let dirpath_dst=format!("{}/icons/hicolor/scalable/apps",cfg.base_dir(all_users));
 let src=format!("{}/blender.svg",cfg.blender_dir);
 let dst=Path::new(&dirpath_dst).join("blender.svg");
 filepath_ensure_removed(&dst);
 if !do_register{return None;}
 if !Path::new(&src).exists(){return None;} // not an error
 ensure_dir(&dirpath_dst);
 if let Ok(data)=std::fs::read(&src){let _=std::fs::write(&dst,data);}
 None}
pub fn main_run_as_root_command(cfg:&Config,do_register:bool,python_exe:&str,
 python_args:&[String],script_file:&str)->Result<Vec<String>,String>{
 if !Path::new(SYSTEM_PREFIX).exists(){
  return Err(format!("Error: system path does not exist {SYSTEM_PREFIX:?}"));}
 let mut args:Vec<String>=python_args.to_vec();
 if !args.iter().any(|a|a=="-s"){args.push("-s".into());}
 let mut cmd=vec!["pkexec".to_string(),python_exe.to_string()];
 cmd.extend(args);cmd.push(script_file.into());cmd.push(cfg.blender_bin.clone());
 cmd.push(format!("--action={}",if do_register{"register-allusers"}else{"unregister-allusers"}));
 Ok(cmd)}
pub fn call_handle_checked<F:FnOnce()->Option<String>>(f:F)->Option<String>{f()}
pub fn register_impl(cfg:&Config,do_register:bool,all_users:bool)->Option<String>{
 if cfg.blender_env{
  if !cfg.portable{
   return Some("System Installation, registration is handled by the package manager".into());}
  if cfg.snap{
   return Some("Snap Package Installation, registration is handled by the package manager".into());}}
 if cfg.xdg_mime_prog.is_empty(){
  return Some("Could not find \"xdg-mime\", unable to associate mime-types".into());}
 type Handler=fn(&Config,bool,bool)->Option<String>;
 let mut handlers:Vec<Handler>=vec![handle_bin,handle_icon,handle_desktop_file,
  |c,d,a|handle_mime_association_xml(c,d,a).0];
 if !all_users{handlers.push(|c,d,a|{let _=handle_mime_association_default(c,d,a);None});}
 if all_users{handlers.push(handle_thumbnailer);}
 let mut error=None;let mut failed_at=0usize;
 for (i,handler) in handlers.iter().enumerate(){
  if let Some(e)=call_handle_checked(||handler(cfg,do_register,all_users)){
   error=Some(e);failed_at=i;break;}}
 if error.is_some()&&do_register{
  for handler in handlers[..=failed_at].iter().rev(){
   let _=call_handle_checked(||handler(cfg,false,all_users));}} // rollback
 error}
pub fn register(cfg:&Config,all_users:bool)->Option<String>{register_impl(cfg,true,all_users)}
pub fn unregister(cfg:&Config,all_users:bool)->Option<String>{register_impl(cfg,false,all_users)}
pub const CLI_TABLE:&[(&str,&str)]=&[("BLENDER_BIN","The location of Blender's binary"),
 ("--action","one of register/unregister/register-allusers/unregister-allusers (required)")];
pub fn parse_action(action:&str)->Option<(bool,bool)>{
 REGISTER_ACTIONS.iter().find(|(n,_,_)|*n==action).map(|(_,d,a)|(*d,*a))}
#[cfg(test)] mod tests{use super::*;
 fn cfg()->Config{Config{home_dir:"/home/u".into(),xdg_data_home:"/home/u/.local/share".into(),
  blender_bin:"/opt/blender/blender".into(),blender_dir:"/opt/blender".into(),
  xdg_mime_prog:"xdg-mime".into(),blender_env:false,portable:true,snap:false,
  verbose:true,path_env:"/usr/bin:/home/u/.local/bin".into(),has_bwrap:false}}
 #[test] fn helpers(){let c=cfg();
  assert_eq!(filepath_repr(&c,"/home/u/x"),"~/x");
  assert!(system_path_contains(&c,"/home/u/.local/bin"));
  assert_eq!(parse_action("register-allusers"),Some((true,true)));
  assert!(mime_xml_content().contains("application/x-blender"));
  assert!(desktop_file_content("Exec=blender %f\n","/b").contains("Exec=blender"));
  assert!(desktop_file_content("\nExec=blender %f\n","/b").contains("Exec=/b %f"));}}
