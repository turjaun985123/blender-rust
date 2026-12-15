//! System information text generation.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/system_info/text_generate_runtime.py";
pub const ORIGINAL_LINES: u32 = 258;
pub const STATUS: &str = "written-partial: bpy/gpu/cycles/addon runtime queries omitted (values supplied via stand-in struct); report sections, labels and formatting ported";

pub const FFMPEG_LIBS:&[&str]=&["avcodec","avdevice","avformat","avutil","swscale"];
pub const SECTIONS:&[&str]=&["Blender","Python","Python (External Binary)","Directories",
 "FFmpeg","SDL","Other Libraries","GPU","Implementation Dependent GPU Limits","Cycles","Enabled add-ons"];
pub const LIBRARY_ROWS:&[(&str,&str)]=&[
 ("OpenColorIO","Blender was built without OpenColorIO support"),
 ("OpenImageIO","Blender was built without OpenImageIO support"),
 ("OpenShadingLanguage","Blender was built without Cycles support"),
 ("OpenSubdiv","Blender was built without OpenSubdiv support"),
 ("OpenVDB","Blender was built without OpenVDB support"),
 ("Alembic","Blender was built without Alembic support"),
 ("USD","Blender was built without USD support")];
pub const GPU_LIMIT_ROWS:&[&str]=&["Maximum Batch Vertices","Maximum Batch Indices",
 "Maximum Varying Floats","Maximum Vertex Attributes","Maximum Vertex Uniform Components",
 "Maximum Fragment Uniform Components","Maximum Vertex Image Units",
 "Maximum Fragment Image Units","Maximum Pipeline Image Units","Maximum Image Units"];
#[derive(Clone,Debug,Default)] pub struct SystemInfo{
 pub version_string:String,pub build_branch:String,pub build_commit_date:String,
 pub build_commit_time:String,pub build_hash:String,pub build_type:String,
 pub build_date:String,pub build_time:String,pub platform:String,pub binary_path:String,
 pub build_cflags:String,pub build_cxxflags:String,pub build_linkflags:String,
 pub build_system:String,pub ghost_backend:String,pub python_version:String,
 pub fs_encoding:String,pub fs_encode_errors:String,pub sys_path:Vec<String>,
 pub python_binary:String,pub python_external_version:String,
 pub script_paths:Vec<String>,pub user_scripts:String,pub pref_script_paths:Vec<String>,
 pub datafiles:String,pub config:String,pub scripts:String,pub extensions:String,
 pub tempdir:String,pub ffmpeg_supported:bool,pub ffmpeg_versions:Vec<String>,
 pub sdl_supported:bool,pub sdl_version:String,
 pub libraries:Vec<(String,Option<String>)>,pub background:bool,
 pub gpu_renderer:String,pub gpu_vendor:String,pub gpu_version:String,
 pub gpu_device_type:String,pub gpu_backend_type:String,pub gpu_extensions:Vec<String>,
 pub gpu_limits:Vec<i64>,pub cycles_info:Option<String>,
 pub addons:Vec<(String,Option<(String,String)>)>}
