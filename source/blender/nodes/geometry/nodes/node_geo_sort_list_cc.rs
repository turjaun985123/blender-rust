//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sort_list.cc` (upstream 7d892b4e).
//! Sort List: typed list sorted within groups by weight, honoring selection.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sort_list.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Sort List"];
pub const UI_DESCRIPTION: &str = "Sort a list based on weights";
pub const IDNAMES: &[&str] = &["GeometryNodeSortList"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];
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
    PropertyDef { name: "socket_type", kind: "enum", default_value: "FLOAT", items: "tree-supported socket types" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "List", identifier: "List", socket_type: "Dynamic", structure_type: "List", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Dynamic", default_value: "true", min: "", max: "", flags: "hide_value", description: "Whether each element should participate in sorting" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Dynamic", default_value: "0", min: "", max: "", flags: "hide_value", description: "Elements with the same Group ID are sorted together" },
    SocketDef { name: "Sort Weight", identifier: "Sort Weight", socket_type: "Float", structure_type: "Dynamic", default_value: "0.0f", min: "", max: "", flags: "hide_value", description: "A field or list of values that will determine the sorted order" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "List", identifier: "List", socket_type: "Dynamic", structure_type: "List", default_value: "", min: "", max: "", flags: "propagate_all,align_with_previous", description: "" },
];

/// Same grouping rule as Sort Elements but over a plain list: values may
/// be single (broadcast), list, or field-like; here all are slices and
/// missing entries broadcast the defaults (selection true, group 0,
/// weight 0). Empty list passes through; output propagates from input.
pub fn execute<T: Clone>(list: &[T], selection: &[bool], group_id: &[i32],
                         weight: &[f32]) -> Vec<T> {
    let n = list.len();
    let sel: Vec<bool> = (0..n).map(|i| selection.get(i).copied()
        .unwrap_or_else(|| selection.first().copied().unwrap_or(true))).collect();
    let mut order: Vec<usize> = (0..n).filter(|&i| sel[i]).collect();
    order.sort_by(|&a, &b| {
        let ga = group_id.get(a).copied().unwrap_or(0);
        let gb = group_id.get(b).copied().unwrap_or(0);
        ga.cmp(&gb).then_with(|| weight.get(a).copied().unwrap_or(0.0)
            .partial_cmp(&weight.get(b).copied().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal))
    });
    let mut out = list.to_vec();
    let slots: Vec<usize> = (0..n).filter(|&i| sel[i]).collect();
    for (slot, src) in slots.into_iter().zip(order) { out[slot] = list[src].clone(); }
    out
}
/// Link search adopts the dragged socket type when the tree supports it.
pub fn type_for_link(socket_type: &str, tree_supports: bool) -> Option<&str> {
    if tree_supports { Some(socket_type) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sorts_within_groups() {
        assert_eq!(execute(&[10, 20, 30, 40], &[true; 4], &[0, 0, 1, 1],
                            &[2.0, 1.0, 9.0, 0.0]), vec![20, 10, 40, 30]);
    }
    #[test] fn empty_and_unselected() {
        assert!(execute::<i32>(&[], &[], &[], &[]).is_empty());
        assert_eq!(execute(&[3, 1, 2], &[false, true, true], &[], &[0.0, 2.0, 1.0]),
                   vec![3, 2, 1]);
    }
}
