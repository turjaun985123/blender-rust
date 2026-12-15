//! Cache file operator declarations.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_cache.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct WmOperatorType{pub idname:String,pub name:String}
pub const CACHEFILE_OT_OPEN:&str="CACHEFILE_OT_open";
pub const CACHEFILE_OT_RELOAD:&str="CACHEFILE_OT_reload";
pub const CACHEFILE_OT_LAYER_ADD:&str="CACHEFILE_OT_layer_add";
pub const CACHEFILE_OT_LAYER_REMOVE:&str="CACHEFILE_OT_layer_remove";
pub const CACHEFILE_OT_LAYER_MOVE:&str="CACHEFILE_OT_layer_move";
fn fill(ot:&mut WmOperatorType,idname:&str,name:&str){ot.idname=idname.into();ot.name=name.into();}
pub fn cachefile_ot_open(ot:&mut WmOperatorType){fill(ot,CACHEFILE_OT_OPEN,"Open Cache File");}
pub fn cachefile_ot_reload(ot:&mut WmOperatorType){fill(ot,CACHEFILE_OT_RELOAD,"Refresh Archive");}
pub fn cachefile_ot_layer_add(ot:&mut WmOperatorType){fill(ot,CACHEFILE_OT_LAYER_ADD,"Add layer");}
pub fn cachefile_ot_layer_remove(ot:&mut WmOperatorType){fill(ot,CACHEFILE_OT_LAYER_REMOVE,"Add layer");}
pub fn cachefile_ot_layer_move(ot:&mut WmOperatorType){fill(ot,CACHEFILE_OT_LAYER_MOVE,"Move layer");}
pub fn register_all()->Vec<WmOperatorType>{
 [cachefile_ot_open as fn(&mut WmOperatorType),cachefile_ot_reload,cachefile_ot_layer_add,
  cachefile_ot_layer_remove,cachefile_ot_layer_move].iter().map(|f|{
   let mut ot=WmOperatorType::default();f(&mut ot);ot}).collect()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn declarations(){let ops=register_all();assert_eq!(ops.len(),5);
  assert_eq!(ops[4].idname,"CACHEFILE_OT_layer_move");}}
