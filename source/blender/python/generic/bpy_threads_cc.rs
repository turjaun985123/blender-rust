//! Bridge port of `source/blender/python/generic/bpy_threads.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/generic/bpy_threads.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


/// Stand-in for an opaque CPython thread-state pointer.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct ThreadState(pub u64);
/// Interpreter state relevant to save/restore decisions.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Interpreter{pub has_thread_state:bool,pub gil_held:bool,pub current:Option<ThreadState>}
impl Interpreter{
    /// Save releases the GIL only when a state exists and the GIL is held;
    /// a null state (quitting) is tolerated instead of aborting.
    pub fn bpy_thread_save(&mut self)->Option<ThreadState>{
        if self.has_thread_state&&self.gil_held{self.gil_held=false;self.current.take()}else{None}
    }
    pub fn bpy_thread_restore(&mut self,tstate:Option<ThreadState>){
        if let Some(t)=tstate{self.current=Some(t);self.has_thread_state=true;self.gil_held=true;}
    }
}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct Frame{pub filename:String,pub line:i32,pub funcname:String}
/// Format a Python stack trace the way the backtrace printer does.
pub fn bpy_thread_backtrace_format(frames:Option<&[Frame]>)->String{
    match frames{
        None=>"No Python thread state available.\n".to_string(),
        Some([])=>"No Python stack trace available.\n".to_string(),
        Some(fs)=>{let mut s="Python stack trace:\n".to_string();for f in fs{s+=&format!("    {}:{} {}\n",f.filename,f.line,f.funcname);}s.push('\n');s}
    }
}
#[cfg(test)] mod tests{use super::*;
#[test]fn save_restore(){let mut i=Interpreter{has_thread_state:true,gil_held:true,current:Some(ThreadState(1))};
let t=i.bpy_thread_save();assert_eq!(t,Some(ThreadState(1)));assert!(!i.gil_held);
i.bpy_thread_restore(t);assert!(i.gil_held);
let mut q=Interpreter::default();assert_eq!(q.bpy_thread_save(),None);}
#[test]fn trace(){assert!(bpy_thread_backtrace_format(None).contains("No Python thread state"));
assert!(bpy_thread_backtrace_format(Some(&[Frame{filename:"a.py".into(),line:3,funcname:"f".into()}])).contains("a.py:3 f"));}}
