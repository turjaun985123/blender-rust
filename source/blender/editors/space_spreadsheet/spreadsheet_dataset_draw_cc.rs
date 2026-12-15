//! Data-set tree view model: geometry components, domains, bundle items, viewer path.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_spreadsheet/spreadsheet_dataset_draw.cc";
pub const ORIGINAL_LINES: u32 = 1548;
pub const STATUS: &str = "written-partial: ui::TreeView widget construction and RNA property binding replaced by a plain tree model; viewer-path log resolution omitted";

/// Evaluation state of the displayed object (DNA ordering).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ObjectEvalState { #[default] Evaluated = 0, Original = 1, ViewerNode = 2 }
impl ObjectEvalState {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Evaluated => " (Evaluated)",
            Self::Original => " (Original)",
            Self::ViewerNode => " (Viewer)",
        }
    }
}

/// Identity of a selectable data-set node: component + domain, or bundle path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GeometryDataIdentifier {
    Domain { component_type: u8, domain: u8, layer_index: i32 },
    Bundle { path: Vec<String>, closure_in_out: u8 },
}
impl GeometryDataIdentifier {
    pub fn domain(component_type: u8, domain: u8) -> Self {
        Self::Domain { component_type, domain, layer_index: -1 }
    }
}

/// One node of the data-set tree (stand-in for the TreeView items).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeItem {
    pub label: String,
    pub icon: &'static str,
    pub identifier: Option<GeometryDataIdentifier>,
    pub children: Vec<TreeItem>,
    pub is_active: bool,
    pub row_count: Option<usize>,
}
impl TreeItem {
    pub fn new(label: impl Into<String>, icon: &'static str) -> Self {
        Self { label: label.into(), icon, ..Default::default() }
    }
    pub fn with_id(mut self, id: GeometryDataIdentifier) -> Self {
        self.identifier = Some(id); self
    }
    pub fn find_active(&self) -> Option<&TreeItem> {
        if self.is_active { return Some(self); }
        self.children.iter().find_map(|c| c.find_active())
    }
    pub fn count_nodes(&self) -> usize {
        1 + self.children.iter().map(|c| c.count_nodes()).sum::<usize>()
    }
}

/// Component/domain labels used by the tree items.
pub fn component_label(component_type: u8) -> &'static str {
    match component_type {
        0 => "Mesh", 1 => "Point Cloud", 2 => "Instances",
        3 => "Curves", 4 => "Volume", 5 => "Grease Pencil", _ => "Geometry",
    }
}
pub fn component_icon(component_type: u8) -> &'static str {
    match component_type {
        0 => "MESH_DATA", 1 => "POINTCLOUD_DATA", 2 => "GEOMETRY_SET",
        3 => "CURVE_DATA", 4 => "VOLUME_DATA", 5 => "OUTLINER_DATA_GREASEPENCIL",
        _ => "NONE",
    }
}
pub fn domain_label(domain: u8) -> &'static str {
    match domain {
        0 => "Vertex", 1 => "Edge", 2 => "Face", 3 => "Face Corner",
        4 => "Spline", 5 => "Instance", 6 => "Layer", _ => "Domain",
    }
}
pub fn domain_icon(domain: u8) -> &'static str {
    match domain {
        0 => "VERTEXSEL", 1 => "EDGESEL", 2 => "FACESEL", 3 => "FACE_CORNER",
        4 => "CURVE_PATH", 5 => "EMPTY_AXIS", 6 => "OUTLINER_DATA_GP_LAYER",
        _ => "NONE",
    }
}

/// Domains listed under each component (mesh 4, curves 2, grease pencil
/// layers handled separately, point cloud/instances 1, volume grids).
pub fn component_domains(component_type: u8) -> &'static [u8] {
    match component_type {
        0 => &[0, 1, 2, 3],
        1 => &[0],
        2 => &[5],
        3 => &[0, 4],
        5 => &[6],
        _ => &[],
    }
}

/// Summary of a geometry set for tree construction.
#[derive(Clone, Debug, Default)]
pub struct GeometrySummary {
    /// (component_type, [(domain, size)])
    pub components: Vec<(u8, Vec<(u8, usize)>)>,
    pub volume_grids: Vec<String>,
    pub grease_pencil_layers: Vec<String>,
    pub instance_references: Vec<String>,
    pub bundle_items: Vec<String>,
}

