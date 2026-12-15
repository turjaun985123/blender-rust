//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy operator registration,
//! context access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/node_wrangler/operators/align_selected.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 117;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator registration/context/datablock mutation omitted (operator descriptor, poll and execute logic modelled over plain data)";

pub const BL_IDNAME: &str = "node.nw_align_nodes";
pub const BL_LABEL: &str = "Align Nodes";
pub const BL_OPTIONS: &[&str] = &["REGISTER", "UNDO"];
/// `margin` IntProperty: name, description, default.
pub const MARGIN_NAME: &str = "Margin";
pub const MARGIN_DESCRIPTION: &str = "The amount of space between nodes";
pub const MARGIN_DEFAULT: i32 = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String,
    pub node_type: String,
    pub select: bool,
    pub hide: bool,
    /// Absolute (frame-unparented) location, top-left origin.
    pub location_absolute: (f32, f32),
    pub width: f32,
    pub height: f32,
    pub bl_height_min: f32,
}

impl Node {
    /// `get_center`: reroutes report their x, others x + half width.
    pub fn center(&self) -> f32 {
        if self.node_type == "REROUTE" { self.location_absolute.0 }
        else { self.location_absolute.0 + 0.5 * self.width }
    }
    /// `get_middle` with collapsed offset 10 for hidden nodes.
    pub fn middle(&self) -> f32 {
        if self.node_type == "REROUTE" { self.location_absolute.1 }
        else if self.hide { self.location_absolute.1 - 10.0 }
        else { self.location_absolute.1 - 0.5 * self.height }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished(Vec<(String, (f32, f32))>),
    /// Warning "No nodes to arrange in selection."
    Cancelled,
}

pub fn poll(is_node_editor: bool, has_tree: bool, tree_is_library: bool,
            tree_not_empty: bool, selected: usize) -> bool {
    is_node_editor && has_tree && !tree_is_library && tree_not_empty && selected >= 1
}

/// Mirror of `execute`: selected non-frame nodes are laid out in a row
/// when their x spread exceeds their y spread, else in a column.
/// Returns new absolute locations in layout order. When the active node
/// is in the selection the layout is shifted so it stays put, otherwise
/// it is re-centred on the selection's previous midpoint.
pub fn execute(nodes: &[Node], active_name: Option<&str>, margin: i32) -> Outcome {
    let mut selection: Vec<Node> = nodes.iter()
        .filter(|n| n.select && n.node_type != "FRAME").cloned().collect();
    if selection.is_empty() { return Outcome::Cancelled; }
    let active_loc = active_name.and_then(|name|
        selection.iter().find(|n| n.name == name).map(|n| n.location_absolute));
    let x_locs: Vec<f32> = selection.iter().map(|n| n.center()).collect();
    let y_locs: Vec<f32> = selection.iter().map(|n| n.middle()).collect();
    let (x_min, x_max) = (x_locs.iter().cloned().fold(f32::INFINITY, f32::min),
                          x_locs.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    let (y_min, y_max) = (y_locs.iter().cloned().fold(f32::INFINITY, f32::min),
                          y_locs.iter().cloned().fold(f32::NEG_INFINITY, f32::max));
    let mid_x = (x_max + x_min) / 2.0;
    let mid_y = (y_max + y_min) / 2.0;
    let horizontal = (x_max - x_min) > (y_max - y_min);
    if horizontal {
        selection.sort_by(|a, b| a.center().partial_cmp(&b.center()).unwrap());
    } else {
        selection.sort_by(|a, b| b.middle().partial_cmp(&a.middle()).unwrap());
    }
    let mut current_pos = 0.0f32;
    for node in &mut selection {
        let current_margin = margin as f32 * if node.hide { 0.5 } else { 1.0 };
        if horizontal {
            node.location_absolute.0 = current_pos;
            current_pos += current_margin + node.width;
            node.location_absolute.1 = mid_y + node.height / 2.0;
        } else {
            let hide_offset = if node.hide {
                (node.height - (node.bl_height_min + 6.0)) / 2.0
            } else { 0.0 };
            node.location_absolute.1 = current_pos - hide_offset;
            current_pos -= current_margin * 0.3 + node.height;
            node.location_absolute.0 = mid_x - node.width / 2.0;
        }
    }
    if let (Some(name), Some(old)) = (active_name, active_loc) {
        if let Some(active) = selection.iter().find(|n| n.name == name) {
            let diff = (old.0 - active.location_absolute.0, old.1 - active.location_absolute.1);
            for node in &mut selection {
                node.location_absolute.0 += diff.0;
                node.location_absolute.1 += diff.1;
            }
        }
    } else {
        let locs: Vec<f32> = selection.iter()
            .map(|n| if horizontal { n.center() } else { n.middle() }).collect();
        let new_mid = (locs.iter().cloned().fold(f32::INFINITY, f32::min)
            + locs.iter().cloned().fold(f32::NEG_INFINITY, f32::max)) / 2.0;
        for node in &mut selection {
            if horizontal { node.location_absolute.0 += mid_x - new_mid; }
            else { node.location_absolute.1 += mid_y - new_mid; }
        }
    }
    Outcome::Finished(selection.into_iter().map(|n| (n.name, n.location_absolute)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(name: &str, x: f32, y: f32) -> Node {
        Node { name: name.into(), node_type: "MATH".into(), select: true, hide: false,
            location_absolute: (x, y), width: 100.0, height: 80.0, bl_height_min: 30.0 }
    }
    #[test]
    fn wide_selection_aligns_horizontally() {
        match execute(&[node("A", 0.0, 0.0), node("B", 400.0, 10.0)], None, 50) {
            Outcome::Finished(v) => {
                assert_eq!(v[0].0, "A");
                assert!((v[1].1.0 - v[0].1.0 - 150.0).abs() < 0.001);
                assert_eq!(v[0].1.1, v[1].1.1);
            }
            Outcome::Cancelled => panic!("expected layout"),
        }
    }
    #[test]
    fn frames_only_cancels() {
        let mut f = node("F", 0.0, 0.0); f.node_type = "FRAME".into();
        assert_eq!(execute(&[f], None, 50), Outcome::Cancelled);
    }
}
