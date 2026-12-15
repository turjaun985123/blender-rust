//! Future generated-name prediction for arm, leg and paw super-limb rigs.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/utils.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/utils.py";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: bpy pose-bone traversal in get_limb_generated_names";

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "get_future_names_arm", "get_future_names_leg", "get_future_names_paw", "get_future_names",
    "get_limb_generated_names",
];


#[derive(Clone, Debug, Default, PartialEq)]
pub struct FutureNames { pub controls: Vec<String>, pub ik_ctrl: Vec<String>,
    pub fk_ctrl: String, pub parent: String, pub hand_fk: String, pub pole: String,
    pub limb_type: &'static str }
pub fn strip_mch(name:&str)->&str{name.strip_prefix("MCH-").unwrap_or(name)}
pub fn strip_org(name:&str)->&str{name.strip_prefix("ORG-").unwrap_or(name)}
pub fn make_mechanism_name(name:&str)->String{format!("MCH-{}",strip_mch(name))}
/// Split a trailing .L/.R suffix. Upstream uses rstrip(suffix) which also
/// strips repeated suffix characters; this mirrors the common case exactly
/// for names whose stem does not end in '.', 'L' or 'R' runs.
pub fn split_suffix(name:&str)->(String,String){
    if name.ends_with(".L")||name.ends_with(".R"){
        (name[..name.len()-2].to_string(),name[name.len()-2..].to_string())
    } else {(name.to_string(),String::new())} }
fn prepare(bones:&[&str])->Vec<String>{
    bones.iter().map(|b|strip_mch(strip_org(b)).to_string()).collect() }
pub fn get_future_names_arm(bones:&[&str])->Option<FutureNames>{
    if bones.len()!=3{return None;}
    let names=prepare(bones);
    let (uarm,suffix)=split_suffix(&names[0]);
    let farm=split_suffix(&names[1]).0; let hand=split_suffix(&names[2]).0;
    let mut controls=vec![format!("{uarm}_ik"),format!("{uarm}_fk"),format!("{farm}_fk"),
        format!("{hand}_fk"),format!("{hand}_ik"),make_mechanism_name(&format!("{hand}_fk")),
        format!("{uarm}_parent")];
    let mut ik_ctrl=vec![format!("{hand}_ik"),format!("{}_ik",make_mechanism_name(&uarm)),
        format!("{}_ik_target",make_mechanism_name(&uarm))];
    for n in controls.iter_mut().chain(ik_ctrl.iter_mut()){n.push_str(&suffix);}
    Some(FutureNames{controls,ik_ctrl,fk_ctrl:format!("{uarm}_fk{suffix}"),
        parent:format!("{uarm}_parent{suffix}"),hand_fk:format!("{hand}_fk{suffix}"),
        pole:format!("{uarm}_ik_target{suffix}"),limb_type:"arm"}) }
fn leg_like(bones:&[&str],limb_type:&'static str)->Option<FutureNames>{
    if bones.len()!=4{return None;}
    let names=prepare(bones);
    let (thigh,suffix)=split_suffix(&names[0]);
    let shin=split_suffix(&names[1]).0; let foot=split_suffix(&names[2]).0;
    let toe=split_suffix(&names[3]).0;
    let mut controls=vec![format!("{thigh}_ik"),format!("{thigh}_fk"),format!("{shin}_fk"),
        format!("{foot}_fk"),toe.clone(),format!("{foot}_heel_ik"),format!("{foot}_ik"),
        make_mechanism_name(&format!("{foot}_fk")),format!("{thigh}_parent")];
    let mut ik_ctrl=vec![format!("{foot}_ik"),format!("{}_ik",make_mechanism_name(&thigh)),
        format!("{}_ik_target",make_mechanism_name(&thigh))];
    for n in controls.iter_mut().chain(ik_ctrl.iter_mut()){n.push_str(&suffix);}
    Some(FutureNames{controls,ik_ctrl,fk_ctrl:format!("{thigh}_fk{suffix}"),
        parent:format!("{thigh}_parent{suffix}"),hand_fk:format!("{foot}_fk{suffix}"),
        pole:format!("{thigh}_ik_target{suffix}"),limb_type}) }
pub fn get_future_names_leg(bones:&[&str])->Option<FutureNames>{leg_like(bones,"leg")}
pub fn get_future_names_paw(bones:&[&str])->Option<FutureNames>{leg_like(bones,"paw")}
pub fn get_future_names(limb_type:&str,bones:&[&str])->Option<FutureNames>{
    match limb_type{"arm"=>get_future_names_arm(bones),"leg"=>get_future_names_leg(bones),
        "paw"=>get_future_names_paw(bones),_=>None} }
/// get_limb_generated_names over (name, rigify_type, connected children).
pub fn limb_generated_names(bones:&[(&str,&str,&[&str],&str)])->Vec<(String,FutureNames)>{
    let mut out=vec![];
    for (name,rig_type,children,limb_type) in bones{
        if name.starts_with("ORG")&&*rig_type=="limbs.super_limb"{
            let mut orgs=vec![*name];
            for c in *children{if c.starts_with("ORG")||c.starts_with("MCH"){orgs.push(c);}}
            if let Some(n)=get_future_names(limb_type,&orgs){out.push((name.to_string(),n));} } }
    out }
#[cfg(test)] mod tests{use super::*;
    #[test] fn arm(){let n=get_future_names_arm(&["ORG-upper_arm.L","ORG-forearm.L","ORG-hand.L"]).unwrap();
        assert_eq!(n.controls[0],"upper_arm_ik.L"); assert_eq!(n.pole,"upper_arm_ik_target.L");
        assert_eq!(n.ik_ctrl[1],"MCH-upper_arm_ik.L");}
    #[test] fn leg(){let n=get_future_names_leg(&["thigh.R","shin.R","foot.R","toe.R"]).unwrap();
        assert_eq!(n.controls.len(),9); assert_eq!(n.controls[4],"toe.R"); assert_eq!(n.limb_type,"leg");}}

