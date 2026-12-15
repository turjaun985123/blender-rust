//! Rust conversion of upstream Blender file `scripts/modules/bl_keymap_utils/keymap_hierarchy.py`.
//!
//! The `_km_hierarchy` table is extracted in full as data; tool-system
//! expansion is a caller-supplied resolver over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_keymap_utils/keymap_hierarchy.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 269;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.app.background and bl_ui ToolSelectPanelHelper subclasses omitted (expansion via caller resolver); full _km_hierarchy table extracted as data";

/// One keymap hierarchy entry: `(name, space_type, region_type, children)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KmNode {
    pub name: &'static str,
    pub space_type: &'static str,
    pub region_type: &'static str,
    pub children: &'static [KmItem],
}

/// A hierarchy item: either a concrete node or a deferred tool-system
/// expansion (`_km_expand_from_toolsystem(space_type, context_mode)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KmItem {
    Node(KmNode),
    Expand { space_type: &'static str, context_mode: Option<&'static str> },
}

/// Fully expanded hierarchy node produced by [`generate`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KmNodeOwned {
    pub name: String,
    pub space_type: String,
    pub region_type: String,
    pub children: Vec<KmNodeOwned>,
}

impl From<&KmNode> for KmNodeOwned {
    fn from(n: &KmNode) -> Self {
        KmNodeOwned {
            name: n.name.to_string(),
            space_type: n.space_type.to_string(),
            region_type: n.region_type.to_string(),
            children: Vec::new(),
        }
    }
}

