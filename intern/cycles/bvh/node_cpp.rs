//! Rust port of `intern/cycles/bvh/node.cpp` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/bvh/node.cpp";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str = "written";

/// Bounding box stand-in with guarded surface area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BoundBox {
    pub fn safe_area(&self) -> f32 {
        let s = [self.max[0] - self.min[0], self.max[1] - self.min[1], self.max[2] - self.min[2]];
        if s.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return 0.0;
        }
        2.0 * (s[0] * s[1] + s[1] * s[2] + s[2] * s[0])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BvhStat {
    NodeCount,
    InnerCount,
    LeafCount,
    TriangleCount,
    ChildNodeCount,
    AlignedCount,
    UnalignedCount,
    AlignedInnerCount,
    UnalignedInnerCount,
    AlignedLeafCount,
    UnalignedLeafCount,
    Depth,
}

/// Node tree the statistics/cost walks operate on.
#[derive(Clone, Debug, PartialEq)]
pub enum BvhNode {
    Inner {
        bounds: BoundBox,
        visibility: u32,
        is_unaligned: bool,
        time_from: f32,
        time_to: f32,
        children: Vec<BvhNode>,
    },
    Leaf {
        bounds: BoundBox,
        visibility: u32,
        is_unaligned: bool,
        time_from: f32,
        time_to: f32,
        lo: i32,
        hi: i32,
    },
}

impl BvhNode {
    pub fn leaf(bounds: BoundBox, visibility: u32, lo: i32, hi: i32) -> Self {
        BvhNode::Leaf { bounds, visibility, is_unaligned: false, time_from: 0.0, time_to: 1.0, lo, hi }
    }
    pub fn inner(bounds: BoundBox, children: Vec<BvhNode>) -> Self {
        BvhNode::Inner { bounds, visibility: 0, is_unaligned: false, time_from: 0.0, time_to: 1.0, children }
    }
    pub fn is_leaf(&self) -> bool {
        matches!(self, BvhNode::Leaf { .. })
    }
    pub fn num_children(&self) -> usize {
        match self {
            BvhNode::Inner { children, .. } => children.len(),
            BvhNode::Leaf { .. } => 0,
        }
    }
    pub fn num_triangles(&self) -> i32 {
        match self {
            BvhNode::Leaf { lo, hi, .. } => hi - lo,
            BvhNode::Inner { .. } => 0,
        }
    }
    fn bounds(&self) -> BoundBox {
        match self {
            BvhNode::Inner { bounds, .. } | BvhNode::Leaf { bounds, .. } => *bounds,
        }
    }
    fn is_unaligned(&self) -> bool {
        match self {
            BvhNode::Inner { is_unaligned, .. } | BvhNode::Leaf { is_unaligned, .. } => *is_unaligned,
        }
    }
    fn children(&self) -> &[BvhNode] {
        match self {
            BvhNode::Inner { children, .. } => children,
            BvhNode::Leaf { .. } => &[],
        }
    }

    /// Recursive subtree statistic, mirroring the original switch:
    /// depth counts levels, the rest accumulate over the subtree.
    pub fn subtree_size(&self, stat: BvhStat) -> i32 {
        if stat == BvhStat::Depth {
            if self.is_leaf() {
                return 1;
            }
            return 1 + self.children().iter().map(|c| c.subtree_size(stat)).max().unwrap_or(0);
        }
        let has_unaligned_child = self.children().iter().any(|c| c.is_unaligned());
        let own = match stat {
            BvhStat::NodeCount => 1,
            BvhStat::LeafCount => i32::from(self.is_leaf()),
            BvhStat::InnerCount => i32::from(!self.is_leaf()),
            BvhStat::TriangleCount => self.num_triangles(),
            BvhStat::ChildNodeCount => self.num_children() as i32,
            BvhStat::AlignedCount => i32::from(!self.is_unaligned()),
            BvhStat::UnalignedCount => i32::from(self.is_unaligned()),
            BvhStat::AlignedInnerCount => i32::from(!self.is_leaf() && !has_unaligned_child),
            BvhStat::UnalignedInnerCount => i32::from(!self.is_leaf() && has_unaligned_child),
            BvhStat::AlignedLeafCount => i32::from(self.is_leaf() && !self.is_unaligned()),
            BvhStat::UnalignedLeafCount => i32::from(self.is_leaf() && self.is_unaligned()),
            BvhStat::Depth => unreachable!(),
        };
        own + self.children().iter().map(|c| c.subtree_size(stat)).sum::<i32>()
    }

