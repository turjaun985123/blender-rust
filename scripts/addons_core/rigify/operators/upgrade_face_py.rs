
//! Upgrade legacy faces.super_face metarig to the modular skin face: new master/glue bones, reparent, layers, rig types.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/operators/upgrade_face.py";
pub const ORIGINAL_LINES:u32=457;
pub const STATUS:&str="written-partial: bpy edit-bone creation, roll alignment and layer assignment execution";
pub const OPERATOR_IDNAME:&str="pose.rigify_upgrade_face";
pub const OPERATOR_LABEL:&str="Upgrade Face Rig";
pub const OPERATOR_DESCRIPTION:&str="Upgrades the legacy super_face rig type to the new modular face. This preserves compatibility with existing weight painting, but not animation";
pub const OPERATOR_OPTIONS:&[&str]=&["UNDO"];
/// find_face_bone(): pose bone 'face' with rigify type faces.super_face.
pub fn find_face_bone(face_bone_exists:bool,rigify_type:&str)->Option<&'static str>{
    if face_bone_exists&&rigify_type=="faces.super_face"{Some("face")}else{None}
}
pub fn poll(is_armature:bool,face_bone_exists:bool,rigify_type:&str)->bool{
    is_armature&&find_face_bone(face_bone_exists,rigify_type).is_some()
}
/// One process_all() row. Empty/None fields mean "not specified":
/// parent None leaves parenting alone, rig None leaves type alone,
/// layer "" defaults to 2 (secondary) in set_layers.
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct ProcessRow{
    pub bone:&'static str,pub parent:Option<&'static str>,pub rig:Option<&'static str>,
    pub layer:&'static str,pub pri_layer:&'static str,pub sec_layer:&'static str,
    pub connect:bool,pub connect_ends:&'static str,pub priority:i64,pub middle:i64,
    pub sharpen:&'static str,pub falloff:&'static str,pub spherical:&'static str,
    pub scale:bool,pub glue_copy:f64,pub glue_reparent:bool,
    pub bbone_mapping_mode:Option<&'static str>,pub params:&'static str,
    pub only_if_in_name_map:&'static str,
}
/// Full process_all table in source order (107 rows; the conditional
/// nose_end_glue row runs only when that bone was created).
pub const PROCESS_TABLE:&[ProcessRow]=&[
    ProcessRow{bone:"face",parent:None,rig:None,layer:"*",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose",parent:None,rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:1,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.002",parent:Some("nose_master"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:1,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.004",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.T.L",parent:Some("jaw_master"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"[0, 90]",falloff:"[0.7, 1, 0.1]",spherical:"[True, False, True]",scale:true,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.T.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:Some("CURVED"),params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.B.L",parent:Some("jaw_master"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"[0, 90]",falloff:"[0.7, 1, 0.1]",spherical:"[True, False, True]",scale:true,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.B.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:Some("CURVED"),params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw",parent:Some("jaw_master"),rig:Some("skin.basic_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"chin",parent:Some("jaw_master"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"chin.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.L",parent:None,rig:Some("basic.super_copy"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"super_copy_widget_type='sphere'",only_if_in_name_map:""},
    ProcessRow{bone:"ear.L.001",parent:Some("ear.L"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.L.002",parent:Some("ear.L"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.L.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.L.004",parent:Some("ear.L"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.R",parent:None,rig:Some("basic.super_copy"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"super_copy_widget_type='sphere'",only_if_in_name_map:""},
    ProcessRow{bone:"ear.R.001",parent:Some("ear.R"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.R.002",parent:Some("ear.R"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.R.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"ear.R.004",parent:Some("ear.R"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.T.R",parent:Some("jaw_master"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"[0, 90]",falloff:"[0.7, 1, 0.1]",spherical:"[True, False, True]",scale:true,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.T.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:Some("CURVED"),params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.B.R",parent:Some("jaw_master"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"[0, 90]",falloff:"[0.7, 1, 0.1]",spherical:"[True, False, True]",scale:true,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lip.B.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:Some("CURVED"),params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.L",parent:None,rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.L.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.L.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.L",parent:Some("eye.L"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"1",connect:false,connect_ends:"''",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"[False, True, False]",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.L.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.L.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.L",parent:Some("eye.L"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"1",connect:false,connect_ends:"''",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.L.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.L.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.R",parent:None,rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.R.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.R.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.R",parent:Some("eye.R"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"1",connect:false,connect_ends:"''",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"[False, True, False]",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.R.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.T.R.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.R",parent:Some("eye.R"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"1",connect:false,connect_ends:"''",priority:0,middle:2,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.R.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid.B.R.003",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.L",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.L.001",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.L.002",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"temple.L",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"False",priority:1,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw.L",parent:Some("jaw_master"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"chin.L",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.B.L",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.B.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.L",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.L.001",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.L.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.L.003",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.R",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.R.001",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"forehead.R.002",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"temple.R",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"False",priority:1,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw.R",parent:Some("jaw_master"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"chin.R",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.B.R",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'next'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.B.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.R",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.R.001",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"True",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.R.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.T.R.003",parent:Some("face"),rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"eye.L",parent:None,rig:Some("face.skin_eye"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"eye.R",parent:None,rig:Some("face.skin_eye"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.T.L",parent:None,rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.T.L.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.L",parent:Some("brow.B.L.004"),rig:None,layer:"",pri_layer:"",sec_layer:"",connect:true,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.L.001",parent:Some("nose_master"),rig:Some("skin.basic_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.T.R",parent:None,rig:Some("skin.basic_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek.T.R.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.R",parent:Some("brow.B.R.004"),rig:None,layer:"",pri_layer:"",sec_layer:"",connect:true,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose.R.001",parent:Some("nose_master"),rig:Some("skin.basic_chain"),layer:"1",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"teeth.T",parent:None,rig:Some("basic.super_copy"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"super_copy_widget_type='teeth'",only_if_in_name_map:""},
    ProcessRow{bone:"teeth.B",parent:Some("jaw_master"),rig:Some("basic.super_copy"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"super_copy_widget_type='teeth'",only_if_in_name_map:""},
    ProcessRow{bone:"tongue",parent:Some("jaw_master"),rig:Some("face.basic_tongue"),layer:"",pri_layer:"0",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"tongue.001",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"tongue.002",parent:None,rig:None,layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"jaw_master",parent:Some("face"),rig:Some("face.skin_jaw"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"jaw_mouth_influence=1.0",only_if_in_name_map:""},
    ProcessRow{bone:"nose_master",parent:Some("face"),rig:Some("basic.super_copy"),layer:"0",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"super_copy_widget_type='diamond';make_deform=False",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.L.004",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"[-10, 1, 0]",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow.B.R.004",parent:Some("face"),rig:Some("skin.stretchy_chain"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"'prev'",priority:0,middle:0,sharpen:"''",falloff:"[-10, 1, 0]",spherical:"''",scale:false,glue_copy:0.0,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow_glue.B.L.002",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.25,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"brow_glue.B.R.002",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.25,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid_glue.B.L.002",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.1,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"lid_glue.B.R.002",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.1,glue_reparent:false,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek_glue.T.L.001",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.5,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"cheek_glue.T.R.001",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.5,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose_glue.L.001",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.2,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose_glue.R.001",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.2,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose_glue.004",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.2,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"chin_end_glue.001",parent:Some("jaw_master"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.5,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:""},
    ProcessRow{bone:"nose_end_glue.004",parent:Some("face"),rig:Some("skin.glue"),layer:"",pri_layer:"",sec_layer:"",connect:false,connect_ends:"''",priority:0,middle:0,sharpen:"''",falloff:"''",spherical:"''",scale:false,glue_copy:0.5,glue_reparent:true,bbone_mapping_mode:None,params:"",only_if_in_name_map:"nose_end_glue.004"},
];
pub fn process_rows(name_map_has_nose_end_glue:bool)->Vec<&'static ProcessRow>{
    PROCESS_TABLE.iter().filter(|r|r.only_if_in_name_map.is_empty()||name_map_has_nose_end_glue).collect()
}
/// connect_ends_map: prev/next/True to (start,end) connect flags.
pub fn connect_ends_flags(spec:&str)->Option<(bool,bool)>{
    match spec{"prev"=>Some((true,false)),"next"=>Some((false,true)),"True"=>Some((true,true)),_=>None}
}
/// Layer table keys: 0 main, 1 primary, 2 secondary, '*' union.
/// set_layers defaults layer=2; pri/sec layer options are set only
/// when they differ from the main layers (else cleared to None).
pub fn layer_key(row:&ProcessRow)->&str{if row.layer.is_empty(){"2"}else{row.layer}}
pub fn layer_option_value<'a>(option_layers:&'a str,main_layers:&str)->Option<&'a str>{
    if option_layers!=main_layers{Some(option_layers)}else{None}
}
/// set_rig(): skin chains get orientation bone 'face'; sharpen angles
/// are degrees converted to radians; scale sets falloff_scale only for
/// stretchy chains plus use_scale all-true; glue sets relink + tail
/// glue constraint COPY_LOCATION_OWNER with the given influence.
pub fn needs_orientation_bone(rig:&str)->bool{
    matches!(rig,"skin.basic_chain"|"skin.stretchy_chain"|"skin.anchor")
}
pub fn sharpen_radians(degrees:(f64,f64))->(f64,f64){(degrees.0.to_radians(),degrees.1.to_radians())}
#[derive(Debug,Clone,PartialEq)]
pub struct GlueSettings{pub relink_constraints:bool,pub use_tail:bool,pub tail_reparent:bool,
    pub constraint:&'static str,pub influence:f64}
pub fn glue_settings(glue_copy:f64,glue_reparent:bool)->Option<GlueSettings>{
    if glue_copy==0.0{None}else{Some(GlueSettings{relink_constraints:true,use_tail:true,
        tail_reparent:glue_reparent,constraint:"COPY_LOCATION_OWNER",influence:glue_copy})}
}
/// New master bones: jaw_master midpoint of jaw.L/R heads to jaw tail;
/// nose_master midpoint of nose.L/R.001 heads, tail offset -Y by
/// max(1.5*nose_width, 2*nose_length); both roll 0.
pub fn midpoint(a:[f64;3],b:[f64;3])->[f64;3]{[(a[0]+b[0])/2.0,(a[1]+b[1])/2.0,(a[2]+b[2])/2.0]}
pub fn nose_master_tail(head:[f64;3],nose_width:f64,nose_length:f64)->[f64;3]{
    [head[0],head[1]-(1.5*nose_width).max(2.0*nose_length),head[2]]
}
/// align_bones chains whose rolls are twist-aligned sequentially.
pub const ALIGN_CHAINS:&[&[&str]]=&[
    &["ear.L","ear.L.001","ear.L.002","ear.L.003","ear.L.004"],
    &["ear.R","ear.R.001","ear.R.002","ear.R.003","ear.R.004"],
    &["cheek.B.L","cheek.B.L.001","brow.T.L","brow.T.L.001","brow.T.L.002","brow.T.L.003"],
    &["cheek.B.R","cheek.B.R.001","brow.T.R","brow.T.R.001","brow.T.R.002","brow.T.R.003"],
    &["cheek.T.L","cheek.T.L.001"],
    &["cheek.T.R","cheek.T.R.001"],
    &["temple.L","jaw.L","jaw.L.001","chin.L"],
    &["temple.R","jaw.R","jaw.R.001","chin.R"],
    &["brow.B.L","brow.B.L.001","brow.B.L.002","brow.B.L.003","nose.L"],
    &["brow.B.R","brow.B.R.001","brow.B.R.002","brow.B.R.003","nose.R"],
];
/// Bridge bones: (name, from bone, from end, to bone, to end, roll spec).
/// 'mix' averages endpoint rolls; numbers are degrees. Glue bridges go
/// head-to-head with roll -45 for R names, +45 otherwise.
pub const BRIDGES:&[(&str,&str,&str,&str,&str,&str)]=&[
    ("brow.B.L.004","brow.B.L.003","tail","nose.L","head","mix"),
    ("brow.B.R.004","brow.B.R.003","tail","nose.R","head","mix"),
    ("brow_glue.B.L.002","brow.B.L.002","head","brow.T.L.002","head","45"),
    ("brow_glue.B.R.002","brow.B.R.002","head","brow.T.R.002","head","-45"),
    ("lid_glue.B.L.002","lid.B.L.002","head","cheek.T.L.001","head","45"),
    ("lid_glue.B.R.002","lid.B.R.002","head","cheek.T.R.001","head","-45"),
    ("cheek_glue.T.L.001","cheek.T.L.001","head","cheek.B.L.001","head","45"),
    ("cheek_glue.T.R.001","cheek.T.R.001","head","cheek.B.R.001","head","-45"),
    ("nose_glue.L.001","nose.L.001","head","lip.T.L.001","head","45"),
    ("nose_glue.R.001","nose.R.001","head","lip.T.R.001","head","-45"),
    ("nose_glue.004","nose.004","head","lip.T.L","head","45"),
    ("chin_end_glue.001","chin.001","tail","lip.B.L","head","45"),
];
pub fn bridge_roll(spec:&str,from_roll:f64,to_roll:f64)->f64{
    if spec=="mix"{(from_roll+to_roll)/2.0}
    else{spec.parse::<f64>().unwrap_or(0.0).to_radians()}
}
pub fn glue_bridge_roll(name:&str)->f64{if name.contains('R'){-45.0}else{45.0}}
/// is_same_pos: distance below 2*NodeMerger.epsilon counts as overlap;
/// bridge() errors on overlap, and nose_end_glue is skipped (nose.004
/// tail snapped instead) when its endpoints already coincide.
pub fn is_same_pos(distance:f64,epsilon:f64)->bool{distance<2.0*epsilon}
pub fn bridge_error(from:&str,from_end:&str,to:&str,to_end:&str)->String{
    format!("Locations of {} {} and {} {} overlap.",from,from_end,to,to_end)
}
/// update_face_rig() phase order.
pub const UPDATE_PHASES:&[&str]=&[
    "object_mode","read_face_layers","edit_mode","make_new_bones",
    "parent_all","object_mode","check_all","set_rig_all","set_layers_all",
    "show_union_collections",
];
pub fn check_bone(name:&str,exists:bool)->Result<(),String>{
    if exists{Ok(())}else{Err(format!("Bone '{}' not found",name))}
}
#[cfg(test)]
mod tests{use super::*;
#[test]fn table_and_logic(){
    assert_eq!(PROCESS_TABLE.len(),107);
    assert_eq!(process_rows(false).len(),106);
    assert_eq!(connect_ends_flags("prev"),Some((true,false)));
    assert!(needs_orientation_bone("skin.basic_chain"));
    assert_eq!(glue_bridge_roll("nose_glue.R.001"),-45.0);
    assert!(poll(true,true,"faces.super_face"));
}}
