//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sort_elements.cc` (upstream 7d892b4e).
//! Sort Elements: reorder selected elements within groups by sort weight, per domain.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sort_elements.cc";
pub const ORIGINAL_LINES: u32 = 191;
pub const STATUS: &str = "written-partial: per-component element reordering (mesh/curve/instance topology remap) omitted";

pub const UI_NAMES: &[&str] = &["Sort Elements"];
pub const UI_DESCRIPTION: &str = "Rearrange geometry elements, changing their indices";
pub const IDNAMES: &[&str] = &["GeometryNodeSortElements"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 0;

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
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CORNER,CURVE,INSTANCE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to sort the elements of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Sort Weight", identifier: "Sort Weight", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Corner, Curve, Instance }
/// Core permutation: selected elements are sorted by (group_id, weight)
/// and written back into the selected slots in order; unselected elements
/// keep their positions. Stable for equal keys.
pub fn sort_permutation(selection: &[bool], group_id: &[i32], weight: &[f32]) -> Vec<usize> {
    let mut selected: Vec<usize> = (0..selection.len())
        .filter(|&i| selection.get(i).copied().unwrap_or(true)).collect();
    selected.sort_by(|&a, &b| {
        let ga = group_id.get(a).copied().unwrap_or(0);
        let gb = group_id.get(b).copied().unwrap_or(0);
        ga.cmp(&gb).then_with(|| {
            let wa = weight.get(a).copied().unwrap_or(0.0);
            let wb = weight.get(b).copied().unwrap_or(0.0);
            wa.partial_cmp(&wb).unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let mut perm: Vec<usize> = (0..selection.len()).collect();
    let slots: Vec<usize> = (0..selection.len())
        .filter(|&i| selection.get(i).copied().unwrap_or(true)).collect();
    for (slot, src) in slots.into_iter().zip(selected) { perm[slot] = src; }
    perm
}
pub fn apply<T: Clone>(values: &[T], perm: &[usize]) -> Vec<T> {
    perm.iter().map(|&i| values[i].clone()).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn groups_then_weight() {
        let perm = sort_permutation(&[true; 4], &[1, 0, 1, 0], &[2.0, 5.0, 1.0, 3.0]);
        assert_eq!(apply(&["a", "b", "c", "d"], &perm), vec!["d", "b", "c", "a"]);
    }
    #[test] fn unselected_fixed() {
        let perm = sort_permutation(&[true, false, true], &[0; 3], &[2.0, 0.0, 1.0]);
        assert_eq!(perm, vec![2, 1, 0]);
    }
}
