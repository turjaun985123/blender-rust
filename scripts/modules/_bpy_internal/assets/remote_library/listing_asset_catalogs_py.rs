//! Asset catalog (.cats.txt) parser and writer.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/listing_asset_catalogs.py";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;use std::path::{Path,PathBuf};
pub const SUPPORTED_VERSION:u32=1;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct AssetCatalog{pub uuid:String,pub path:String,pub simple_name:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct CatalogV1{pub path:String,pub uuids:Vec<String>,pub simple_name:String}
pub const ASSET_CATS_HEADER:&str="# This is an Asset Catalog Definition file for Blender.\n#\n# Empty lines and lines starting with `#` will be ignored.\n# The first non-ignored line should be the version indicator.\n# Other lines are of the format \"UUID:catalog/path/for/assets:simple catalog name\"\n#\n# Remote Asset Library: {library_name}\n\nVERSION 1\n";
/// Parse one catalog file's text; unsupported version or malformed line ignores whole file.
pub fn parse_catalog_text(text:&str)->BTreeMap<String,AssetCatalog>{
 let mut out=BTreeMap::new();
 for raw in text.lines(){let line=raw.trim();
  if line.is_empty()||line.starts_with('#'){continue;}
  if let Some(rest)=line.strip_prefix("VERSION "){
   if rest.trim()!=SUPPORTED_VERSION.to_string(){return BTreeMap::new();}continue;}
  let parts:Vec<&str>=line.splitn(3,':').collect();
  if parts.len()<2{return BTreeMap::new();}
  let cat=AssetCatalog{uuid:parts[0].into(),path:parts[1].into(),
   simple_name:parts.get(2).copied().unwrap_or("").into()};
  out.insert(cat.uuid.clone(),cat);}
 out}
/// Merge all `*.cats.txt` contents (later files win per UUID), group by path, sort by path.
pub fn parse_catalogs_texts(texts:&[String])->Vec<CatalogV1>{
 let mut by_uuid:BTreeMap<String,AssetCatalog>=BTreeMap::new();
 for t in texts{by_uuid.extend(parse_catalog_text(t));}
 let mut by_path:BTreeMap<String,CatalogV1>=BTreeMap::new();
 for cat in by_uuid.values(){
  by_path.entry(cat.path.clone()).or_insert_with(||CatalogV1{path:cat.path.clone(),
   uuids:Vec::new(),simple_name:cat.simple_name.clone()}).uuids.push(cat.uuid.clone());}
 by_path.into_values().collect()}
pub fn find_catalog_files(library_path:&Path)->Vec<PathBuf>{let mut out=Vec::new();walk(library_path,&mut out);out}
fn walk(dir:&Path,out:&mut Vec<PathBuf>){if let Ok(rd)=std::fs::read_dir(dir){
 for e in rd.flatten(){let p=e.path();
  if p.is_dir(){walk(&p,out);}
  else if p.file_name().map(|n|n.to_string_lossy().ends_with(".cats.txt")).unwrap_or(false){out.push(p);}}}}
pub fn sanitize_field(s:&str)->String{let mut out=String::new();let mut last_space=false;
 for c in s.chars(){if c.is_whitespace()||c==':'{if !last_space{out.push(' ');}last_space=true;}
  else{out.push(c);last_space=false;}}out}
pub fn is_valid_uuid(s:&str)->bool{let p:Vec<&str>=s.split('-').collect();
 p.len()==5&&[8,4,4,4,12].iter().zip(&p).all(|(n,g)|g.len()==*n&&g.chars().all(|c|c.is_ascii_hexdigit()))}
/// Render catalog file: header with sanitized library name, sorted catalogs,
/// invalid UUIDs skipped, fields sanitized of whitespace/colons.
pub fn write_catalogs(catalogs:&[CatalogV1],library_name:&str)->String{
 let mut out=ASSET_CATS_HEADER.replace("{library_name}",&sanitize_field(library_name));
 out.push('\n');
 let mut sorted=catalogs.to_vec();sorted.sort_by(|a,b|a.path.cmp(&b.path));
 for cat in &sorted{for uuid in &cat.uuids{
  if !is_valid_uuid(uuid){continue;}
  out.push_str(&format!("{}:{}:{}\n",uuid,sanitize_field(&cat.path),sanitize_field(&cat.simple_name)));}}
 out}
#[cfg(test)] mod tests{use super::*;
 #[test] fn parse_and_write(){let u="123e4567-e89b-12d3-a456-426614174000";
  let cats=parse_catalogs_texts(&[format!("VERSION 1\n{u}:a/b:Name\n")]);
  assert_eq!(cats.len(),1);assert!(write_catalogs(&cats,"My Lib").contains("VERSION 1"));
  assert!(parse_catalog_text("VERSION 2\n").is_empty());}}
