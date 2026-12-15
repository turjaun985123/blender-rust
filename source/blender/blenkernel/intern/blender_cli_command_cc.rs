//! Rust port of upstream `source/blender/blenkernel/intern/blender_cli_command.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_cli_command.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written";

//! Generic CLI `--command` registry. Duplicate ids disable *both*
//! registrations (destructive actions must not run the wrong handler).
use std::sync::Mutex;
pub struct CommandHandler{
    pub id:String,
    pub is_duplicate:bool,
    pub exec:Box<dyn Fn(&[String])->i32+Send>,
}
impl CommandHandler{
    pub fn new(id:&str,exec:impl Fn(&[String])->i32+Send+'static)->Self{
        Self{id:id.into(),is_duplicate:false,exec:Box::new(exec)}
    }
}
pub struct CliCommands{handlers:Vec<CommandHandler>}
impl CliCommands{
    pub fn new()->Self{Self{handlers:Vec::new()}}
    fn lookup_index(&self,id:&str)->Option<usize>{self.handlers.iter().position(|h|h.id==id)}
    pub fn register(&mut self,mut cmd:CommandHandler)->bool{
        let mut is_duplicate=false;
        if let Some(i)=self.lookup_index(&cmd.id){
            eprintln!("warning: registered duplicate command {:?}, this will be inaccessible",cmd.id);
            self.handlers[i].is_duplicate=true;
            is_duplicate=true;
        }
        cmd.is_duplicate=is_duplicate;
        self.handlers.push(cmd);
        !is_duplicate
    }
    /// Unregister by id (first match). If exactly one other duplicate
    /// remains, it becomes usable again.
    pub fn unregister(&mut self,id:&str)->bool{
        let Some(index)=self.lookup_index(id) else{
            eprintln!("failed to unregister command handler");return false;};
        let removed=self.handlers.remove(index);
        if removed.is_duplicate{
            let others:Vec<usize>=self.handlers.iter().enumerate()
                .filter(|(_,h)|h.is_duplicate&&h.id==removed.id).map(|(i,_)|i).collect();
            if others.len()==1{self.handlers[others[0]].is_duplicate=false;}
        }
        true
    }
    pub fn exec(&self,id:&str,argv:&[String])->i32{
        let Some(i)=self.lookup_index(id) else{
            eprintln!("Unrecognized command: {id:?} (see 'help')");return 1;};
        if self.handlers[i].is_duplicate{
            eprintln!("Command: {id:?} was registered multiple times, must be resolved, aborting!");
            return 1;
        }
        (self.handlers[i].exec)(argv)
    }
    pub fn help_text(&mut self)->String{
        self.handlers.sort_by(|a,b|a.id.cmp(&b.id));
        let mut out=String::new();
        for pass in 0..2{
            out.push_str(if pass==0{"Blender Command Listing:\n"}else{"Duplicate Command Listing (ignored):\n"});
            let show_duplicates=pass>0;
            let mut found=false;let mut has_duplicate=false;
            for h in &self.handlers{
                if h.is_duplicate{has_duplicate=true;}
                if h.is_duplicate!=show_duplicates{continue;}
                out.push_str(&format!("\t{}\n",h.id));found=true;
            }
            if !found{out.push_str("\tNone found\n");}
            if pass==0&&!has_duplicate{break;}
        }
        out
    }
    pub fn print_help(&mut self){print!("{}",self.help_text());}
    pub fn free_all(&mut self){self.handlers.clear();}
    pub fn len(&self)->usize{self.handlers.len()}
}
impl Default for CliCommands{fn default()->Self{Self::new()}}
pub static CLI_COMMANDS:Mutex<Option<CliCommands>>=Mutex::new(None);
fn with_registry<R>(f:impl FnOnce(&mut CliCommands)->R)->R{
    let mut guard=CLI_COMMANDS.lock().unwrap();
    f(guard.get_or_insert_with(CliCommands::new))
}
pub fn cli_command_register(cmd:CommandHandler){with_registry(|r|{r.register(cmd);});}
pub fn cli_command_unregister(id:&str)->bool{with_registry(|r|r.unregister(id))}
pub fn cli_command_exec(id:&str,argv:&[String])->i32{with_registry(|r|r.exec(id,argv))}
pub fn cli_command_print_help(){with_registry(|r|r.print_help())}
pub fn cli_command_free_all(){with_registry(|r|r.free_all())}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn duplicates_disabled_then_restored(){
   let mut reg=CliCommands::new();
   assert!(reg.register(CommandHandler::new("render",|_|42)));
   assert!(!reg.register(CommandHandler::new("render",|_|7)));
   assert_eq!(reg.exec("render",&[]),1); // both disabled
   assert!(reg.unregister("render"));
   assert_eq!(reg.exec("render",&[]),7); // survivor re-enabled
   assert_eq!(reg.exec("missing",&[]),1);
   let help=reg.help_text(); assert!(help.contains("\trender\n"));
   reg.free_all(); assert_eq!(reg.len(),0);
 }
}
