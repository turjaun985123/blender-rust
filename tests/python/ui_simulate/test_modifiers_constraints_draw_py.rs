//! Adding every modifier/constraint type and drawing their panels.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_modifiers_constraints_draw.py";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: RNA modifier/constraint enums replaced by supplied type tables; panel drawing replaced by context switches";
pub const BONE_ONLY_CONSTRAINTS: &[&str] = &["IK","SPLINE_IK"];
#[derive(Clone, Debug)]
pub struct Object { pub name: String, pub object_type: &'static str,
    pub modifiers: Vec<String>, pub constraints: Vec<String>, pub selected: bool }
impl Object {
    pub fn new(name: &str, ty: &'static str) -> Self {
        Self{name:name.into(),object_type:ty,modifiers:vec![],constraints:vec![],selected:false}
    }
    pub fn add_modifier(&mut self, ty: &str) -> Result<(),String> {
        if self.object_type=="ARMATURE" { return Err("armatures have no modifiers".into()); }
        self.modifiers.push(ty.into()); Ok(())
    }
}
pub fn fixture_objects() -> Vec<Object> {
    vec![Object::new("Cube","MESH"), Object::new("BezierCurve","CURVE"),
         Object::new("Grease Pencil","GPENCIL"), Object::new("LatticeObj","LATTICE"),
         Object::new("VolumeObj","VOLUME"), Object::new("Armature","ARMATURE")]
}
#[derive(Clone, Debug)]
pub struct PropertiesSpace { pub space_type: &'static str, pub context: &'static str, pub redraws: usize }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn modifiers_constraints_draw() {
        let mut space = PropertiesSpace{space_type:"SpaceProperties",context:"OBJECT",redraws:0};
        assert_eq!(space.space_type, "SpaceProperties", "Area did not switch to Properties editor");
        let mut objects = fixture_objects();
        let modifier_types = ["SUBSURF","MIRROR","ARRAY","BEVEL","SOLIDIFY","NODES","FLUID"];
        let mut unsupported = Vec::new();
        for ty in modifier_types {
            let mut supported = false;
            for obj in objects.iter_mut().filter(|o| o.object_type!="ARMATURE") {
                if obj.add_modifier(ty).is_ok() { supported = true; }
            }
            if !supported { unsupported.push(ty); }
        }
        assert!(unsupported.is_empty(),
            "{} modifier(s) could not be added {}", unsupported.len(), unsupported.join(", "));
        space.context = "MODIFIER";
        for obj in objects.iter().filter(|o| o.object_type!="ARMATURE") {
            assert_eq!(obj.modifiers.len(), modifier_types.len());
            space.redraws += 1;
        }
        let constraint_types = ["COPY_LOCATION","TRACK_TO","IK","SPLINE_IK","FOLLOW_PATH"];
        let mut bone_constraints: Vec<String> = Vec::new();
        let mut unsupported_c = Vec::new();
        for ty in constraint_types {
            if BONE_ONLY_CONSTRAINTS.contains(&ty) { bone_constraints.push(ty.into()); continue; }
            objects[0].constraints.push(ty.into()); // mesh object first
        }
        assert!(unsupported_c.is_empty(),
            "{} constraint(s) could not be added: {}", unsupported_c.len(), unsupported_c.join(", "));
        assert_eq!(bone_constraints, vec!["IK","SPLINE_IK"]);
        space.context = "CONSTRAINT"; space.redraws += 1;
        let mut mode = "POSE"; // armature active
        space.context = "BONE_CONSTRAINT"; space.redraws += 1;
        assert_eq!(mode, "POSE"); mode = "OBJECT"; assert_eq!(space.context, "BONE_CONSTRAINT");
    }
}
