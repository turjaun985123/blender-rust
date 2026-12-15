//! Rust port of sculpt-mode batch gathering.
//!
//! Visible PBVH leaf nodes become draw batches. Visibility is a
//! frustum test in object space; which nodes get their buffers
//! refreshed depends on navigation/painting state and paint flags.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_sculpt.cc";
pub const ORIGINAL_LINES: u32 = 202;
pub const STATUS: &str = "written";

pub const OB_MESH: i16 = 1;
pub const PAINT_FAST_NAVIGATE: i32 = 1 << 1;
pub const PAINT_SCULPT_DELAY_UPDATES: i32 = 1 << 4;
pub const RV3D_TAG_NAVIGATING: i32 = 1 << 0;
pub const RV3D_TAG_PAINTING: i32 = 1 << 2;

pub type SculptBatchFeature = u32;
pub const SCULPT_BATCH_DEFAULT: SculptBatchFeature = 0;
pub const SCULPT_BATCH_WIREFRAME: SculptBatchFeature = 1 << 0;
pub const SCULPT_BATCH_MASK: SculptBatchFeature = 1 << 1;
pub const SCULPT_BATCH_FACE_SET: SculptBatchFeature = 1 << 2;
pub const SCULPT_BATCH_VERTEX_COLOR: SculptBatchFeature = 1 << 3;
pub const SCULPT_BATCH_UV: SculptBatchFeature = 1 << 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: u64,
    pub has_elements: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SculptBatch {
    pub batch: Batch,
    pub material_slot: i32,
    pub debug_index: i32,
}

impl SculptBatch {
    pub fn debug_color(&self) -> [f32; 3] {
        const COLORS: [[f32; 3]; 9] = [
            [1.0, 0.2, 0.2],
            [0.2, 1.0, 0.2],
            [0.2, 0.2, 1.0],
            [1.0, 1.0, 0.2],
            [0.2, 1.0, 1.0],
            [1.0, 0.2, 1.0],
            [1.0, 0.7, 0.2],
            [0.2, 1.0, 0.7],
            [0.7, 0.2, 1.0],
        ];
        COLORS[(self.debug_index % 9) as usize]
    }
}

/// Attribute the batch buffers must carry.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum AttributeRequest {
    Position,
    Normal,
    Mask,
    FaceSet,
    Generic(String),
}

/// One PBVH leaf node as the gather step sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PbvhNode {
    pub fully_hidden: bool,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub tris_batch: Option<Batch>,
    pub lines_batch: Option<Batch>,
}

/// Object + mesh facts the gather step branches on. Matrices are
/// column-major `float4x4` (four columns of four).
#[derive(Clone, Debug, PartialEq)]
pub struct SculptObject {
    pub object_type: i16,
    pub has_sculpt_session: bool,
    pub has_pbvh: bool,
    pub object_to_world: [[f32; 4]; 4],
    pub material_count: i32,
    pub active_color_attribute: Option<String>,
    pub active_uv_map: Option<String>,
    pub nodes: Vec<PbvhNode>,
    /// Per-node material indices; empty means "all slot zero".
    pub material_indices: Vec<i32>,
}

/// Viewport/paint state, normally read from the global draw context.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SculptContext {
    pub has_region: bool,
    pub region_tags: i32,
    pub paint_flags: Option<i32>,
    /// World-space frustum planes `(normal, distance)`.
    pub frustum_planes: [[f32; 4]; 6],
}

/// What the draw cache is asked to ensure, recorded for inspection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnsureRequest {
    pub wireframe: bool,
    pub attributes: Vec<AttributeRequest>,
    pub fast_mode: bool,
    pub nodes_to_update: Vec<usize>,
}

fn transpose(m: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = m[row][col];
        }
    }
    out
}

fn transform_plane(m: &[[f32; 4]; 4], plane: [f32; 4]) -> [f32; 4] {
    // Column-major matrix times vector.
    let mut out = [0.0; 4];
    for row in 0..4 {
        out[row] = m[0][row] * plane[0]
            + m[1][row] * plane[1]
            + m[2][row] * plane[2]
            + m[3][row] * plane[3];
    }
    out
}

/// True when the AABB is not fully outside any frustum plane
/// (positive-vertex test).
pub fn aabb_intersects_frustum(min: [f32; 3], max: [f32; 3], planes: &[[f32; 4]; 6]) -> bool {
    for plane in planes {
        let corner = [
            if plane[0] >= 0.0 { max[0] } else { min[0] },
            if plane[1] >= 0.0 { max[1] } else { min[1] },
            if plane[2] >= 0.0 { max[2] } else { min[2] },
        ];
        let dist = plane[0] * corner[0] + plane[1] * corner[1] + plane[2] * corner[2] + plane[3];
        if dist < 0.0 {
            return false;
        }
    }
    true
}