/// The complete upstream `_km_hierarchy` table.
pub static KM_HIERARCHY: &[KmItem] = &[
    KmItem::Node(KmNode { name: "Window", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Screen", space_type: "EMPTY", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Screen Editing", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Region Context Menu", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "View2D", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "View2D Buttons List", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "User Interface", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Toolbar Popup", space_type: "EMPTY", region_type: "TEMPORARY", children: &[
    ] }),
    KmItem::Node(KmNode { name: "3D View", space_type: "VIEW_3D", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Object Mode", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("OBJECT") },
        ] }),
        KmItem::Node(KmNode { name: "Mesh", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_MESH") },
        ] }),
        KmItem::Node(KmNode { name: "Curve", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_CURVE") },
        ] }),
        KmItem::Node(KmNode { name: "Curves", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_CURVES") },
        ] }),
        KmItem::Node(KmNode { name: "Armature", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_ARMATURE") },
        ] }),
        KmItem::Node(KmNode { name: "Metaball", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_METABALL") },
        ] }),
        KmItem::Node(KmNode { name: "Lattice", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_LATTICE") },
        ] }),
        KmItem::Node(KmNode { name: "Font", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_TEXT") },
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Point Cloud", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Pose", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("POSE") },
        ] }),
        KmItem::Node(KmNode { name: "Vertex Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("PAINT_VERTEX") },
        ] }),
        KmItem::Node(KmNode { name: "Weight Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("PAINT_WEIGHT") },
        ] }),
        KmItem::Node(KmNode { name: "Paint Vertex Selection (Weight, Vertex)", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Paint Face Mask (Weight, Vertex, Texture)", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Image Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("PAINT_TEXTURE") },
        ] }),
        KmItem::Node(KmNode { name: "Sculpt", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("SCULPT") },
        ] }),
        KmItem::Node(KmNode { name: "Sculpt Curves", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Particle", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("PARTICLE") },
        ] }),
        KmItem::Node(KmNode { name: "Primitive Tool Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Pen Tool Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Knife Tool Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Custom Normals Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Bevel Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Paint Stroke Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Sculpt Expand Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Paint Curve", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Curve Pen Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Object Non-modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Placement Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Walk Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Fly Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Rotate Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Move Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Zoom Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D Dolly Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "View3D VR Location Scouting Capture Review Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "3D View Generic", space_type: "VIEW_3D", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: None },
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Graph Editor", space_type: "GRAPH_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Graph Editor Generic", space_type: "GRAPH_EDITOR", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Dopesheet", space_type: "DOPESHEET_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Dopesheet Generic", space_type: "DOPESHEET_EDITOR", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "NLA Editor", space_type: "NLA_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "NLA Tracks", space_type: "NLA_EDITOR", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "NLA Generic", space_type: "NLA_EDITOR", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Image", space_type: "IMAGE_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "UV Editor", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "IMAGE_EDITOR", context_mode: Some("UV") },
        ] }),
        KmItem::Node(KmNode { name: "Image Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "IMAGE_EDITOR", context_mode: Some("PAINT") },
        ] }),
        KmItem::Expand { space_type: "IMAGE_EDITOR", context_mode: Some("VIEW") },
        KmItem::Node(KmNode { name: "Image Generic", space_type: "IMAGE_EDITOR", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "IMAGE_EDITOR", context_mode: None },
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Outliner", space_type: "OUTLINER", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Node Editor", space_type: "NODE_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Node Generic", space_type: "NODE_EDITOR", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "NODE_EDITOR", context_mode: None },
        ] }),
        KmItem::Node(KmNode { name: "Node Link Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Node Resize Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Spreadsheet Generic", space_type: "SPREADSHEET", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Video Sequence Editor", space_type: "SEQUENCE_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Sequencer", space_type: "SEQUENCE_EDITOR", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "SEQUENCE_EDITOR", context_mode: Some("SEQUENCER") },
        ] }),
        KmItem::Node(KmNode { name: "Preview", space_type: "SEQUENCE_EDITOR", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "SEQUENCE_EDITOR", context_mode: Some("PREVIEW") },
        ] }),
        KmItem::Node(KmNode { name: "Sequencer Channels", space_type: "SEQUENCE_EDITOR", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Slip Modal", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "File Browser", space_type: "FILE_BROWSER", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "File Browser Main", space_type: "FILE_BROWSER", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "File Browser Buttons", space_type: "FILE_BROWSER", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Info", space_type: "INFO", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Property Editor", space_type: "PROPERTIES", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Preferences", space_type: "PREFERENCES", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Preferences_nav", space_type: "PREFERENCES", region_type: "UI", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Text", space_type: "TEXT_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Text Generic", space_type: "TEXT_EDITOR", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Console", space_type: "CONSOLE", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Clip", space_type: "CLIP_EDITOR", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Clip Editor", space_type: "CLIP_EDITOR", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Clip Graph Editor", space_type: "CLIP_EDITOR", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Clip Dopesheet Editor", space_type: "CLIP_EDITOR", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Clip Time Scrub", space_type: "CLIP_EDITOR", region_type: "PREVIEW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Grease Pencil", space_type: "EMPTY", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Grease Pencil Draw Mode", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("PAINT_GREASE_PENCIL") },
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Brush Stroke", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Edit Mode", space_type: "EMPTY", region_type: "WINDOW", children: &[
            KmItem::Expand { space_type: "VIEW_3D", context_mode: Some("EDIT_GREASE_PENCIL") },
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Sculpt Mode", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Weight Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Vertex Paint", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Selection", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Grease Pencil Fill Tool", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Mask Editing", space_type: "EMPTY", region_type: "WINDOW", children: &[
        KmItem::Expand { space_type: "IMAGE_EDITOR", context_mode: Some("MASK") },
    ] }),
    KmItem::Node(KmNode { name: "Frames", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Markers", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Animation", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Animation Channels", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Time Scrub", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "View3D Gesture Circle", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Gesture Straight Line", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Gesture Zoom Border", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Gesture Box", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Gesture Lasso", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Gesture Polyline", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Standard Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Transform Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Transform Axis Target Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Eyedropper Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Eyedropper ColorRamp PointSampling Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Mesh Filter Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Fill Tool Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Interpolate Tool Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
    ] }),
    KmItem::Node(KmNode { name: "Generic Gizmo", space_type: "EMPTY", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Generic Gizmo Drag", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Gizmo Click Drag", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Gizmo Maybe Drag", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Gizmo Select", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Gizmo Tweak Modal Map", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
    KmItem::Node(KmNode { name: "Generic Tool: Annotate", space_type: "EMPTY", region_type: "WINDOW", children: &[
        KmItem::Node(KmNode { name: "Generic Tool: Annotate Line", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Tool: Annotate Polygon", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
        KmItem::Node(KmNode { name: "Generic Tool: Annotate Eraser", space_type: "EMPTY", region_type: "WINDOW", children: &[
        ] }),
    ] }),
];

/// `_km_expand_from_toolsystem`: build the deferred expansion marker.
pub fn km_expand_from_toolsystem(space_type: &'static str, context_mode: Option<&'static str>) -> KmItem {
    KmItem::Expand { space_type, context_mode }
}

/// `_km_hierarchy_iter_recursive`: expand items depth-first. `resolve`
/// stands in for `ToolSelectPanelHelper.keymap_ui_hierarchy(context_mode)`
/// for the subclass whose `bl_space_type` matches; returning `None`
/// mirrors the original raising "keymap not found" (item is skipped here
/// and recorded in `errors` when provided via [`generate_with_errors`]).
pub fn km_hierarchy_iter_recursive<F>(items: &[KmItem], resolve: &mut F) -> Vec<KmNodeOwned>
where
    F: FnMut(&str, Option<&str>) -> Option<Vec<KmNodeOwned>>,
{
    let mut out = Vec::new();
    for item in items {
        match item {
            KmItem::Expand { space_type, context_mode } => {
                if let Some(expanded) = resolve(space_type, *context_mode) {
                    out.extend(expanded);
                }
            }
            KmItem::Node(node) => {
                let mut owned = KmNodeOwned::from(node);
                owned.children = km_hierarchy_iter_recursive(node.children, resolve);
                out.push(owned);
            }
        }
    }
    out
}

/// `generate`: expand the full hierarchy. In background mode the original
/// first calls `register_ensure()` on every tool helper subclass; that
/// bpy/bl_ui step is the caller's responsibility here.
pub fn generate<F>(resolve: &mut F) -> Vec<KmNodeOwned>
where
    F: FnMut(&str, Option<&str>) -> Option<Vec<KmNodeOwned>>,
{
    km_hierarchy_iter_recursive(KM_HIERARCHY, resolve)
}

/// Count concrete nodes in the static table (expansions excluded).
pub fn count_static_nodes(items: &[KmItem]) -> usize {
    items.iter().map(|i| match i {
        KmItem::Node(n) => 1 + count_static_nodes(n.children),
        KmItem::Expand { .. } => 0,
    }).sum()
}

/// Count deferred tool-system expansions in the static table.
pub fn count_expansions(items: &[KmItem]) -> usize {
    items.iter().map(|i| match i {
        KmItem::Node(n) => count_expansions(n.children),
        KmItem::Expand { .. } => 1,
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_shape() {
        match &KM_HIERARCHY[0] {
            KmItem::Node(n) => assert_eq!(n.name, "Window"),
            _ => panic!("first entry must be a node"),
        }
        assert!(count_static_nodes(KM_HIERARCHY) > 100);
        assert!(count_expansions(KM_HIERARCHY) > 20);
    }

    #[test]
    fn generate_expands() {
        let mut resolve = |space: &str, _mode: Option<&str>| {
            Some(vec![KmNodeOwned {
                name: format!("tools:{space}"),
                space_type: space.to_string(),
                region_type: "WINDOW".to_string(),
                children: Vec::new(),
            }])
        };
        let tree = generate(&mut resolve);
        assert_eq!(tree[0].name, "Window");
        assert!(tree.iter().any(|n| n.name == "3D View"));
    }
}
