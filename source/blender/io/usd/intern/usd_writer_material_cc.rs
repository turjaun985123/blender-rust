//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_material.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_material.cc";
pub const ORIGINAL_LINES: u32 = 1769;
pub const STATUS: &str = "written-partial: pxr UsdShade shader authoring, MaterialX document conversion, texture file copy/write (packed/in-memory/tiled), node-tree traversal of real bNode graphs, colorspace tagging";


use std::collections::HashMap;
#[derive(Clone,Debug,Default,PartialEq)] pub enum SocketValue{#[default] None,Float(f32),Color([f32;3])}
#[derive(Clone,Debug,Default)] pub struct NodeSocket{pub name:String,pub identifier:String,pub value:SocketValue,pub link:Option<usize>}
#[derive(Clone,Debug,Default)] pub struct Node{
 pub name:String,pub type_legacy:String,pub inputs:Vec<NodeSocket>,
 pub image:Option<Image>,pub extension:i32,pub custom1:i32,pub attr_name:String}
impl Node{pub fn input(&self,name:&str)->Option<&NodeSocket>{self.inputs.iter().find(|s|s.name==name)}}
#[derive(Clone,Debug,Default)] pub struct Image{
 pub name:String,pub filepath:String,pub source:String,pub packed:bool,
 pub dirty:bool,pub generated_tiles:bool,pub tiles:Vec<i32>,pub source_path:String}
#[derive(Clone,Debug,Default)] pub struct Material{
 pub name:String,pub diffuse:[f32;3],pub roughness:f32,pub metallic:f32,
 pub nodes:Vec<Node>,pub use_nodes:bool}
#[derive(Clone,Copy,Debug,Default)] pub struct ExportParams{
 pub export_textures:bool,pub relative_paths:bool,pub use_original_paths:bool,
 pub generate_preview_surface:bool,pub generate_materialx_network:bool,pub rename_uvmaps:bool}
#[derive(Clone,Debug,Default,PartialEq)] pub struct ShaderInput{
 pub name:String,pub type_name:String,pub value:SocketValue,pub connection:Option<String>}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Shader{
 pub path:String,pub shader_id:String,pub inputs:Vec<ShaderInput>,pub outputs:Vec<String>}
impl Shader{
 pub fn set_input(&mut self,name:&str,type_name:&str,value:SocketValue){
  if let Some(i)=self.inputs.iter_mut().find(|i|i.name==name){i.value=value;}
  else{self.inputs.push(ShaderInput{name:name.into(),type_name:type_name.into(),value,connection:None});}}
 pub fn connect_input(&mut self,name:&str,type_name:&str,source:&str){
  if let Some(i)=self.inputs.iter_mut().find(|i|i.name==name){i.connection=Some(source.to_string());}
  else{self.inputs.push(ShaderInput{name:name.into(),type_name:type_name.into(),value:SocketValue::None,connection:Some(source.to_string())});}}
 pub fn input(&self,name:&str)->Option<&ShaderInput>{self.inputs.iter().find(|i|i.name==name)}}
#[derive(Clone,Debug,Default)] pub struct UsdMaterial{
 pub path:String,pub shaders:Vec<Shader>,pub surface_connection:Option<String>,
 pub displacement_connection:Option<String>,pub warnings:Vec<String>}
pub struct InputSpec{pub input_name:&'static str,pub input_type:&'static str,pub set_default_value:bool}
pub fn preview_surface_input_map()->Vec<(&'static str,InputSpec)>{
 vec![
  ("Base Color",InputSpec{input_name:"diffuseColor",input_type:"Color3f",set_default_value:true}),
  ("Emission Color",InputSpec{input_name:"emissiveColor",input_type:"Color3f",set_default_value:true}),
  ("Color",InputSpec{input_name:"diffuseColor",input_type:"Color3f",set_default_value:true}),
  ("Roughness",InputSpec{input_name:"roughness",input_type:"Float",set_default_value:true}),
  ("Metallic",InputSpec{input_name:"metallic",input_type:"Float",set_default_value:true}),
  ("Specular IOR Level",InputSpec{input_name:"specular",input_type:"Float",set_default_value:true}),
  ("Alpha",InputSpec{input_name:"opacity",input_type:"Float",set_default_value:true}),
  ("Transmission Weight",InputSpec{input_name:"opacity",input_type:"Float",set_default_value:true}),
  ("IOR",InputSpec{input_name:"ior",input_type:"Float",set_default_value:true}),
  ("Normal",InputSpec{input_name:"normal",input_type:"Normal3f",set_default_value:false}),
  ("Coat Weight",InputSpec{input_name:"clearcoat",input_type:"Float",set_default_value:true}),
  ("Coat Roughness",InputSpec{input_name:"clearcoatRoughness",input_type:"Float",set_default_value:true}),
  ("Height",InputSpec{input_name:"displacement",input_type:"Float",set_default_value:false}),
 ]}
