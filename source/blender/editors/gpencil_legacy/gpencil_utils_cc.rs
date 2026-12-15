//! Legacy annotation utilities: which data-block slot an editor space
//! owns, whether a stroke may be used in a space, stroke-point to
//! screen conversion, brush-circle segment test, and the chunked
//! session stroke buffer. Editor/RNA/view objects are stand-ins; the
//! routing and arithmetic are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/gpencil_legacy/gpencil_utils.cc";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written";

pub const GP_STROKE_BUFFER_CHUNK: usize = 2048;
/// Screen coordinate used when a 3D point fails to project.
pub const V2D_IS_CLIPPED: i32 = -10000;

pub const GP_STROKE_3DSPACE: u32 = 1 << 0;
pub const GP_STROKE_2DSPACE: u32 = 1 << 1;
pub const GP_STROKE_2DIMAGE: u32 = 1 << 2;

/// Editor space types relevant to annotation routing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceType {
    Empty,
    Info,
    TopBar,
    View3d,
    Properties,
    Node,
    Sequencer,
    Image,
    Clip,
    Other,
}

/// Where a space's annotation data lives, and what the RNA owner
/// pointer is created from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationOwner {
    /// `scene->gpd`, owner is the scene ID.
    Scene,
    /// `nodetree->gpd`, owner is the node-tree ID.
    NodeTree,
    /// `sseq->gpd`, discrete pointer on the screen.
    SpaceSequencer,
    /// `sima->gpd`, discrete pointer on the screen.
    SpaceImage,
    /// `clip->gpd`, owner is the clip ID.
    MovieClip,
    /// `track->gpd`, discrete pointer on the clip.
    MovieTrackingTrack,
}

/// Context facts the routing switch reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpaceContext {
    pub has_area: bool,
    pub space_type: Option<SpaceType>,
    pub has_node_tree: bool,
    pub has_clip: bool,
    /// Clip editor annotation source is the active track.
    pub clip_src_is_track: bool,
    pub has_active_track: bool,
}

/// `ED_annotation_data_get_pointers_direct`: resolve the annotation
/// slot owner for an area. Unsupported spaces, the info space, a node
/// editor without a tree, a clip editor without a clip, and a track
/// source without an active track all yield `None` (no slot). Note
/// the clip-without-clip case falls out of the switch to `None` too.
pub fn annotation_data_owner(ctx: &SpaceContext) -> Option<AnnotationOwner> {
    if !ctx.has_area {
        return None;
    }
    match ctx.space_type? {
        SpaceType::Info => None,
        SpaceType::TopBar | SpaceType::View3d | SpaceType::Properties => {
            Some(AnnotationOwner::Scene)
        }
        SpaceType::Node => {
            if ctx.has_node_tree {
                Some(AnnotationOwner::NodeTree)
            } else {
                None
            }
        }
        SpaceType::Sequencer => Some(AnnotationOwner::SpaceSequencer),
        SpaceType::Image => Some(AnnotationOwner::SpaceImage),
        SpaceType::Clip => {
            if !ctx.has_clip {
                return None;
            }
            if ctx.clip_src_is_track {
                if ctx.has_active_track {
                    Some(AnnotationOwner::MovieTrackingTrack)
                } else {
                    None
                }
            } else {
                Some(AnnotationOwner::MovieClip)
            }
        }
        SpaceType::Empty | SpaceType::Other => None,
    }
}

/// `ED_annotation_data_get_active`: the data in the resolved slot, or
/// `None` when there is no slot.
pub fn annotation_data_active<'a, T>(ctx: &SpaceContext, slot: Option<&'a T>) -> Option<&'a T> {
    annotation_data_owner(ctx)?;
    slot
}

/// `ED_gpencil_stroke_can_use_direct`: 3D strokes only in the 3D view
/// (or properties), image strokes only in the image editor, 2D-space
/// strokes anywhere except the 3D view, view-aligned strokes anywhere.
pub fn stroke_can_use(space_type: Option<SpaceType>, stroke_flag: u32) -> bool {
    let Some(space) = space_type else { return false };
    if stroke_flag & GP_STROKE_3DSPACE != 0 {
        return matches!(space, SpaceType::View3d | SpaceType::Properties);
    }
    if stroke_flag & GP_STROKE_2DIMAGE != 0 {
        return space == SpaceType::Image;
    }
    if stroke_flag & GP_STROKE_2DSPACE != 0 {
        return space != SpaceType::View3d;
    }
    true
}

