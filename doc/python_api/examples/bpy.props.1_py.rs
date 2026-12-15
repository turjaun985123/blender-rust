//! Operator + panel with float/bool/string properties.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.1.py";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written-partial: bpy Operator/Panel registration and ops call (property/report/draw logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct PropertyExample{ pub my_float:f64,
    pub my_bool:bool, pub my_string:String }
impl Default for PropertyExample{ fn default()->Self{
    Self{my_float:0.0,my_bool:false,my_string:String::new()} } }
pub const BL_IDNAME:&str="object.property_example"; pub const BL_LABEL:&str="Property Example";
pub const BL_OPTIONS:[&str;2]=["REGISTER","UNDO"];
impl PropertyExample{
    pub fn execute(&self)->(&'static str,String){
        ("FINISHED",format!("F: {:.2}  B: {}  S: {:?}",self.my_float,self.my_bool,self.my_string)) }
    pub fn panel_props(object_location_x:Option<f64>)->Self{
        Self{my_float:object_location_x.unwrap_or(327.0),my_bool:true,
            my_string:"Shouldn't that be 47?".into()} } }
pub const PANEL:(&str,&str,&str,&str)=("object_PT_property_example","VIEW_3D","UI","Tool");
pub fn demo_call()->PropertyExample{ PropertyExample{my_float:47.0,my_bool:true,
    my_string:"Shouldn't that be 327?".into()} }
pub fn registration()->Vec<&'static str>{ vec![
    "register_class(OBJECT_OT_property_example)","register_class(OBJECT_PT_property_example)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn execute_and_panel(){ assert_eq!(demo_call().execute().0,"FINISHED");
        assert!(demo_call().execute().1.contains("F: 47.00"));
        assert_eq!(PropertyExample::panel_props(None).my_float,327.0);
        assert_eq!(PropertyExample::panel_props(Some(1.5)).my_float,1.5); } }
