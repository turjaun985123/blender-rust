//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_xform.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_xform.cc";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written-partial: pxr xformable sampling, BKE object/constraint creation and matrix application, custom-property import";


pub type Mat4=[[f32;4];4];
pub fn identity4()->Mat4{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub fn mul4(a:&Mat4,b:&Mat4)->Mat4{let mut o=[[0.0;4];4];
 for i in 0..4{for j in 0..4{o[i][j]=(0..4).map(|k|a[i][k]*b[k][j]).sum();}}o}
pub fn scale4(s:f32)->Mat4{let mut m=identity4();m[0][0]=s;m[1][1]=s;m[2][2]=s;m}
#[derive(Clone,Debug,Default)] pub struct Prim{
 pub path:String,pub type_name:String,pub valid:bool,pub xformable:bool,
 pub resets_xform_stack:bool,pub has_xform_ops:bool,pub time_varying:bool,
 pub local:Option<Mat4>,pub ancestors:Vec<Prim>,pub in_prototype:bool}
impl Prim{pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}}
#[derive(Clone,Debug,Default)] pub struct Settings{pub scene_scale:f64,pub do_convert_mat:bool,pub conversion_mat:Mat4,pub has_cache_file:bool}
#[derive(Clone,Debug)] pub struct UsdXformReader{
 pub prim:Prim,pub parent:Option<Prim>,pub settings:Settings,pub use_parent_xform:bool,
 pub object_kind:Option<String>,pub empty_drawsize:f32,pub applied:Option<Mat4>,
 pub constraint_object_path:Option<String>,pub props_set:bool}
impl UsdXformReader{
 pub fn new(prim:Prim,parent:Option<Prim>,settings:Settings)->Self{
  Self{prim,parent,settings,use_parent_xform:false,object_kind:None,empty_drawsize:0.0,
   applied:None,constraint_object_path:None,props_set:false}}
 pub fn create_object(&mut self){self.object_kind=Some("EMPTY".into());self.empty_drawsize=0.1;}
 fn xformable(&self)->Option<&Prim>{if self.use_parent_xform{self.parent.as_ref()}else{Some(&self.prim)}}
 pub fn object_prim_path(&self)->String{self.xformable().map_or(String::new(),|p|p.path.clone())}
 pub fn get_local_usd_xform(&self)->Option<(Mat4,bool)>{
  let p=self.xformable()?;
  if !p.xformable{return None;}
  p.local.map(|m|(m,!p.time_varying))}
 pub fn read_matrix(&self,scale:f32)->(Mat4,bool){
  let Some((mut mat,is_constant))=self.get_local_usd_xform() else{return (identity4(),true);};
  if self.is_root_xform_prim(){
   if scale!=1.0{mat=mul4(&scale4(scale),&mat);}
   if self.settings.do_convert_mat{mat=mul4(&self.settings.conversion_mat,&mat);}
  }
  (mat,is_constant)}
 pub fn prim_has_xform_ops(&self)->bool{self.prim.xformable&&self.prim.has_xform_ops}
 pub fn resets_xform_stack(&self)->bool{self.xformable().map_or(false,|p|p.xformable&&p.resets_xform_stack)}
 pub fn ancestor_xform_might_be_time_varying(&self)->bool{
  let Some(p)=self.xformable() else{return false;};
  for a in &p.ancestors{
   if a.xformable{
    if a.time_varying{return true;}
    if a.resets_xform_stack{return false;}
   }}false}
 pub fn is_root_xform_prim(&self)->bool{
  if !self.prim.valid||self.prim.in_prototype{return false;}
  if self.resets_xform_stack(){return true;}
  if self.prim.xformable{
   let skip=if self.use_parent_xform{1}else{0};
   return !self.prim.ancestors.iter().skip(skip).any(|a|a.xformable);
  }
  false}
 pub fn read_object_data(&mut self){
  let (mat,is_constant)=self.read_matrix(self.settings.scene_scale as f32);
  if !is_constant&&self.settings.has_cache_file{
   self.constraint_object_path=Some(if self.use_parent_xform{
    self.parent.as_ref().map_or(String::new(),|p|p.path.clone())}else{self.prim.path.clone()});
  }
  self.applied=Some(mat);self.props_set=true;}
}
#[cfg(test)] mod tests{use super::*;
 fn prim(path:&str)->Prim{Prim{path:path.into(),valid:true,xformable:true,local:Some(identity4()),..Default::default()}}
 #[test] fn root_scale(){let mut s=Settings{scene_scale:2.0,..Default::default()};s.conversion_mat=identity4();
  let r=UsdXformReader::new(prim("/a"),None,s);let (m,c)=r.read_matrix(2.0);assert!(c);assert_eq!(m[0][0],2.0);}
 #[test] fn ancestor_reset(){let mut p=prim("/a/b");let mut a=prim("/a");a.resets_xform_stack=true;a.time_varying=false;
  let mut top=prim("/");top.time_varying=true;p.ancestors=vec![a,top];
  let r=UsdXformReader::new(p,None,Settings::default());assert!(!r.ancestor_xform_might_be_time_varying());}}
