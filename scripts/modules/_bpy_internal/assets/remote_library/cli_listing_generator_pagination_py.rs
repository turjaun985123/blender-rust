//! Pagination of asset listing pages.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/cli_listing_generator_pagination.py";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

use std::collections::HashSet;
#[derive(Clone,Debug,PartialEq,Eq)] pub struct AssetV1{pub files:Vec<String>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct FileV1{pub path:String}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct AssetLibraryIndexPageV1{pub asset_count:usize,pub assets:Vec<AssetV1>,pub file_count:usize,pub files:Vec<FileV1>}
pub fn file_sort_key(file:&FileV1)->&str{&file.path}
/// Each page holds at most `num_assets_per_page` assets (0 = one page with all).
/// Files on a page are those referenced by its assets, sorted by path for stability;
/// a file may repeat across pages.
pub fn paginate_asset_list(assets:Vec<AssetV1>,files:Vec<FileV1>,num_assets_per_page:usize)->Vec<AssetLibraryIndexPageV1>{
 if num_assets_per_page==0{let mut f=files;f.sort_by(|a,b|file_sort_key(a).cmp(file_sort_key(b)));
  return vec![AssetLibraryIndexPageV1{asset_count:assets.len(),assets,file_count:f.len(),files:f}];}
 let mut pages=Vec::new();
 for batch in assets.chunks(num_assets_per_page){
  let used:HashSet<&str>=batch.iter().flat_map(|a|a.files.iter().map(|s|s.as_str())).collect();
  let mut fb:Vec<FileV1>=files.iter().filter(|f|used.contains(f.path.as_str())).cloned().collect();
  fb.sort_by(|a,b|file_sort_key(a).cmp(file_sort_key(b)));
  pages.push(AssetLibraryIndexPageV1{asset_count:batch.len(),assets:batch.to_vec(),file_count:fb.len(),files:fb});}
 pages}
#[cfg(test)] mod tests{use super::*;
 #[test] fn paginates(){let a=vec![AssetV1{files:vec!["b".into()]},AssetV1{files:vec!["a".into()]}];
  let f=vec![FileV1{path:"a".into()},FileV1{path:"b".into()}];
  let p=paginate_asset_list(a,f,1);assert_eq!(p.len(),2);assert_eq!(p[0].files[0].path,"b");}
 #[test] fn zero_one_page(){assert_eq!(paginate_asset_list(vec![],vec![],0).len(),1);}}
