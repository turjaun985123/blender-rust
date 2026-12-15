//! Extracting mesh attribute data into flat rows.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/attribute_utils.py";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written-partial: bpy foreach_get omitted; domain/type dispatch and reshaping implemented";

pub const DOMAINS: &[&str] = &["CORNER","POINT","EDGE","FACE"];
/// (data_type, foreach_get property, components)
pub const TYPES: &[(&str,&str,usize)] = &[
    ("BYTE_COLOR","color",4),("FLOAT_COLOR","color",4),
    ("INT8","value",1),("BOOLEAN","value",1),("STRING","value",1),
    ("INT","value",1),("FLOAT","value",1),("QUATERNION","value",4),
    ("FLOAT4X4","value",16),("FLOAT2","vector",2),
    ("FLOAT_VECTOR","vector",3),("FLOAT4","vector",4)];
pub fn foreach_property(data_type:&str) -> Option<&'static str> {
    TYPES.iter().find(|(t,_,_)| *t==data_type).map(|(_,p,_)| *p) }
pub fn components(data_type:&str) -> Option<usize> {
    TYPES.iter().find(|(t,_,_)| *t==data_type).map(|(_,_,n)| *n) }
/// Validate domain/type and reshape a flat buffer into rows of `length`.
/// Errors mirror the upstream log messages.
pub fn extract_attribute_data(flat:&[f64], size:usize, data_type:&str,
        domain:&str, length:usize) -> Result<Vec<Vec<f64>>, String> {
    if !DOMAINS.contains(&domain) { return Err("domain not known".into()); }
    if foreach_property(data_type).is_none() {
        return Err(format!("blender type not found {data_type}")); }
    if length==0 { return Ok(Vec::new()); }
    let expected=size*length;
    let mut buf=flat.to_vec(); buf.resize(expected,0.0); buf.truncate(expected);
    Ok(buf.chunks(length).map(|c| c.to_vec()).collect())
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn reshape_and_errors() {
        assert_eq!(extract_attribute_data(&[1.0,2.0,3.0,4.0],2,"FLOAT_VECTOR","POINT",2).unwrap(),
                   vec![vec![1.0,2.0],vec![3.0,4.0]]);
        assert!(extract_attribute_data(&[],0,"FLOAT","VERTEX",1).is_err());
        assert!(extract_attribute_data(&[],0,"NOPE","POINT",1).is_err());
    } }

