//! Rust port of upstream `source/blender/blenkernel/intern/bake_geometry_nodes_modifier_pack.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_geometry_nodes_modifier_pack.cc";
pub const ORIGINAL_LINES: u32 = 281;
pub const STATUS: &str = "written-partial: packed bake modelled as in-memory file list; disk pack/unpack uses std::fs";

use std::path::{Path,PathBuf};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedBakeFile{pub relative_path:String,pub data:Vec<u8>}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackedBake{pub files:Vec<PackedBakeFile>}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePath{pub bake_dir:PathBuf,pub meta_dir:PathBuf,pub blobs_dir:PathBuf}
impl BakePath{pub fn from_single_root(root:&Path)->Self{Self{bake_dir:root.into(),meta_dir:root.join("meta"),blobs_dir:root.join("blobs")}}}
#[derive(Default,Debug)] pub struct Reports(pub Vec<String>);
fn collect(dir:&Path,base:&Path,out:&mut Vec<PackedBakeFile>){
    let Ok(entries)=std::fs::read_dir(dir) else{return};
    let mut paths:Vec<PathBuf>=entries.flatten().map(|e|e.path()).collect();
    paths.sort();
    for p in paths{
        if p.is_dir(){collect(&p,base,out);}
        else if let Ok(data)=std::fs::read(&p){
            let rel=p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\',"/");
            out.push(PackedBakeFile{relative_path:rel,data});
        }
    }
}
pub fn pack_files_from_directory(directory:&Path)->Vec<PackedBakeFile>{
    let mut out=Vec::new(); collect(directory,directory,&mut out); out
}
pub fn pack_bake_from_disk(bake_path:&BakePath,reports:&mut Reports)->Option<PackedBake>{
    if !bake_path.bake_dir.is_dir(){reports.0.push("bake directory does not exist".into());return None;}
    let files=pack_files_from_directory(&bake_path.bake_dir);
    if files.is_empty(){reports.0.push("no bake files found".into());return None;}
    Some(PackedBake{files})
}
pub fn unpack_bake_to_disk(packed:&PackedBake,bake_path:&BakePath,reports:&mut Reports)->bool{
    for f in &packed.files{
        // Reject path traversal in packed entries.
        if f.relative_path.split('/').any(|p|p=="..") { reports.0.push(format!("unsafe path {}",f.relative_path)); return false; }
        let dest=bake_path.bake_dir.join(&f.relative_path);
        if let Some(parent)=dest.parent(){ if std::fs::create_dir_all(parent).is_err(){return false;} }
        if std::fs::write(&dest,&f.data).is_err(){ reports.0.push(format!("cannot write {}",dest.display())); return false; }
    }
    true
}
pub fn disk_bake_exists(path:&BakePath)->bool{
    path.meta_dir.is_dir() && std::fs::read_dir(&path.meta_dir)
        .map(|mut e|e.any(|x|x.map(|x|x.path().extension().map(|e|e=="json").unwrap_or(false)).unwrap_or(false)))
        .unwrap_or(false)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackResult{Packed,AlreadyPacked,NoBakeOnDisk,Failed}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnpackResult{Unpacked,AlreadyOnDisk,NoPackedBake,Failed}
#[derive(Clone, Debug, Default)]
pub struct ModifierBakeState{pub packed:Option<PackedBake>,pub bake_path:Option<BakePath>}
pub fn pack_geometry_nodes_bake(state:&mut ModifierBakeState,reports:&mut Reports)->PackResult{
    if state.packed.is_some(){return PackResult::AlreadyPacked;}
    let Some(path)=&state.bake_path else{return PackResult::NoBakeOnDisk};
    if !disk_bake_exists(path){return PackResult::NoBakeOnDisk;}
    match pack_bake_from_disk(path,reports){
        Some(p)=>{state.packed=Some(p);PackResult::Packed}
        None=>PackResult::Failed,
    }
}
pub fn unpack_geometry_nodes_bake(state:&mut ModifierBakeState,reports:&mut Reports)->UnpackResult{
    let Some(packed)=state.packed.clone() else{return UnpackResult::NoPackedBake};
    let Some(path)=&state.bake_path else{return UnpackResult::Failed};
    if disk_bake_exists(path){return UnpackResult::AlreadyOnDisk;}
    if unpack_bake_to_disk(&packed,path,reports){UnpackResult::Unpacked}else{UnpackResult::Failed}
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn pack_unpack_roundtrip(){
   let dir=std::env::temp_dir().join(format!("bk9_pack_{}",std::process::id()));
   let path=BakePath::from_single_root(&dir);
   std::fs::create_dir_all(&path.meta_dir).unwrap();
   std::fs::write(path.meta_dir.join("00001_00000.json"),b"{}").unwrap();
   assert!(disk_bake_exists(&path));
   let mut reports=Reports::default();
   let packed=pack_bake_from_disk(&path,&mut reports).unwrap();
   assert_eq!(packed.files.len(),1);
   std::fs::remove_dir_all(&dir).unwrap();
   assert!(unpack_bake_to_disk(&packed,&path,&mut reports));
   assert!(disk_bake_exists(&path));
   std::fs::remove_dir_all(&dir).unwrap();
 }
}