    /// SAH cost of the subtree: own cost weighted by hit probability,
    /// children weighted by relative surface area.
    pub fn subtree_sah_cost(&self, node_cost: f32, prim_cost: f32, probability: f32) -> f32 {
        let own = probability
            * (self.num_children() as f32 * node_cost + self.num_triangles() as f32 * prim_cost);
        let area = self.bounds().safe_area();
        own + self
            .children()
            .iter()
            .map(|c| {
                let ratio = if area > 0.0 { c.bounds().safe_area() / area } else { 0.0 };
                c.subtree_sah_cost(node_cost, prim_cost, probability * ratio)
            })
            .sum::<f32>()
    }

    /// Fill in zero visibility on inner nodes from their first two
    /// children, bottom-up; returns the node's visibility.
    pub fn update_visibility(&mut self) -> u32 {
        match self {
            BvhNode::Leaf { visibility, .. } => *visibility,
            BvhNode::Inner { visibility, children, .. } => {
                if *visibility == 0 && children.len() >= 2 {
                    let a = children[0].update_visibility();
                    let b = children[1].update_visibility();
                    *visibility = a | b;
                }
                *visibility
            }
        }
    }

    /// Propagate motion time ranges up from the first two children.
    pub fn update_time(&mut self) {
        if let BvhNode::Inner { time_from, time_to, children, .. } = self {
            if children.len() >= 2 {
                children[0].update_time();
                children[1].update_time();
                let (f0, t0) = children[0].time_range();
                let (f1, t1) = children[1].time_range();
                *time_from = f0.min(f1);
                *time_to = t0.max(t1);
            }
        }
    }

    pub fn time_range(&self) -> (f32, f32) {
        match self {
            BvhNode::Inner { time_from, time_to, .. }
            | BvhNode::Leaf { time_from, time_to, .. } => (*time_from, *time_to),
        }
    }

    /// Graphviz dump as a string (file writing stays with the caller;
    /// leaves and inner nodes get distinct fill colours).
    pub fn dump_graph(&self) -> String {
        fn walk(node: &BvhNode, parent: Option<usize>, next_id: &mut usize, out: &mut String) {
            let id = *next_id;
            *next_id += 1;
            let fill = if node.is_leaf() { "#ccccee" } else { "#cceecc" };
            out.push_str(&format!(
                "  node_{id} [label=\"{id}\",fillcolor=\"{fill}\",style=filled]\n"
            ));
            if let Some(p) = parent {
                out.push_str(&format!("  node_{p} -> node_{id};\n"));
            }
            for child in node.children() {
                walk(child, Some(id), next_id, out);
            }
        }
        let mut out = String::from("digraph BVH {\n");
        walk(self, None, &mut 0, &mut out);
        out.push_str("}\n");
        out
    }

    /// Indented debug print of the tree shape.
    pub fn print(&self, depth: usize) -> String {
        let indent = "  ".repeat(depth);
        match self {
            BvhNode::Leaf { lo, hi, .. } => format!("{indent}leaf node {lo} to {hi}\n"),
            BvhNode::Inner { children, .. } => {
                let mut s = format!("{indent}inner node\n");
                for child in children.iter().take(2) {
                    s.push_str(&child.print(depth + 1));
                }
                s
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bx(s: f32) -> BoundBox {
        BoundBox { min: [0.0; 3], max: [s; 3] }
    }
    fn tree() -> BvhNode {
        BvhNode::inner(
            bx(2.0),
            vec![BvhNode::leaf(bx(1.0), 0b01, 0, 3), BvhNode::leaf(bx(1.0), 0b10, 3, 5)],
        )
    }
    #[test]
    fn stats_and_cost() {
        let t = tree();
        assert_eq!(t.subtree_size(BvhStat::NodeCount), 3);
        assert_eq!(t.subtree_size(BvhStat::TriangleCount), 5);
        assert_eq!(t.subtree_size(BvhStat::Depth), 2);
        assert_eq!(t.subtree_size(BvhStat::AlignedInnerCount), 1);
        assert!(t.subtree_sah_cost(1.0, 1.0, 1.0) > 2.0);
    }
    #[test]
    fn visibility_time_and_dump() {
        let mut t = tree();
        assert_eq!(t.update_visibility(), 0b11);
        t.update_time();
        assert_eq!(t.time_range(), (0.0, 1.0));
        let g = t.dump_graph();
        assert!(g.starts_with("digraph BVH {"));
        assert!(g.contains("node_0 -> node_1;"));
        assert!(t.print(0).contains("leaf node 0 to 3"));
    }
}