/// Segment-to-point distance test behind `edge_inside_circle`: true
/// when the closest point on segment a-b is within `radius` of `mval`.
pub fn edge_inside_circle(mval: [f32; 2], radius: i32, a: [f32; 2], b: [f32; 2]) -> bool {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len_sq > 0.0 {
        (((mval[0] - a[0]) * ab[0] + (mval[1] - a[1]) * ab[1]) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = [a[0] + t * ab[0], a[1] + t * ab[1]];
    let d = [mval[0] - closest[0], mval[1] - closest[1]];
    d[0] * d[0] + d[1] * d[1] <= (radius as f32) * (radius as f32)
}

/// `gpencil_stroke_inside_circle`.
pub fn stroke_inside_circle(mval: [f32; 2], radius: i32, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    edge_inside_circle(mval, radius, [x0 as f32, y0 as f32], [x1 as f32, y1 as f32])
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

/// Inputs for `gpencil_point_to_xy` over stand-ins. `projected_3d` is
/// the result of the 3D-view projection (`None` = projection failed);
/// `view2d` maps data-space coordinates to region coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointToXy {
    pub stroke_flag: u32,
    pub point: [f32; 3],
    pub region_winx: i32,
    pub region_winy: i32,
    pub subrect: Option<Rctf>,
    pub mat: [[f32; 4]; 4],
    pub projected_3d: Option<[i32; 2]>,
    /// View2D scale/offset: region = (view - offset) * scale, clipped
    /// to the region size by the caller stand-in.
    pub view2d_scale: [f32; 2],
    pub view2d_offset: [f32; 2],
}

impl Default for PointToXy {
    fn default() -> Self {
        Self {
            stroke_flag: 0,
            point: [0.0; 3],
            region_winx: 0,
            region_winy: 0,
            subrect: None,
            mat: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
            projected_3d: None,
            view2d_scale: [1.0, 1.0],
            view2d_offset: [0.0, 0.0],
        }
    }
}

/// `gpencil_point_to_xy`: 3D strokes project (clipped sentinel on
/// failure), 2D-space strokes go through the matrix then View2D, and
/// view-aligned strokes are percentages of the region (or of the
/// camera sub-rectangle when present).
pub fn point_to_xy(input: &PointToXy) -> (i32, i32) {
    if input.stroke_flag & GP_STROKE_3DSPACE != 0 {
        return match input.projected_3d {
            Some(xy) => (xy[0], xy[1]),
            None => (V2D_IS_CLIPPED, V2D_IS_CLIPPED),
        };
    }
    if input.stroke_flag & GP_STROKE_2DSPACE != 0 {
        let m = &input.mat;
        let p = input.point;
        let vec = [
            m[0][0] * p[0] + m[1][0] * p[1] + m[3][0],
            m[0][1] * p[0] + m[1][1] * p[1] + m[3][1],
        ];
        let x = ((vec[0] - input.view2d_offset[0]) * input.view2d_scale[0]) as i32;
        let y = ((vec[1] - input.view2d_offset[1]) * input.view2d_scale[1]) as i32;
        return (
            x.clamp(0, input.region_winx.max(0)),
            y.clamp(0, input.region_winy.max(0)),
        );
    }
    match input.subrect {
        None => (
            (input.point[0] / 100.0 * input.region_winx as f32) as i32,
            (input.point[1] / 100.0 * input.region_winy as f32) as i32,
        ),
        Some(rect) => (
            ((input.point[0] / 100.0) * (rect.xmax - rect.xmin)) as i32 + rect.xmin as i32,
            ((input.point[1] / 100.0) * (rect.ymax - rect.ymin)) as i32 + rect.ymin as i32,
        ),
    }
}

/// One session stroke point (`tGPspoint` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SessionPoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
    pub strength: f32,
}

/// Chunked session buffer behind `ED_gpencil_sbuffer_ensure`:
/// capacity grows one chunk at a time only when the next point would
/// overflow; `clear` zeroes the whole capacity and resets usage.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StrokeBuffer {
    points: Vec<SessionPoint>,
    used: usize,
}