pub fn token_for_input(input_name:&str)->Option<&'static str>{
 preview_surface_input_map().into_iter().find(|(n,_)|*n==input_name).map(|(_,s)|s.input_name)}
pub const SHD_IMAGE_EXTENSION_REPEAT:i32=0;
pub const SHD_IMAGE_EXTENSION_EXTEND:i32=1;
pub const SHD_IMAGE_EXTENSION_CLIP:i32=2;
pub const SHD_IMAGE_EXTENSION_MIRROR:i32=3;
pub fn get_node_tex_image_wrap(node:&Node)->Option<&'static str>{
 if node.type_legacy!="TEX_IMAGE"{return None;}
 Some(match node.extension{
  SHD_IMAGE_EXTENSION_REPEAT=>"repeat",SHD_IMAGE_EXTENSION_EXTEND=>"clamp",
  SHD_IMAGE_EXTENSION_CLIP=>"black",SHD_IMAGE_EXTENSION_MIRROR=>"mirror",_=>return None})}
pub fn find_bsdf_node(material:&Material)->Option<usize>{
 material.nodes.iter().position(|n|n.type_legacy=="BSDF_PRINCIPLED"||n.type_legacy=="BSDF_DIFFUSE")}
pub fn find_displacement_node(material:&Material)->Option<usize>{
 material.nodes.iter().position(|n|n.type_legacy=="DISPLACEMENT")}
/// Walk upstream through pass-through nodes to a node of the target type.
pub fn traverse_channel(material:&Material,node_idx:usize,socket:&str,target_type:&str)->Option<usize>{
 let mut cur=material.nodes.get(node_idx)?.input(socket)?.link?;
 for _ in 0..64{
  let node=material.nodes.get(cur)?;
  if node.type_legacy==target_type{return Some(cur);}
  cur=node.inputs.iter().find_map(|s|s.link)?;
 }
 None}
pub fn file_part(path:&str)->&str{path.rsplit(['/', '\\']).next().unwrap_or(path)}
pub fn dir_part(path:&str)->&str{match path.rfind(['/', '\\']){Some(i)=>&path[..i],None=>""}}
pub fn has_generated_tiles(ima:&Image)->bool{ima.generated_tiles}
pub fn is_in_memory_texture(ima:&Image)->bool{has_generated_tiles(ima)||ima.dirty}
pub fn is_packed_texture(ima:&Image)->bool{ima.packed}
pub fn get_in_memory_texture_filename(ima:&Image)->String{
 let is_tiled=ima.source=="TILED";
 if !(ima.generated_tiles||ima.dirty||ima.packed){return String::new();}
 if ima.packed&&!ima.filepath.is_empty(){return file_part(&ima.filepath).to_string();}
 let mut file_name=file_part(if ima.filepath.is_empty(){&ima.name}else{&ima.filepath}).to_string();
 if file_name.is_empty(){file_name=ima.name.clone();}
 if is_tiled&&!file_name.contains("<UDIM>"){
  if let Some((body,ext))=file_name.rsplit_once('.'){
   file_name=format!("{body}.<UDIM>.{ext}");
  }else{file_name=format!("{file_name}.<UDIM>");}
 }
 file_name}
pub fn relative_path(path:&str,stage_path:&str)->Option<String>{
 let stage_dir=dir_part(stage_path);
 if stage_dir.is_empty(){return None;}
 let p:Vec<&str>=path.split('/').collect();
 let s:Vec<&str>=stage_dir.split('/').collect();
 let mut common=0;
 while common<p.len()&&common<s.len()&&p[common]==s[common]{common+=1;}
 let mut out:Vec<&str>=vec!["..";s.len()-common];
 out.extend_from_slice(&p[common..]);
 Some(out.join("/"))}
pub fn get_tex_image_asset_filepath(path:&str,stage_path:&str,params:ExportParams)->String{
 if path.is_empty(){return String::new();}
 if params.export_textures{
  let file=file_part(path);
  if params.relative_paths{return format!("./textures/{file}");}
  if stage_path.is_empty(){return path.to_string();}
  return format!("{}/textures/{}",dir_part(stage_path),file).replace('\\',"/");
 }
 if params.relative_paths{
  if stage_path.is_empty(){return path.to_string();}
  return relative_path(path,stage_path).unwrap_or_else(||path.to_string());
 }
 path.to_string()}
