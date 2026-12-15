//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_physics_bundles.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_physics_bundles.hh";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written-partial: bundle item definitions in .cc omitted, names and registry kept";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PhysicsBundleDef{pub class_name:&'static str,pub name:&'static str,pub used_by_builtin_nodes:bool}
pub const PHYSICS_BUNDLES:&[PhysicsBundleDef]=&[
 PhysicsBundleDef{class_name:"MeshColliderBundle",name:"Blender.Collider.Mesh",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"CollisionContactsBundle",name:"Blender.CollisionContacts",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"DampingBundle",name:"Blender.Damping",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"PinPositionBundle",name:"Blender.Constraint.PinPosition",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"PinRotationBundle",name:"Blender.Constraint.PinRotation",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"RodStretchShearBundle",name:"Blender.Constraint.RodStretchShear",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"RodBendTwistBundle",name:"Blender.Constraint.RodBendTwist",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"EdgeLengthConstraintBundle",name:"Blender.Constraint.EdgeLength",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"CrossEdgeLengthConstraintBundle",name:"Blender.Constraint.CrossEdgeLength",used_by_builtin_nodes:true},
 PhysicsBundleDef{class_name:"ForceBundle",name:"Blender.Force",used_by_builtin_nodes:false},
 PhysicsBundleDef{class_name:"CustomGeometryEffector",name:"Blender.CustomEffector.Geometry",used_by_builtin_nodes:false},
 PhysicsBundleDef{class_name:"CustomWorldEffector",name:"Blender.CustomEffector.World",used_by_builtin_nodes:false}];
pub fn get_bundle_type_name(class_name:&str)->Option<&'static str>{
 PHYSICS_BUNDLES.iter().find(|b|b.class_name==class_name).map(|b|b.name)}
pub fn find_by_bundle_name(name:&str)->Option<&'static PhysicsBundleDef>{
 PHYSICS_BUNDLES.iter().find(|b|b.name==name)}
#[cfg(test)] mod tests{use super::*;#[test]fn bundles(){
 assert_eq!(PHYSICS_BUNDLES.len(),12);
 assert_eq!(get_bundle_type_name("ForceBundle"),Some("Blender.Force"));
 assert!(!find_by_bundle_name("Blender.Force").unwrap().used_by_builtin_nodes);}}
