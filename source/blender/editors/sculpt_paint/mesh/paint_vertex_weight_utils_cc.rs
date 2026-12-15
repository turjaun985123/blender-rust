//! Weight-paint utilities: sanity/ensure logic for the active vertex group
//! (incl. mirror group) and the scalar blend modes shared by weight and
//! vertex-color painting. Stand-ins: Object/Mesh -> plain group list state;
//! armature bone lookup -> optional active bone name. Blend-mode values
//! verified in IMB_imbuf.hh; formulas reproduced from the original helpers.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_vertex_weight_utils.cc";
pub const ORIGINAL_LINES: u32 = 319;
pub const STATUS: &str = "written-partial: Object/armature/notifier stand-ins, ensure logic and blend formulas faithful";

pub const WPAINT_ENSURE_MIRROR: u32 = 1 << 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WPaintVGroupIndex { pub active: i32, pub mirror: i32 }

#[derive(Clone, Debug, Default)]
pub struct WeightPaintObject {
    pub in_edit_mode: bool,
    pub has_mesh: bool,
    pub faces_num: usize,
    pub has_deform_verts: bool,
    pub defgroup_names: Vec<String>,
    /// 1-based active index, 0 = none (upstream vertex_group_active_index).
    pub vertex_group_active_index: i32,
    pub using_mirror_x_vertex_groups: bool,
    pub active_bone_name: Option<String>,
    pub deformed_by_armature: bool,
}
#[derive(Clone, Debug, Default)]
pub struct EnsureOutcome {
    pub ok: bool,
    pub created_deform_data: bool,
    pub created_group: bool,
    pub relations_tagged: bool,
    pub warning: Option<&'static str>,
    pub index: WPaintVGroupIndex,
}

/// Flip `.L`/`.R` (also `_L`/`_R`, `.l`/`.r`) side suffix, as
/// BLI_string_flip_side_name does for mirror group lookup.
pub fn flip_side_name(name: &str) -> String {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l"), ("_l", "_r"), ("_r", "_l")] {
        if let Some(stem) = name.strip_suffix(a) {
            return format!("{stem}{b}");
        }
    }
    name.to_string()
}

pub fn mirror_vgroup_ensure(ob: &mut WeightPaintObject, vgroup_active: i32) -> i32 {
    let Some(name) = ob.defgroup_names.get(vgroup_active as usize).cloned() else {
        return -1;
    };
    let flipped = flip_side_name(&name);
    if let Some(i) = ob.defgroup_names.iter().position(|n| *n == flipped) {
        return i as i32;
    }
    ob.defgroup_names.push(flipped);
    (ob.defgroup_names.len() - 1) as i32
}

pub fn ensure_data(ob: &mut WeightPaintObject, flag: u32) -> EnsureOutcome {
    let mut out = EnsureOutcome { index: WPaintVGroupIndex { active: -1, mirror: -1 }, ..Default::default() };
    if ob.in_edit_mode { return out; }
    if !ob.has_mesh || ob.faces_num == 0 { return out; }
    if !ob.has_deform_verts {
        ob.has_deform_verts = true;
        out.created_deform_data = true;
    }
    if ob.vertex_group_active_index <= 0 && ob.deformed_by_armature {
        if let Some(bone) = ob.active_bone_name.clone() {
            match ob.defgroup_names.iter().position(|n| *n == bone) {
                Some(i) => ob.vertex_group_active_index = i as i32 + 1,
                None => {
                    ob.defgroup_names.push(bone);
                    ob.vertex_group_active_index = ob.defgroup_names.len() as i32;
                    out.created_group = true;
                    out.relations_tagged = true;
                }
            }
        }
    }
    if ob.defgroup_names.is_empty() {
        ob.defgroup_names.push("Group".to_string());
        if ob.vertex_group_active_index <= 0 { ob.vertex_group_active_index = 1; }
        out.created_group = true;
        out.relations_tagged = true;
    }
    if ob.vertex_group_active_index <= 0 {
        out.warning = Some("No active vertex group for painting, aborting");
        return out;
    }
    out.index.active = ob.vertex_group_active_index - 1;
    if flag & WPAINT_ENSURE_MIRROR != 0 && ob.using_mirror_x_vertex_groups {
        out.index.mirror = mirror_vgroup_ensure(ob, out.index.active);
    }
    out.ok = true;
    out
}

/// IMB_BlendMode values used by the weight blend tool.
pub mod blend_mode {
    pub const MIX: i32 = 0;
    pub const ADD: i32 = 1;
    pub const SUB: i32 = 2;
    pub const MUL: i32 = 3;
    pub const LIGHTEN: i32 = 4;
    pub const DARKEN: i32 = 5;
    pub const ERASE_ALPHA: i32 = 6;
    pub const ADD_ALPHA: i32 = 7;
    pub const OVERLAY: i32 = 8;
    pub const HARDLIGHT: i32 = 9;
    pub const COLORDODGE: i32 = 12;
    pub const SCREEN: i32 = 13;
    pub const SOFTLIGHT: i32 = 14;
    pub const DIFFERENCE: i32 = 18;
    pub const EXCLUSION: i32 = 19;
}