impl StrokeBuffer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn capacity(&self) -> usize {
        self.points.len()
    }
    pub fn used(&self) -> usize {
        self.used
    }
    pub fn ensure(&mut self, clear: bool) {
        if self.used + 1 > self.points.len() {
            let new_len = self.points.len() + GP_STROKE_BUFFER_CHUNK;
            self.points.resize(new_len, SessionPoint::default());
        }
        if clear {
            self.used = 0;
            for point in &mut self.points {
                *point = SessionPoint::default();
            }
        }
    }
    pub fn push(&mut self, point: SessionPoint) {
        self.ensure(false);
        self.points[self.used] = point;
        self.used += 1;
    }
    pub fn as_slice(&self) -> &[SessionPoint] {
        &self.points[..self.used]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(space: SpaceType) -> SpaceContext {
        SpaceContext {
            has_area: true,
            space_type: Some(space),
            ..Default::default()
        }
    }

    #[test]
    fn routing() {
        assert_eq!(annotation_data_owner(&ctx(SpaceType::View3d)), Some(AnnotationOwner::Scene));
        assert_eq!(annotation_data_owner(&ctx(SpaceType::Info)), None);
        assert_eq!(annotation_data_owner(&ctx(SpaceType::Node)), None);
        let mut node = ctx(SpaceType::Node);
        node.has_node_tree = true;
        assert_eq!(annotation_data_owner(&node), Some(AnnotationOwner::NodeTree));
        let mut clip = ctx(SpaceType::Clip);
        assert_eq!(annotation_data_owner(&clip), None);
        clip.has_clip = true;
        clip.clip_src_is_track = true;
        assert_eq!(annotation_data_owner(&clip), None);
        clip.has_active_track = true;
        assert_eq!(
            annotation_data_owner(&clip),
            Some(AnnotationOwner::MovieTrackingTrack)
        );
        assert_eq!(annotation_data_owner(&SpaceContext::default()), None);
    }

    #[test]
    fn stroke_use_and_circle() {
        assert!(stroke_can_use(Some(SpaceType::View3d), GP_STROKE_3DSPACE));
        assert!(!stroke_can_use(Some(SpaceType::Image), GP_STROKE_3DSPACE));
        assert!(stroke_can_use(Some(SpaceType::Image), GP_STROKE_2DIMAGE));
        assert!(!stroke_can_use(Some(SpaceType::View3d), GP_STROKE_2DSPACE));
        assert!(stroke_can_use(Some(SpaceType::Sequencer), 0));
        assert!(!stroke_can_use(None, 0));
        assert!(stroke_inside_circle([5.0, 3.0], 3, 0, 0, 10, 0));
        assert!(!stroke_inside_circle([5.0, 4.0], 3, 0, 0, 10, 0));
    }

    #[test]
    fn point_conversion_and_buffer() {
        let view_aligned = PointToXy {
            point: [50.0, 25.0, 0.0],
            region_winx: 800,
            region_winy: 400,
            ..Default::default()
        };
        assert_eq!(point_to_xy(&view_aligned), (400, 100));
        let camera = PointToXy {
            subrect: Some(Rctf { xmin: 100.0, xmax: 500.0, ymin: 50.0, ymax: 250.0 }),
            ..view_aligned
        };
        assert_eq!(point_to_xy(&camera), (300, 100));
        let clipped = PointToXy {
            stroke_flag: GP_STROKE_3DSPACE,
            ..view_aligned
        };
        assert_eq!(point_to_xy(&clipped), (V2D_IS_CLIPPED, V2D_IS_CLIPPED));

        let mut buffer = StrokeBuffer::new();
        buffer.ensure(false);
        assert_eq!(buffer.capacity(), GP_STROKE_BUFFER_CHUNK);
        for _ in 0..GP_STROKE_BUFFER_CHUNK {
            buffer.push(SessionPoint::default());
        }
        buffer.push(SessionPoint { x: 1.0, ..Default::default() });
        assert_eq!(buffer.capacity(), 2 * GP_STROKE_BUFFER_CHUNK);
        buffer.ensure(true);
        assert_eq!(buffer.used(), 0);
        assert_eq!(buffer.capacity(), 2 * GP_STROKE_BUFFER_CHUNK);
    }
}
