//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_path.cc`.
//! Shortest-path selection over a stand-in element graph (Dijkstra).

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_path.cc";
pub const ORIGINAL_LINES: u32 = 892;
pub const STATUS: &str = "written-partial: BMesh loop/edge/face tagging callbacks and mouse picking replaced by stand-in element graph";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str,
                         pub label: &'static str, pub description: &'static str,
                         pub default: &'static str }
const PATH_PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "use_face_step", kind: "bool", label: "Face Stepping",
        description: "Traverse connected faces (includes diagonals and edge-rings)",
        default: "false" },
    PropertyDef { identifier: "use_topology_distance", kind: "bool",
        label: "Topology Distance",
        description: "Find the minimum number of steps, ignoring spatial distance",
        default: "false" },
    PropertyDef { identifier: "use_fill", kind: "bool", label: "Fill Region",
        description: "Select all paths between the source/destination elements",
        default: "false" },
    PropertyDef { identifier: "skip", kind: "int", label: "Deselected",
        description: "Number of deselected elements in the repetitive sequence",
        default: "0" },
    PropertyDef { identifier: "nth", kind: "int", label: "Selected",
        description: "Number of selected elements in the repetitive sequence",
        default: "1" },
    PropertyDef { identifier: "offset", kind: "int", label: "Offset",
        description: "Offset from the starting point", default: "0" },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
                         pub description: &'static str, pub flag: u32,
                         pub properties: &'static [PropertyDef] }
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "UV_OT_shortest_path_pick", name: "Pick Shortest Path",
        description: "Select shortest path between two selections",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: PATH_PROPERTIES },
    OperatorDef { idname: "UV_OT_shortest_path_select", name: "Select Shortest Path",
        description: "Select shortest path between two vertices/edges/faces",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO, properties: PATH_PROPERTIES },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvSelectMode { Vert, Edge, Face }
