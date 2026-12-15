//! Rigify UI: complete panel/operator/menu registration tables + logic.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/ui.py";
pub const ORIGINAL_LINES: u32 = 1848;
pub const STATUS: &str = "written-partial: bpy Panel/Operator drawing and execution, rig generation";
use std::collections::{BTreeMap,BTreeSet};
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct UiClass{pub name:&'static str,pub bases:&'static [&'static str],
    pub bl_idname:&'static str,pub bl_label:&'static str,pub bl_description:&'static str,
    pub bl_space_type:&'static str,pub bl_region_type:&'static str,
    pub bl_context:&'static str,pub bl_parent_id:&'static str,
    pub bl_category:&'static str,pub bl_options:&'static [&'static str],
    pub properties:&'static [(&'static str,&'static str)],
    pub methods:&'static [&'static str]}

pub const UI_CLASSES:&[UiClass]=&[
 UiClass{name:"DATA_PT_rigify",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Rigify",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"DATA_PT_rigify_advanced",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Advanced",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"DATA_PT_rigify",bl_category:"",bl_options:&["DEFAULT_CLOSED"],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"DATA_PT_rigify_samples",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Samples",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"DATA_PT_rigify",bl_category:"",bl_options:&["DEFAULT_CLOSED"],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"DATA_UL_rigify_bone_collections",bases:&["UIList"],bl_idname:"",bl_label:"",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[],methods:&["filter_items","draw_item"]},
 UiClass{name:"DATA_PT_rigify_collection_list",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Bone Collection UI",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"DATA_PT_rigify",bl_category:"",bl_options:&["DEFAULT_CLOSED"],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"DATA_PT_rigify_collection_ui",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"UI Layout",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"DATA_PT_rigify_collection_list",bl_category:"",bl_options:&[],properties:&[],methods:&["poll","draw_btn_block","draw"]},
 UiClass{name:"DATA_OT_rigify_collection_select",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_collection_select",bl_label:"Make Collection Active",bl_description:"Make this collection active",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO_GROUPED"],properties:&[("index","IntProperty(name='Index')")],methods:&["button","poll","execute"]},
 UiClass{name:"DATA_OT_rigify_collection_set_ui_row",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_collection_set_ui_row",bl_label:"Move/Delete Button",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("index","IntProperty(name='Index')"),("row","IntProperty(name='Row')"),("select","BoolProperty(name='Select')")],methods:&["poll","description","execute"]},
 UiClass{name:"DATA_OT_rigify_collection_add_ui_row",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_collection_add_ui_row",bl_label:"Add/Remove UI Rows",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("row","IntProperty(name='Row')"),("add","BoolProperty(name='Add')")],methods:&["poll","description","execute"]},
 UiClass{name:"DATA_OT_rigify_add_color_sets",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_add_color_sets",bl_label:"Rigify Add Standard Color Sets",bl_description:"Add the predefined color sets included with Rigify",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_use_standard_colors",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_use_standard_colors",bl_label:"Get active/selected colors from current Blender theme",bl_description:"Set the color palette to match Blender's active theme for selected and active bones",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_apply_selection_colors",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_apply_selection_colors",bl_label:"Rigify Apply user defined active/select colors",bl_description:"Apply the active/selected colors above to all color sets below",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_color_set_add",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_color_set_add",bl_label:"Add Color Set",bl_description:"Add New Rigify Color Set",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_color_set_add_theme",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_color_set_add_theme",bl_label:"Rigify Add Color Set from Theme",bl_description:"Add the color set from the bone theme on the left",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["REGISTER","UNDO"],properties:&[("theme","EnumProperty(items=(('THEME01', 'Theme 01', ''), ('THEME02', 'Theme 02', ''), ('THEME03', 'Theme 03', ''), ('THEME04', 'Theme 04', ''), ('THEME05', 'Theme 05', ''), ('THEME06', 'Theme 06', ''), ('THEME07', 'Theme 07', ''")],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_color_set_remove",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_color_set_remove",bl_label:"Rigify Remove Color Set",bl_description:"Remove the active color set from the list",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("idx","IntProperty()")],methods:&["poll","execute"]},
 UiClass{name:"DATA_OT_rigify_color_set_remove_all",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_color_set_remove_all",bl_label:"Rigify Remove All Color Sets",bl_description:"Remove All Color Sets",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"DATA_UL_rigify_color_sets",bases:&["bpy.types.UIList"],bl_idname:"",bl_label:"",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[],methods:&["draw_item"]},
 UiClass{name:"DATA_MT_rigify_color_sets_context_menu",bases:&["bpy.types.Menu"],bl_idname:"",bl_label:"Rigify Color Sets Specials",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[],methods:&["draw"]},
 UiClass{name:"DATA_PT_rigify_color_sets",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Color Sets",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"data",bl_parent_id:"DATA_PT_rigify",bl_category:"",bl_options:&["DEFAULT_CLOSED"],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"BONE_PT_rigify_buttons",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Rigify Type",bl_description:"",bl_space_type:"PROPERTIES",bl_region_type:"WINDOW",bl_context:"bone",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"VIEW3D_PT_tools_rigify_dev",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Rigify Dev Tools",bl_description:"",bl_space_type:"VIEW_3D",bl_region_type:"UI",bl_context:"",bl_parent_id:"",bl_category:"Rigify",bl_options:&[],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"VIEW3D_PT_rigify_animation_tools",bases:&["bpy.types.Panel"],bl_idname:"",bl_label:"Rigify Animation Tools",bl_description:"",bl_space_type:"VIEW_3D",bl_region_type:"UI",bl_context:"posemode",bl_parent_id:"",bl_category:"Rigify",bl_options:&[],properties:&[],methods:&["poll","draw"]},
 UiClass{name:"Generate",bases:&["bpy.types.Operator"],bl_idname:"pose.rigify_generate",bl_label:"Rigify Generate Rig",bl_description:"Generate a rig from the active metarig armature",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"UpgradeMetarigTypes",bases:&["bpy.types.Operator"],bl_idname:"pose.rigify_upgrade_types",bl_label:"Rigify Upgrade Metarig Types",bl_description:"Upgrade the Rigify types on the active metarig armature",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["execute"]},
 UiClass{name:"UpgradeMetarigLayers",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_upgrade_layers",bl_label:"Rigify Upgrade Metarig Layers",bl_description:"Upgrade the metarig from bone layers to bone collections",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["execute"]},
 UiClass{name:"ValidateMetarigLayers",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_validate_layers",bl_label:"Validate Collection References",bl_description:"Ensure that the settings on each component in this armature refer to a bone collection that actually exists.\nRun this both before and after joining two metarig armature objects to avoid glitches.",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"Sample",bases:&["bpy.types.Operator"],bl_idname:"armature.metarig_sample_add",bl_label:"Add Metarig Sample",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("metarig_type","StringProperty(name='Type', description='Name of the rig type to generate a sample of', maxlen=128, options={'SKIP_SAVE'})")],methods:&["poll","draw","invoke","execute"]},
 UiClass{name:"EncodeMetarig",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_encode_metarig",bl_label:"Rigify Encode Metarig",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"EncodeMetarigSample",bases:&["bpy.types.Operator"],bl_idname:"armature.rigify_encode_metarig_sample",bl_label:"Rigify Encode Metarig Sample",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"VIEW3D_MT_rigify",bases:&["bpy.types.Menu"],bl_idname:"VIEW3D_MT_rigify",bl_label:"Rigify",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&[],properties:&[("append","Callable"),("remove","Callable")],methods:&["draw"]},
 UiClass{name:"EncodeWidget",bases:&["bpy.types.Operator"],bl_idname:"mesh.rigify_encode_mesh_widget",bl_label:"Rigify Encode Widget",bl_description:"",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[],methods:&["poll","execute"]},
 UiClass{name:"OBJECT_OT_IK2FK",bases:&["bpy.types.Operator"],bl_idname:"rigify.ik2fk",bl_label:"IK2FK",bl_description:"Snaps IK limb on FK",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL"],properties:&[],methods:&["execute"]},
 UiClass{name:"OBJECT_OT_FK2IK",bases:&["bpy.types.Operator"],bl_idname:"rigify.fk2ik",bl_label:"FK2IK",bl_description:"Snaps FK limb on IK",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL"],properties:&[],methods:&["execute"]},
 UiClass{name:"OBJECT_OT_TransferFKtoIK",bases:&["bpy.types.Operator"],bl_idname:"rigify.transfer_fk_to_ik",bl_label:"Transfer FK anim to IK",bl_description:"Transfer FK animation to IK bones",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL"],properties:&[],methods:&["execute"]},
 UiClass{name:"OBJECT_OT_TransferIKtoFK",bases:&["bpy.types.Operator"],bl_idname:"rigify.transfer_ik_to_fk",bl_label:"Transfer IK anim to FK",bl_description:"Transfer IK animation to FK bones",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL"],properties:&[],methods:&["execute"]},
 UiClass{name:"OBJECT_OT_ClearAnimation",bases:&["bpy.types.Operator"],bl_idname:"rigify.clear_animation",bl_label:"Clear Animation",bl_description:"Clear animation for FK or IK bones",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL","UNDO"],properties:&[("anim_type","StringProperty()")],methods:&["execute"]},
 UiClass{name:"OBJECT_OT_Rot2Pole",bases:&["bpy.types.Operator"],bl_idname:"rigify.rotation_pole",bl_label:"Rotation - Pole toggle",bl_description:"Toggles IK chain between rotation and pole target",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["INTERNAL"],properties:&[("bone_name","StringProperty(default='')"),("window","StringProperty(default='ALL')"),("toggle","BoolProperty(default=True)"),("value","BoolProperty(default=True)"),("bake","BoolProperty(default=True)")],methods:&["execute"]},
 UiClass{name:"POSE_OT_rigify_collection_ref_add",bases:&["bpy.types.Operator"],bl_idname:"pose.rigify_collection_ref_add",bl_label:"Add Bone Collection Reference",bl_description:"Add a new row to the bone collection reference list",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("prop_name","StringProperty(name='Property Name')")],methods:&["poll","execute"]},
 UiClass{name:"POSE_OT_rigify_collection_ref_remove",bases:&["bpy.types.Operator"],bl_idname:"pose.rigify_collection_ref_remove",bl_label:"Remove Bone Collection Reference",bl_description:"Remove this row from the bone collection reference list",bl_space_type:"",bl_region_type:"",bl_context:"",bl_parent_id:"",bl_category:"",bl_options:&["UNDO"],properties:&[("prop_name","StringProperty(name='Property Name')"),("index","IntProperty(name='Entry Index')")],methods:&["poll","execute"]},
];
pub const CLASSES:&[&str]=&["DATA_OT_rigify_add_color_sets","DATA_OT_rigify_use_standard_colors","DATA_OT_rigify_apply_selection_colors","DATA_OT_rigify_color_set_add","DATA_OT_rigify_color_set_add_theme","DATA_OT_rigify_color_set_remove","DATA_OT_rigify_color_set_remove_all","DATA_UL_rigify_color_sets","DATA_MT_rigify_color_sets_context_menu","DATA_PT_rigify","DATA_PT_rigify_advanced","DATA_PT_rigify_color_sets","DATA_UL_rigify_bone_collections","DATA_PT_rigify_collection_list","DATA_PT_rigify_collection_ui","DATA_OT_rigify_collection_select","DATA_OT_rigify_collection_set_ui_row","DATA_OT_rigify_collection_add_ui_row","DATA_PT_rigify_samples","BONE_PT_rigify_buttons","VIEW3D_PT_rigify_animation_tools","VIEW3D_PT_tools_rigify_dev","Generate","UpgradeMetarigTypes","UpgradeMetarigLayers","ValidateMetarigLayers","Sample","VIEW3D_MT_rigify","EncodeMetarig","EncodeMetarigSample","EncodeWidget","OBJECT_OT_FK2IK","OBJECT_OT_IK2FK","OBJECT_OT_TransferFKtoIK","OBJECT_OT_TransferIKtoFK","OBJECT_OT_ClearAnimation","OBJECT_OT_Rot2Pole","POSE_OT_rigify_collection_ref_add","POSE_OT_rigify_collection_ref_remove"];
pub const THEME_ITEMS:&[(&str,&str,&str)]=&[("THEME01","Theme 01",""),("THEME02","Theme 02",""),("THEME03","Theme 03",""),("THEME04","Theme 04",""),("THEME05","Theme 05",""),("THEME06","Theme 06",""),("THEME07","Theme 07",""),("THEME08","Theme 08",""),("THEME09","Theme 09",""),("THEME10","Theme 10",""),("THEME11","Theme 11",""),("THEME12","Theme 12",""),("THEME13","Theme 13",""),("THEME14","Theme 14",""),("THEME15","Theme 15",""),("THEME16","Theme 16",""),("THEME17","Theme 17",""),("THEME18","Theme 18",""),("THEME19","Theme 19",""),("THEME20","Theme 20","")];
pub fn ui_class(name:&str)->Option<&'static UiClass>{ UI_CLASSES.iter().find(|c|c.name==name) }
pub fn build_type_list(rigs:&BTreeMap<String,String>,active_feature_set:&str,
    enabled_modules:usize)->Vec<String>{
    rigs.iter().filter(|(_,feature_set)|
        active_feature_set=="all"||active_feature_set==feature_set.as_str()||enabled_modules==0)
        .map(|(name,_)|name.clone()).collect() }
pub const WARNING_CHECK_PROPS:&[&str]=&["IK_follow","root/parent","FK_limb_follow","IK_Stretch"];
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct MetarigPanelState{pub needs_upgrade:bool,pub show_warning:bool,
    pub show_update:bool,pub show_not_updatable:bool,pub show_upgrade_face:bool,
    pub old_rig:String,pub old_bone:String,pub enable_generate:bool}
pub fn metarig_panel_state(needs_upgrade:bool,bone_props:&[Vec<String>],
    bone_types:&[(String,String)],outdated:&BTreeMap<String,String>)->MetarigPanelState{
    let mut s=MetarigPanelState{needs_upgrade,..Default::default()};
    if needs_upgrade{ return s; }
    s.show_warning=bone_props.iter().any(|props|
        props.iter().any(|p|WARNING_CHECK_PROPS.contains(&p.as_str())));
    for (bone,rig) in bone_types{
        s.old_rig=rig.clone();
        if let Some(new)=outdated.get(rig){
            s.old_bone=bone.clone();
            if !new.is_empty(){ s.show_update=true; }
            else{ s.show_update=false; s.show_not_updatable=true; break; }
        } else if rig=="faces.super_face"{ s.show_upgrade_face=true; }
    }
    s.enable_generate=!(s.show_not_updatable||s.show_update);
    s
}
pub fn generate_button_text(has_target_rig:bool)->&'static str{
    if has_target_rig{"Re-Generate Rig"}else{"Generate Rig"} }
/// Bone-collection UIList filtering/sorting.
pub fn filter_bone_collections(names:&[String],filter_name:&str,invert:bool,
    sort_alpha:bool,tree_order:&[String])->(Vec<bool>,Vec<usize>){
    let flags=if filter_name.is_empty(){ vec![true;names.len()] }
        else{ names.iter().map(|n|{
            let m=n.to_lowercase().contains(&filter_name.to_lowercase());
            if invert{!m}else{m} }).collect() };
    let indices=if sort_alpha{
        let mut idx:Vec<usize>=(0..names.len()).collect();
        idx.sort_by(|&a,&b|names[a].cmp(&names[b])); idx
    } else {
        names.iter().map(|n|tree_order.iter().position(|t|t==n).unwrap_or(usize::MAX)).collect()
    };
    (flags,indices)
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CollectionUiRow{pub row_id:i64,pub items:Vec<usize>,
    pub show_add:bool,pub show_remove:bool}
pub fn collection_ui_rows(ui_rows:&[(usize,i64)])->(Vec<CollectionUiRow>,Vec<usize>,bool){
    let mut row_table:BTreeMap<i64,Vec<usize>>=BTreeMap::new();
    let mut has_buttons=false;
    for (idx,row) in ui_rows{
        row_table.entry(*row).or_default().push(*idx);
        if *row>0{has_buttons=true;}
    }
    let last_row=row_table.keys().max().copied().unwrap_or(0);
    let mut rows=vec![];
    for row_id in 1..last_row+2{
        rows.push(CollectionUiRow{row_id,
            items:row_table.get(&row_id).cloned().unwrap_or_default(),
            show_add:row_id<last_row+1,show_remove:row_id<last_row});
    }
    (rows,row_table.get(&0).cloned().unwrap_or_default(),has_buttons)
}
pub fn collection_set_ui_row_description(row:i64)->&'static str{
    if row==0{"Remove this button from the UI panel"}
    else{"Move the active button to this UI panel row"} }
pub fn collection_add_ui_row_description(add:bool)->&'static str{
    if add{"Insert a new row before this one, shifting buttons down"}
    else{"Remove this row, shifting buttons up"} }
pub fn shift_ui_rows(rows:&mut [i64],row:i64,add:bool){
    for r in rows.iter_mut(){ if *r>=row{ *r+=if add{1}else{-1}; } } }
#[derive(Debug,Clone,PartialEq)]
pub struct ColorSet{pub name:String,pub normal:[f64;3],pub select:[f64;3],
    pub active:[f64;3],pub standard_colors_lock:bool}
pub const STANDARD_COLOR_SETS:&[(&str,[f64;3])]=&[
 ("Root",[0.43529415130615234,0.18431372940540314,0.41568630933761597]),
 ("IK",[0.6039215922355652,0.0,0.0]),
 ("Special",[0.9568628072738647,0.7882353663444519,0.0470588281750679]),
 ("Tweak",[0.03921568766236305,0.21176472306251526,0.5803921818733215]),
 ("FK",[0.11764706671237946,0.5686274766921997,0.03529411926865578]),
 ("Extra",[0.9686275124549866,0.250980406999588,0.0941176563501358])];
pub const STANDARD_SELECT:[f64;3]=[0.3140000104904175,0.7839999794960022,1.0];
pub const STANDARD_ACTIVE:[f64;3]=[0.5490000247955322,1.0,1.0];
pub fn add_standard_color_sets(existing:&mut Vec<ColorSet>){
    for (name,normal) in STANDARD_COLOR_SETS{
        if existing.iter().any(|c|c.name==*name){continue;}
        existing.push(ColorSet{name:name.to_string(),normal:*normal,
            select:STANDARD_SELECT,active:STANDARD_ACTIVE,standard_colors_lock:true});
    }
}
pub fn apply_selection_colors(sets:&mut [ColorSet],select:[f64;3],active:[f64;3]){
    for c in sets{ c.select=select; c.active=active; } }
pub fn theme_color_id(theme:&str)->Option<usize>{
    theme.strip_prefix("THEME")?.parse::<usize>().ok().and_then(|n|n.checked_sub(1)) }
/// Remove color set idx; fix collection color_set_id references (1-based).
pub fn remove_color_set(sets:&mut Vec<ColorSet>,idx:usize,coll_ids:&mut [i64]){
    if idx<sets.len(){ sets.remove(idx); }
    for id in coll_ids.iter_mut(){
        if *id==idx as i64+1{ *id=0; }
        else if *id>idx as i64+1{ *id-=1; } }
}
pub fn remove_all_color_sets(sets:&mut Vec<ColorSet>,coll_ids:&mut [i64]){
    sets.clear(); for id in coll_ids{ *id=0; } }
pub fn is_metarig(has_obj:bool,obj_type:&str,has_rig_id:bool,rigify_types:&[&str])->bool{
    has_obj&&obj_type=="ARMATURE"&&!has_rig_id&&rigify_types.iter().any(|t|!t.is_empty()) }
pub fn generate_poll(has_ui_buttons:bool)->Result<(),&'static str>{
    if has_ui_buttons{Ok(())}else{Err(
        "No bone collections have UI buttons assigned - please check the Bone Collections UI sub-panel")} }
pub fn rigify_report_message(module_file:&str,exception_message:&str)->Vec<String>{
    // reversed for Blender menu display
    let stem=module_file.rsplit('/').next().unwrap_or(module_file)
        .strip_suffix(".py").unwrap_or(module_file);
    let first=if stem.starts_with("__"){"Incorrect armature...".to_string()}
        else{format!("Incorrect armature for type '{}'",stem)};
    vec![exception_message.to_string(),first]
}
pub fn encode_text_block_name(kind:&str)->&'static str{
    match kind{"metarig"=>"metarig.py","sample"=>"metarig_sample.py",_=>"widget.py"} }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct LimbNames{pub limb_type:String,pub controls:Vec<String>,
    pub ik_ctrl:Vec<String>,pub parent:String,pub pole:String,pub values:Vec<String>}
impl LimbNames{
    pub fn matches(&self,bone:&str)->bool{
        self.values.iter().any(|v|v==bone)||self.controls.iter().any(|v|v==bone)
            ||self.ik_ctrl.iter().any(|v|v==bone) }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SnapCall{pub operator:String,pub kwargs:BTreeMap<String,String>,
    pub select:Vec<String>,pub check_bones:Vec<String>}
pub fn fk_to_ik_call(names:&LimbNames,rig_id:&str)->SnapCall{
    let c=&names.controls; let ik=&names.ik_ctrl;
    if names.limb_type=="arm"{
        SnapCall{operator:format!("rigify_arm_ik2fk_{}",rig_id),
            kwargs:BTreeMap::from([
                ("uarm_fk".into(),c[1].clone()),("farm_fk".into(),c[2].clone()),
                ("hand_fk".into(),c[3].clone()),("uarm_ik".into(),c[0].clone()),
                ("farm_ik".into(),ik[1].clone()),("hand_ik".into(),c[4].clone()),
                ("pole".into(),names.pole.clone()),("main_parent".into(),names.parent.clone())]),
            select:vec![c[0].clone(),c[4].clone(),names.pole.clone(),names.parent.clone()],
            check_bones:vec![c[0].clone(),c[1].clone(),c[2].clone(),c[3].clone(),c[4].clone(),
                names.pole.clone(),names.parent.clone()]}
    } else {
        SnapCall{operator:format!("rigify_leg_ik2fk_{}",rig_id),
            kwargs:BTreeMap::from([
                ("thigh_fk".into(),c[1].clone()),("shin_fk".into(),c[2].clone()),
                ("foot_fk".into(),c[3].clone()),("mfoot_fk".into(),c[7].clone()),
                ("thigh_ik".into(),c[0].clone()),("shin_ik".into(),ik[1].clone()),
                ("foot_ik".into(),c[6].clone()),("pole".into(),names.pole.clone()),
                ("footroll".into(),c[5].clone()),("mfoot_ik".into(),ik[2].clone()),
                ("main_parent".into(),names.parent.clone())]),
            select:vec![c[0].clone(),c[6].clone(),c[5].clone(),names.pole.clone(),names.parent.clone()],
            check_bones:vec![c[0].clone(),c[1].clone(),c[2].clone(),c[3].clone(),c[6].clone(),
                c[5].clone(),names.pole.clone(),names.parent.clone()]}
    }
}
pub fn ik_to_fk_call(names:&LimbNames,rig_id:&str)->SnapCall{
    let c=&names.controls; let ik=&names.ik_ctrl;
    if names.limb_type=="arm"{
        SnapCall{operator:format!("rigify_arm_fk2ik_{}",rig_id),
            kwargs:BTreeMap::from([
                ("uarm_fk".into(),c[1].clone()),("farm_fk".into(),c[2].clone()),
                ("hand_fk".into(),c[3].clone()),("uarm_ik".into(),c[0].clone()),
                ("farm_ik".into(),ik[1].clone()),("hand_ik".into(),c[4].clone())]),
            select:vec![c[1].clone(),c[2].clone(),c[3].clone()],
            check_bones:vec![c[0].clone(),c[1].clone(),c[2].clone(),c[3].clone(),c[4].clone(),
                names.pole.clone(),names.parent.clone()]}
    } else {
        SnapCall{operator:format!("rigify_leg_fk2ik_{}",rig_id),
            kwargs:BTreeMap::from([
                ("thigh_fk".into(),c[1].clone()),("shin_fk".into(),c[2].clone()),
                ("foot_fk".into(),c[3].clone()),("mfoot_fk".into(),c[7].clone()),
                ("thigh_ik".into(),c[0].clone()),("shin_ik".into(),ik[1].clone()),
                ("foot_ik".into(),ik[2].clone()),("mfoot_ik".into(),ik[2].clone())]),
            select:vec![c[1].clone(),c[2].clone(),c[3].clone()],
            check_bones:vec![c[0].clone(),c[1].clone(),c[2].clone(),c[3].clone(),c[6].clone(),
                c[5].clone(),names.pole.clone(),names.parent.clone()]}
    }
}
pub fn frames_for_window(window:&str,current:f64,keyed:&[f64])->Vec<f64>{
    if window=="ALL"{keyed.to_vec()}else{vec![current]} }
pub fn clear_animation_bones(groups:&BTreeMap<String,LimbNames>,anim_type:&str)->Vec<String>{
    let mut bones=vec![];
    for names in groups.values(){
        let c=&names.controls;
        if names.limb_type=="arm"{
            if anim_type=="IK"{bones.extend([c[0].clone(),c[4].clone()]);}
            else if anim_type=="FK"{bones.extend([c[1].clone(),c[2].clone(),c[3].clone()]);}
        } else {
            if anim_type=="IK"{bones.extend([c[0].clone(),c[6].clone(),c[5].clone(),c[4].clone()]);}
            else if anim_type=="FK"{bones.extend([c[1].clone(),c[2].clone(),c[3].clone(),c[4].clone()]);}
        }
    }
    bones
}
pub fn rot_pole_new_value(current:bool,toggle:bool,value:bool)->bool{
    if toggle{!current}else{value} }
pub fn animation_tools_poll(rig_id:&str,has_arm:bool,has_leg:bool)->bool{
    !rig_id.is_empty()&&(has_arm||has_leg) }
pub fn register_plan()->Vec<String>{
    let mut v=vec!["animation_register".to_string()];
    v.extend(CLASSES.iter().map(|c|format!("register_class:{}",c)));
    v.push("VIEW3D_MT_editor_menus.append:draw_rigify_menu".into());
    v.push("VIEW3D_MT_edit_mesh.prepend:draw_mesh_edit_menu".into());
    v.push("rot_mode.register".into());
    v
}
pub fn unregister_plan()->Vec<String>{
    let mut v=vec!["rot_mode.unregister".to_string()];
    v.extend(CLASSES.iter().map(|c|format!("unregister_class:{}",c)));
    v.push("VIEW3D_MT_editor_menus.remove:draw_rigify_menu".into());
    v.push("VIEW3D_MT_edit_mesh.remove:draw_mesh_edit_menu".into());
    v.push("animation_unregister".into());
    v
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn ui(){
  assert_eq!(UI_CLASSES.len(),39); assert_eq!(CLASSES.len(),39);
  assert_eq!(ui_class("Generate").unwrap().bl_idname,"pose.rigify_generate");
  assert_eq!(THEME_ITEMS.len(),20);
  let mut sets=vec![]; add_standard_color_sets(&mut sets);
  assert_eq!(sets.len(),6); add_standard_color_sets(&mut sets); assert_eq!(sets.len(),6);
  let mut rows=vec![1,2,3]; shift_ui_rows(&mut rows,2,true); assert_eq!(rows,vec![1,3,4]);
  assert_eq!(register_plan().len(),43);
 } }
