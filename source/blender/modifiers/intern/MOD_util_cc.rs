//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_util.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_util.cc";
pub const ORIGINAL_LINES: u32 = 294;
pub const STATUS: &str = "written-partial: texture evaluation and depsgraph internals represented by descriptors/callbacks";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a); if l>1e-12{vscale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];let q=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];if w.abs()>1e-12{vscale(q,1.0/w)}else{q}}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn set_weight(&mut self,vert:usize,group:u32,w:f32){if self.deform.len()<=vert{self.deform.resize(vert+1,Vec::new());}let d=&mut self.deform[vert];if let Some(e)=d.iter_mut().find(|(i,_)|*i==group){e.1=w;}else{d.push((group,w));}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0,0.0,0.0];}let mut n=[0.0f32;3];for i in 0..f.len(){let a=self.positions[f[i]];let b=self.positions[f[(i+1)%f.len()]];n=vadd(n,vcross(a,b));}vnorm(n)}
 pub fn face_area(&self,f:&[usize])->f32{if f.len()<3{return 0.0;}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}0.5*vlen(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=vscale(self.face_normal(f),self.face_area(f));for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{OnlyDeform,Constructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_NO_USER_ADD:u32=1<<8;
pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub type_id:i32,pub kind:ModifierKind,pub flags:u32,pub properties:&'static[&'static str],pub depends_on_time:bool}

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum TexMapping{Local=0,Global=1,Object=2,Uv=3}
#[derive(Clone,Debug,Default)] pub struct MappingInfo{pub texture:Option<String>,pub map_object:Option<String>,
 pub map_bone:String,pub uvlayer_name:String,pub texmapping:TexMapping}
impl Default for TexMapping{fn default()->Self{TexMapping::Local}}
#[derive(Clone,Debug,Default)] pub struct ModifierEvalContext{pub object_to_world:Mat4,pub map_object_to_world:Mat4,pub is_render:bool,pub time:f32}
pub fn init_texture(info:&MappingInfo,_ctx:&ModifierEvalContext)->bool{info.texture.is_some()}
/// Texture coordinates per mapping mode: local positions, global
/// (object-transformed), object-space (inverse map transform supplied
/// precomputed in the context), or UVs lifted to 3D.
pub fn get_texture_coords(info:&MappingInfo,ctx:&ModifierEvalContext,mesh:&Mesh,cos:Option<&[Vec3]>)->Vec<Vec3>{
 let src:Vec<Vec3>=match cos{Some(c)=>c.to_vec(),None=>mesh.positions.clone()};
 match info.texmapping{
  TexMapping::Local=>src,
  TexMapping::Global=>src.iter().map(|p|mat_point(&ctx.object_to_world,*p)).collect(),
  TexMapping::Object=>src.iter().map(|p|mat_point(&ctx.map_object_to_world,*p)).collect(),
  TexMapping::Uv=>{
   // Corner UVs averaged per vertex.
   let mut sums=vec![[0.0f32;2];mesh.positions.len()];let mut counts=vec![0usize;mesh.positions.len()];
   let mut corner=0usize;
   for f in &mesh.faces{for &v in f{if let Some(uv)=mesh.corner_uvs.get(corner){sums[v][0]+=uv[0];sums[v][1]+=uv[1];counts[v]+=1;}corner+=1;}}
   (0..mesh.positions.len()).map(|v|if counts[v]>0{[sums[v][0]/counts[v] as f32,sums[v][1]/counts[v] as f32,0.0]}else{[0.0;3]}).collect()}}}
#[derive(Clone,Debug,Default)] pub struct PreviousVcos{pub coords:Vec<Vec3>}
pub fn previous_vcos_store(store:&mut PreviousVcos,coords:&[Vec3]){store.coords=coords.to_vec();}
pub fn get_vgroup(mesh:&Mesh,name:&str)->Option<u32>{mesh.group_index(name)}
#[derive(Clone,Debug,PartialEq)] pub struct DepsRelation{pub object:String,pub bone:String,pub description:String}
pub fn depsgraph_update_object_bone_relation(object:&str,bone:&str,description:&str)->DepsRelation{
 DepsRelation{object:object.to_string(),bone:bone.to_string(),description:description.to_string()}}
/// Modifier type registry (id, idname) in DNA eModifierType order.
pub const MODIFIER_TYPES:&[(i32,&str)]=&[
 (0,"None"),(1,"Subdivision"),(2,"Lattice"),(3,"Curve"),(4,"Build"),(5,"Mirror"),(6,"Decimate"),(7,"Wave"),
 (8,"Armature"),(9,"Hook"),(10,"Softbody"),(11,"Boolean"),(12,"Array"),(13,"EdgeSplit"),(14,"Displace"),
 (15,"UVProject"),(16,"Smooth"),(17,"Cast"),(18,"MeshDeform"),(19,"ParticleSystem"),(20,"ParticleInstance"),
 (21,"Explode"),(22,"Cloth"),(23,"Collision"),(24,"Bevel"),(25,"Shrinkwrap"),(26,"Fluidsim"),(27,"Mask"),
 (28,"SimpleDeform"),(29,"Multires"),(30,"Surface"),(31,"Smoke"),(32,"ShapeKey"),(33,"Solidify"),(34,"Screw"),
 (35,"Warp"),(36,"VertexWeightEdit"),(37,"VertexWeightMix"),(38,"VertexWeightProximity"),(39,"Ocean"),
 (40,"DynamicPaint"),(41,"Remesh"),(42,"Skin"),(43,"LaplacianSmooth"),(44,"Triangulate"),(45,"UVWarp"),
 (46,"MeshCache"),(47,"LaplacianDeform"),(48,"Wireframe"),(49,"DataTransfer"),(50,"NormalEdit"),
 (51,"CorrectiveSmooth"),(52,"MeshSequenceCache"),(53,"SurfaceDeform"),(54,"WeightedNormal"),(55,"Weld"),
 (56,"Fluid"),(57,"Nodes"),(58,"MeshToVolume"),(59,"VolumeDisplace"),(60,"VolumeToMesh")];
pub fn modifier_type_name(type_id:i32)->Option<&'static str>{
 MODIFIER_TYPES.iter().find(|(id,_)|*id==type_id).map(|(_,n)|*n)}
pub fn modifier_type_init()->Vec<Option<&'static str>>{
 let max=MODIFIER_TYPES.iter().map(|(id,_)|*id).max().unwrap_or(0);
 (0..=max).map(modifier_type_name).collect()}
#[cfg(test)] mod tests{use super::*;
#[test] fn registry(){assert_eq!(modifier_type_name(33),Some("Solidify"));assert_eq!(modifier_type_name(999),None);}
#[test] fn local_texco(){let m=Mesh{positions:vec![[1.,2.,3.]],..Default::default()};
 assert_eq!(get_texture_coords(&MappingInfo::default(),&ModifierEvalContext::default(),&m,None),vec![[1.,2.,3.]]);}}

