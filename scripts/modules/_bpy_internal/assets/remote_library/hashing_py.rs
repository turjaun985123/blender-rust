//! File hashing helpers for remote asset libraries.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_internal/assets/remote_library/hashing.py";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: bpy cachedir/version and disk-file-hash-service SHA256 omitted (hasher is a stand-in callback); URL/hash-string logic ported";

use std::path::PathBuf;
pub fn hash_file<F:FnOnce()->String>(sha256_hex:F)->String{format!("SHA256:{}",sha256_hex())}
/// `_dfhs_storage_path`: `{cachedir}/{major}.{minor}/file_hashes/dfhs` (bpy values supplied).
pub fn dfhs_storage_path(cachedir:&str,version:(u32,u32))->PathBuf{
 PathBuf::from(cachedir).join(format!("{}.{}/file_hashes",version.0,version.1)).join("dfhs")}
pub fn percent_quote(s:&str)->String{let mut out=String::new();
 for b in s.bytes(){match b{b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'_'|b'.'|b'-'|b'~'=>out.push(b as char),
  _=>out.push_str(&format!("%{b:02X}"))}}out}
/// Append `hash=` (type prefix stripped) to a URL with the right separator.
pub fn url(base:&str,hash_with_type:&str)->String{
 if hash_with_type.is_empty(){return base.to_string();}
 let value=match hash_with_type.split_once(':'){Some((_,v))=>v,None=>hash_with_type};
 let sep=if base.contains('?'){'&'}else{'?'};
 format!("{base}{sep}hash={}",percent_quote(value))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn urls(){assert_eq!(url("http://localhost/","sha256:the-hash"),"http://localhost/?hash=the-hash");
  assert_eq!(url("http://x/?a=1","sha256:h"),"http://x/?a=1&hash=h");
  assert_eq!(url("http://x/",""),"http://x/");}}