/// Core gather shared by the feature and per-material entry points.
/// `ensure` stands in for the PBVH draw cache: it receives the
/// request and returns one optional batch per node.
pub fn sculpt_batches_get_ex<F>(
    object: &SculptObject,
    context: &SculptContext,
    use_wire: bool,
    attributes: &[AttributeRequest],
    ensure: F,
) -> (Vec<SculptBatch>, Option<EnsureRequest>)
where
    F: FnOnce(&EnsureRequest) -> Vec<Option<Batch>>,
{
    // The PBVH should always exist for non-empty sculpt meshes; it is
    // only reachable through a sculpt session.
    if !object.has_sculpt_session || !object.has_pbvh {
        return (Vec::new(), None);
    }

    let navigating = context.has_region && context.region_tags & RV3D_TAG_NAVIGATING != 0;

    // Move frustum planes to object space. Planes transform by the
    // transpose-inverse; using the inverse object matrix cancels the
    // inverse, leaving the transpose of the object matrix.
    let tmat = transpose(&object.object_to_world);
    let mut planes = context.frustum_planes;
    for plane in &mut planes {
        *plane = transform_plane(&tmat, *plane);
    }

    // Low-poly multires while navigating, when the paint allows it.
    let fast_mode = match context.paint_flags {
        Some(flags) if flags & PAINT_FAST_NAVIGATE != 0 => navigating,
        _ => false,
    };

    // Refresh only visible nodes while painting; refresh everything
    // otherwise so navigation stays smooth. Delayed updates force
    // the visible-only path.
    let mut update_only_visible =
        context.has_region && context.region_tags & RV3D_TAG_PAINTING == 0;
    if let Some(flags) = context.paint_flags {
        if flags & PAINT_SCULPT_DELAY_UPDATES != 0 {
            update_only_visible = true;
        }
    }

    let visible_nodes: Vec<usize> = object
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            !node.fully_hidden
                && aabb_intersects_frustum(node.bounds_min, node.bounds_max, &planes)
        })
        .map(|(index, _)| index)
        .collect();

    let nodes_to_update = if update_only_visible {
        visible_nodes.clone()
    } else {
        (0..object.nodes.len()).collect()
    };

    let request = EnsureRequest {
        wireframe: use_wire,
        attributes: if use_wire { Vec::new() } else { attributes.to_vec() },
        fast_mode,
        nodes_to_update,
    };
    let batches = ensure(&request);

    let max_material = (object.material_count - 1).max(0);
    let mut result = Vec::with_capacity(visible_nodes.len());
    for (pos, &node_index) in visible_nodes.iter().enumerate() {
        // Skip nodes with no visible geometry (e.g. all faces hidden).
        let Some(Some(batch)) = batches.get(node_index) else {
            continue;
        };
        if !batch.has_elements {
            continue;
        }
        let material_slot = if object.material_indices.is_empty() {
            0
        } else {
            object.material_indices[node_index].clamp(0, max_material)
        };
        result.push(SculptBatch {
            batch: *batch,
            material_slot,
            debug_index: pos as i32,
        });
    }
    (result, Some(request))
}

/// Feature-flag entry point: builds the attribute request list, then
/// gathers. Wireframe requests carry no attributes.
pub fn sculpt_batches_get<F>(
    object: &SculptObject,
    context: &SculptContext,
    features: SculptBatchFeature,
    ensure: F,
) -> (Vec<SculptBatch>, Option<EnsureRequest>)
where
    F: FnOnce(&EnsureRequest) -> Vec<Option<Batch>>,
{
    let mut attrs = vec![AttributeRequest::Position, AttributeRequest::Normal];
    if features & SCULPT_BATCH_MASK != 0 {
        attrs.push(AttributeRequest::Mask);
    }
    if features & SCULPT_BATCH_FACE_SET != 0 {
        attrs.push(AttributeRequest::FaceSet);
    }
    if features & SCULPT_BATCH_VERTEX_COLOR != 0 {
        if let Some(name) = &object.active_color_attribute {
            attrs.push(AttributeRequest::Generic(name.clone()));
        }
    }
    if features & SCULPT_BATCH_UV != 0 {
        if let Some(name) = &object.active_uv_map {
            if !name.is_empty() {
                attrs.push(AttributeRequest::Generic(name.clone()));
            }
        }
    }
    sculpt_batches_get_ex(object, context, features & SCULPT_BATCH_WIREFRAME != 0, &attrs, ensure)
}

