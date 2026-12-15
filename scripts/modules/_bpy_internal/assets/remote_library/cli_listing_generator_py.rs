//! Asset listing generator CLI.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/cli_listing_generator.py";
pub const ORIGINAL_LINES: u32 = 284;
pub const STATUS: &str = "written-partial: bpy blend-file asset finding, cattrs JSON conversion and argparse omitted; CLI table, sorting, pagination glue, metadata defaults and file-writing plan ported over stand-ins";

use std::path::{Path,PathBuf};
pub const SCHEMA_VERSION:&str="1.0.0";
pub const DEFAULT_LIBRARY_NAME:&str="Your Asset Library";
pub const DEFAULT_CONTACT_NAME:&str="Your Name";
pub const DEFAULT_CONTACT_URL:&str="https://example.org/";
pub const DEFAULT_CONTACT_EMAIL:&str="example@example.org";
pub const ASSET_TOP_METADATA_FILENAME:&str="_asset-library-meta.json";
pub const ASSET_INDEX_JSON_FILENAME:&str="asset-index.json";
pub const API_VERSION:u32=1; pub const API_VERSIONED_SUBDIR:&str="_v1";
pub const CLI_TABLE:&[(&str,&str,&str)]=&[
 ("generate","","Generate files necessary to serve an asset library"),
 ("repository","","Asset repository folder"),
 ("--limit","-l","Limit the number of files to process (debugging/testing)"),
 ("--page","-p","Number of assets per JSON file, 0 disables pagination (default 1000)")];
#[derive(Clone,Debug)] pub struct CliArguments{pub repository:PathBuf,pub limit:i64,pub page_size:i64}
#[derive(Clone,Debug,Default)] pub struct RawArgs{pub repository:PathBuf,pub limit:Option<i64>,pub page:Option<i64>}
#[derive(Clone,Debug)] pub struct AssetV1{pub files:Vec<String>,pub id_type:String,pub name:String}
#[derive(Clone,Debug)] pub struct Page{pub asset_count:usize,pub file_count:usize,pub file_sizes:Vec<u64>}
pub fn parse_cli_args(raw:&RawArgs)->Result<CliArguments,String>{
 let repository=if raw.repository.is_absolute(){raw.repository.clone()}
  else{std::env::current_dir().unwrap_or_default().join(&raw.repository)};
 if !repository.is_dir(){return Err(format!("Error: Repository specified is not a folder: {}",repository.display()));}
 Ok(CliArguments{repository,limit:raw.limit.unwrap_or(0),page_size:raw.page.unwrap_or(0)})}
pub fn total_files_to_process(args:&CliArguments,files_total:usize)->usize{
 if args.limit==0{files_total}else{(args.limit.max(0) as usize).min(files_total)}}
pub fn sort_key(asset:&AssetV1)->(String,String,String){
 (asset.files.first().map(|s|s.to_lowercase()).unwrap_or_default(),
  asset.id_type.to_lowercase(),asset.name.to_lowercase())}
pub fn sort_assets(assets:&mut Vec<AssetV1>){assets.sort_by_key(|a|sort_key(a));}
pub fn page_relpath(page_index:usize)->PathBuf{Path::new(API_VERSIONED_SUBDIR).join(format!("assets-{page_index:05}.json"))}
pub fn index_path(repository:&Path)->PathBuf{repository.join(API_VERSIONED_SUBDIR).join(ASSET_INDEX_JSON_FILENAME)}
pub fn meta_json_path(repository:&Path)->PathBuf{repository.join(ASSET_TOP_METADATA_FILENAME)}
/// Plan for `_write_json_files`: old `assets-*.json` removed, one file per page,
/// then the index aggregating counts and total asset size.
#[derive(Debug,PartialEq)] pub struct WritePlan{pub remove_glob:String,pub page_files:Vec<PathBuf>,
 pub index:PathBuf,pub total_assets:usize,pub total_files:usize,pub asset_size_bytes:u64}
pub fn write_json_plan(args:&CliArguments,pages:&[Page])->WritePlan{
 WritePlan{remove_glob:"assets-*.json".into(),
  page_files:(0..pages.len()).map(|i|args.repository.join(page_relpath(i))).collect(),
  index:index_path(&args.repository),
  total_assets:pages.iter().map(|p|p.asset_count).sum(),
  total_files:pages.iter().map(|p|p.file_count).sum(),
  asset_size_bytes:pages.iter().flat_map(|p|p.file_sizes.iter()).sum()}}
/// `_toplevel_metadata`: unreadable/missing file yields defaults; existing file is
/// parsed (stand-in: caller supplies parsed name) and api_versions reset for rewrite.
pub fn toplevel_metadata(existing:Option<String>)->(String,Vec<String>){
 (existing.unwrap_or_else(||DEFAULT_LIBRARY_NAME.into()),Vec::new())}
pub fn api_version_key()->String{format!("v{API_VERSION}")}
pub fn save_json(json:&str,path:&Path)->std::io::Result<()>{
 if let Some(p)=path.parent(){std::fs::create_dir_all(p)?;} std::fs::write(path,json)}
/// Orchestration order of `cli_main` over stand-in steps.
pub const CLI_MAIN_STEPS:&[&str]=&["parse-args","read-toplevel-meta","find-blend-files",
 "limit","list-assets","sort-assets","paginate","write-json-files","write-toplevel-meta-with-hash"];
#[cfg(test)] mod tests{use super::*;
 #[test] fn limit_logic(){let a=CliArguments{repository:".".into(),limit:2,page_size:1000};
  assert_eq!(total_files_to_process(&a,10),2);assert_eq!(page_relpath(3).to_string_lossy(),"_v1/assets-00003.json");}
 #[test] fn sorting(){let mut v=vec![AssetV1{files:vec!["B.blend".into()],id_type:"OB".into(),name:"z".into()},
  AssetV1{files:vec![],id_type:"OB".into(),name:"a".into()}];sort_assets(&mut v);assert_eq!(v[0].name,"a");}}
