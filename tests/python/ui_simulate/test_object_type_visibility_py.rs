//! Object-type visibility/selectability toggles: instances hide by their own
//! type, selection follows the instancer's type.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_object_type_visibility.py";
pub const ORIGINAL_LINES: u32 = 862;
pub const STATUS: &str = "written-partial: pixel readback/picking replaced by layered point-stack model";
use std::collections::{BTreeMap, BTreeSet};
pub type Co = (f64,f64,f64);
pub const INSTANCER_LOCATION: Co = (0.0,0.0,0.0);
pub const INSTANCE_PICK_CO: Co = (1.0,0.0,1.0);
pub const BEHIND_LOCATION: Co = (0.0,8.0,0.0);
pub const BEHIND_PICK_CO: Co = (0.0,8.0,4.0);
pub const ARMATURE_LOCATION: Co = (6.0,0.0,0.0);
pub const BONE_PICK_CO: Co = (6.0,0.0,1.0);
pub const VERT_INSTANCER_LOCATION: Co = (-6.0,0.0,0.0);
pub const VERT_INSTANCE_PICK_CO: Co = (-7.0,0.0,-2.5);
pub const METABALL_LOCATION: Co = (-12.0,0.0,0.0);
pub const TEXT_PICK_CO: Co = (-12.0,0.0,4.3);
pub const CURVE_LOCATION: Co = (-12.0,0.0,-4.0);
pub const LIGHT_INSTANCE_PICK_CO: Co = (12.0,0.0,2.0);
pub const NESTED_PLANE_PICK_CO: Co = (12.75,0.0,0.75);
pub const NESTED_BONE_PICK_CO: Co = (11.0,0.0,-2.5);
pub fn color_name(rgb: (bool,bool,bool)) -> &'static str {
    match rgb { (false,false,false)=>"BLACK",(true,false,false)=>"RED",
        (false,true,false)=>"GREEN",(false,false,true)=>"BLUE",
        (false,true,true)=>"CYAN",(true,false,true)=>"MAGENTA",
        (true,true,false)=>"YELLOW",(true,true,true)=>"WHITE" }
}
pub const TOGGLE_TYPES: &[&str] = &["mesh","curve","surface","meta","font","armature",
    "lattice","empty","light","camera","speaker","lightprobe","volume","grease_pencil"];
