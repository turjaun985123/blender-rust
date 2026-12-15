//! Rust port of `source/blender/editors/animation/anim_ipo_utils.cc`.
//! FCurve display names and rainbow channel colour. Live RNA
//! resolution is caller-supplied resolved data; naming/colour logic
//! is implemented here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_ipo_utils.cc";
pub const ORIGINAL_LINES: u32 = 343;
pub const STATUS: &str =
    "written-partial: live RNA path resolution and StructRNA property lookup (caller-supplied resolved names instead)";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResolvedProperty {
    pub prop_name: Option<String>,
    pub struct_name: Option<String>,
    pub element_name: Option<String>,
    pub is_array: bool,
    pub index_label: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurveRef {
    pub rna_path: String,
    pub array_index: i32,
    pub group_name: Option<String>,
    pub explicit_name: Option<String>,
}

/// Split RNA path honouring `["key"]` and `[index]` subscripts.
pub fn split_rna_path(path: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '.' => {
                if !cur.is_empty() {
                    out.push((std::mem::take(&mut cur), None));
                }
            }
            '[' => {
                let mut sub = String::new();
                let mut quoted = false;
                for c2 in chars.by_ref() {
                    match c2 {
                        '"' => quoted = !quoted,
                        ']' if !quoted => break,
                        _ => sub.push(c2),
                    }
                }
                out.push((std::mem::take(&mut cur), Some(sub)));
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push((cur, None));
    }
    out
}
pub fn last_property_name(path: &str) -> Option<String> {
    split_rna_path(path).into_iter().rev().find(|(n, _)| !n.is_empty()).map(|(n, _)| n)
}
pub fn quoted_element_key(path: &str) -> Option<String> {
    split_rna_path(path).into_iter().find_map(|(_, sub)| {
        sub.filter(|s| !s.is_empty() && s.chars().any(|c| !c.is_ascii_digit() && c != '-'))
    })
}
pub fn index_label(index: i32, resolved: Option<&str>) -> String {
    if let Some(l) = resolved.filter(|s| !s.is_empty()) {
        return l.to_string();
    }
    match index {
        0 => "X".into(),
        1 => "Y".into(),
        2 => "Z".into(),
        3 => "W".into(),
        other => other.to_string(),
    }
}
pub fn prettify(ident: &str) -> String {
    ident
        .split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut cs = w.chars();
            match cs.next() {
                Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `getname_anim_fcurve`: name plus whether a group prefix applies.
pub fn getname_anim_fcurve(fcu: &FCurveRef, res: &ResolvedProperty) -> (String, Option<bool>) {
    if let Some(name) = fcu.explicit_name.as_ref().filter(|s| !s.is_empty()) {
        return (name.clone(), Some(false));
    }
    let prop = res
        .prop_name
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| last_property_name(&fcu.rna_path).map(|s| prettify(&s)))
        .unwrap_or_else(|| fcu.rna_path.clone());
    let element = res
        .element_name
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| quoted_element_key(&fcu.rna_path));
    let mut name = match (&element, &fcu.group_name) {
        (Some(el), Some(g)) if el == g => prop.clone(),
        (Some(el), _) => format!("{el} : {prop}"),
        (None, Some(g)) => format!("{g} : {prop}"),
        (None, None) => prop.clone(),
    };
    if res.is_array && fcu.array_index >= 0 {
        name.push(' ');
        name.push_str(&index_label(fcu.array_index, res.index_label.as_deref()));
    }
    (name, Some(fcu.group_name.is_some()))
}

/// `getname_anim_fcurve_for_slot`.
pub fn getname_anim_fcurve_for_slot(slot: &str, fcu: &FCurveRef, res: &ResolvedProperty) -> String {
    let (name, _) = getname_anim_fcurve(fcu, res);
    if slot.is_empty() || name.starts_with(slot) {
        name
    } else {
        format!("{slot} : {name}")
    }
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i.rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}
/// `getcolor_fcurve_rainbow`.
pub fn getcolor_fcurve_rainbow(cur: i32, tot: i32) -> [f32; 3] {
    if tot <= 1 {
        return hsv_to_rgb(0.6, 0.5, 0.9);
    }
    hsv_to_rgb(cur.rem_euclid(tot) as f32 / tot as f32 * 0.85, 0.65, 0.9)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn naming() {
        assert_eq!(quoted_element_key("pose.bones[\"Arm.L\"].location").as_deref(), Some("Arm.L"));
        assert_eq!(quoted_element_key("modifiers[0].strength"), None);
        let fcu = FCurveRef {
            rna_path: "pose.bones[\"Arm\"].location".into(),
            array_index: 1,
            group_name: Some("Arm".into()),
            explicit_name: None,
        };
        let res = ResolvedProperty { prop_name: Some("Location".into()), is_array: true, ..Default::default() };
        assert_eq!(getname_anim_fcurve(&fcu, &res).0, "Location Y");
        let u = FCurveRef { group_name: None, ..fcu };
        assert_eq!(getname_anim_fcurve(&u, &res).0, "Arm : Location Y");
        assert_eq!(prettify("delta_rotation_euler"), "Delta Rotation Euler");
    }
    #[test]
    fn rainbow() {
        assert_ne!(getcolor_fcurve_rainbow(0, 4), getcolor_fcurve_rainbow(2, 4));
        assert_eq!(getcolor_fcurve_rainbow(5, 4), getcolor_fcurve_rainbow(1, 4));
        assert!(getcolor_fcurve_rainbow(1, 3).iter().all(|c| (0.0..=1.0).contains(c)));
    }
}
