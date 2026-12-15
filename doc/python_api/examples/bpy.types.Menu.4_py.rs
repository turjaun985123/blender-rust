//! Button context menu entry dumping button data.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Menu.4.py";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: bpy Operator/UI_MT_button_context_menu registration (poll/dump/draw logic over stand-ins)";
pub const BL_IDNAME:&str="wm.button_context_test"; pub const BL_LABEL:&str="Run Context Test";
pub fn poll(has_active_object:bool)->bool{ has_active_object }
pub fn dump(obj_repr:&str,attrs:&[(&str,&str)])->Vec<String>{
    attrs.iter().map(|(attr,value)|format!("{obj_repr:?}.{attr} = {value}")).collect() }
#[derive(Clone,Debug,Default,PartialEq)] pub struct ButtonContext{
    pub button_pointer:Option<Vec<(String,String)>>,
    pub button_prop:Option<Vec<(String,String)>>,
    pub button_operator:Option<Vec<(String,String)>> }
pub fn execute(ctx:&ButtonContext)->(&'static str,Vec<String>){
    let mut lines=Vec::new();
    for (name,attrs) in [("button_pointer",&ctx.button_pointer),
        ("button_prop",&ctx.button_prop),("button_operator",&ctx.button_operator)]{
        if let Some(attrs)=attrs{
            let pairs:Vec<(&str,&str)>=attrs.iter()
                .map(|(a,v)|(a.as_str(),v.as_str())).collect();
            lines.extend(dump(name,&pairs)); } }
    ("FINISHED",lines) }
pub fn draw_menu()->Vec<&'static str>{ vec!["separator","operator: wm.button_context_test"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn dump_present_only(){ let ctx=ButtonContext{
        button_prop:Some(vec![("name".into(),"location".into())]),..Default::default()};
        let (result,lines)=execute(&ctx);
        assert_eq!(result,"FINISHED"); assert_eq!(lines.len(),1); } }
