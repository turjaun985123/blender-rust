// Rust port of upstream `source/blender/blenkernel/intern/bake_items_paths.cc` (commit 7d892b4e).
// Self-contained model of the original logic; no verbatim C++.
// Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bake_items_paths.cc";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written";

use std::path::{Path,PathBuf};
pub type SubFrame = f32;
/// `%011.5f` with `.` replaced by `_`, e.g. frame 1.5 -> `00001_50000`.
pub fn frame_to_file_name(frame:SubFrame)->String{
    format!("{frame:011.5}").replace('.',"_")
}
pub fn file_name_to_frame(file_name:&str)->Option<SubFrame>{
    // Upstream `std::stof` parses the longest valid leading float and
    // stops at the first invalid char (e.g. the `.` of `.json` after
    // `00001.50000`); mirror that grammar: sign, digits, one optional
    // fraction, one optional exponent.
    let replaced=file_name.replace('_',".");
    let bytes=replaced.as_bytes();
    let mut end=0;
    if end<bytes.len()&&matches!(bytes[end],b'-'|b'+'){ end+=1; }
    let int_start=end;
    while end<bytes.len()&&bytes[end].is_ascii_digit(){ end+=1; }
    let mut digits=end-int_start;
    if end<bytes.len()&&bytes[end]==b'.'{
        let mut frac=end+1;
        while frac<bytes.len()&&bytes[frac].is_ascii_digit(){ frac+=1; }
        digits+=frac-(end+1);
        end=frac;
    }
    if digits==0{return None;}
    if end<bytes.len()&&matches!(bytes[end],b'e'|b'E'){
        let mut exp=end+1;
        if exp<bytes.len()&&matches!(bytes[exp],b'-'|b'+'){ exp+=1; }
        let exp_start=exp;
        while exp<bytes.len()&&bytes[exp].is_ascii_digit(){ exp+=1; }
        if exp>exp_start{ end=exp; }
    }
    replaced[..end].parse::<SubFrame>().ok()
}
#[derive(Clone, Debug, PartialEq)]
pub struct MetaFile { pub frame:SubFrame, pub path:PathBuf }
pub fn find_sorted_meta_files(meta_dir:&Path)->Vec<MetaFile>{
    let mut out=Vec::new();
    let Ok(entries)=std::fs::read_dir(meta_dir) else { return out; };
    for e in entries.flatten(){
        let path=e.path();
        if path.extension().map(|x|x!="json").unwrap_or(true){ continue; }
        let Some(name)=path.file_name().map(|n|n.to_string_lossy().into_owned()) else{continue};
        if let Some(frame)=file_name_to_frame(&name){ out.push(MetaFile{frame,path}); }
    }
    out.sort_by(|a,b|a.frame.partial_cmp(&b.frame).unwrap_or(std::cmp::Ordering::Equal));
    out
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BakePath { pub bake_dir:PathBuf, pub meta_dir:PathBuf, pub blobs_dir:PathBuf }
impl BakePath{
    pub fn from_single_root(root_dir:&Path)->Self{
        Self{bake_dir:root_dir.to_path_buf(),meta_dir:root_dir.join("meta"),blobs_dir:root_dir.join("blobs")}
    }
    pub fn meta_file_for_frame(&self,frame:SubFrame)->PathBuf{
        self.meta_dir.join(format!("{}.json",frame_to_file_name(frame)))
    }
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn frame_names(){
   assert_eq!(frame_to_file_name(1.5),"00001_50000");
   assert_eq!(file_name_to_frame("00001_50000.json"),Some(1.5));
   assert_eq!(file_name_to_frame("not_a_frame.json"),None);
   let p=BakePath::from_single_root(Path::new("/bake"));
   assert_eq!(p.meta_dir,Path::new("/bake/meta")); assert_eq!(p.blobs_dir,Path::new("/bake/blobs"));
 }
}
