//! Rust port of `extern/mantaflow/preprocessed/timing.h.reg.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/timing.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Registration{pub class_name:&'static str,pub member:&'static str,pub base:Option<&'static str>}
pub const REGISTRATIONS:&[Registration]=&[
    Registration{class_name:"Timings",member:"Timings",base:Some("PbClass")},
    Registration{class_name:"Timings",member:"Timings (ctor)",base:None},
    Registration{class_name:"Timings",member:"display",base:None},
    Registration{class_name:"Timings",member:"saveMean",base:None},
];
pub fn pb_register_file_16()->&'static [Registration]{REGISTRATIONS}
pub fn find(class_name:&str,member:&str)->Option<&'static Registration>{
 REGISTRATIONS.iter().find(|r|r.class_name==class_name&&r.member==member)}
pub fn members_of(class_name:&str)->Vec<&'static str>{
 REGISTRATIONS.iter().filter(|r|r.class_name==class_name).map(|r|r.member).collect()}

#[cfg(test)] mod tests{use super::*;
 #[test] fn registry_nonempty_and_unique(){
  assert!(!REGISTRATIONS.is_empty());
  for (i,a) in REGISTRATIONS.iter().enumerate(){
   assert!(!REGISTRATIONS[i+1..].iter().any(|b|b.class_name==a.class_name&&b.member==a.member));}}
}
