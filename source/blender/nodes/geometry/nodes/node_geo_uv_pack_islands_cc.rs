//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_uv_pack_islands.cc` (upstream 7d892b4e).
//! Pack UV Islands: shelf-pack UV islands into bounds with margin, optional rotation.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_uv_pack_islands.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: island extraction from mesh topology and exact shape packing omitted";

pub const UI_NAMES: &[&str] = &["Pack UV Islands"];
pub const UI_DESCRIPTION: &str = "Scale islands of a UV map and move them so they fill the UV space as much as possible";
pub const IDNAMES: &[&str] = &["GeometryNodeUVPackIslands"];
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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "UV", identifier: "UV", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value", description: "Faces to consider when packing islands" },
    SocketDef { name: "Margin", identifier: "Margin", socket_type: "Float", structure_type: "Single", default_value: "0.001f", min: "0.0f", max: "1.0f", flags: "", description: "Space between islands" },
    SocketDef { name: "Rotate", identifier: "Rotate", socket_type: "Bool", structure_type: "Single", default_value: "true", min: "", max: "", flags: "", description: "Rotate islands for best fit" },
    SocketDef { name: "Method", identifier: "Method", socket_type: "Menu", structure_type: "Single", default_value: "ShapeMethod::Aabb", min: "", max: "", flags: "optional_label,items=shape_method_items", description: "Method used for packing UV islands" },
    SocketDef { name: "Bottom Left", identifier: "Bottom Left", socket_type: "Vector", structure_type: "Single", default_value: "{0.0f, 0.0f}", min: "", max: "", flags: "subtype=PROP_XYZ", description: "Bottom-left corner of packing bounds" },
    SocketDef { name: "Top Right", identifier: "Top Right", socket_type: "Vector", structure_type: "Single", default_value: "{1.0f, 1.0f}", min: "", max: "", flags: "subtype=PROP_XYZ", description: "Top-right corner of packing bounds" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "UV", identifier: "UV", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_references", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeMethod { Aabb, Convex, Concave }
#[derive(Clone, Debug, PartialEq)]
pub struct IslandStandIn {
    pub corner_indices: Vec<usize>,
    pub min: [f32; 2],
    pub max: [f32; 2],
}
impl IslandStandIn {
    pub fn size(&self) -> [f32; 2] { [self.max[0]-self.min[0], self.max[1]-self.min[1]] }
}
/// Simplified shelf packing of island AABBs into [bottom_left, top_right]:
/// islands sorted by height descending, placed left-to-right with margin,
/// optionally rotated 90 degrees when that fits the shelf better. Returns
/// per-island (offset, rotated). Unselected islands keep offset zero.
pub fn execute(islands: &[IslandStandIn], selection: &[bool], margin: f32,
               rotate: bool, bottom_left: [f32; 2], top_right: [f32; 2])
    -> Vec<([f32; 2], bool)> {
    let margin = margin.clamp(0.0, 1.0);
    let width = (top_right[0] - bottom_left[0]).max(0.0);
    let mut order: Vec<usize> = (0..islands.len())
        .filter(|&i| selection.get(i).copied().unwrap_or(true)).collect();
    order.sort_by(|&a, &b| islands[b].size()[1]
        .partial_cmp(&islands[a].size()[1]).unwrap_or(std::cmp::Ordering::Equal));
    let mut result = vec![([0.0, 0.0], false); islands.len()];
    let (mut x, mut y, mut shelf_h) = (bottom_left[0], bottom_left[1], 0.0f32);
    for i in order {
        let size = islands[i].size();
        let rotated = rotate && size[0] > width && size[1] <= width;
        let (w, h) = if rotated { (size[1], size[0]) } else { (size[0], size[1]) };
        if x + w > bottom_left[0] + width && x > bottom_left[0] {
            x = bottom_left[0];
            y += shelf_h + margin;
            shelf_h = 0.0;
        }
        result[i] = ([x - islands[i].min[0], y - islands[i].min[1]], rotated);
        x += w + margin;
        shelf_h = shelf_h.max(h);
    }
    result
}
/// Apply offsets to corner UVs (z preserved).
pub fn apply(uvs: &mut [[f32; 3]], islands: &[IslandStandIn],
             placements: &[([f32; 2], bool)]) {
    for (island, (offset, _)) in islands.iter().zip(placements) {
        for &ci in &island.corner_indices {
            if let Some(uv) = uvs.get_mut(ci) { uv[0] += offset[0]; uv[1] += offset[1]; }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn packs_into_bounds() {
        let islands = vec![
            IslandStandIn { corner_indices: vec![0], min: [0.0, 0.0], max: [0.4, 0.4] },
            IslandStandIn { corner_indices: vec![1], min: [0.0, 0.0], max: [0.4, 0.4] },
        ];
        let placed = execute(&islands, &[true, true], 0.01, true, [0.0, 0.0], [1.0, 1.0]);
        assert_eq!(placed[0].0, [0.0, 0.0]);
        assert!((placed[1].0[0] - 0.41).abs() < 1e-6);
    }
}
