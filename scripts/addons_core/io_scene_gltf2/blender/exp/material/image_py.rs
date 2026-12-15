//! Gathering glTF images from Blender shader sockets.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/image.py";
pub const ORIGINAL_LINES: u32 = 559;
pub const STATUS: &str = "written-partial: bpy image/socket traversal and file access omitted; mime/name/uri decisions and channel mapping implemented";

#[derive(Debug,Clone,PartialEq)]
pub struct GltfImage{pub name:String,pub mime_type:String,pub uri:Option<String>,
    pub buffer_view:Option<usize>,pub extensions:Option<String>,pub extras:Option<String>}
pub const CHANNEL_SLOTS:&[(&str,&str)]=&[
    ("Metallic","B"),("Roughness","G"),("Occlusion","R"),("Alpha","A"),
    ("Coat Weight","R"),("Coat Roughness","G"),("Sheen Roughness","A"),
    ("Specular IOR Level","A"),("Thickness","G"),
    ("Anisotropic","B"),("Anisotropic Rotation","RG")];
pub fn is_blender_image_a_jpeg(name:&str,filepath:&str)->bool{
    let p=filepath.to_lowercase();
    p.ends_with(".jpg")||p.ends_with(".jpeg")||p.ends_with(".jpe")
        ||name.to_lowercase().ends_with(".jpg")}
pub fn is_blender_image_a_webp(filepath:&str)->bool{
    filepath.to_lowercase().ends_with(".webp")}
pub fn is_blender_image_a_ktx2(filepath:&str)->bool{
    filepath.to_lowercase().ends_with(".ktx2")}
pub fn mime_type_of_image(filepath:&str)->&'static str{
    if is_blender_image_a_jpeg("",filepath){"image/jpeg"}
    else if is_blender_image_a_webp(filepath){"image/webp"}
    else if is_blender_image_a_ktx2(filepath){"image/ktx2"}
    else{"image/png"}}
/// Requested format wins unless AUTO, which keeps the original type
/// when keep-original-textures is on.
pub fn gather_mime_type(requested:&str,original_filepath:&str,keep_original:bool,
        is_data:bool)->&'static str{
    match requested{
        "JPEG" if !is_data=>"image/jpeg",
        "WEBP"=>"image/webp","KTX2"=>"image/ktx2","PNG"=>"image/png",
        _ if keep_original=>mime_type_of_image(original_filepath),
        _=>"image/png"}}
pub fn extension_for_mime(mime:&str)->&'static str{
    match mime{"image/jpeg"=>".jpg","image/webp"=>".webp",
        "image/ktx2"=>".ktx2",_=>".png"}}
/// Image name: socket-derived base plus tile suffix for UDIM, with the
/// extension swapped to the export mime type; deduplicated by caller.
pub fn gather_name(base:&str,tile:Option<u32>,mime:&str)->String{
    let stem=match base.rfind('.'){
        Some(i) if !base[i..].contains('/')=>&base[..i],_=>base};
    match tile{Some(t)=>format!("{stem}.{t}{}",extension_for_mime(mime)),
               None=>format!("{stem}{}",extension_for_mime(mime))}}
pub fn gather_uri(format:&str,texture_dir:&str,name:&str)->Option<String>{
    if format=="GLTF_SEPARATE"{
        Some(if texture_dir.is_empty(){name.into()}
             else{format!("{}/{}",texture_dir.trim_end_matches('/'),name)})}
    else{None}}
pub fn set_real_uri(image:&mut GltfImage,format:&str,texture_dir:&str){
    image.uri=gather_uri(format,texture_dir,&image.name);}
pub fn gather_original_uri(original_uri:&str,library:Option<&str>)->String{
    match library{Some(lib)=>format!("{}/{}",lib.trim_end_matches('/'),
        original_uri.trim_start_matches('/')),None=>original_uri.into()}}
pub fn filter_image(has_sockets:bool,has_image:bool)->bool{has_sockets&&has_image}
pub fn make_image(buffer_view:Option<usize>,mime:&str,name:&str,uri:Option<String>)
        ->GltfImage{
    GltfImage{name:name.into(),mime_type:mime.into(),uri,buffer_view,
        extensions:None,extras:None}}
pub fn gather_image(base_name:&str,original_filepath:&str,requested_format:&str,
        export_format:&str,texture_dir:&str,tile:Option<u32>,keep_original:bool,
        is_data:bool,buffer_view:Option<usize>)->Option<GltfImage>{
    if base_name.is_empty(){return None;}
    let mime=gather_mime_type(requested_format,original_filepath,keep_original,is_data);
    let name=gather_name(base_name,tile,mime);
    let uri=gather_uri(export_format,texture_dir,&name);
    Some(make_image(buffer_view,mime,&name,uri))}
pub fn get_gltf_image_from_blender_image<'a>(images:&'a [GltfImage],name:&str)
        ->Option<&'a GltfImage>{images.iter().find(|i|i.name==name)}
pub fn gather_extensions()->Option<String>{None}
pub fn gather_extras()->Option<String>{None}
#[cfg(test)]mod tests{use super::*;
 #[test]fn mime_name_uri(){
  assert_eq!(mime_type_of_image("tex.JPG"),"image/jpeg");
  assert_eq!(gather_name("wood.png",Some(1001),"image/jpeg"),"wood.1001.jpg");
  assert_eq!(gather_uri("GLTF_SEPARATE","textures","a.png").as_deref(),
             Some("textures/a.png"));
  assert_eq!(gather_uri("GLB","","a.png"),None);}}