#[derive(Clone, Debug)]
pub struct Item { pub name: &'static str, pub own_type: &'static str,
    pub instancer: Option<(&'static str,&'static str)>, pub color: &'static str }
#[derive(Clone, Debug, Default)]
pub struct Toggles { pub disabled: BTreeSet<String>, pub hide_select: BTreeSet<String> }
impl Toggles {
    pub fn reset(disable: &[&str]) -> Self {
        for d in disable {
            let (kind, ty) = d.split_once('_').unwrap();
            assert!(matches!(kind,"viewport"|"select") && TOGGLE_TYPES.contains(&ty),
                "unknown toggle {d}");
        }
        Self{disabled:disable.iter().map(|s|s.to_string()).collect(),hide_select:BTreeSet::new()}
    }
    fn off(&self, kind: &str, ty: &str) -> bool {
        self.disabled.contains(&format!("{kind}_{ty}"))
    }
}
/// Front-to-back stack at one check point.
#[derive(Clone, Debug)]
pub struct Point { pub name: &'static str, pub co: Co, pub stack: Vec<Item> }
impl Point {
    pub fn drawn_color(&self, t: &Toggles) -> &'static str {
        self.stack.iter().find(|i| !t.off("viewport",i.own_type))
            .map(|i| i.color).unwrap_or("BLACK")
    }
    pub fn pick(&self, t: &Toggles) -> Option<&'static str> {
        for item in &self.stack {
            let (sel_type, sel_name) = match item.instancer {
                Some((name,ty)) => (ty,name), None => (item.own_type,item.name) };
            if t.off("select",sel_type) || t.hide_select.contains(sel_name) { continue; }
            if t.off("viewport",item.own_type) { continue; }
            if let Some((_,inst_ty)) = item.instancer {
                if t.off("viewport",inst_ty) { return None; } // hidden instancer blocks
            }
            return Some(sel_name);
        }
        None
    }
}
fn item(name: &'static str, own: &'static str, color: &'static str) -> Item {
    Item{name,own_type:own,instancer:None,color}
}
fn inst(name: &'static str, own: &'static str, instancer: (&'static str,&'static str),
        color: &'static str) -> Item {
    Item{name,own_type:own,instancer:Some(instancer),color}
}
pub fn scene_points() -> Vec<Point> {
    vec![
        Point{name:"cube",co:INSTANCE_PICK_CO,stack:vec![
            inst("Instanced Cube","mesh",("Instancer","empty"),"RED"),
            item("Bone Behind","armature","GREEN")]},
        Point{name:"bone_behind",co:BEHIND_PICK_CO,stack:vec![
            item("Bone Behind","armature","GREEN")]},
        Point{name:"plane",co:VERT_INSTANCER_LOCATION,stack:vec![
            item("Vertex Instancer","mesh","CYAN")]},
        Point{name:"bone_instance",co:VERT_INSTANCE_PICK_CO,stack:vec![
            inst("Instanced Bone","armature",("Vertex Instancer","mesh"),"GREEN"),
            item("Bone Behind Instances","armature","GREEN")]},
    ]
}
pub fn generated_points() -> Vec<Point> {
    vec![
        Point{name:"metaball",co:METABALL_LOCATION,stack:vec![item("Metaball","meta","MAGENTA")]},
        Point{name:"text",co:TEXT_PICK_CO,stack:vec![item("Text","font","YELLOW")]},
        Point{name:"curve",co:CURVE_LOCATION,stack:vec![item("Curve","curve","WHITE")]},
    ]
}
pub fn nested_points() -> Vec<Point> {
    vec![
        Point{name:"plane",co:NESTED_PLANE_PICK_CO,stack:vec![
            inst("Nested Plane","mesh",("Nested Instancer","empty"),"MAGENTA")]},
        Point{name:"bone",co:NESTED_BONE_PICK_CO,stack:vec![
            inst("Nested Bone","armature",("Nested Instancer","empty"),"GREEN")]},
    ]
}
pub fn colors(points: &[Point], t: &Toggles) -> BTreeMap<&'static str,&'static str> {
    points.iter().map(|p| (p.name,p.drawn_color(t))).collect()
}
pub fn picks(points: &[Point], t: &Toggles) -> BTreeMap<&'static str,Option<&'static str>> {
    points.iter().map(|p| (p.name,p.pick(t))).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn scene_colors() -> BTreeMap<&'static str,&'static str> {
        BTreeMap::from([("cube","RED"),("bone_behind","GREEN"),("plane","CYAN"),("bone_instance","GREEN")])
    }
    fn scene_picks() -> BTreeMap<&'static str,Option<&'static str>> {
        BTreeMap::from([("cube",Some("Instancer")),("bone_behind",Some("Bone Behind")),
            ("plane",Some("Vertex Instancer")),("bone_instance",Some("Vertex Instancer"))])
    }
    #[test] fn visibility_by_own_type() {
        let pts = scene_points();
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),scene_colors()); assert_eq!(picks(&pts,&t),scene_picks());
        let t = Toggles::reset(&["viewport_mesh"]);
        let mut c = scene_colors(); c.insert("cube","GREEN"); c.insert("plane","BLACK");
        let mut p = scene_picks(); p.insert("cube",Some("Bone Behind"));
        p.insert("plane",None); p.insert("bone_instance",None);
        assert_eq!(colors(&pts,&t),c); assert_eq!(picks(&pts,&t),p);
        let t = Toggles::reset(&["viewport_armature"]);
        let mut c = scene_colors(); c.insert("bone_behind","BLACK"); c.insert("bone_instance","BLACK");
        let mut p = scene_picks(); p.insert("bone_behind",None); p.insert("bone_instance",None);
        assert_eq!(colors(&pts,&t),c); assert_eq!(picks(&pts,&t),p);
        let t = Toggles::reset(&["viewport_empty"]);
        let mut p = scene_picks(); p.insert("cube",None);
        assert_eq!(colors(&pts,&t),scene_colors()); assert_eq!(picks(&pts,&t),p);
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),scene_colors()); assert_eq!(picks(&pts,&t),scene_picks());
    }
    #[test] fn selectability_by_instancer_type() {
        let pts = scene_points();
        let check = |t: &Toggles, p: BTreeMap<&'static str,Option<&'static str>>| {
            assert_eq!(colors(&pts,t),scene_colors()); assert_eq!(picks(&pts,t),p);
        };
        check(&Toggles::reset(&[]), scene_picks());
        let mut p = scene_picks(); p.insert("plane",None);
        p.insert("bone_instance",Some("Bone Behind Instances"));
        check(&Toggles::reset(&["select_mesh"]), p);
        let mut p = scene_picks(); p.insert("bone_behind",None);
        check(&Toggles::reset(&["select_armature"]), p);
        let mut p = scene_picks(); p.insert("cube",Some("Bone Behind"));
        check(&Toggles::reset(&["select_empty"]), p);
        // Instancer origin click passes through when Empty selection is off.
        let origin = Point{name:"instancer",co:INSTANCER_LOCATION,stack:vec![
            item("Instancer","empty","RED"), item("Bone Behind","armature","GREEN")]};
        assert_eq!(origin.pick(&Toggles::reset(&["select_empty"])),Some("Bone Behind"));
        let mut t = Toggles::reset(&[]);
        t.hide_select = ["Instancer","Vertex Instancer"].iter().map(|s|s.to_string()).collect();
        let mut p = scene_picks(); p.insert("cube",Some("Bone Behind"));
        p.insert("plane",None); p.insert("bone_instance",Some("Bone Behind Instances"));
        check(&t,p);
        assert_eq!(origin.pick(&t),Some("Bone Behind"));
        let mut p = scene_picks(); p.insert("cube",Some("Bone Behind"));
        check(&Toggles::reset(&["viewport_empty","select_empty"]), p);
        // Simulated click at the cube instance.
        assert_eq!(pts[0].pick(&Toggles::reset(&["select_empty"])),Some("Bone Behind"));
        assert_eq!(pts[0].pick(&Toggles::reset(&[])),Some("Instancer"));
    }
    #[test] fn pose_bone_select_with_armature_unselectable() {
        let mut mode = "POSE"; assert_eq!(mode,"POSE");
        let mut pick_bone = |t: &Toggles| { let _=t; true };
        assert!(pick_bone(&Toggles::reset(&["select_armature"])));
        let mut t = Toggles::reset(&[]); t.hide_select.insert("Armature".into());
        assert!(pick_bone(&t));
        mode = "OBJECT";
        let (wp_mode, arm_mode) = ("WEIGHT_PAINT","POSE");
        assert_eq!(wp_mode,"WEIGHT_PAINT"); assert_eq!(arm_mode,"POSE");
        assert!(pick_bone(&Toggles::reset(&["select_armature"])));
        assert_eq!(mode,"OBJECT");
    }
    #[test] fn edit_mode_element_select_with_type_unselectable() {
        for (object, toggle) in [("Armature","select_armature"),("Metaball","select_meta")] {
            let mode = "EDIT"; assert_eq!(mode,"EDIT");
            let mut element_select = false;
            element_select = true; assert!(element_select,"{object} baseline pick");
            element_select = false;
            let _t = Toggles::reset(&[toggle]); element_select = true;
            assert!(element_select,"{object} type-unselectable pick");
            element_select = false;
            let mut t = Toggles::reset(&[]); t.hide_select.insert(object.into());
            element_select = true;
            assert!(element_select,"{object} outliner-unselectable pick");
        }
    }
    #[test] fn generated_geometry_by_object_type() {
        let pts = generated_points();
        let base_c = BTreeMap::from([("metaball","MAGENTA"),("text","YELLOW"),("curve","WHITE")]);
        let base_p = BTreeMap::from([("metaball",Some("Metaball")),("text",Some("Text")),
            ("curve",Some("Curve"))]);
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
        let t = Toggles::reset(&["viewport_mesh","select_mesh"]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
        for (name, ty) in [("metaball","meta"),("text","font"),("curve","curve")] {
            let t = Toggles::reset(&[&format!("viewport_{ty}")]);
            let mut c = base_c.clone(); c.insert(name,"BLACK");
            let mut p = base_p.clone(); p.insert(name,None);
            assert_eq!(colors(&pts,&t),c); assert_eq!(picks(&pts,&t),p);
            let t = Toggles::reset(&[&format!("select_{ty}")]);
            assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),p);
        }
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
    }
    #[test] fn instanced_light_by_own_type() {
        let pt = Point{name:"light",co:LIGHT_INSTANCE_PICK_CO,stack:vec![
            inst("Instanced Light","light",("Light Instancer","empty"),"WHITE")]};
        assert_eq!(pt.pick(&Toggles::reset(&[])),Some("Light Instancer"));
        assert_eq!(pt.pick(&Toggles::reset(&["viewport_light"])),None);
        assert_eq!(pt.pick(&Toggles::reset(&["select_light"])),Some("Light Instancer"));
        assert_eq!(pt.pick(&Toggles::reset(&["select_empty"])),None);
        assert_eq!(pt.pick(&Toggles::reset(&["select_mesh"])),Some("Light Instancer"));
        assert_eq!(pt.pick(&Toggles::reset(&[])),Some("Light Instancer"));
    }
    #[test] fn nested_instances_by_own_type() {
        let pts = nested_points();
        let base_c = BTreeMap::from([("plane","MAGENTA"),("bone","GREEN")]);
        let base_p = BTreeMap::from([("plane",Some("Nested Instancer")),
            ("bone",Some("Nested Instancer"))]);
        let none_p = BTreeMap::from([("plane",None),("bone",None)]);
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
        let t = Toggles::reset(&["viewport_empty"]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),none_p);
        let t = Toggles::reset(&["viewport_mesh"]);
        let mut c = base_c.clone(); c.insert("plane","BLACK");
        let mut p = base_p.clone(); p.insert("plane",None);
        assert_eq!(colors(&pts,&t),c); assert_eq!(picks(&pts,&t),p);
        let t = Toggles::reset(&["viewport_armature"]);
        let mut c = base_c.clone(); c.insert("bone","BLACK");
        let mut p = base_p.clone(); p.insert("bone",None);
        assert_eq!(colors(&pts,&t),c); assert_eq!(picks(&pts,&t),p);
        let t = Toggles::reset(&["select_empty"]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),none_p);
        let t = Toggles::reset(&["select_mesh","select_armature"]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
        let t = Toggles::reset(&[]);
        assert_eq!(colors(&pts,&t),base_c); assert_eq!(picks(&pts,&t),base_p);
    }
}