#[derive(Clone, Copy, Debug)]
pub struct CheckerIntervalParams { pub nth: i32, pub skip: i32, pub offset: i32 }
impl Default for CheckerIntervalParams {
    fn default() -> Self { Self { nth: 1, skip: 0, offset: 0 } }
}
impl CheckerIntervalParams {
    pub fn from_op(nth: i32, skip: i32, offset: i32) -> Self {
        let period = (nth + skip).max(1);
        Self { nth, skip, offset: offset.rem_euclid(period) }
    }
    pub fn test(&self, depth: i32) -> bool {
        self.skip == 0
            || (self.offset + depth).rem_euclid(self.skip + self.nth) >= self.skip
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PathSelectParams {
    pub track_active: bool,
    pub use_topology_distance: bool,
    pub use_face_step: bool,
    pub use_fill: bool,
    pub interval: CheckerIntervalParams,
}
/// One selectable element (vert/edge/face depending on mode).
#[derive(Clone, Debug)]
pub struct PathElement {
    pub uv: [f32; 2],
    pub selected: bool,
    pub visible: bool,
    /// Neighbour element indices (face stepping adds diagonals upstream).
    pub neighbours: Vec<usize>,
}
fn dijkstra(elements: &[PathElement], src: usize, params: &PathSelectParams,
            aspect_y: f32) -> (Vec<f32>, Vec<Option<usize>>) {
    let n = elements.len();
    let mut dist = vec![f32::INFINITY; n];
    let mut prev: Vec<Option<usize>> = vec![None; n];
    let mut done = vec![false; n];
    if src >= n { return (dist, prev); }
    dist[src] = 0.0;
    loop {
        let mut u: Option<usize> = None;
        for i in 0..n {
            if !done[i] && dist[i] < f32::INFINITY
                && u.map_or(true, |c| dist[i] < dist[c]) { u = Some(i); }
        }
        let u = match u { Some(u) => u, None => break };
        done[u] = true;
        for &v in &elements[u].neighbours {
            if v >= n || !elements[v].visible { continue; }
            let w = if params.use_topology_distance { 1.0 } else {
                let dx = elements[v].uv[0] - elements[u].uv[0];
                let dy = (elements[v].uv[1] - elements[u].uv[1]) * aspect_y;
                (dx * dx + dy * dy).sqrt()
            };
            if dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                prev[v] = Some(u);
            }
        }
    }
    (dist, prev)
}
/// Select the shortest path src..dst. Returns the selected indices in
/// path order (empty when unreachable). Fill mode selects every element
/// lying on some shortest path; checker interval filters by depth.
pub fn uv_shortest_path_pick_ex(elements: &mut [PathElement], src: usize, dst: usize,
                               params: &PathSelectParams, aspect_y: f32) -> Vec<usize> {
    if src >= elements.len() || dst >= elements.len() { return Vec::new(); }
    let (dist_src, prev) = dijkstra(elements, src, params, aspect_y);
    if !dist_src[dst].is_finite() { return Vec::new(); }
    let mut chosen: Vec<(usize, i32)> = Vec::new(); // (index, depth)
    if params.use_fill {
        let (dist_dst, _) = dijkstra(elements, dst, params, aspect_y);
        let total = dist_src[dst];
        for i in 0..elements.len() {
            if elements[i].visible
                && (dist_src[i] + dist_dst[i] - total).abs() < 1e-5 {
                // Depth approximated by topological steps from src.
                let mut depth = 0; let mut cur = i;
                while cur != src {
                    match prev[cur] { Some(p) => { depth += 1; cur = p; }
                                      None => break }
                }
                chosen.push((i, depth));
            }
        }
    } else {
        let mut path = vec![dst];
        let mut cur = dst;
        while cur != src {
            match prev[cur] { Some(p) => { path.push(p); cur = p; }
                              None => return Vec::new() }
        }
        path.reverse();
        chosen = path.into_iter().enumerate().map(|(d, i)| (i, d as i32)).collect();
    }
    let mut selected = Vec::new();
    for (i, depth) in chosen {
        if params.interval.test(depth) {
            elements[i].selected = true;
            selected.push(i);
        }
    }
    selected
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus { Finished, Cancelled }
/// Pick variant: destination comes from the mouse-picked element index.
pub fn uv_shortest_path_pick_exec(elements: &mut [PathElement], active: Option<usize>,
                                  picked_index: i32, object_index: i32,
                                  params: &PathSelectParams, aspect_y: f32)
    -> OperatorStatus {
    if object_index == -1 || picked_index < 0 { return OperatorStatus::Cancelled; }
    let src = match active { Some(s) => s, None => return OperatorStatus::Cancelled };
    let mut params = *params;
    params.track_active = true;
    if uv_shortest_path_pick_ex(elements, src, picked_index as usize, &params, aspect_y)
        .is_empty() {
        OperatorStatus::Cancelled
    } else { OperatorStatus::Finished }
}
/// Select variant: exactly two elements must already be selected.
pub fn uv_shortest_path_select_exec(elements: &mut [PathElement],
                                    params: &PathSelectParams, aspect_y: f32)
    -> OperatorStatus {
    let selected: Vec<usize> = elements.iter().enumerate()
        .filter(|(_, e)| e.selected && e.visible).map(|(i, _)| i).collect();
    if selected.len() != 2 { return OperatorStatus::Cancelled; }
    if uv_shortest_path_pick_ex(elements, selected[0], selected[1], params, aspect_y)
        .is_empty() {
        OperatorStatus::Cancelled
    } else { OperatorStatus::Finished }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> Vec<PathElement> {
        // 3x3 grid, index = y*3+x.
        (0..9).map(|i| {
            let (x, y) = (i % 3, i / 3);
            let mut nb = Vec::new();
            if x > 0 { nb.push(i - 1); }
            if x < 2 { nb.push(i + 1); }
            if y > 0 { nb.push(i - 3); }
            if y < 2 { nb.push(i + 3); }
            PathElement { uv: [x as f32, y as f32], selected: false,
                          visible: true, neighbours: nb }
        }).collect()
    }
    #[test] fn shortest_path() {
        let mut els = grid();
        let params = PathSelectParams::default();
        let path = uv_shortest_path_pick_ex(&mut els, 0, 8, &params, 1.0);
        assert_eq!(path.len(), 5);
        assert_eq!(path[0], 0);
        assert_eq!(path[4], 8);
    }
    #[test] fn fill_and_checker() {
        let mut els = grid();
        let params = PathSelectParams { use_fill: true, ..Default::default() };
        let filled = uv_shortest_path_pick_ex(&mut els, 0, 8, &params, 1.0);
        assert_eq!(filled.len(), 9);
        let mut els = grid();
        let params = PathSelectParams {
            interval: CheckerIntervalParams::from_op(1, 1, 0),
            ..Default::default() };
        let path = uv_shortest_path_pick_ex(&mut els, 0, 2, &params, 1.0);
        assert_eq!(path, vec![1]);
    }
    #[test] fn select_exec_needs_two() {
        let mut els = grid();
        els[0].selected = true;
        assert_eq!(uv_shortest_path_select_exec(&mut els, &PathSelectParams::default(), 1.0),
                   OperatorStatus::Cancelled);
        els[8].selected = true;
        assert_eq!(uv_shortest_path_select_exec(&mut els, &PathSelectParams::default(), 1.0),
                   OperatorStatus::Finished);
        assert_eq!(OPERATORS[0].properties.len(), 6);
    }
}
