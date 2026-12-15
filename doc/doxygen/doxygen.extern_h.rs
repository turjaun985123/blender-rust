//! Doxygen groups: external libraries.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/doxygen/doxygen.extern.h";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Group{ pub id:&'static str,
    pub title:&'static str, pub parents:&'static [&'static str] }
pub const GROUPS:[Group;3]=[
    Group{id:"extern",title:"External libraries",parents:&[]},
    Group{id:"curve_fit",title:"Curve Fitting Library",parents:&["extern"]},
    Group{id:"bullet",title:"Bullet Physics Library",parents:&["extern"]}];
pub fn group(id:&str)->Option<&'static Group>{ GROUPS.iter().find(|g|g.id==id) }
pub fn children(parent:&str)->Vec<&'static Group>{
    GROUPS.iter().filter(|g|g.parents.contains(&parent)).collect() }
pub fn roots()->Vec<&'static Group>{ GROUPS.iter().filter(|g|g.parents.is_empty()).collect() }
pub const SECTION:(&str,&str)=("externabout","External libraries");
pub const NOTE:&str="extern/ libraries developed separately, updated when necessary";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn table(){ assert_eq!(GROUPS.len(),3);
        assert!(group(GROUPS[0].id).is_some()); } }
