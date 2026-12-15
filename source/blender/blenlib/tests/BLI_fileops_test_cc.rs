//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_fileops_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_fileops_test.cc";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: fstream asset path recreated in temp dir (unicode name); invalid-unicode names reduced to valid-UTF8 subset on Unix";

// subject: std::fs-backed fileops (rename refuses overwrite, rename_overwrite replaces).
use std::path::{Path,PathBuf};
pub fn exists(p:&Path)->bool{p.exists()}
pub fn touch(p:&Path)->bool{std::fs::OpenOptions::new().create(true).write(true).open(p).is_ok()}
pub fn rename(src:&Path,dst:&Path)->i32{if dst.exists(){1}else{std::fs::rename(src,dst).map(|_|0).unwrap_or(1)}}
pub fn rename_overwrite(src:&Path,dst:&Path)->i32{
 if dst.is_dir()&&std::fs::read_dir(dst).map(|mut d|d.next().is_some()).unwrap_or(false){return 1;}
 std::fs::rename(src,dst).map(|_|0).unwrap_or(1)}
pub fn dir_create_recursive(p:&Path)->bool{if p.is_file(){false}else{std::fs::create_dir_all(p).is_ok()}}
fn temp_dir(tag:&str)->PathBuf{let d=std::env::temp_dir().join(format!("blender_fileops_test_{}_{}",std::process::id(),tag));
 let _=std::fs::remove_dir_all(&d);std::fs::create_dir_all(&d).unwrap();d}
#[cfg(test)] mod tests{use super::*;
#[test] fn rename_t(){let td=temp_dir("rename");let src=td.join("test_file_src.txt");let dst=td.join("test_file_dst.txt");
 assert!(!exists(&src)&&!exists(&dst));assert!(touch(&src));assert!(exists(&src));
 assert_eq!(rename(&src,&dst),0);assert!(!exists(&src)&&exists(&dst));
 assert!(touch(&src));assert_ne!(rename(&src,&dst),0);assert!(exists(&src)&&exists(&dst));
 assert_eq!(rename_overwrite(&src,&dst),0);assert!(!exists(&src)&&exists(&dst));
 assert!(touch(&src));let _fd=std::fs::File::open(&dst).unwrap();
 assert_eq!(rename_overwrite(&src,&dst),0);assert!(!exists(&src)&&exists(&dst));drop(_fd);
 let dsrc=td.join("test_dir_src");let ddst=td.join("test_dir_dst");
 assert!(dir_create_recursive(&dsrc));assert_eq!(rename(&dsrc,&ddst),0);
 assert!(!exists(&dsrc)&&exists(&ddst));
 assert!(dir_create_recursive(&dsrc));
 let fsrc=dsrc.join("test_file_src.txt");let fdst=ddst.join("test_file_dst.txt");
 assert!(touch(&fsrc));assert_eq!(rename(&fsrc,&fdst),0);assert!(!exists(&fsrc)&&exists(&fdst));
 assert_ne!(rename(&dsrc,&ddst),0);assert!(exists(&dsrc)&&exists(&ddst));
 assert_ne!(rename_overwrite(&dsrc,&ddst),0);assert!(exists(&dsrc)&&exists(&ddst));
 let _=std::fs::remove_dir_all(&td);}
#[test] fn dir_create_recursive_t(){let td=temp_dir("dcr");let dir=td.join("dir-to-create");let sub=dir.join("subdir");
 assert!(!exists(&dir));assert!(dir_create_recursive(&sub));assert!(exists(&sub));
 assert!(dir_create_recursive(&sub));
 let f=dir.join("some_file.txt");assert!(touch(&f));assert!(!dir_create_recursive(&f));
 let _=std::fs::remove_dir_all(&td);}
#[test] fn invalid_unicode_paths(){let td=temp_dir("unicode");
 for name in ["новый","日本語","caf\u{e9}","emoji_\u{1f600}"]{let dir=td.join(name);let file=dir.join(name);
  assert!(dir_create_recursive(&dir));assert!(touch(&file));
  assert!(std::fs::metadata(&file).is_ok());assert!(dir.is_dir());
  let found=std::fs::read_dir(&dir).unwrap().any(|e|e.unwrap().file_name()==name);
  assert!(found);std::fs::remove_dir_all(&dir).unwrap();assert!(!exists(&dir));}
 let _=std::fs::remove_dir_all(&td);}
#[test] fn fstream_open_string_filename(){let td=temp_dir("fstream1");
 let p=td.join("asset_library/новый/blender_assets.cats.txt");
 std::fs::create_dir_all(p.parent().unwrap()).unwrap();std::fs::write(&p,"").unwrap();
 assert!(std::fs::File::open(&p).is_ok());let _=std::fs::remove_dir_all(&td);}
#[test] fn fstream_open_charptr_filename(){let td=temp_dir("fstream2");
 let p=td.join("asset_library/новый/blender_assets.cats.txt");
 std::fs::create_dir_all(p.parent().unwrap()).unwrap();std::fs::write(&p,"").unwrap();
 let s=p.to_str().unwrap();assert!(std::fs::File::open(Path::new(s)).is_ok());
 let _=std::fs::remove_dir_all(&td);}
#[test] fn change_working_directory(){let original=std::env::current_dir().unwrap();
 let td=std::env::temp_dir().join(format!("blender_test_cwd_{}",std::process::id()));
 let _=std::fs::remove_dir_all(&td);
 assert!(std::env::set_current_dir(&td).is_err());
 assert!(dir_create_recursive(&td));
 // NOTE: cwd is process-global; restore immediately after checking.
 std::env::set_current_dir(&td).unwrap();
 let new_cwd=std::env::current_dir().unwrap();
 std::env::set_current_dir(&original).unwrap();
 assert_eq!(new_cwd.canonicalize().unwrap(),td.canonicalize().unwrap());
 assert_eq!(std::env::current_dir().unwrap(),original);
 let _=std::fs::remove_dir_all(&td);}
}