pub fn wval_blend(weight: f32, paintval: f32, alpha: f32) -> f32 {
    let talpha = alpha.min(1.0);
    paintval * talpha + weight * (1.0 - talpha)
}
pub fn wval_add(weight: f32, paintval: f32, alpha: f32) -> f32 { weight + paintval * alpha }
pub fn wval_sub(weight: f32, paintval: f32, alpha: f32) -> f32 { weight - paintval * alpha }
pub fn wval_mul(weight: f32, paintval: f32, alpha: f32) -> f32 {
    ((1.0 - alpha) + alpha * paintval) * weight
}
pub fn wval_lighten(weight: f32, paintval: f32, alpha: f32) -> f32 {
    if weight < paintval { wval_blend(weight, paintval, alpha) } else { weight }
}
pub fn wval_darken(weight: f32, paintval: f32, alpha: f32) -> f32 {
    if weight > paintval { wval_blend(weight, paintval, alpha) } else { weight }
}
fn fac_mix(weight: f32, temp: f32, fac: f32) -> f32 { (1.0 - fac) * weight + temp * fac }
pub fn wval_colordodge(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    let temp = if paintval == 1.0 { 1.0 }
        else { ((weight * (225.0 / 255.0)) / (1.0 - paintval)).min(1.0) };
    fac_mix(weight, temp, fac)
}
pub fn wval_difference(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    fac_mix(weight, (weight - paintval).abs(), fac)
}
pub fn wval_screen(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    fac_mix(weight, (1.0 - (1.0 - weight) * (1.0 - paintval)).max(0.0), fac)
}
pub fn wval_hardlight(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    let temp = if paintval > 0.5 {
        1.0 - (1.0 - 2.0 * (paintval - 0.5)) * (1.0 - weight)
    } else { 2.0 * paintval * weight };
    fac_mix(weight, temp, fac)
}
pub fn wval_overlay(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    let temp = if weight > 0.5 {
        1.0 - (1.0 - 2.0 * (weight - 0.5)) * (1.0 - paintval)
    } else { 2.0 * paintval * weight };
    fac_mix(weight, temp, fac)
}
pub fn wval_softlight(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    let temp = if weight < 0.5 {
        2.0 * ((paintval / 2.0) + 0.25) * weight
    } else {
        1.0 - 2.0 * (1.0 - ((paintval / 2.0) + 0.25)) * (1.0 - weight)
    };
    temp * fac + weight * (1.0 - fac)
}
pub fn wval_exclusion(weight: f32, paintval: f32, fac: f32) -> f32 {
    if fac == 0.0 { return weight; }
    let temp = 0.5 - 2.0 * (weight - 0.5) * (paintval - 0.5);
    temp * fac + weight * (1.0 - fac)
}

/// Color-only modes fall back to plain blend upstream.
pub fn blend_tool(tool: i32, weight: f32, paintval: f32, alpha: f32) -> f32 {
    use blend_mode::*;
    match tool {
        MIX => wval_blend(weight, paintval, alpha),
        ADD => wval_add(weight, paintval, alpha),
        SUB => wval_sub(weight, paintval, alpha),
        MUL => wval_mul(weight, paintval, alpha),
        LIGHTEN => wval_lighten(weight, paintval, alpha),
        DARKEN => wval_darken(weight, paintval, alpha),
        COLORDODGE => wval_colordodge(weight, paintval, alpha),
        DIFFERENCE => wval_difference(weight, paintval, alpha),
        SCREEN => wval_screen(weight, paintval, alpha),
        HARDLIGHT => wval_hardlight(weight, paintval, alpha),
        OVERLAY => wval_overlay(weight, paintval, alpha),
        SOFTLIGHT => wval_softlight(weight, paintval, alpha),
        EXCLUSION => wval_exclusion(weight, paintval, alpha),
        _ => wval_blend(weight, paintval, alpha),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn blends() {
        assert_eq!(wval_blend(0.0, 1.0, 2.0), 1.0); // alpha clamped to 1
        assert_eq!(blend_tool(blend_mode::ADD, 0.5, 0.5, 1.0), 1.0);
        assert_eq!(wval_lighten(0.8, 0.2, 1.0), 0.8);
        assert_eq!(wval_screen(0.5, 0.5, 0.0), 0.5);
        assert_eq!(blend_tool(999, 0.0, 1.0, 0.5), 0.5);
    }
    #[test] fn ensure_and_mirror() {
        let mut ob = WeightPaintObject { has_mesh: true, faces_num: 1,
            defgroup_names: vec!["Arm.L".into()], vertex_group_active_index: 1,
            using_mirror_x_vertex_groups: true, ..Default::default() };
        let out = ensure_data(&mut ob, WPAINT_ENSURE_MIRROR);
        assert!(out.ok && out.index.active == 0 && out.index.mirror == 1);
        assert_eq!(ob.defgroup_names[1], "Arm.R");
        assert_eq!(flip_side_name("plain"), "plain");
    }
}
