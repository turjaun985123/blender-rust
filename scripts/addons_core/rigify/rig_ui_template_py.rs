//! Rig UI script generator: PanelExpression/PanelLayout code builders and ScriptGenerator assembling the generated rig UI script.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rig_ui_template.py";
pub const ORIGINAL_LINES:u32=1451;
pub const STATUS:&str="written-partial: bpy text datablock creation/exec and verbatim generated-script template bodies";
use std::collections::BTreeSet;
/// Imports written at the top of every generated UI script, in order.
pub const UI_IMPORTS:&[&str]=&[
    "import bpy","import math","import json","import collections","import traceback",
    "from math import pi","from bpy.props import StringProperty",
    "from mathutils import Euler, Matrix, Quaternion, Vector",
    "from rna_prop_ui import rna_idprop_quote_path",
];
/// Template fragments as metadata (name, generated classes, generated
/// functions, idname prefixes): bodies are generated Python and are
/// represented by their interface, not copied verbatim.
pub const TEMPLATES:&[(&str,&[&str],&[&str],&[&str])]=&[
    ("UI_BASE_UTILITIES",&[],&["perpendicular_vector","rotation_difference","find_min_range","ternarySearch","flatten_children"],&[]),
    ("UTILITIES_FUNC_COMMON_IK_FK",&[],&["get_pose_matrix_in_other_space","convert_pose_matrix_via_rest_delta","convert_pose_matrix_via_pose_delta","get_local_pose_matrix","set_pose_translation","set_pose_rotation","set_pose_scale","match_pose_translation","match_pose_rotation","match_pose_scale","correct_rotation","correct_scale","match_pole_target","parse_bone_names"],&[]),
    ("UTILITIES_FUNC_OLD_ARM_FKIK",&[],&["fk2ik_arm","ik2fk_arm"],&[]),
    ("UTILITIES_FUNC_OLD_LEG_FKIK",&[],&["fk2ik_leg","ik2fk_leg"],&[]),
    ("UTILITIES_FUNC_OLD_POLE",&[],&["rotPoleToggle"],&[]),
    ("UTILITIES_OP_OLD_ARM_FKIK",&["Rigify_Arm_FK2IK","Rigify_Arm_IK2FK"],&[],&["pose.rigify_arm_fk2ik_","pose.rigify_arm_ik2fk_"]),
    ("UTILITIES_OP_OLD_LEG_FKIK",&["Rigify_Leg_FK2IK","Rigify_Leg_IK2FK"],&[],&["pose.rigify_leg_fk2ik_","pose.rigify_leg_ik2fk_"]),
    ("UTILITIES_OP_OLD_POLE",&["Rigify_Rot2PoleSwitch"],&[],&["pose.rigify_rot2pole_"]),
    ("UI_SLIDERS",&["RigUI"],&[],&["VIEW3D_PT_rig_ui_"]),
    ("UI_BAKE_SETTINGS",&["RigBakeSettings"],&[],&["VIEW3D_PT_rig_bake_settings_"]),
    ("UI_LAYERS_PANEL",&["RigLayers"],&[],&["VIEW3D_PT_rig_layers_"]),
];
/// Registration groups composed from the fragments above.
pub const REGISTER_OP_OLD_ARM_FKIK:&[&str]=&["Rigify_Arm_FK2IK","Rigify_Arm_IK2FK"];
pub const REGISTER_OP_OLD_LEG_FKIK:&[&str]=&["Rigify_Leg_FK2IK","Rigify_Leg_IK2FK"];
pub const REGISTER_OP_OLD_POLE:&[&str]=&["Rigify_Rot2PoleSwitch"];
pub const UI_REGISTER:&[&str]=&["RigUI","RigLayers"];
pub const UI_REGISTER_BAKE_SETTINGS:&[&str]=&["RigBakeSettings"];
/// Generated panels: (class, bl_idname prefix, bl_label); all are
/// VIEW_3D / UI region / Item category, rig_id appended to idname.
pub const PANELS:&[(&str,&str,&str)]=&[
    ("RigUI","VIEW3D_PT_rig_ui_","Rig Main Properties"),
    ("RigBakeSettings","VIEW3D_PT_rig_bake_settings_","Rig Bake Settings"),
    ("RigLayers","VIEW3D_PT_rig_layers_","Rig Layers"),
];
pub const PANEL_SPACE_TYPE:&str="VIEW_3D";
pub const PANEL_REGION_TYPE:&str="UI";
pub const PANEL_CATEGORY:&str="Item";
/// Legacy snap operator labels/options inside the templates.
pub const LEGACY_OPERATORS:&[(&str,&str,&str)]=&[
    ("Rigify_Arm_FK2IK","pose.rigify_arm_fk2ik_","Rigify Snap FK arm to IK"),
    ("Rigify_Arm_IK2FK","pose.rigify_arm_ik2fk_","Rigify Snap IK arm to FK"),
    ("Rigify_Leg_FK2IK","pose.rigify_leg_fk2ik_","Rigify Snap FK leg to IK"),
    ("Rigify_Leg_IK2FK","pose.rigify_leg_ik2fk_","Rigify Snap IK leg to FK"),
    ("Rigify_Rot2PoleSwitch","pose.rigify_rot2pole_","Rotation - Pole toggle"),
];
/// Runtime expression string builder (PanelExpression). Binary ops
/// parenthesize; repr of the other side is inserted as-is. Casting to
/// bool is an error in the original.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PanelExpression(pub String);
impl PanelExpression{
    pub fn new(expr:&str)->Self{Self(expr.to_string())}
    fn bin(&self,op:&str,other:&str)->Self{Self(format!("({} {} {})",self.0,op,other))}
    fn rbin(&self,op:&str,other:&str)->Self{Self(format!("({} {} {})",other,op,self.0))}
    pub fn add(&self,o:&str)->Self{self.bin("+",o)}
    pub fn sub(&self,o:&str)->Self{self.bin("-",o)}
    pub fn mul(&self,o:&str)->Self{self.bin("*",o)}
    pub fn matmul(&self,o:&str)->Self{self.bin("@",o)}
    pub fn truediv(&self,o:&str)->Self{self.bin("/",o)}
    pub fn floordiv(&self,o:&str)->Self{self.bin("//",o)}
    pub fn modulo(&self,o:&str)->Self{self.bin("%",o)}
    pub fn lshift(&self,o:&str)->Self{self.bin("<<",o)}
    pub fn rshift(&self,o:&str)->Self{self.bin(">>",o)}
    pub fn bitand(&self,o:&str)->Self{self.bin("&",o)}
    pub fn bitxor(&self,o:&str)->Self{self.bin("^",o)}
    pub fn bitor(&self,o:&str)->Self{self.bin("|",o)}
    pub fn radd(&self,o:&str)->Self{self.rbin("+",o)}
    pub fn rsub(&self,o:&str)->Self{self.rbin("-",o)}
    pub fn rmul(&self,o:&str)->Self{self.rbin("*",o)}
    pub fn rmatmul(&self,o:&str)->Self{self.rbin("@",o)}
    pub fn rtruediv(&self,o:&str)->Self{self.rbin("/",o)}
    pub fn rfloordiv(&self,o:&str)->Self{self.rbin("//",o)}
    pub fn rmodulo(&self,o:&str)->Self{self.rbin("%",o)}
    pub fn rlshift(&self,o:&str)->Self{self.rbin("<<",o)}
    pub fn rrshift(&self,o:&str)->Self{self.rbin(">>",o)}
    pub fn rbitand(&self,o:&str)->Self{self.rbin("&",o)}
    pub fn rbitxor(&self,o:&str)->Self{self.rbin("^",o)}
    pub fn rbitor(&self,o:&str)->Self{self.rbin("|",o)}
    pub fn neg(&self)->Self{Self(format!("-{}",self.0))}
    pub fn pos(&self)->Self{Self(format!("+{}",self.0))}
    pub fn abs(&self)->Self{Self(format!("abs({})",self.0))}
    pub fn invert(&self)->Self{Self(format!("~{}",self.0))}
    pub fn round(&self,digits:Option<i64>)->Self{
        Self(format!("round({}, {})",self.0,digits.map(|d|d.to_string()).unwrap_or_else(||"None".to_string())))
    }
    pub fn trunc(&self)->Self{Self(format!("trunc({})",self.0))}
    pub fn floor(&self)->Self{Self(format!("floor({})",self.0))}
    pub fn ceil(&self)->Self{Self(format!("ceil({})",self.0))}
    pub fn lt(&self,o:&str)->Self{self.bin("<",o)}
    pub fn le(&self,o:&str)->Self{self.bin("<=",o)}
    pub fn eq_expr(&self,o:&str)->Self{self.bin("==",o)}
    pub fn ne_expr(&self,o:&str)->Self{self.bin("!=",o)}
    pub fn gt(&self,o:&str)->Self{self.bin(">",o)}
    pub fn ge(&self,o:&str)->Self{self.bin(">=",o)}
    pub fn to_bool(&self)->Result<bool,String>{
        Err("This object wraps an expression, not a value; casting to boolean is meaningless".to_string())
    }
    /// PanelReferenceExpression indexing/attribute/get.
    pub fn index(&self,item_repr:&str)->Self{Self(format!("{}[{}]",self.0,item_repr))}
    pub fn attr(&self,item:&str)->Self{Self(format!("{}.{}",self.0,item))}
    pub fn get(&self,item_repr:&str,default_repr:&str)->Self{
        Self(format!("{}.get({}, {})",self.0,item_repr,default_repr))
    }
}
pub fn expr_bone(bone_name:&str)->PanelExpression{
    PanelExpression(format!("pose_bones[{:?}]",bone_name))
}
pub fn expr_and(exprs:&[&str])->PanelExpression{PanelExpression(format!("({})",exprs.join(" and ")))}
pub fn expr_or(exprs:&[&str])->PanelExpression{PanelExpression(format!("({})",exprs.join(" or ")))}
pub fn expr_if_else(condition:&str,true_expr:&str,false_expr:&str)->PanelExpression{
    PanelExpression(format!("({} if {} else {})",true_expr,condition,false_expr))
}
pub fn expr_call(func:&str,exprs:&[&str])->PanelExpression{
    PanelExpression(format!("{}({})",func,exprs.join(", ")))
}
/// quote_parameters(): positional reprs then name=repr pairs.
pub fn quote_parameters(positional:&[String],named:&[(String,String)])->String{
    let mut parts:Vec<String>=positional.to_vec();
    parts.extend(named.iter().map(|(k,v)|format!("{}={}",k,v)));
    parts.join(", ")
}
pub fn indent_lines(lines:&[String],indent:usize)->Vec<String>{
    if indent>0{let prefix=" ".repeat(indent);lines.iter().map(|l|format!("{}{}",prefix,l)).collect()}
    else{lines.to_vec()}
}
/// Layout tree node (PanelLayout). Children are lines or sub-layouts;
/// adding a line clears the empty flag up the parent chain (modeled by
/// is_empty propagation in get_lines/clear_empty callers).
#[derive(Debug,Clone,PartialEq)]
pub enum LayoutItem{Line(String),Child(Box<PanelLayout>)}
#[derive(Debug,Clone,PartialEq)]
pub struct PanelLayout{
    pub index:usize,pub layout:String,pub header:Vec<String>,
    pub items:Vec<LayoutItem>,pub indent:usize,pub is_empty:bool,
    /// Bone-set restriction for BoneSetPanelLayout/RigPanelLayout.
    pub bones:BTreeSet<String>,pub kind:LayoutKind,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum LayoutKind{Plain,BoneSet,RigPanel}
impl PanelLayout{
    pub fn new(index:usize)->Self{
        Self{index,layout:layout_var(index),header:vec![],items:vec![],indent:0,
            is_empty:true,bones:BTreeSet::new(),kind:LayoutKind::Plain}
    }
    pub fn clear_empty(&mut self){self.is_empty=false;}
    pub fn add_line(&mut self,line:&str){
        self.items.push(LayoutItem::Line(line.to_string()));
        if self.is_empty{self.clear_empty();}
    }
    pub fn wrap_lines(&self,lines:Vec<String>)->Vec<String>{
        let mut out=self.header.clone();
        out.extend(indent_lines(&lines,self.indent));
        out
    }
    pub fn get_lines(&self)->Vec<String>{
        let mut lines=vec![];
        for item in &self.items{
            match item{LayoutItem::Line(l)=>lines.push(l.clone()),
                LayoutItem::Child(c)=>lines.extend(c.get_lines())}
        }
        if lines.is_empty(){vec![]}else{self.wrap_lines(lines)}
    }
    /// custom_prop(): layout.prop(pose_bones['bone'], '["prop"]', ...)
    pub fn custom_prop(&mut self,bone_name:&str,prop_name:&str,params:&[(String,String)]){
        let quoted=format!("{:?}",format!("[{:?}]",prop_name));
        let param_str=quote_parameters(&[quoted],params);
        let line=format!("{}.prop(pose_bones[{:?}], {})",self.layout,bone_name,param_str);
        self.add_line(&line);
    }
    /// operator(): optional properties become props.* assignments.
    pub fn operator(&mut self,operator_name:&str,params:&[(String,String)],
        properties:&[(String,String)]){
        let param_str=quote_parameters(&[format!("{:?}",operator_name)],params);
        let call=format!("{}.operator({})",self.layout,param_str);
        if properties.is_empty(){self.add_line(&call);}
        else{
            self.add_line(&format!("props = {}",call));
            for (k,v) in properties{self.add_line(&format!("props.{} = {}",k,v));}
        }
    }
    pub fn nested(&mut self,method:&str,params:&[(String,String)])->usize{
        let param_str=quote_parameters(&[],params);
        let mut sub=PanelLayout::new(self.index+1);
        sub.header.push(format!("{} = {}.{}({})",sub.layout,self.layout,method,param_str));
        self.items.push(LayoutItem::Child(Box::new(sub)));
        self.items.len()-1
    }
    pub fn row(&mut self,params:&[(String,String)])->usize{self.nested("row",params)}
    pub fn column(&mut self,params:&[(String,String)])->usize{self.nested("column",params)}
    pub fn split(&mut self,params:&[(String,String)])->usize{self.nested("split",params)}
    /// set_layout_property asserts index > 0 (not the root layout).
    pub fn set_layout_property(&mut self,prop:&str,value_repr:&str)->Result<(),String>{
        if self.index==0{return Err("Don't change properties on the root layout".to_string());}
        let line=format!("{}.{} = {}",self.layout,prop,value_repr);
        self.add_line(&line);Ok(())
    }
}
pub fn layout_var(index:usize)->String{
    if index==0{"layout".to_string()}else{format!("group{}",index)}
}
/// BoneSet wrap: guard with is_selected(bones) unless the set equals
/// the parent rig panel set. RigPanel wrap always guards and emits a
/// separator first.
pub fn bone_set_wrap(bones:&BTreeSet<String>,parent_bones:&BTreeSet<String>,lines:Vec<String>)->Vec<String>{
    if bones!=parent_bones{
        let mut out=vec![format!("if is_selected({{{}}})",bones.iter()
            .map(|b|format!("{:?}",b)).collect::<Vec<_>>().join(", "))];
        out.extend(indent_lines(&lines,4));out
    }else{lines}
}
pub fn rig_panel_wrap(bones:&BTreeSet<String>,lines:Vec<String>)->Vec<String>{
    let mut out=vec![format!("if is_selected({{{}}})",bones.iter()
        .map(|b|format!("{:?}",b)).collect::<Vec<_>>().join(", "))];
    let mut inner=vec!["emit_rig_separator()".to_string()];
    inner.extend(lines);
    out.extend(indent_lines(&inner,4));out
}
/// ScriptGenerator state and finalize() assembly order.
#[derive(Debug,Clone,Default)]
pub struct ScriptGenerator{
    pub ui_scripts:Vec<String>,pub ui_imports:Vec<String>,
    pub ui_utilities:Vec<String>,pub ui_register:Vec<String>,
    pub ui_register_drivers:Vec<String>,
    pub ui_register_props:Vec<(String,String)>,
    pub use_bake_settings:bool,pub rig_id:String,
}
pub const SCRIPT_GENERATOR_PRIORITY:i64=-100;
impl ScriptGenerator{
    pub fn new(rig_id:&str)->Self{
        Self{ui_imports:UI_IMPORTS.iter().map(|s|s.to_string()).collect(),
            ui_register:UI_REGISTER.iter().map(|s|s.to_string()).collect(),
            rig_id:rig_id.to_string(),..Default::default()}
    }
    pub fn add_panel_code(&mut self,items:&[&str]){self.ui_scripts.extend(items.iter().map(|s|s.to_string()));}
    pub fn add_imports(&mut self,items:&[&str]){self.ui_imports.extend(items.iter().map(|s|s.to_string()));}
    pub fn add_utilities(&mut self,items:&[&str]){self.ui_utilities.extend(items.iter().map(|s|s.to_string()));}
    pub fn register_classes(&mut self,items:&[&str]){self.ui_register.extend(items.iter().map(|s|s.to_string()));}
    pub fn register_driver_functions(&mut self,items:&[&str]){self.ui_register_drivers.extend(items.iter().map(|s|s.to_string()));}
    pub fn register_property(&mut self,name:&str,definition:&str){
        self.ui_register_props.push((name.to_string(),definition.to_string()));
    }
    /// use_bake_settings: first caller pulls in bake utilities/classes.
    pub fn use_bake_settings(&mut self)->bool{
        if self.use_bake_settings{return false;}
        self.use_bake_settings=true;true
    }
    /// finalize() section order; bake settings panel/register entries
    /// are prepended when used, layers panel always follows sliders.
    pub fn finalize_sections(&self,panel_count:usize)->Vec<&'static str>{
        let mut out=vec!["imports","base_utilities","utilities","sliders"];
        if !self.ui_scripts.is_empty(){out.push("raw_panel_code");out.push("reset_separator_counter");}
        if panel_count>0{out.push("rig_panels");}
        if self.use_bake_settings{out.push("bake_settings");}
        out.extend(["layers_panel","rna_prop_register_funcs","register","unregister","register_call"]);
        out
    }
    /// Dedupe preserving order (OrderedDict.fromkeys).
    pub fn dedupe(items:&[String])->Vec<String>{
        let mut seen=BTreeSet::new();let mut out=vec![];
        for i in items{if seen.insert(i.clone()){out.push(i.clone());}}
        out
    }
    pub fn script_name(obj_name:&str)->String{format!("{}_ui.py",obj_name)}
}
#[cfg(test)]
mod tests{use super::*;
#[test]fn expression_and_layout(){
    let e=PanelExpression::new("x");
    assert_eq!(e.add("1").0,"(x + 1)");
    assert_eq!(e.rsub("1").0,"(1 - x)");
    assert!(e.to_bool().is_err());
    assert_eq!(layout_var(0),"layout");assert_eq!(layout_var(2),"group2");
    let mut root=PanelLayout::new(0);
    root.add_line("layout.label(text='hi')");
    assert!(!root.is_empty);
    assert_eq!(root.get_lines().len(),1);
    let mut gen=ScriptGenerator::new("abc");
    assert!(gen.use_bake_settings());assert!(!gen.use_bake_settings());
    assert!(gen.finalize_sections(1).contains(&"bake_settings"));
}}
