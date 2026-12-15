//! Rotation-mode converter: quaternion/Euler keyframe conversion over FCurve data.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rot_mode.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rot_mode.py";
pub const ORIGINAL_LINES: u32 = 303;
pub const STATUS: &str = "written-partial: bpy Operator, Action channelbags and FCurve mutation";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("POSE_OT_convert_rotation", &["bpy.types.Operator"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_keyframe_quat", "add_keyframe_euler", "frames_matching", "group_qe",
    "group_eq", "convert_curves_of_bone", "register", "unregister",
    "invoke", "draw", "execute",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "target_rotation_mode", kind: "EnumProperty", detail: "items=[('QUATERNION', 'Quaternion', 'Quaternion'), ('XYZ', 'XYZ', 'XYZ Euler'), ('XZY', 'XZY', 'XZY Euler'), ('YXZ', 'YXZ', 'YXZ Euler'), ('YZX', 'YZX', 'YZX Euler'), ('ZXY', 'ZXY', 'ZXY Euler'), ('ZYX', 'ZYX', 'ZYX Euler')], name='Convert To', description='The target rotation mode', default='QUATERNION'" },
    ParamSpec { name: "affected_bones", kind: "EnumProperty", detail: "name='Affected Bones', items=[('SELECT', 'Selected', 'Selected'), ('ALL', 'All', 'All')], description='Which bones to affect', default='SELECT'" },
    ParamSpec { name: "affected_actions", kind: "EnumProperty", detail: "name='Affected Actions', items=[('SINGLE', 'Single', 'Single'), ('ALL', 'All', 'All')], description='Which Actions to affect', default='SINGLE'" },
    ParamSpec { name: "selected_action", kind: "StringProperty", detail: "name='Action'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode { Quaternion, Xyz, Xzy, Yxz, Yzx, Zxy, Zyx }
pub const TARGET_MODE_ITEMS: &[(&str,&str,&str)] = &[
    ("QUATERNION","Quaternion","Quaternion"),("XYZ","XYZ","XYZ Euler"),
    ("XZY","XZY","XZY Euler"),("YXZ","YXZ","YXZ Euler"),("YZX","YZX","YZX Euler"),
    ("ZXY","ZXY","ZXY Euler"),("ZYX","ZYX","ZYX Euler")];
pub const AFFECTED_BONES_ITEMS: &[(&str,&str,&str)] = &[("SELECT","Selected","Selected"),("ALL","All","All")];
pub const AFFECTED_ACTIONS_ITEMS: &[(&str,&str,&str)] = &[("SINGLE","Single","Single"),("ALL","All","All")];
pub const OPERATOR_IDNAME: &str = "pose.convert_rotation";
pub const OPERATOR_LABEL: &str = "Convert Rotation Modes";
pub const REGISTERED_CLASSES: &[&str] = &["POSE_OT_convert_rotation"];
impl RotationMode{
    pub fn parse(s:&str)->Result<Self,String>{match s{"QUATERNION"=>Ok(Self::Quaternion),
        "XYZ"=>Ok(Self::Xyz),"XZY"=>Ok(Self::Xzy),"YXZ"=>Ok(Self::Yxz),"YZX"=>Ok(Self::Yzx),
        "ZXY"=>Ok(Self::Zxy),"ZYX"=>Ok(Self::Zyx),o=>Err(format!("unknown rotation mode {o}"))}}
    pub fn order(self)->[usize;3]{match self{Self::Quaternion|Self::Xyz=>[0,1,2],
        Self::Xzy=>[0,2,1],Self::Yxz=>[1,0,2],Self::Yzx=>[1,2,0],Self::Zxy=>[2,0,1],Self::Zyx=>[2,1,0]}}
}
#[derive(Clone, Debug, PartialEq)]
pub struct FCurve { pub data_path: String, pub array_index: usize, pub group: String,
    pub keys: Vec<(f64,f64)> }
impl FCurve{
    /// Linear evaluation, clamped at the ends (upstream uses FCurve.evaluate).
    pub fn evaluate(&self,frame:f64)->f64{
        if self.keys.is_empty(){return 0.0;}
        let mut keys=self.keys.clone(); keys.sort_by(|a,b|a.0.partial_cmp(&b.0).unwrap());
        if frame<=keys[0].0{return keys[0].1;}
        if frame>=keys.last().unwrap().0{return keys.last().unwrap().1;}
        for w in keys.windows(2){if frame>=w[0].0&&frame<=w[1].0{
            let t=(frame-w[0].0)/(w[1].0-w[0].0); return w[0].1+(w[1].1-w[0].1)*t;}}
        0.0 }
}
pub fn frames_matching(curves:&[FCurve],data_path:&str)->Vec<f64>{
    let mut frames:Vec<f64>=vec![];
    for fc in curves.iter().filter(|c|c.data_path==data_path){
        for (f,_) in &fc.keys{if !frames.contains(f){frames.push(*f);}} }
    frames.sort_by(|a,b|a.partial_cmp(b).unwrap()); frames }
pub fn add_keyframe(curves:&mut Vec<FCurve>,data_path:&str,index:usize,group:&str,frame:f64,value:f64){
    if let Some(fc)=curves.iter_mut().find(|c|c.data_path==data_path&&c.array_index==index){
        fc.keys.push((frame,value)); }
    else {curves.push(FCurve{data_path:data_path.into(),array_index:index,
        group:group.into(),keys:vec![(frame,value)]});} }
/// Euler (radians, given order) to quaternion (w,x,y,z).
pub fn euler_to_quat(euler:[f64;3],mode:RotationMode)->[f64;4]{
    let mut q=[1.0,0.0,0.0,0.0];
    for axis in mode.order(){
        let half=euler[axis]/2.0; let (s,c)=(half.sin(),half.cos());
        let mut r=[c,0.0,0.0,0.0]; r[axis+1]=s; q=quat_mul(q,r); }
    normalize_quat(q) }
pub fn quat_mul(a:[f64;4],b:[f64;4])->[f64;4]{
    [a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
     a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
     a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
     a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]] }
pub fn normalize_quat(q:[f64;4])->[f64;4]{
    let l=(q.iter().map(|v|v*v).sum::<f64>()).sqrt();
    if l==0.0{[1.,0.,0.,0.]}else{[q[0]/l,q[1]/l,q[2]/l,q[3]/l]} }
/// Quaternion to Euler for the XYZ order (other orders via matrix below).
pub fn quat_to_euler(q:[f64;4],mode:RotationMode)->[f64;3]{
    let [w,x,y,z]=normalize_quat(q);
    let m=[[1.-2.*(y*y+z*z),2.*(x*y-z*w),2.*(x*z+y*w)],
           [2.*(x*y+z*w),1.-2.*(x*x+z*z),2.*(y*z-x*w)],
           [2.*(x*z-y*w),2.*(y*z+x*w),1.-2.*(x*x+y*y)]];
    // Extract for order a,b,c: R = Ra * Rb * Rc applied as intrinsic rotations.
    let [a,b,c]=mode.order();
    let sb=(m[a][c]*sign(a,b,c)).clamp(-1.,1.);
    let ang_b=sb.asin();
    let ang_a=(-m[b][c]*sign(a,b,c)).atan2(m[c][c]);
    let ang_c=(-m[a][b]*sign(a,b,c)).atan2(m[a][a]);
    let mut e=[0.0;3]; e[a]=ang_a; e[b]=ang_b; e[c]=ang_c; e }
fn sign(a:usize,b:usize,c:usize)->f64{
    // +1 for cyclic (even) permutations of axes, -1 otherwise.
    if (a+1)%3==b&&(b+1)%3==c {1.0} else {-1.0} }
/// convert_curves_of_bone over in-memory curves: returns new curve set.
pub fn convert_curves_of_bone(curves:&[FCurve],bone:&str,order:RotationMode,
    rest_quat:[f64;4],rest_euler:[f64;3])->Vec<FCurve>{
    let to_euler=order!=RotationMode::Quaternion;
    let suffix=if to_euler{"rotation_quaternion"}else{"rotation_euler"};
    let mut prefix=None;
    for fc in curves{ if fc.group==bone&&fc.data_path.ends_with(suffix){
        prefix=Some(fc.data_path[..fc.data_path.len()-suffix.len()].to_string()); break; } }
    let mut out=curves.to_vec();
    if let Some(prefix)=prefix{
        let data_path=format!("{prefix}{suffix}");
        for frame in frames_matching(curves,&data_path){
            if to_euler{
                let mut q=rest_quat;
                for fc in curves.iter().filter(|c|c.data_path==data_path){
                    if fc.array_index<4{q[fc.array_index]=fc.evaluate(frame);} }
                let e=quat_to_euler(q,order);
                for i in 0..3{add_keyframe(&mut out,&format!("{prefix}rotation_euler"),i,bone,frame,e[i]);}
            } else {
                let mut e=rest_euler;
                for fc in curves.iter().filter(|c|c.data_path==data_path){
                    if fc.array_index<3{e[fc.array_index]=fc.evaluate(frame);} }
                // Source order is the bone's previous mode; XYZ assumed here
                // when unknown, matching rest_euler component layout.
                let q=euler_to_quat(e,RotationMode::Xyz);
                for i in 0..4{add_keyframe(&mut out,&format!("{prefix}rotation_quaternion"),i,bone,frame,q[i]);}
            } }
        let remove_path=format!("pose.bones[\"{bone}\"].{suffix}");
        out.retain(|c|c.data_path!=remove_path); }
    out }
#[cfg(test)] mod tests{use super::*;
    #[test] fn roundtrip(){let e=[0.1,-0.2,0.3];
        let q=euler_to_quat(e,RotationMode::Xyz);
        let back=quat_to_euler(q,RotationMode::Xyz);
        for i in 0..3{assert!((back[i]-e[i]).abs()<1e-9,"{back:?}");}}
    #[test] fn frames(){let curves=vec![FCurve{data_path:"x".into(),array_index:0,
        group:"b".into(),keys:vec![(1.,0.),(5.,1.)]}];
        assert_eq!(frames_matching(&curves,"x"),vec![1.,5.]);
        assert_eq!(curves[0].evaluate(3.),0.5);} }

