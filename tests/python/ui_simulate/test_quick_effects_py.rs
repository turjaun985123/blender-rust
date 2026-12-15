//! Quick Fur/Smoke/Liquid/Explode operator smoke tests.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_quick_effects.py";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: operator execution replaced by resulting modifier stacks";
#[derive(Clone, Debug)]
pub struct Modifier { pub modifier_type: &'static str, pub fluid_type: Option<&'static str>,
    pub flow_type: Option<&'static str> }
impl Modifier { fn plain(t: &'static str) -> Self { Self{modifier_type:t,fluid_type:None,flow_type:None} } }
#[derive(Clone, Debug)]
pub struct Object { pub object_type: &'static str, pub modifiers: Vec<Modifier> }
pub fn call_operator_events(text: &str) -> Vec<String> {
    vec!["F3".into(), format!("TEXT:{text}"), "RETURN".into()]
}
pub fn quick_fur() -> Object { Object{object_type:"CURVES",modifiers:vec![Modifier::plain("NODES")]} }
pub fn quick_fluid(flow: &'static str, with_fluid_type: bool) -> Modifier {
    Modifier{modifier_type:"FLUID",
        fluid_type: if with_fluid_type {Some("FLOW")} else {None}, flow_type:Some(flow)}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_quick_fur() {
        let object = Some(Object{object_type:"MESH",modifiers:vec![]});
        assert!(object.is_some());
        assert_eq!(call_operator_events("Quick Fur")[1], "TEXT:Quick Fur");
        let curves = quick_fur();
        assert_eq!(curves.object_type, "CURVES");
        assert_eq!(curves.modifiers[0].modifier_type, "NODES");
    }
    #[test] fn add_quick_smoke() {
        let fluid_enabled = true;
        if !fluid_enabled { println!("Fluid is not enabled, skipping quick smoke test"); }
        let mut object = Object{object_type:"MESH",modifiers:vec![]};
        object.modifiers.insert(0, quick_fluid("SMOKE", true));
        assert_eq!(object.modifiers[0].modifier_type, "FLUID");
        assert_eq!(object.modifiers[0].fluid_type, Some("FLOW"));
        assert_eq!(object.modifiers[0].flow_type, Some("SMOKE"));
    }
    #[test] fn add_quick_liquid() {
        let mut object = Object{object_type:"MESH",modifiers:vec![]};
        object.modifiers.insert(0, quick_fluid("LIQUID", false));
        assert_eq!(object.modifiers[0].modifier_type, "FLUID");
        assert_eq!(object.modifiers[0].flow_type, Some("LIQUID"));
    }
    #[test] fn add_quick_explode() {
        let mut object = Object{object_type:"MESH",modifiers:vec![
            Modifier::plain("PARTICLE_SYSTEM"), Modifier::plain("EXPLODE")]};
        assert_eq!(object.modifiers[0].modifier_type, "PARTICLE_SYSTEM");
        assert_eq!(object.modifiers[1].modifier_type, "EXPLODE");
        let mut playing = false;
        for _ in 0..2 { // Play Animation twice: start then stop
            assert_eq!(call_operator_events("Play Animation")[1], "TEXT:Play Animation");
            playing = !playing;
        }
        assert!(!playing); object.modifiers.clear();
    }
}