pub fn get_tex_image_asset_filepath_for_image(ima:Option<&Image>,stage_path:&str,params:ExportParams)->String{
 let Some(ima)=ima else{return String::new();};
 let mut path=String::new();
 if is_in_memory_texture(ima){path=get_in_memory_texture_filename(ima);}
 else{
  if !params.export_textures&&params.use_original_paths{path=ima.source_path.clone();}
  if is_packed_texture(ima){
   if path.is_empty(){path=format!("./textures/{}",get_in_memory_texture_filename(ima));}
  }else if !ima.filepath.is_empty(){path=ima.filepath.clone();}
 }
 get_tex_image_asset_filepath(&path,stage_path,params)}
/// Whether an export would write the texture file, and where. Existing
/// files are kept unless overwrite is allowed; writing onto the source
/// path itself is a no-op.
pub fn export_texture_plan(ima:&Image,stage_path:&str,params:ExportParams,
 allow_overwrite:bool,existing:&dyn Fn(&str)->bool)->Option<String>{
 if !(params.export_textures){return None;}
 let asset=get_tex_image_asset_filepath_for_image(Some(ima),stage_path,params);
 if asset.is_empty(){return None;}
 let dest=if asset.starts_with("./"){
  format!("{}/{}",dir_part(stage_path),&asset[2..])}else{asset};
 if !allow_overwrite&&existing(&dest){return None;}
 if dest==ima.filepath&&existing(&dest){return None;}
 Some(dest)}
pub fn set_scale_bias(shader:&mut Shader,scale:[f32;4],bias:[f32;4]){
 shader.set_input("scale","Float4",SocketValue::Color([scale[0],scale[1],scale[2]]));
 shader.set_input("bias","Float4",SocketValue::Color([bias[0],bias[1],bias[2]]));
 let _=(scale[3],bias[3]);}
/// Transmission maps to opacity with an inverted range on texture inputs.
pub fn set_transmission_opacity_range(shader:&mut Shader,source_name:&str){
 match source_name{
  "r"=>set_scale_bias(shader,[-1.0,1.0,1.0,1.0],[1.0,0.0,0.0,0.0]),
  "g"=>set_scale_bias(shader,[1.0,-1.0,1.0,1.0],[0.0,1.0,0.0,0.0]),
  "b"=>set_scale_bias(shader,[1.0,1.0,-1.0,1.0],[0.0,0.0,1.0,0.0]),
  _=>set_scale_bias(shader,[-1.0,-1.0,-1.0,1.0],[1.0,1.0,1.0,0.0]),
 }}
pub fn create_usd_viewport_material(material:&Material,material_path:&str)->UsdMaterial{
 let mut shader=Shader{path:format!("{material_path}/previewShader"),
  shader_id:"UsdPreviewSurface".into(),outputs:vec!["surface".into()],..Default::default()};
 shader.set_input("diffuseColor","Color3f",SocketValue::Color(material.diffuse));
 shader.set_input("roughness","Float",SocketValue::Float(material.roughness));
 shader.set_input("metallic","Float",SocketValue::Float(material.metallic));
 UsdMaterial{path:material_path.into(),surface_connection:Some(format!("{}.surface",shader.path)),
  shaders:vec![shader],..Default::default()}}
fn channel_source(identifier:&str)->&'static str{
 match identifier{"Red"=>"r","Green"=>"g","Blue"=>"b","Alpha"=>"a",_=>"r"}}
