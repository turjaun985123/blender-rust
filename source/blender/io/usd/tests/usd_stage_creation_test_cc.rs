//! Rust equivalent of upstream `source/blender/io/usd/tests/usd_stage_creation_test.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/tests/usd_stage_creation_test.cc";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: pxr plugin/stage creation omitted; extension-recognition logic modelled";

pub const KNOWN_USD_EXTENSIONS:&[&str]=&["usd","usda","usdc","usdz"];
pub fn stage_plugin_available(filename:&str)->bool{
 filename.rsplit('.').next().map(|e|KNOWN_USD_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false)}
/// Creating a stage succeeds iff a plugin recognizes the extension;
/// the created file is removed again by the test.
pub fn create_new_stage(filename:&str)->Result<String,String>{
 if stage_plugin_available(filename){Ok(filename.to_string())}else{Err(format!("unable to find suitable USD plugin to write {}",filename))}}
#[cfg(test)]mod tests{use super::*;
#[test]fn usdc_recognized(){assert!(create_new_stage("usd-stage-creation-test.usdc").is_ok());}
#[test]fn unknown_rejected(){assert!(create_new_stage("x.txt").is_err());}
}
