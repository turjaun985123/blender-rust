//! CustomPivotControl component plan.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/components.py";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written-partial: bpy bone creation/placement and pivot widget mesh creation";
pub type Vec3 = [f64;3];
#[derive(Debug, Clone, PartialEq)]
pub struct CustomPivotControl {
    pub id_name: String, pub ctrl: String, pub mch: String,
    pub parent: Option<String>, pub scale: f64, pub scale_mch: f64,
    pub move_to: Option<String>, pub align_to: Option<String>, pub snap_to: Option<String>,
    pub widget_axis: f64, pub widget_cap: f64, pub widget_square: bool,
    pub position: Option<Vec3>, pub has_matrix: bool,
}
fn derived(name: &str, prefix: &str, suffix: &str) -> String {
    let base = ["ORG-","MCH-","DEF-"].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(name);
    let (stem, side) = match base.rfind('.') {
        Some(i) if matches!(&base[i+1..], "L"|"R"|"l"|"r") => (&base[..i], &base[i..]),
        _ => (base, ""),
    };
    format!("{}{}{}{}", prefix, stem, suffix, side)
}
impl CustomPivotControl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(stage: &str, id_name: &str, org_bone: &str, name: Option<&str>,
        parent: Option<String>, position: Option<Vec3>, has_matrix: bool,
        scale: f64, scale_mch: Option<f64>, move_to: Option<String>,
        align_to: Option<String>, snap_to: Option<String>,
        widget_axis: f64, widget_cap: f64, widget_square: bool) -> Result<Self,String> {
        if stage != "generate_bones" { return Err(format!("stage must be generate_bones, got {}", stage)); }
        let scale = if scale == 0.0 { 1.0 } else { scale };
        let scale_mch = scale_mch.filter(|s| *s != 0.0).unwrap_or(scale * 0.7);
        let ctrl = name.map(|s| s.to_string()).unwrap_or_else(|| derived(org_bone, "", "_pivot"));
        let mch = derived(&ctrl, "MCH-", "");
        Ok(Self { id_name: id_name.into(), ctrl, mch, parent, scale, scale_mch,
            move_to, align_to, snap_to, widget_axis, widget_cap, widget_square, position, has_matrix })
    }
    pub fn defaults(stage: &str, id_name: &str, org_bone: &str) -> Result<Self,String> {
        Self::new(stage,id_name,org_bone,None,None,None,false,1.0,None,None,None,None,1.5,1.0,true)
    }
    pub fn control(&self) -> &str { &self.ctrl }
    pub fn output(&self) -> &str { &self.mch }
    pub fn parent_bones_plan(&self) -> Vec<String> {
        let mut ops = vec![];
        if let Some(s) = &self.snap_to {
            ops.push(format!("copy_position:{}->{} scale={}", s, self.ctrl, self.scale));
            ops.push(format!("copy_position:{}->{} scale={}", s, self.mch, self.scale_mch));
        }
        if let Some(m) = &self.move_to {
            ops.push(format!("put_at_head:{}:{}", self.ctrl, m));
            ops.push(format!("put_at_head:{}:{}", self.mch, m));
        }
        if let Some(a) = &self.align_to {
            ops.push(format!("align_orientation:{}->{}", self.ctrl, a));
            ops.push(format!("align_orientation:{}->{}", self.mch, a));
        }
        if let Some(p) = &self.parent { ops.push(format!("parent:{}->{}", self.ctrl, p)); }
        ops.push(format!("parent:{}->{}", self.mch, self.ctrl));
        ops
    }
    pub fn constraint(&self) -> (String,&'static str,String,&'static str,[bool;3]) {
        (self.mch.clone(), "COPY_LOCATION", self.ctrl.clone(), "LOCAL", [true,true,true])
    }
    pub fn widget_plan(&self) -> (String,f64,f64,bool) {
        (self.ctrl.clone(), self.widget_axis, self.widget_cap, self.widget_square)
    }
    pub fn ctrl_keeps_org_parent(&self) -> bool { self.parent.is_none() }
}
#[cfg(test)]
mod tests { use super::*;
 #[test] fn pivot() {
   let c = CustomPivotControl::defaults("generate_bones","pivot","ORG-arm.L").unwrap();
   assert_eq!(c.control(), "arm_pivot.L"); assert_eq!(c.output(), "MCH-arm_pivot.L");
   assert!((c.scale_mch-0.7).abs()<1e-9);
   assert!(CustomPivotControl::defaults("initialize","p","ORG-x").is_err());
 } }