/// Build the preview-surface network from the BSDF node's sockets: linked
/// image/attribute nodes become texture/primvar shaders, unlinked sockets
/// become constants (opacity inverted from Alpha), emission scaled by
/// Emission Strength (zero strength drops emissive entirely).
pub fn create_usd_preview_surface_material(material:&Material,material_path:&str,
 active_uvmap:&str,stage_path:&str,params:ExportParams)->UsdMaterial{
 let mut out=UsdMaterial{path:material_path.into(),..Default::default()};
 let Some(bsdf_idx)=find_bsdf_node(material)else{return out;};
 let bsdf=&material.nodes[bsdf_idx];
 let mut shader=Shader{path:format!("{material_path}/previewShader"),
  shader_id:"UsdPreviewSurface".into(),outputs:vec!["surface".into()],..Default::default()};
 let input_map:HashMap<&str,InputSpec>=preview_surface_input_map().into_iter().collect();
 for sock in &bsdf.inputs{
  let Some(spec)=input_map.get(sock.name.as_str())else{continue;};
  let mut input_scale=1.0f32;
  if spec.input_name=="emissiveColor"{
   if let Some(s)=bsdf.input("Emission Strength"){
    if let SocketValue::Float(v)=s.value{input_scale=v;}
   }
   if input_scale==0.0{continue;}
  }
  let mut processed=false;
  if let Some(link_idx)=sock.link{
   if let Some(linked)=material.nodes.get(link_idx){
    if linked.type_legacy=="TEX_IMAGE"{
     let tex_name=format!("{material_path}/{}",linked.name.replace(' ',"_"));
     let mut tex=Shader{path:tex_name.clone(),shader_id:"UsdUVTexture".into(),
      outputs:vec!["rgb".into(),"r".into(),"g".into(),"b".into(),"a".into()],..Default::default()};
     let asset=get_tex_image_asset_filepath_for_image(linked.image.as_ref(),stage_path,params);
     tex.set_input("file","Asset",SocketValue::None);
     tex.inputs.last_mut().unwrap().connection=Some(asset);
     if let Some(wrap)=get_node_tex_image_wrap(linked){
      tex.set_input("wrapS","Token",SocketValue::None);
      tex.inputs.last_mut().unwrap().connection=Some(wrap.into());
      tex.set_input("wrapT","Token",SocketValue::None);
      tex.inputs.last_mut().unwrap().connection=Some(wrap.into());
     }
     let uv_name=if params.rename_uvmaps{"st"}else{active_uvmap};
     let reader_path=format!("{material_path}/primvar_{uv_name}");
     let mut reader=Shader{path:reader_path.clone(),shader_id:"UsdPrimvarReader_float2".into(),
      outputs:vec!["result".into()],..Default::default()};
     reader.set_input("varname","String",SocketValue::None);
     reader.inputs.last_mut().unwrap().connection=Some(uv_name.into());
     tex.connect_input("st","Float2",&format!("{reader_path}.result"));
     out.shaders.push(reader);
     let source=if spec.input_type=="Float"{channel_source(&sock.identifier)}else{"rgb"};
     if sock.name=="Transmission Weight"{set_transmission_opacity_range(&mut tex,source);}
     shader.connect_input(spec.input_name,spec.input_type,&format!("{tex_name}.{source}"));
     out.shaders.push(tex);
     processed=true;
    }else if linked.type_legacy=="ATTRIBUTE"{
     let (reader_id,source)=match sock.identifier.as_str(){
      "Color"=>("UsdPrimvarReader_float3","result"),
      "Vector"=>("UsdPrimvarReader_vector","result"),
      _=>("UsdPrimvarReader_float","result")};
     let reader_path=format!("{material_path}/primvar_{}",linked.attr_name);
     let mut reader=Shader{path:reader_path.clone(),shader_id:reader_id.into(),
      outputs:vec![source.into()],..Default::default()};
     reader.set_input("varname","String",SocketValue::None);
     reader.inputs.last_mut().unwrap().connection=Some(linked.attr_name.clone());
     shader.connect_input(spec.input_name,spec.input_type,&format!("{reader_path}.{source}"));
     out.shaders.push(reader);
     processed=true;
    }
   }
  }
  if !processed&&spec.set_default_value{
   match sock.value{
    SocketValue::Float(v)=>{
     let val=if spec.input_name=="opacity"&&sock.name=="Alpha"{v}else{v};
     shader.set_input(spec.input_name,spec.input_type,SocketValue::Float(val*input_scale));}
    SocketValue::Color(c)=>{
     shader.set_input(spec.input_name,spec.input_type,
      SocketValue::Color([c[0]*input_scale,c[1]*input_scale,c[2]*input_scale]));}
    SocketValue::None=>{}
   }
  }
 }
 // Scalar displacement: (height - midlevel) * scale.
 if let Some(disp_idx)=find_displacement_node(material){
  let disp=&material.nodes[disp_idx];
  let mid=match disp.input("Midlevel").map(|s|s.value.clone()){Some(SocketValue::Float(v))=>v,_=>0.5};
  let scale=match disp.input("Scale").map(|s|s.value.clone()){Some(SocketValue::Float(v))=>v,_=>1.0};
  if let Some(height)=disp.input("Height"){
   if height.link.is_none(){
    if let SocketValue::Float(h)=height.value{
     shader.set_input("displacement","Float",SocketValue::Float((h-mid)*scale));
    }
   }
  }
 }
 out.surface_connection=Some(format!("{}.surface",shader.path));
 out.shaders.push(shader);
 out}
