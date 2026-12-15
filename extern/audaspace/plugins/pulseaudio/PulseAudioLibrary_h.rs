//! Rust port of `extern/audaspace/plugins/pulseaudio/PulseAudioLibrary.h`.
//! Third-party license: Apache-2.0 (Audaspace, Joerg Mueller et al.).
//! Self-contained model of the public types/signatures and core logic; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "extern/audaspace/plugins/pulseaudio/PulseAudioLibrary.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

/// Declaration of load_pulseaudio(); dynamic loading of libpulse: candidate sonames tried in order.
pub const LIBRARY_NAMES:&[&str]=&[
 "libpulse.so.0",
 "libpulse.so",
];
#[derive(Clone,Debug,PartialEq,Eq)] pub enum LoadError{NotFound{tried:Vec<String>},MissingSymbols(Vec<String>)}
#[derive(Clone,Debug)] pub struct LoadedLibrary{pub name:String,pub resolved:Vec<String>}
impl LoadedLibrary{pub fn has(&self,symbol:&str)->bool{self.resolved.iter().any(|s|s==symbol)}}
/// Resolve `required` against symbols a candidate library exports.
pub fn resolve(name:&str,exported:&[&str],required:&[&str])->Result<LoadedLibrary,LoadError>{
 let missing:Vec<String>=required.iter().filter(|r|!exported.contains(r)).map(|s|s.to_string()).collect();
 if missing.is_empty(){Ok(LoadedLibrary{name:name.to_string(),
   resolved:required.iter().map(|s|s.to_string()).collect()})}
 else{Err(LoadError::MissingSymbols(missing))}}
#[cfg(test)] mod tests{use super::*;#[test] fn resolve_ok(){
 assert!(resolve(LIBRARY_NAMES[0],&["a","b"],&["a"]).is_ok());
 assert!(matches!(resolve("x",&["a"],&["b"]),Err(LoadError::MissingSymbols(_))));}}
