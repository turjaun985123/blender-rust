//! Keyframing/curve/bake/snap/clear utilities as owned-data logic.
//! Embedded operator script strings are modelled as Rust plans, not copied.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/animation.py";
pub const ORIGINAL_LINES: u32 = 1024;
pub const STATUS: &str = "written-partial: bpy FCurves/operators/keyframe insertion, embedded script generation";
use std::collections::{BTreeMap,BTreeSet};
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Keyframe{pub frame:f64,pub value:f64,pub interpolation:String}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct FCurve{pub data_path:String,pub array_index:i64,
    pub keyframe_points:Vec<Keyframe>,pub is_empty:bool}
impl FCurve{ pub fn new(path:&str)->Self{Self{data_path:path.into(),..Default::default()}} }
pub fn get_curve_frame_set(curves:&[FCurve],range:Option<(f64,f64)>)->BTreeSet<i64>{
    // frames are floats in Blender; store rounded micro-units key via i64 of frame*1000 in set wrapper below
    let mut out=BTreeSet::new();
    for c in curves{ for k in &c.keyframe_points{
        if range.map(|(a,b)|k.frame>=a&&k.frame<=b).unwrap_or(true){
            out.insert((k.frame*1000.0).round() as i64); } } }
    out
}
pub fn curve_frames(curves:&[FCurve],range:Option<(f64,f64)>)->Vec<f64>{
    get_curve_frame_set(curves,range).into_iter().map(|v|v as f64/1000.0).collect() }
pub fn bones_in_frame(frame:f64,curves:&[FCurve],bones:&[&str])->bool{
    curves.iter().any(|fc|{
        let words:Vec<&str>=fc.data_path.split('"').collect();
        bones.iter().any(|b|words.contains(b))
            &&fc.keyframe_points.iter().any(|k|k.frame==frame) }) }
pub fn overwrite_prop_animation(curves:&mut [FCurve],bone:&str,prop:&str,value:f64,frames:&[f64]){
    for fcu in curves.iter_mut(){
        let words:Vec<&str>=fcu.data_path.split('"').collect();
        if words.len()>=2&&words[0]=="pose.bones["&&words[1]==bone
            &&words.get(words.len()-2)==Some(&prop){
            for kp in &mut fcu.keyframe_points{
                if frames.contains(&kp.frame){ kp.value=value; } }
            return;
        }
    }
}
#[derive(Debug,Clone,Default)]
pub struct KeyingPrefs{pub use_keyframe_insert_needed:bool,pub use_keyframe_cycle_aware:bool,
    pub use_keyframe_insert_auto:bool,pub use_keyframe_insert_keyingset:bool,
    pub use_keyframe_insert_available:bool,pub auto_keying_mode:String}