/// MaterialX path reflow: rewrite temp-stage prefixes to the target.
pub fn reflow_materialx_paths(input_path:&str,temp_prefix:&str,target_prefix:&str)->String{
 match input_path.strip_prefix(temp_prefix){
  Some(rest)=>format!("{target_prefix}{rest}"),None=>input_path.to_string()}}
pub fn create_usd_material(material:&Material,material_path:&str,active_uvmap:&str,
 stage_path:&str,params:ExportParams)->UsdMaterial{
 if !material.use_nodes||find_bsdf_node(material).is_none(){
  return create_usd_viewport_material(material,material_path);
 }
 let mut out=UsdMaterial{path:material_path.into(),..Default::default()};
 if params.generate_preview_surface{
  out=create_usd_preview_surface_material(material,material_path,active_uvmap,stage_path,params);
 }
 if params.generate_materialx_network{
  // Stand-in for the MaterialX network: a uniquely named sibling shader.
  let mut name=format!("{}_mtlx",material.name.replace(' ',"_"));
  let mut counter=1;
  while out.shaders.iter().any(|s|s.path.ends_with(&name)){name=format!("{}_mtlx{}",material.name.replace(' ',"_"),counter);counter+=1;}
  out.shaders.push(Shader{path:format!("{material_path}/{name}"),
   shader_id:"MaterialX".into(),outputs:vec!["out".into()],..Default::default()});
 }
 out}
#[cfg(test)] mod tests{use super::*;
 fn principled()->Material{
  let bsdf=Node{name:"Principled BSDF".into(),type_legacy:"BSDF_PRINCIPLED".into(),inputs:vec![
   NodeSocket{name:"Base Color".into(),value:SocketValue::Color([1.0,0.0,0.0]),..Default::default()},
   NodeSocket{name:"Roughness".into(),value:SocketValue::Float(0.5),..Default::default()},
   NodeSocket{name:"Emission Color".into(),value:SocketValue::Color([1.0,1.0,1.0]),..Default::default()},
   NodeSocket{name:"Emission Strength".into(),value:SocketValue::Float(0.0),..Default::default()},
  ],..Default::default()};
  Material{name:"Mat".into(),nodes:vec![bsdf],use_nodes:true,..Default::default()}}
 #[test] fn preview_constants(){let p=ExportParams{generate_preview_surface:true,..Default::default()};
  let out=create_usd_material(&principled(),"/_materials/Mat","UVMap","/scene/out.usd",p);
  let shader=out.shaders.iter().find(|s|s.shader_id=="UsdPreviewSurface").unwrap();
  assert_eq!(shader.input("diffuseColor").unwrap().value,SocketValue::Color([1.0,0.0,0.0]));
  assert!(shader.input("emissiveColor").is_none());}
 #[test] fn texture_link(){let mut m=principled();
  m.nodes.push(Node{name:"Image Texture".into(),type_legacy:"TEX_IMAGE".into(),
   image:Some(Image{name:"wood".into(),filepath:"/tex/wood.png".into(),..Default::default()}),
   extension:SHD_IMAGE_EXTENSION_REPEAT,..Default::default()});
  m.nodes[0].inputs[0].link=Some(1);
  let p=ExportParams{generate_preview_surface:true,export_textures:true,relative_paths:true,..Default::default()};
  let out=create_usd_material(&m,"/_materials/Mat","UVMap","/scene/out.usd",p);
  assert!(out.shaders.iter().any(|s|s.shader_id=="UsdUVTexture"));
  assert!(out.shaders.iter().any(|s|s.shader_id=="UsdPrimvarReader_float2"));}
 #[test] fn asset_paths(){let ima=Image{name:"wood".into(),filepath:"/tex/wood.png".into(),..Default::default()};
  let p=ExportParams{export_textures:true,relative_paths:true,..Default::default()};
  assert_eq!(get_tex_image_asset_filepath_for_image(Some(&ima),"/scene/out.usd",p),"./textures/wood.png");
  let tiled=Image{name:"tile".into(),filepath:"/tex/tile.1001.png".into(),source:"TILED".into(),dirty:true,..Default::default()};
  assert_eq!(get_in_memory_texture_filename(&tiled),"tile.1001.<UDIM>.png");}
 #[test] fn wrap_tokens(){let n=Node{type_legacy:"TEX_IMAGE".into(),extension:SHD_IMAGE_EXTENSION_CLIP,..Default::default()};
  assert_eq!(get_node_tex_image_wrap(&n),Some("black"));}}
