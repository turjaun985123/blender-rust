//! Doxygen groups: internal libraries.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/doxygen/doxygen.intern.h";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Group{ pub id:&'static str,
    pub title:&'static str, pub parents:&'static [&'static str] }
pub const GROUPS:[Group;31]=[
    Group{id:"intern",title:"Internal libraries",parents:&[]},
    Group{id:"intern_atomic",title:"Atomic Operations",parents:&["intern"]},
    Group{id:"intern_clog",title:"C-Logging (CLOG)",parents:&["intern"]},
    Group{id:"intern_eigen",title:"Eigen",parents:&["intern"]},
    Group{id:"intern_glew-mx",title:"GLEW with Multiple Rendering Context's",parents:&["intern"]},
    Group{id:"intern_iksolver",title:"Inverse Kinematics (Solver)",parents:&["intern"]},
    Group{id:"intern_itasc",title:"Inverse Kinematics (ITASC)",parents:&["intern"]},
    Group{id:"intern_libc_compat",title:"libc Compatibility For Linux",parents:&["intern"]},
    Group{id:"intern_locale",title:"Locale",parents:&["intern"]},
    Group{id:"intern_mantaflow",title:"Manta-Flow Fluid Simulation",parents:&["intern"]},
    Group{id:"intern_mem",title:"Guarded Memory (de)allocation",parents:&["intern"]},
    Group{id:"intern_memutil",title:"Memory Utilities (memutil)",parents:&["intern"]},
    Group{id:"intern_mikktspace",title:"MikktSpace",parents:&["intern"]},
    Group{id:"intern_rigidbody",title:"Rigid-Body C-API",parents:&["intern"]},
    Group{id:"intern_sky_model",title:"Sky Model",parents:&["intern"]},
    Group{id:"intern_slim",title:"SLIM Solver for UV Unwrapping",parents:&["intern"]},
    Group{id:"intern_utf_conv",title:"UTF8/UTF16 Conversion (utfconv)",parents:&["intern"]},
    Group{id:"audaspace",title:"Audaspace",parents:&["intern", "undoc"]},
    Group{id:"audcoreaudio",title:"Audaspace CoreAudio",parents:&["audaspace"]},
    Group{id:"audfx",title:"Audaspace FX",parents:&["audaspace"]},
    Group{id:"audopenal",title:"Audaspace OpenAL",parents:&["audaspace"]},
    Group{id:"audpulseaudio",title:"Audaspace PulseAudio",parents:&["audaspace"]},
    Group{id:"audwasapi",title:"Audaspace WASAPI",parents:&["audaspace"]},
    Group{id:"audpython",title:"Audaspace Python",parents:&["audaspace"]},
    Group{id:"audsdl",title:"Audaspace SDL",parents:&["audaspace"]},
    Group{id:"audsrc",title:"Audaspace SRC",parents:&["audaspace"]},
    Group{id:"audffmpeg",title:"Audaspace FFMpeg",parents:&["audaspace"]},
    Group{id:"audfftw",title:"Audaspace FFTW",parents:&["audaspace"]},
    Group{id:"audjack",title:"Audaspace Jack",parents:&["audaspace"]},
    Group{id:"audsndfile",title:"Audaspace sndfile",parents:&["audaspace"]},
    Group{id:"GHOST",title:"GHOST API",parents:&["intern", "GUI"]}];
pub fn group(id:&str)->Option<&'static Group>{ GROUPS.iter().find(|g|g.id==id) }
pub fn children(parent:&str)->Vec<&'static Group>{
    GROUPS.iter().filter(|g|g.parents.contains(&parent)).collect() }
pub fn roots()->Vec<&'static Group>{ GROUPS.iter().filter(|g|g.parents.is_empty()).collect() }
pub const SECTION:(&str,&str)=("internabout","Internal libraries");
pub const TODO_MODULES:[&str;6]=["libmv","cycles","opencolorio","opensubdiv","openvdb","quadriflow"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn table(){ assert_eq!(GROUPS.len(),31);
        assert!(group(GROUPS[0].id).is_some()); } }