pub fn get_keying_flags(p:&KeyingPrefs)->BTreeSet<&'static str>{
    let mut f=BTreeSet::new();
    if p.use_keyframe_insert_needed{f.insert("INSERTKEY_NEEDED");}
    if p.use_keyframe_cycle_aware{f.insert("INSERTKEY_CYCLE_AWARE");}
    f
}
pub fn get_autokey_flags(p:&KeyingPrefs,ignore_keyingset:bool)->Option<BTreeSet<&'static str>>{
    if p.use_keyframe_insert_auto&&(ignore_keyingset||!p.use_keyframe_insert_keyingset){
        let mut f=get_keying_flags(p);
        if p.use_keyframe_insert_available{f.insert("INSERTKEY_AVAILABLE");}
        if p.auto_keying_mode=="REPLACE_KEYS"{f.insert("INSERTKEY_REPLACE");}
        Some(f)
    } else { None }
}
pub fn add_flags_if_set(base:Option<BTreeSet<&'static str>>,
    new_flags:BTreeSet<&'static str>)->Option<BTreeSet<&'static str>>{
    base.map(|mut b|{b.extend(new_flags);b}) }
pub fn get_4d_rot_lock(lock_rotations_4d:bool,lock_w:bool,lock_rotation:[bool;3])->[bool;4]{
    if lock_rotations_4d{[lock_w,lock_rotation[0],lock_rotation[1],lock_rotation[2]]}
    else{[lock_rotation.iter().all(|l|*l);4]} }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct KeyframeInsert{pub prop:String,pub index:Option<usize>,pub group:String}
pub fn keyframe_channels(prop:&str,locks:&[bool],ignore_locks:bool,group:&str)->Vec<KeyframeInsert>{
    if ignore_locks||!locks.iter().all(|l|*l){
        if ignore_locks||!locks.iter().any(|l|*l){
            return vec![KeyframeInsert{prop:prop.into(),index:None,group:group.into()}]; }
        return locks.iter().enumerate().filter(|(_,l)|!**l)
            .map(|(i,_)|KeyframeInsert{prop:prop.into(),index:Some(i),group:group.into()}).collect();
    }
    vec![]
}
#[derive(Debug,Clone,Default)]
pub struct BoneTransformState{pub name:String,pub use_connect:bool,
    pub lock_location:[bool;3],pub lock_rotation:[bool;3],pub lock_scale:[bool;3],
    pub lock_rotation_w:bool,pub lock_rotations_4d:bool,pub rotation_mode:String}
pub fn keyframe_transform_plan(bone:&BoneTransformState,ignore_locks:bool,
    no_loc:bool,no_rot:bool,no_scale:bool)->Vec<KeyframeInsert>{
    let mut out=vec![];
    if !(no_loc||bone.use_connect){
        out.extend(keyframe_channels("location",&bone.lock_location,ignore_locks,&bone.name)); }
    if !no_rot{
        match bone.rotation_mode.as_str(){
            "QUATERNION"=>out.extend(keyframe_channels("rotation_quaternion",
                &get_4d_rot_lock(bone.lock_rotations_4d,bone.lock_rotation_w,bone.lock_rotation),
                ignore_locks,&bone.name)),
            "AXIS_ANGLE"=>out.extend(keyframe_channels("rotation_axis_angle",
                &get_4d_rot_lock(bone.lock_rotations_4d,bone.lock_rotation_w,bone.lock_rotation),
                ignore_locks,&bone.name)),
            _=>out.extend(keyframe_channels("rotation_euler",&bone.lock_rotation,ignore_locks,&bone.name)),
        }
    }
    if !no_scale{
        out.extend(keyframe_channels("scale",&bone.lock_scale,ignore_locks,&bone.name)); }
    out
}
pub type Mat4=[[f64;4];4];
pub fn identity4()->Mat4{[[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]}
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{
    let mut out=[[0.0;4];4];
    for i in 0..4{for j in 0..4{for k in 0..4{out[i][j]+=a[i][k]*b[k][j];}}} out }
#[derive(Debug,Clone,Default)]
pub struct CopyScaleConstraint{pub mute:bool,pub influence:f64,pub is_valid:bool,
    pub use_offset:bool,pub use_add:bool,pub use_xyz:[bool;3],
    pub use_make_uniform:bool,pub power:f64}
pub fn undo_copy_scale_with_offset(con:&CopyScaleConstraint,target_scale:[f64;3],
    target_determinant:f64,old:&Mat4)->Mat4{
    if con.mute||con.influence==0.0||!con.is_valid||!con.use_offset||con.use_add{
        return *old; }
    let mut tgt=target_scale;
    if con.use_make_uniform{
        let total=if con.use_xyz.iter().all(|u|*u){target_determinant}
            else{ let mut t=1.0; for i in 0..3{ if con.use_xyz[i]{t*=tgt[i];} } t };
        tgt=[total.abs().powf(1.0/3.0);3];
    } else {
        for i in 0..3{ if !con.use_xyz[i]{tgt[i]=1.0;} }
    }
    let delta:[f64;3]=std::array::from_fn(|i|
        1.0/(1.0+(tgt[i].powf(con.power)-1.0)*con.influence));
    let mut diag=identity4();
    diag[0][0]=delta[0]; diag[1][1]=delta[1]; diag[2][2]=delta[2];
    mat_mul(old,&diag)
}
pub fn undo_copy_scale_constraints(cons:&[(CopyScaleConstraint,[f64;3],f64)],matrix:Mat4)->Mat4{
    let mut m=matrix;
    for (con,scale,det) in cons.iter().rev(){
        m=undo_copy_scale_with_offset(con,*scale,*det,&m); }
    m
}
/// restore_channels: which indices keep old values.
pub fn restore_locked_indices(locks:&[bool],extra_lock:bool,ignore_locks:bool)->Vec<usize>{
    if extra_lock||(!ignore_locks&&locks.iter().all(|l|*l)){
        return (0..locks.len()).collect(); }
    if !ignore_locks&&locks.iter().any(|l|*l){
        return locks.iter().enumerate().filter(|(_,l)|**l).map(|(i,_)|i).collect(); }
    vec![]
}
pub fn set_curve_key_interpolation(curves:&mut [FCurve],ipo:&str,range:Option<(f64,f64)>){
    for c in curves{ for k in &mut c.keyframe_points{
        if range.map(|(a,b)|k.frame>=a&&k.frame<=b).unwrap_or(true){
            k.interpolation=ipo.into(); } } }
}
pub fn delete_curve_keys_in_range(curves:&mut [FCurve],range:Option<(f64,f64)>){
    for c in curves{
        c.keyframe_points.retain(|k|!range.map(|(a,b)|k.frame>=a&&k.frame<=b).unwrap_or(true));
        c.is_empty=c.keyframe_points.is_empty();
    }
}
#[derive(Debug,Clone,Default)]
pub struct NlaState{pub use_tweak_mode:bool,pub offset:f64,pub scale:f64}
pub fn nla_tweak_to_scene(state:Option<&NlaState>,frames:Option<&[f64]>,invert:bool)->Option<Vec<f64>>{
    let frames=frames?;
    match state{ None=>Some(frames.to_vec()),
        Some(s) if !s.use_tweak_mode=>Some(frames.to_vec()),
        Some(s)=>Some(frames.iter().map(|f|
            if invert{(f-s.offset)/s.scale}else{f*s.scale+s.offset}).collect()) }
}
pub fn clean_action_empty_curves(curves:&mut Vec<FCurve>){
    curves.retain(|c|!c.is_empty); }
pub const TRANSFORM_PROPS_LOCATION:&[&str]=&["location"];
pub const TRANSFORM_PROPS_ROTATION:&[&str]=&["rotation_euler","rotation_quaternion","rotation_axis_angle"];
pub const TRANSFORM_PROPS_SCALE:&[&str]=&["scale"];
pub fn transform_props_all()->BTreeSet<&'static str>{
    TRANSFORM_PROPS_LOCATION.iter().chain(TRANSFORM_PROPS_ROTATION)
        .chain(TRANSFORM_PROPS_SCALE).copied().collect() }
pub fn transform_props_with_locks(lock_loc:bool,lock_rot:bool,lock_scale:bool)->BTreeSet<&'static str>{
    let mut p=BTreeSet::new();
    if !lock_loc{p.extend(TRANSFORM_PROPS_LOCATION);}
    if !lock_rot{p.extend(TRANSFORM_PROPS_ROTATION);}
    if !lock_scale{p.extend(TRANSFORM_PROPS_SCALE);}
    p
}
#[derive(Debug,Default,Clone)]
pub struct FCurveTable{pub curve_map:BTreeMap<String,BTreeMap<i64,FCurve>>}
impl FCurveTable{
    pub fn index_curves(&mut self,curves:&[FCurve]){
        for c in curves{
            let idx=if c.array_index<0{0}else{c.array_index};
            self.curve_map.entry(c.data_path.clone()).or_default().insert(idx,c.clone()); } }
    pub fn get_prop_curves(&self,path:&str)->Option<&BTreeMap<i64,FCurve>>{
        self.curve_map.get(path) }
    pub fn list_all_prop_curves(&self,paths:&[String])->Vec<FCurve>{
        let mut out=vec![];
        for p in paths{ if let Some(m)=self.curve_map.get(p){
            out.extend(m.values().cloned()); } }
        out }
}
pub fn quote_path(prop:&str)->String{ format!("[\"{}\"]",prop) }
pub const WM_PROPS:&[(&str,&str,&str)]=&[
 ("rigify_transfer_use_all_keys","BoolProperty","Bake All Keyed Frames"),
 ("rigify_transfer_use_frame_range","BoolProperty","Limit Frame Range"),
 ("rigify_transfer_start_frame","IntProperty","Start"),
 ("rigify_transfer_end_frame","IntProperty","End")];
