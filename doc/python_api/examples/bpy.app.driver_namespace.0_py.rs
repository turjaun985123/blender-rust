//! Driver namespace initialization order (documentation only).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.driver_namespace.0.py";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written-partial: bpy driver namespace/text-block execution (documented approaches as data)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Approach{ pub method:&'static str,
    pub reliable:bool, pub note:&'static str }
pub const APPROACHES:[Approach;4]=[
    Approach{method:"registered text data-block on startup",reliable:true,
        note:"scripts execute before drivers are evaluated"},
    Approach{method:"text-block execfile of external driver_namespace.py",reliable:true,
        note:"path relative to blend file via __file__, works when library-linked"},
    Approach{method:"--python before blend file loads",reliable:false,
        note:"first evaluation may miss the function, marking driver invalid; opening a file clears namespace"},
    Approach{method:"--python registering load_post handler",reliable:false,
        note:"works in background; opening via file selector will not set up namespace"} ];
pub fn recommended()->Vec<&'static str>{
    APPROACHES.iter().filter(|a|a.reliable).map(|a|a.method).collect() }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn two_reliable(){ assert_eq!(recommended().len(),2); } }
