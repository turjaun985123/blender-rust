//! Doxygen main page and undocumented group.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/doxygen/doxygen.main.h";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Group{ pub id:&'static str,
    pub title:&'static str, pub parents:&'static [&'static str] }
pub const GROUPS:[Group;1]=[
    Group{id:"undoc",title:"Undocumented",parents:&[]}];
pub fn group(id:&str)->Option<&'static Group>{ GROUPS.iter().find(|g|g.id==id) }
pub fn children(parent:&str)->Vec<&'static Group>{
    GROUPS.iter().filter(|g|g.parents.contains(&parent)).collect() }
pub fn roots()->Vec<&'static Group>{ GROUPS.iter().filter(|g|g.parents.is_empty()).collect() }

pub const MAINPAGE_TITLE:&str="Blender";
pub const SECTIONS:[(&str,&str);3]=[("intro","Introduction"),
    ("implinks","Important Links"),("blother","Other")];
pub const LINKS:[&str;3]=["https://developer.blender.org",
    "https://developer.blender.org/docs/","https://www.blender.org"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn table(){ assert_eq!(GROUPS.len(),1);
        assert!(group(GROUPS[0].id).is_some()); } }