pub const SCRIPT_REGISTER_BAKE:&[&str]=&["RIGIFY_OT_get_frame_range"];
pub const SCRIPT_REGISTER_OP_CLEAR_KEYS:&[&str]=&["POSE_OT_rigify_clear_keyframes"];
pub const SCRIPT_REGISTER_OP_SNAP:&[&str]=&["POSE_OT_rigify_generic_snap","POSE_OT_rigify_generic_snap_bake"];
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct FrameRangeOp{pub bl_idname:String,pub bl_label:String,pub bl_description:String}
pub fn frame_range_op(rig_id:Option<&str>)->FrameRangeOp{
    FrameRangeOp{bl_idname:format!("rigify.get_frame_range{}",
        rig_id.map(|r|format!("_{}",r)).unwrap_or_default()),
        bl_label:"Get Frame Range".into(),
        bl_description:"Set start and end frame from scene".into()} }
pub fn get_range(use_range:bool,start:i64,end:i64)->Option<(i64,i64)>{
    if use_range{Some((start,end))}else{None} }
#[derive(Debug,Default,Clone)]
pub struct BakeState{pub frames_raw:BTreeSet<i64>,pub frames:Vec<i64>,
    pub frame_range:Option<(i64,i64)>,pub current_frame:i64}
impl BakeState{
    pub fn add_frames_done(&mut self,scene_frames:&[f64]){
        let mut frames:Vec<i64>=scene_frames.iter().map(|f|f.round() as i64).collect();
        frames.sort(); frames.dedup(); self.frames=frames; }
    pub fn is_bake_empty(&self)->bool{ self.frames_raw.is_empty() }
    pub fn get_bake_range(&self)->Option<(i64,i64)>{
        self.frame_range.or_else(||match (self.frames.first(),self.frames.last()){
            (Some(a),Some(b))=>Some((*a,*b)),_=>None}) }
}
pub const CLEAR_KEYFRAME_RESET:[(&str,&str);4]=[
 ("location","(0,0,0)"),("rotation_euler","(0,0,0)"),
 ("rotation_quaternion","(1,0,0,0)"),("scale","(1,1,1)")];
