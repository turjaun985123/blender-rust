//! Generic UIList add/remove/move operators addressed by context data paths, plus draw_ui_list layout builder.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/operators/generic_ui_list.py";
pub const ORIGINAL_LINES:u32=191;
pub const STATUS:&str="written-partial: bpy context path_resolve, UILayout drawing and operator registration";
/// Operator registration table: (class, bl_idname, bl_label, bl_options).
pub const OPERATORS:&[(&str,&str,&str,&[&str])]=&[
    ("UILIST_OT_entry_remove","ui.rigify_list_entry_remove","Remove Selected Entry",&["REGISTER","UNDO","INTERNAL"]),
    ("UILIST_OT_entry_add","ui.rigify_list_entry_add","Add Entry",&["REGISTER","UNDO","INTERNAL"]),
    ("UILIST_OT_entry_move","ui.rigify_list_entry_move","Move Entry",&["REGISTER","UNDO","INTERNAL"]),
];
/// Base operator properties (StringProperty, no defaults).
pub const BASE_PROPERTIES:&[&str]=&["list_context_path","active_index_context_path"];
/// Move direction enum items (identifier, name, description), default UP.
pub const DIRECTION_ITEMS:&[(&str,&str,&str)]=&[("UP","UP","UP"),("DOWN","DOWN","DOWN")];
pub const DIRECTION_DEFAULT:&str="UP";
/// Split a dotted context path into owner path and final attribute,
/// as set_context_attr/draw_ui_list do.
pub fn split_context_path(path:&str)->(String,String){
    match path.rfind('.'){
        Some(i)=>(path[..i].to_string(),path[i+1..].to_string()),
        None=>(String::new(),path.to_string()),
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Direction{Up,Down}
impl Direction{
    pub fn parse(s:&str)->Option<Self>{match s{"UP"=>Some(Self::Up),"DOWN"=>Some(Self::Down),_=>None}}
    pub fn delta(self)->i64{match self{Self::Down=>1,Self::Up=>-1}}
}
/// Remove execute(): drop active entry, clamp index to new last
/// (min(active, len-1) after removal; -1 when the list becomes empty).
pub fn remove_entry<T>(list:&mut Vec<T>,active_index:i64)->i64{
    if active_index>=0&&(active_index as usize)<list.len(){list.remove(active_index as usize);}
    active_index.min(list.len() as i64-1)
}
/// Add execute(): append then move to min(len, active+1) computed
/// before insertion; returns the new active index.
pub fn add_entry<T:Default>(list:&mut Vec<T>,active_index:i64)->i64{
    let to_index=(list.len() as i64).min(active_index+1);
    list.push(T::default());
    let last=list.len()-1;
    if to_index>=0&&(to_index as usize)<list.len()&&last!=to_index as usize{
        let item=list.remove(last);list.insert(to_index as usize,item);
    }
    to_index
}
/// Move execute(): step by direction, wrapping past either end.
pub fn move_entry<T>(list:&mut Vec<T>,active_index:i64,direction:Direction)->i64{
    if list.is_empty(){return active_index;}
    let mut to_index=active_index+direction.delta();
    if to_index>list.len() as i64-1{to_index=0;}
    else if to_index<0{to_index=list.len() as i64-1;}
    if active_index>=0&&(active_index as usize)<list.len()&&active_index!=to_index{
        let item=list.remove(active_index as usize);
        list.insert(to_index as usize,item);
    }
    to_index
}
/// draw_ui_list layout plan: template_list rows, which side buttons
/// appear and their enabled state.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct UiListPlan{
    pub class_name:String,pub list_id:String,pub rows:usize,
    pub show_add:bool,pub remove_enabled:bool,pub menu_class:String,
    pub show_move:bool,pub move_enabled:bool,
}
pub fn draw_plan(class_name:&str,list_context_path:&str,list_len:usize,
    insertion_operators:bool,move_operators:bool,menu_class_name:&str)->UiListPlan{
    UiListPlan{
        class_name:class_name.to_string(),
        // list id is the context path only for the default UI_UL_list
        list_id:if class_name=="UI_UL_list"{list_context_path.to_string()}else{String::new()},
        rows:if list_len>0{4}else{1},
        show_add:insertion_operators,
        remove_enabled:list_len>0,
        menu_class:menu_class_name.to_string(),
        show_move:move_operators&&list_len>0,
        move_enabled:list_len>1,
    }
}
/// Side-button operator wiring: (icon, bl_idname, direction or "").
pub fn side_buttons(plan:&UiListPlan)->Vec<(&'static str,&'static str,&'static str)>{
    let mut out=vec![];
    if plan.show_add{
        out.push(("ADD","ui.rigify_list_entry_add",""));
        out.push(("REMOVE","ui.rigify_list_entry_remove",""));
    }
    if !plan.menu_class.is_empty(){out.push(("DOWNARROW_HLT","",""));}
    if plan.show_move{
        out.push(("TRIA_UP","ui.rigify_list_entry_move","UP"));
        out.push(("TRIA_DOWN","ui.rigify_list_entry_move","DOWN"));
    }
    out
}
pub const CLASSES:&[&str]=&["UILIST_OT_entry_remove","UILIST_OT_entry_add","UILIST_OT_entry_move"];
#[cfg(test)]
mod tests{use super::*;
#[test]fn list_ops(){
    let mut v=vec![1,2,3];assert_eq!(move_entry(&mut v,0,Direction::Up),2);assert_eq!(v,vec![2,3,1]);
    assert_eq!(remove_entry(&mut v,2),1);assert_eq!(v,vec![2,3]);
    let mut w:Vec<i32>=vec![];assert_eq!(add_entry(&mut w,-1),0);assert_eq!(w.len(),1);
    assert_eq!(split_context_path("object.vertex_groups.active_index"),
        ("object.vertex_groups".to_string(),"active_index".to_string()));
}}