/// Per-material entry point: attributes come from the materials'
/// node trees (draw attributes first, then UV layers), de-duplicated
/// by the caller the way the upstream sets do.
pub fn sculpt_batches_per_material_get<F>(
    object: &SculptObject,
    context: &SculptContext,
    draw_attribute_names: &[String],
    uv_layer_names: &[String],
    ensure: F,
) -> (Vec<SculptBatch>, Option<EnsureRequest>)
where
    F: FnOnce(&EnsureRequest) -> Vec<Option<Batch>>,
{
    debug_assert_eq!(object.object_type, OB_MESH);
    let mut attrs = vec![AttributeRequest::Position, AttributeRequest::Normal];
    for name in draw_attribute_names.iter().chain(uv_layer_names) {
        attrs.push(AttributeRequest::Generic(name.clone()));
    }
    sculpt_batches_get_ex(object, context, false, &attrs, ensure)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> [[f32; 4]; 4] {
        let mut m = [[0.0; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        m
    }

    fn node(min: f32, max: f32, hidden: bool, id: u64) -> PbvhNode {
        PbvhNode {
            fully_hidden: hidden,
            bounds_min: [min; 3],
            bounds_max: [max; 3],
            tris_batch: Some(Batch { id, has_elements: true }),
            lines_batch: Some(Batch { id: id + 100, has_elements: true }),
        }
    }

    fn object() -> SculptObject {
        SculptObject {
            object_type: OB_MESH,
            has_sculpt_session: true,
            has_pbvh: true,
            object_to_world: identity(),
            material_count: 2,
            active_color_attribute: Some("Col".into()),
            active_uv_map: Some("UVMap".into()),
            nodes: vec![node(-1.0, 1.0, false, 1), node(10.0, 11.0, false, 2), node(-1.0, 1.0, true, 3)],
            material_indices: vec![5, 0, 0],
        }
    }

    fn context() -> SculptContext {
        // Frustum: x,y,z in [-2, 2] via six inward planes.
        SculptContext {
            has_region: true,
            region_tags: 0,
            paint_flags: None,
            frustum_planes: [
                [1.0, 0.0, 0.0, 2.0],
                [-1.0, 0.0, 0.0, 2.0],
                [0.0, 1.0, 0.0, 2.0],
                [0.0, -1.0, 0.0, 2.0],
                [0.0, 0.0, 1.0, 2.0],
                [0.0, 0.0, -1.0, 2.0],
            ],
        }
    }

    fn ensure_from(object: &SculptObject) -> impl FnOnce(&EnsureRequest) -> Vec<Option<Batch>> {
        let batches: Vec<Option<Batch>> =
            object.nodes.iter().map(|n| n.tris_batch).collect();
        move |_| batches
    }

    #[test]
    fn visible_nodes_only_and_material_clamped() {
        let object = object();
        let (batches, request) = sculpt_batches_get(
            &object,
            &context(),
            SCULPT_BATCH_MASK | SCULPT_BATCH_VERTEX_COLOR | SCULPT_BATCH_UV,
            ensure_from(&object),
        );
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].batch.id, 1);
        assert_eq!(batches[0].material_slot, 1);
        assert_eq!(batches[0].debug_index, 0);
        let request = request.unwrap();
        assert_eq!(
            request.attributes,
            vec![
                AttributeRequest::Position,
                AttributeRequest::Normal,
                AttributeRequest::Mask,
                AttributeRequest::Generic("Col".into()),
                AttributeRequest::Generic("UVMap".into()),
            ]
        );
        // Not painting: only visible nodes refresh.
        assert_eq!(request.nodes_to_update, vec![0]);
    }

    #[test]
    fn painting_refreshes_all_and_fast_navigate() {
        let object = object();
        let mut ctx = context();
        ctx.region_tags = RV3D_TAG_PAINTING | RV3D_TAG_NAVIGATING;
        ctx.paint_flags = Some(PAINT_FAST_NAVIGATE);
        let (_, request) =
            sculpt_batches_get(&object, &ctx, SCULPT_BATCH_DEFAULT, ensure_from(&object));
        let request = request.unwrap();
        assert!(request.fast_mode);
        assert_eq!(request.nodes_to_update, vec![0, 1, 2]);
    }

    #[test]
    fn no_session_no_batches() {
        let mut object = object();
        object.has_sculpt_session = false;
        let (batches, request) =
            sculpt_batches_get(&object, &context(), SCULPT_BATCH_DEFAULT, ensure_from(&object));
        assert!(batches.is_empty());
        assert!(request.is_none());
    }

    #[test]
    fn per_material_attributes() {
        let object = object();
        let (_, request) = sculpt_batches_per_material_get(
            &object,
            &context(),
            &["roughness".to_string()],
            &["UVMap".to_string()],
            ensure_from(&object),
        );
        assert_eq!(
            request.unwrap().attributes,
            vec![
                AttributeRequest::Position,
                AttributeRequest::Normal,
                AttributeRequest::Generic("roughness".into()),
                AttributeRequest::Generic("UVMap".into()),
            ]
        );
    }
}