pub fn clear_keyframes_plan(bones:&[String])->Vec<String>{
    let mut ops=vec![format!("delete_curves:{:?}",bones)];
    for b in bones{ for (prop,val) in CLEAR_KEYFRAME_RESET{
        ops.push(format!("{}.{}={}",b,prop,val)); }
        ops.push(format!("{}.rotation_axis_angle=(0,0,1,0)",b)); }
    ops.push("clean_action_empty_curves".into());
    ops
}
#[derive(Debug,Clone,PartialEq)]
pub struct SnapButtonPlan{pub layout:String,pub ops:Vec<String>}
pub fn add_fk_ik_snap_buttons_plan(label:&str,rig_name:&str,clear_bones:&[String],
    compact:Option<bool>)->SnapButtonPlan{
    let label=if rig_name.is_empty(){label.to_string()}else{format!("{} ({})",label,rig_name)};
    if compact.unwrap_or(false)||clear_bones.is_empty(){
        let mut ops=vec![format!("snap:{}",label),"bake".into()];
        if !clear_bones.is_empty(){ ops.push("clear".into()); }
        SnapButtonPlan{layout:"row".into(),ops}
    } else {
        SnapButtonPlan{layout:"column".into(),
            ops:vec![format!("snap:{}",label),"bake:Action".into(),"clear:Clear".into()]}
    }
}
pub fn generic_snap_props(output:&[String],input:&[String],ctrl:&[String],
    undo_copy_scale:bool,locks:Option<[bool;3]>,tooltip:Option<&str>)->BTreeMap<String,String>{
    let mut p=BTreeMap::new();
    p.insert("output_bones".into(),format!("{:?}",output));
    p.insert("input_bones".into(),format!("{:?}",input));
    p.insert("ctrl_bones".into(),format!("{:?}",if ctrl.is_empty(){input}else{ctrl}));
    if undo_copy_scale{p.insert("undo_copy_scale".into(),"true".into());}
    if let Some(l)=locks{p.insert("locks".into(),format!("{:?}",l));}
    if let Some(t)=tooltip{p.insert("tooltip".into(),t.into());}
    p
}
pub fn register_plan()->Vec<String>{
    let mut v:Vec<String>=WM_PROPS.iter().map(|(n,t,_)|format!("WindowManager.{}={}",n,t)).collect();
    v.push("register_class:RIGIFY_OT_get_frame_range".into()); v }
pub fn unregister_plan()->Vec<String>{
    let mut v:Vec<String>=WM_PROPS.iter().map(|(n,_,_)|format!("del WindowManager.{}",n)).collect();
    v.push("unregister_class:RIGIFY_OT_get_frame_range".into()); v }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn animation(){
  let mut c=FCurve::new("pose.bones[\"arm.L\"].location");
  c.keyframe_points=vec![Keyframe{frame:1.0,value:0.0,interpolation:"BEZIER".into()},
      Keyframe{frame:10.0,value:1.0,interpolation:"BEZIER".into()}];
  assert_eq!(curve_frames(&[c.clone()],None),vec![1.0,10.0]);
  assert!(bones_in_frame(1.0,&[c.clone()],&["arm.L"]));
  let mut curves=vec![c];
  delete_curve_keys_in_range(&mut curves,Some((0.0,5.0)));
  assert_eq!(curves[0].keyframe_points.len(),1);
  assert_eq!(transform_props_with_locks(true,false,true).len(),3);
  assert_eq!(get_4d_rot_lock(false,false,[true,true,false]),[false;4]);
 } }
