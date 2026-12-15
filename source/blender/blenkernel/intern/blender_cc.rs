//! Rust port of upstream `source/blender/blenkernel/intern/blender.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender.cc";
pub const ORIGINAL_LINES: u32 = 516;
pub const STATUS: &str = "written-partial: global Main/UserDef and subsystem free functions modelled as records + callback registries; version logic exact";

use std::collections::BTreeMap;
use std::sync::Mutex;
// Version constants (BKE_blender_version.h model; values are parameters here
// so the formatting logic is testable independent of the release).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version{pub major:i32,pub minor:i32,pub patch:i32,pub cycle:&'static str,pub suffix:&'static str}
pub const CURRENT_VERSION:Version=Version{major:5,minor:0,patch:0,cycle:"alpha",suffix:""};
pub fn version_is_alpha(v:&Version)->bool{v.cycle=="alpha"}
pub fn version_is_lts(v:&Version)->bool{v.suffix=="LTS"}
pub fn version_string(v:&Version)->String{
    let cycle=match v.cycle{"alpha"=>" Alpha","beta"=>" Beta","rc"=>" Release Candidate","release"=>"",_=>""};
    let suffix=if version_is_lts(v){" LTS"}else{""};
    format!("{}.{:01}.{}{}{}",v.major,v.minor,v.patch,suffix,cycle)
}
pub fn version_string_compact(v:&Version)->String{
    let cycle=match v.cycle{"alpha"=>" a","beta"=>" b","rc"=>" RC","release"=>"",_=>""};
    if v.patch==0{format!("{}.{:01}{}",v.major,v.minor,cycle)}
    else{format!("{}.{:01}.{}{}",v.major,v.minor,v.patch,cycle)}
}
/// Blendfile header version: `BLENDER-vXXX` style from major/minor.
pub fn version_blendfile_string(v:&Version)->String{format!("BLENDER-v{:03}",v.major*100+v.minor)}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Main{pub filepath:String,pub ids:Vec<String>,pub scene:String}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserDef{
    pub keymaps:Vec<String>,pub keyconfig_prefs:Vec<String>,pub user_menus:Vec<String>,
    pub addons:Vec<String>,pub fonts:Vec<String>,pub app_template:String,
    pub values:BTreeMap<String,String>,
}
impl UserDef{
    pub fn free_keymaps(&mut self){self.keymaps.clear();}
    pub fn free_keyconfig_prefs(&mut self){self.keyconfig_prefs.clear();}
    pub fn free_user_menus(&mut self){self.user_menus.clear();}
    pub fn free_addons(&mut self){self.addons.clear();}
    pub fn free(&mut self,clear_fonts:bool){
        self.free_keymaps();self.free_keyconfig_prefs();self.free_user_menus();self.free_addons();
        if clear_fonts{self.fonts.clear();}
    }
}
#[derive(Default)]
pub struct Globals{
    pub main:Option<Main>,pub userdef:UserDef,pub crashed:bool,
    pub crash_path:String,pub initialized:bool,pub freed_subsystems:Vec<&'static str>,
}
pub static GLOBALS:Mutex<Option<Globals>>=Mutex::new(None);
fn with_globals<R>(f:impl FnOnce(&mut Globals)->R)->R{
    let mut guard=GLOBALS.lock().unwrap();
    f(guard.get_or_insert_with(Globals::default))
}
pub fn globals_init(){with_globals(|g|{g.initialized=true;if g.main.is_none(){g.main=Some(Main::default());}})}
pub fn globals_clear(){with_globals(|g|{g.main=None;g.initialized=false;})}
pub fn globals_main_replace(new_main:Main){with_globals(|g|g.main=Some(new_main));}
pub fn globals_main_swap(new_main:Main)->Option<Main>{with_globals(|g|g.main.replace(new_main))}
pub fn globals_crash_path_get()->String{with_globals(|g|g.crash_path.clone())}
pub fn userdef_data_swap(a:&mut UserDef,b:&mut UserDef){std::mem::swap(a,b);}
pub fn userdef_data_set(userdef:UserDef){with_globals(|g|g.userdef=userdef);}
pub fn userdef_data_set_and_free(userdef:UserDef){userdef_data_set(userdef);}
pub fn userdef_data_free(userdef:&mut UserDef,clear_fonts:bool){userdef.free(clear_fonts);}
pub fn userdef_app_template_data_swap(a:&mut UserDef,b:&mut UserDef){
    std::mem::swap(&mut a.app_template,&mut b.app_template);
}
pub fn userdef_app_template_data_set(userdef:&UserDef){
    let template=userdef.app_template.clone();
    with_globals(|g|g.userdef.app_template=template);
}
pub fn userdef_app_template_data_set_and_free(userdef:&UserDef){userdef_app_template_data_set(userdef);}
/// Free-on-exit: subsystem teardown in upstream order (recorded).
pub fn blender_free()->Vec<&'static str>{
    let order=vec!["studiolight","globals","spacetypes","image","depsgraph_node_types",
                   "brush_system","texture_rng","callbacks","image_cache","movie","node_system"];
    with_globals(|g|{g.freed_subsystems=order.clone();g.main=None;g.initialized=false;});
    order
}
// atexit registry: (callback, user_data id); unregister matches both.
pub type AtexitCallback=fn(usize);
pub static ATEXIT:Mutex<Vec<(AtexitCallback,usize)>>=Mutex::new(Vec::new());
pub fn atexit_register(func:AtexitCallback,user_data:usize){
    ATEXIT.lock().unwrap().push((func,user_data));
}
pub fn atexit_unregister(func:AtexitCallback,user_data:usize){
    ATEXIT.lock().unwrap().retain(|(f,d)|!(*f as usize==func as usize&&*d==user_data));
}
pub fn blender_atexit(){
    let callbacks:Vec<_>=ATEXIT.lock().unwrap().drain(..).collect();
    for (func,data) in callbacks{func(data);}
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn version_formatting(){
   let v=Version{major:4,minor:5,patch:0,cycle:"alpha",suffix:""};
   assert_eq!(version_string(&v),"4.5.0 Alpha");
   assert!(version_is_alpha(&v)); assert!(!version_is_lts(&v));
   let lts=Version{major:4,minor:5,patch:2,cycle:"release",suffix:"LTS"};
   assert_eq!(version_string(&lts),"4.5.2 LTS");
   assert_eq!(version_blendfile_string(&lts),"BLENDER-v405");
 }
 #[test] fn userdef_free(){
   let mut u=UserDef::default();
   u.keymaps.push("km".into());u.fonts.push("f".into());
   userdef_data_free(&mut u,false);
   assert!(u.keymaps.is_empty());assert_eq!(u.fonts.len(),1);
 }
}
