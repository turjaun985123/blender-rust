//! Super limb substitution proxy dispatching to arm, leg or paw rigs.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/limbs/super_limb.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/limbs/super_limb.py";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: bpy substitution rig instantiation and UI layout";

/// Declared classes and their bases, in source order.
pub const CLASSES: &[(&str, &[&str])] = &[
    ("Rig", &["SubstitutionRig"]),
];

/// Every declared function/method name, in first-appearance order.
pub const METHODS: &[&str] = &[
    "add_parameters", "parameters_ui", "create_sample", "substitute",
];

/// One Rigify/RNA parameter declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamSpec { pub name: &'static str, pub kind: &'static str, pub detail: &'static str }
/// Full parameter table (name, RNA kind, complete keyword detail).
pub const PARAMETERS: &[ParamSpec] = &[
    ParamSpec { name: "limb_type", kind: "EnumProperty", detail: "items=[('arm', 'Arm', ''), ('leg', 'Leg', ''), ('paw', 'Paw', '')], name='Limb Type', default='arm'" },
];

pub fn parameter(name: &str) -> Option<&'static ParamSpec> { PARAMETERS.iter().find(|p| p.name == name) }


#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum LimbType { Arm, Leg, Paw }
pub const LIMB_TYPE_ITEMS: &[(&str,&str,&str)] = &[("arm","Arm",""),("leg","Leg",""),("paw","Paw","")];
pub const RIGS: &[(&str,&str)] = &[("arm","limbs.arm"),("leg","limbs.leg"),("paw","limbs.paw")];
impl LimbType{
    pub fn parse(s:&str)->Result<Self,String>{match s{"arm"=>Ok(Self::Arm),"leg"=>Ok(Self::Leg),
        "paw"=>Ok(Self::Paw),o=>Err(format!("unknown limb type {o}"))}}
    pub fn id(self)->&'static str{match self{Self::Arm=>"arm",Self::Leg=>"leg",Self::Paw=>"paw"}}
    pub fn rig_type(self)->&'static str{RIGS.iter().find(|(k,_)|*k==self.id()).unwrap().1}
    /// Minimum org chain length the substituted rig accepts.
    pub fn min_orgs(self)->usize{match self{Self::Arm=>3,Self::Leg=>4,Self::Paw=>4}}
}
impl Default for LimbType{fn default()->Self{Self::Arm}}
/// substitute(): one instantiated rig of the selected type on the base bone.
pub fn substitute(limb:LimbType,base_bone:&str)->Vec<(String,String)>{
    vec![(limb.rig_type().into(),base_bone.into())] }
pub fn sample_rig_type()->&'static str{"limbs.arm"}
#[cfg(test)] mod tests{use super::*;
    #[test] fn dispatch(){assert_eq!(LimbType::parse("paw").unwrap().rig_type(),"limbs.paw");
        assert_eq!(substitute(LimbType::Arm,"upper_arm.L").len(),1);}}

