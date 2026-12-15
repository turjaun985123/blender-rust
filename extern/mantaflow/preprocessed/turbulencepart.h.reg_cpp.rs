//! Rust port of `extern/mantaflow/preprocessed/turbulencepart.h.reg.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/turbulencepart.h.reg.cpp";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Registration{pub class_name:&'static str,pub member:&'static str,pub base:Option<&'static str>}
pub const REGISTRATIONS:&[Registration]=&[
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"ParticleSystem<TurbulenceParticleData>",base:Some("ParticleBase")},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"ParticleSystem",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"pySize",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"setPos",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"getPos",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"getPosPdata",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"setPosPdata",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"clear",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"advectInGrid",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"projectOutside",base:None},
    Registration{class_name:"ParticleSystem<TurbulenceParticleData>",member:"projectOutOfBnd",base:None},
    Registration{class_name:"TurbulenceParticleSystem",member:"TurbulenceParticleSystem",base:Some("ParticleSystem<TurbulenceParticleData>")},
    Registration{class_name:"TurbulenceParticleSystem",member:"TurbulenceParticleSystem (ctor)",base:None},
    Registration{class_name:"TurbulenceParticleSystem",member:"resetTexCoords",base:None},
    Registration{class_name:"TurbulenceParticleSystem",member:"seed",base:None},
    Registration{class_name:"TurbulenceParticleSystem",member:"synthesize",base:None},
    Registration{class_name:"TurbulenceParticleSystem",member:"deleteInObstacle",base:None},
];
pub fn pb_register_file_21()->&'static [Registration]{REGISTRATIONS}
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