/// Build the "Data Set" tree: root geometry item with component children,
/// each with domain children carrying row counts.
pub fn build_data_set_tree(
    root_label: &str, eval_state: ObjectEvalState, summary: &GeometrySummary,
    active: Option<&GeometryDataIdentifier>,
) -> TreeItem {
    let mut root = TreeItem::new(
        format!("{root_label}{}", eval_state.suffix()), "GEOMETRY_SET");
    for (ctype, domains) in &summary.components {
        let mut comp = TreeItem::new(component_label(*ctype), component_icon(*ctype));
        if *ctype == 4 {
            let mut grids = TreeItem::new("Volume Grids", "VOLUME_DATA");
            for name in &summary.volume_grids {
                grids.children.push(TreeItem::new(name.clone(), "VOLUME_DATA"));
            }
            comp.children.push(grids);
        }
        if *ctype == 5 {
            let mut layers = TreeItem::new("Layers", "OUTLINER_DATA_GP_LAYER");
            for (i, name) in summary.grease_pencil_layers.iter().enumerate() {
                let mut layer = TreeItem::new(name.clone(), "OUTLINER_DATA_GP_LAYER")
                    .with_id(GeometryDataIdentifier::Domain {
                        component_type: 5, domain: 6, layer_index: i as i32 });
                layer.is_active = active == layer.identifier.as_ref();
                layers.children.push(layer);
            }
            comp.children.push(layers);
        }
        for (domain, size) in domains {
            let mut item = TreeItem::new(domain_label(*domain), domain_icon(*domain))
                .with_id(GeometryDataIdentifier::domain(*ctype, *domain));
            item.row_count = Some(*size);
            item.is_active = active == item.identifier.as_ref();
            comp.children.push(item);
        }
        root.children.push(comp);
    }
    if !summary.bundle_items.is_empty() {
        let mut bundle = TreeItem::new("Bundle", "GEOMETRY_SET");
        for key in &summary.bundle_items {
            bundle.children.push(
                TreeItem::new(key.clone(), "NONE")
                    .with_id(GeometryDataIdentifier::Bundle {
                        path: vec![key.clone()], closure_in_out: 0 }));
        }
        // Closure signature entries.
        for (label, in_out) in [("Inputs", 1u8), ("Outputs", 2u8)] {
            bundle.children.push(TreeItem::new(label, "NODE")
                .with_id(GeometryDataIdentifier::Bundle {
                    path: Vec::new(), closure_in_out: in_out }));
        }
        root.children.push(bundle);
    }
    root
}

/// Instances tree: one child per instance reference.
pub fn build_instances_tree(references: &[String]) -> TreeItem {
    let mut root = TreeItem::new("Instances", "GEOMETRY_SET");
    for name in references {
        root.children.push(TreeItem::new(name.clone(), "OBJECT_DATA"));
    }
    root
}

/// Viewer-path element kinds (DNA viewer path ordering).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ViewerPathElemType {
    Id = 0, Modifier = 1, GroupNode = 2, ViewerNode = 3,
    RepeatZone = 4, SimulationZone = 5, ForeachZone = 6, EvaluateClosure = 7,
}
impl ViewerPathElemType {
    pub fn label(self) -> &'static str {
        match self {
            Self::Id => "Data-Block", Self::Modifier => "Modifier",
            Self::GroupNode => "Group Node", Self::ViewerNode => "Viewer",
            Self::RepeatZone => "Repeat", Self::SimulationZone => "Simulation",
            Self::ForeachZone => "For Each Element",
            Self::EvaluateClosure => "Evaluate Closure",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerPathElem {
    pub elem_type: ViewerPathElemType,
    pub label: String,
    pub iteration: i32,
}
/// Build the viewer-path tree; the last element is the active one.
pub fn build_viewer_path_tree(path: &[ViewerPathElem]) -> TreeItem {
    let mut root = TreeItem::new("Viewer Path", "NODE");
    if path.is_empty() {
        root.children.push(TreeItem::new("No Data-Block", "NONE"));
        return root;
    }
    for (i, elem) in path.iter().enumerate() {
        let mut label = elem.label.clone();
        if elem.iteration > 0 {
            label = format!("{label} ({})", elem.iteration);
        }
        let mut item = TreeItem::new(label, "NODE");
        item.is_active = i + 1 == path.len();
        root.children.push(item);
    }
    root
}

/// Tree-view ids registered with the UI system.
pub const DATA_SET_TREE_VIEW_ID: &str = "geometry_domain_tree_view";
pub const INSTANCES_TREE_VIEW_ID: &str = "instance tree";
pub const VIEWER_PATH_TREE_VIEW_ID: &str = "viewer path";
pub const VIEWER_DATA_TREE_VIEW_ID: &str = "viewer data";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds_mesh_tree_with_active_domain() {
        let summary = GeometrySummary {
            components: vec![(0, vec![(0, 8), (2, 6)])],
            ..Default::default()
        };
        let active = GeometryDataIdentifier::domain(0, 2);
        let tree = build_data_set_tree("Cube", ObjectEvalState::Evaluated,
                                       &summary, Some(&active));
        assert_eq!(tree.label, "Cube (Evaluated)");
        assert_eq!(tree.find_active().unwrap().label, "Face");
        assert_eq!(tree.find_active().unwrap().row_count, Some(6));
    }
    #[test]
    fn empty_viewer_path() {
        let tree = build_viewer_path_tree(&[]);
        assert_eq!(tree.children[0].label, "No Data-Block");
    }
    #[test]
    fn bundle_and_closure_items() {
        let summary = GeometrySummary {
            bundle_items: vec!["value".into()], ..Default::default()
        };
        let tree = build_data_set_tree("Geo", ObjectEvalState::ViewerNode,
                                       &summary, None);
        let bundle = &tree.children[0];
        assert_eq!(bundle.children.len(), 3);
        assert_eq!(bundle.children[1].label, "Inputs");
    }
}
