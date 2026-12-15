//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_offset_point_in_curve.cc` (upstream 7d892b4e).
//! Offset Point in Curve: shift control-point index within its spline.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_offset_point_in_curve.cc";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Offset Point in Curve"];
pub const UI_DESCRIPTION: &str = "Offset a control point index within its curve";
pub const IDNAMES: &[&str] = &[];
pub const ENUM_NAME_LEGACY: &[&str] = &["OFFSET_POINT_IN_CURVE"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Point Index", identifier: "Point Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The index of the control point to evaluate. Defaults to the current index" },
    SocketDef { name: "Offset", identifier: "Offset", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The number of control points along the curve to traverse" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Is Valid Offset", identifier: "Is Valid Offset", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "Whether the input control point plus the offset is a valid index of the original curve" },
    SocketDef { name: "Point Index", identifier: "Point Index", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "", description: "The index of the control point plus the offset within the entire curves data-block" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveInfo { pub point_counts: Vec<usize>, pub cyclic: Vec<bool> }
impl CurveInfo {
    pub fn curve_of_point(&self, point: usize) -> Option<(usize, usize)> {
        let mut start = 0;
        for (i, &n) in self.point_counts.iter().enumerate() {
            if point < start + n { return Some((i, point - start)); }
            start += n;
        }
        None
    }
    pub fn curve_start(&self, curve: usize) -> usize {
        self.point_counts.iter().take(curve).sum() }
}
/// Cyclic splines wrap the offset; open splines report Is Valid = false
/// and keep the original index when the offset leaves the spline.
pub fn execute(curves: &CurveInfo, point_indices: &[i32], offsets: &[i32])
    -> (Vec<i32>, Vec<bool>) {
    let mut out = Vec::new(); let mut valid = Vec::new();
    for (i, &p) in point_indices.iter().enumerate() {
        let off = offsets.get(i).copied().unwrap_or(0);
        let found = if p >= 0 { curves.curve_of_point(p as usize) } else { None };
        match found {
            Some((ci, idx)) => {
                let n = curves.point_counts[ci] as i32;
                let target = idx as i32 + off;
                if curves.cyclic.get(ci).copied().unwrap_or(false) {
                    out.push(curves.curve_start(ci) as i32 + target.rem_euclid(n));
                    valid.push(true);
                } else if target >= 0 && target < n {
                    out.push(curves.curve_start(ci) as i32 + target);
                    valid.push(true);
                } else { out.push(p); valid.push(false); }
            }
            None => { out.push(p); valid.push(false); }
        }
    }
    (out, valid)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn open_and_cyclic() {
        let c=CurveInfo{point_counts:vec![3,4],cyclic:vec![false,true]};
        let (o,v)=execute(&c,&[1,2,6],&[1,1,1]);
        assert_eq!(o,vec![2,2,3]); assert_eq!(v,vec![true,false,true]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