pub fn prepr(v:&str)->String{v.to_string()} // bytes/list unwrapping done by caller stand-in
pub fn write(info:&SystemInfo)->String{
 let header=format!("= Blender {} System Information =\n",info.version_string);
 let lilies=format!("{}\n\n","=".repeat(header.len()-1));
 let mut out=String::new();
 out.push_str(&lilies[..lilies.len()-1]);out.push_str(&header);out.push_str(&lilies);
 let title=|text:&str|format!("\n{text}:\n{lilies}");
 out.push_str(&title("Blender"));
 out.push_str(&format!("version: {}, branch: {}, commit date: {} {}, hash: {}, type: {}\n",
  info.version_string,info.build_branch,info.build_commit_date,info.build_commit_time,
  info.build_hash,info.build_type));
 out.push_str(&format!("build date: {}, {}\n",info.build_date,info.build_time));
 out.push_str(&format!("platform: {}\n",info.platform));
 out.push_str(&format!("binary path: {}\n",info.binary_path));
 out.push_str(&format!("build cflags: {}\nbuild cxxflags: {}\nbuild linkflags: {}\nbuild system: {}\n",
  info.build_cflags,info.build_cxxflags,info.build_linkflags,info.build_system));
 if info.ghost_backend!="NONE"&&info.ghost_backend!="DEFAULT"&&!info.ghost_backend.is_empty(){
  out.push_str(&format!("windowing environment: {}\n",info.ghost_backend));}
 out.push_str(&title("Python"));
 out.push_str(&format!("version: {}\n",info.python_version.replace('\n'," ")));
 out.push_str(&format!("file system encoding: {}:{}\n",info.fs_encoding,info.fs_encode_errors));
 out.push_str("paths:\n");
 for p in &info.sys_path{out.push_str(&format!("\t{p:?}\n"));}
 out.push_str(&title("Python (External Binary)"));
 out.push_str(&format!("binary path: {}\nversion: {}\n",info.python_binary,info.python_external_version));
 out.push_str(&title("Directories"));
 out.push_str("scripts:\n");
 for p in &info.script_paths{out.push_str(&format!("\t{p:?}\n"));}
 out.push_str(&format!("user scripts: {:?}\n",info.user_scripts));
 out.push_str("pref scripts:\n");
 for p in &info.pref_script_paths{out.push_str(&format!("\t{p:?}\n"));}
 out.push_str(&format!("datafiles: {:?}\nconfig: {:?}\nscripts: {:?}\nextensions: {:?}\ntempdir: {:?}\n",
  info.datafiles,info.config,info.scripts,info.extensions,info.tempdir));
 out.push_str(&title("FFmpeg"));
 if info.ffmpeg_supported{
  for (lib,ver) in FFMPEG_LIBS.iter().zip(info.ffmpeg_versions.iter()){
   out.push_str(&format!("{lib}:{}{ver:?}\n"," ".repeat(10-lib.len())));}}
 else{out.push_str("Blender was built without FFmpeg support\n");}
 if info.sdl_supported{out.push_str(&title("SDL"));
  out.push_str(&format!("Version: {}\n",info.sdl_version));}
 out.push_str(&title("Other Libraries"));
 for (name,version) in &info.libraries{
  match version{Some(v)=>out.push_str(&format!("{name}: {v}\n")),
   None=>{let msg=LIBRARY_ROWS.iter().find(|(n,_)|n==name).map(|(_,m)|*m).unwrap_or("");
    out.push_str(&format!("{name}: {msg}\n"));}}}
 if !info.sdl_supported{out.push_str("SDL: Blender was built without SDL support\n");}
 if info.background{out.push_str("\nGPU: missing, background mode\n");}
 else{
  out.push_str(&title("GPU"));
  out.push_str(&format!("renderer:\t{:?}\nvendor:\t\t{:?}\nversion:\t{:?}\ndevice type:\t{:?}\nbackend type:\t{:?}\n",
   info.gpu_renderer,info.gpu_vendor,info.gpu_version,info.gpu_device_type,info.gpu_backend_type));
  out.push_str("extensions:\n");
  let mut ext=info.gpu_extensions.clone();ext.sort();
  for e in ext{out.push_str(&format!("\t{e}\n"));}
  out.push_str(&title("Implementation Dependent GPU Limits"));
  for (i,row) in GPU_LIMIT_ROWS.iter().enumerate(){
   if i==2{out.push_str("\nGLSL:\n");}
   out.push_str(&format!("{row}:\t{}\n",info.gpu_limits.get(i).copied().unwrap_or(0)));}}
 if let Some(cycles)=&info.cycles_info{out.push_str(&title("Cycles"));out.push_str(cycles);}
 out.push_str(&title("Enabled add-ons"));
 for (name,detail) in &info.addons{match detail{
  None=>out.push_str(&format!("{name} (MISSING)\n")),
  Some((version,path))=>out.push_str(&format!("{name} (version: {version}, path: {path:?})\n"))}}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn report(){let mut info=SystemInfo::default();
  info.version_string="5.0.0".into();info.background=true;
  let text=write(&info);
  assert!(text.contains("= Blender 5.0.0 System Information ="));
  assert!(text.contains("GPU: missing, background mode"));}}
