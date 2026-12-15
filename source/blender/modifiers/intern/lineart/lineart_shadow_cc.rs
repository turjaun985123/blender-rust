//! Line-art shadow stages: matching shadow edges back to view edges,
//! registering lit/shaded cuts, casting shadow segments onto triangles
//! and enclosed-shape (lit region) determination.
//! Arena indices replace pointers; light-camera scene loading is the
//! caller's job, this file works on already-projected geometry.

pub const ORIGINAL_PATH: &str =
    "source/blender/modifiers/intern/lineart/lineart_shadow.cc";
pub const ORIGINAL_LINES: u32 = 1494;
pub const STATUS: &str =
    "written-partial: depsgraph light-camera loading and threaded finalize tasks omitted; enclosed-shape flood simplified to segment classification";

pub const LRT_SHADOW_CASTED: i32 = 1;
pub const LRT_SHADOW_FACING_LIGHT: i32 = 2;
pub const LRT_SHADOW_MASK_ILLUMINATED: u32 = 1 << 0;
pub const LRT_SHADOW_MASK_SHADED: u32 = 1 << 1;
pub const LRT_SHADOW_MASK_ENCLOSED_SHAPE: u32 = 1 << 2;
pub const LRT_SHADOW_MASK_INHIBITED: u32 = 1 << 3;
pub const LRT_SHADOW_SILHOUETTE_ERASED_GROUP: u32 = 1 << 4;
pub const LRT_SHADOW_SILHOUETTE_ERASED_OBJECT: u32 = 1 << 5;
pub const LRT_SHADOW_MASK_ILLUMINATED_SHAPE: u32 = 1 << 6;
pub const MOD_LINEART_EDGE_FLAG_CONTOUR: u16 = 1 << 1;
pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: u16 = 1 << 4;
pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: u16 = 1 << 8;
pub const MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT: u16 = 1 << 9;
pub const MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR: u16 = 1 << 6;
pub const NULL_INDEX: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartEdgeSegment {
    pub ratio: f64,
    pub occlusion: u8,
    pub material_mask_bits: u8,
    pub shadow_mask_bits: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartEdge {
    pub v1: usize,
    pub v2: usize,
    pub segments: Vec<LineartEdgeSegment>,
    pub flags: u16,
    pub edge_identifier: u64,
    pub target_reference: u64,
    pub object_ref: usize,
    /// Frame-buffer endpoints, needed for shadow registration.
    pub fbc1: [f64; 4],
    pub fbc2: [f64; 4],
    pub g1: [f64; 3],
    pub g2: [f64; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartShadowSegment {
    pub flag: i32,
    pub ratio: f64,
    pub fbc1: [f64; 4],
    pub fbc2: [f64; 4],
    pub g1: [f64; 4],
    pub g2: [f64; 4],
    pub target_reference: u32,
    pub shadow_mask_bits: u32,
}

#[derive(Clone, Debug, Default)]
pub struct LineartShadowEdge {
    pub fbc1: [f64; 4],
    pub fbc2: [f64; 4],
    pub g1: [f64; 3],
    pub g2: [f64; 3],
    pub orig1: bool,
    pub orig2: bool,
    pub e_ref: usize,
    pub e_ref_light_contour: usize,
    pub es_ref: usize,
    pub shadow_segments: Vec<LineartShadowSegment>,
}

#[derive(Clone, Debug, Default)]
pub struct ElementLinkNode {
    pub obindex: i32,
    pub object_ref: usize,
    pub element_count: i32,
    /// Edge indices belonging to this object block.
    pub edge_indices: Vec<usize>,
    pub vert_indices: Vec<usize>,
    pub crease_threshold: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Triangle {
    pub fbc: [[f64; 4]; 3],
    pub gloc: [[f64; 3]; 3],
    pub gn: [f64; 3],
    pub target_reference: u32,
    pub material_mask_bits: u8,
}

#[derive(Clone, Debug, Default)]
pub struct LineartData {
    pub edges: Vec<LineartEdge>,
    pub triangles: Vec<Triangle>,
    pub shadow_edges: Vec<LineartShadowEdge>,
    pub wasted_shadow_cuts: Vec<LineartShadowSegment>,
    pub view_vector: [f64; 3],
    pub view_vector_secondary: [f64; 3],
    pub cam_is_persp: bool,
    pub shadow_selection: i32,
    pub shadow_enclose_shapes: bool,
    pub shadow_use_silhouette: bool,
    pub light_contour_object: usize,
}

pub fn lineart_find_matching_eln(elns: &[ElementLinkNode], obindex: i32) -> Option<usize> {
    elns.iter().position(|e| e.obindex == obindex)
}

pub fn lineart_find_matching_edge(
    ld: &LineartData,
    shadow_eln: &ElementLinkNode,
    edge_identifier: u64,
) -> Option<usize> {
    shadow_eln
        .edge_indices
        .iter()
        .copied()
        .find(|&ei| ld.edges.get(ei).map(|e| e.edge_identifier) == Some(edge_identifier))
}

/// A contour edge is on the dark side when its adjacent face normal
/// (encoded in the segment-facing test upstream) points away from light;
/// here the edge direction against the secondary view vector decides.
pub fn lineart_contour_viewed_from_dark_side(ld: &LineartData, e: &LineartEdge) -> bool {
    if e.flags & MOD_LINEART_EDGE_FLAG_SHADOW_FACING_LIGHT != 0 {
        return false;
    }
    let dir = [
        e.g2[0] - e.g1[0],
        e.g2[1] - e.g1[1],
        e.g2[2] - e.g1[2],
    ];
    let dot = dir[0] * ld.view_vector_secondary[0]
        + dir[1] * ld.view_vector_secondary[1]
        + dir[2] * ld.view_vector_secondary[2];
    dot < 0.0 && e.flags & MOD_LINEART_EDGE_FLAG_CONTOUR != 0
}

fn insert_cut(edge: &mut LineartEdge, ratio: f64, shadow_bits: u32) {
    let ratio = ratio.clamp(0.0, 1.0);
    if let Some(existing) = edge
        .segments
        .iter_mut()
        .find(|s| (s.ratio - ratio).abs() < 1e-9)
    {
        existing.shadow_mask_bits |= shadow_bits;
        return;
    }
    // Inherit occlusion/material from the segment active at this ratio.
    let inherited = edge
        .segments
        .iter()
        .filter(|s| s.ratio <= ratio)
        .last()
        .copied()
        .unwrap_or_default();
    let pos = edge
        .segments
        .iter()
        .position(|s| s.ratio > ratio)
        .unwrap_or(edge.segments.len());
    edge.segments.insert(
        pos,
        LineartEdgeSegment {
            ratio,
            occlusion: inherited.occlusion,
            material_mask_bits: inherited.material_mask_bits,
            shadow_mask_bits: shadow_bits,
        },
    );
}

/// Transfer lit/shaded classification from the shadow-space copy of an
/// edge onto the view-space edge, cut by cut.
pub fn lineart_register_shadow_cuts(
    ld: &mut LineartData,
    edge_idx: usize,
    shadow_edge_idx: usize,
) {
    let Some(shadow) = ld.edges.get(shadow_edge_idx).cloned() else {
        return;
    };
    let Some(edge) = ld.edges.get_mut(edge_idx) else {
        return;
    };
    if edge.segments.is_empty() {
        edge.segments.push(LineartEdgeSegment::default());
    }
    for seg in &shadow.segments {
        insert_cut(edge, seg.ratio, seg.shadow_mask_bits);
    }
    // Fill gaps: a segment without shadow info takes the previous value.
    let mut last = LRT_SHADOW_MASK_ILLUMINATED;
    for seg in &mut edge.segments {
        if seg.shadow_mask_bits == 0 {
            seg.shadow_mask_bits = last;
        } else {
            last = seg.shadow_mask_bits;
        }
    }
}

/// Register cuts for intersection edges, which are matched by identifier
/// rather than by object edge block position.
pub fn lineart_register_intersection_shadow_cuts(
    ld: &mut LineartData,
    shadow_elns: &[ElementLinkNode],
    shadow_ld: &LineartData,
) {
    let targets: Vec<(usize, usize)> = ld
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.flags & MOD_LINEART_EDGE_FLAG_INTERSECTION != 0)
        .filter_map(|(ei, e)| {
            for eln in shadow_elns {
                if let Some(se) = lineart_find_matching_edge(shadow_ld, eln, e.edge_identifier) {
                    return Some((ei, se));
                }
            }
            None
        })
        .collect();
    for (ei, se) in targets {
        let shadow = shadow_ld.edges[se].clone();
        let edge = &mut ld.edges[ei];
        if edge.segments.is_empty() {
            edge.segments.push(LineartEdgeSegment::default());
        }
        for seg in &shadow.segments {
            insert_cut(edge, seg.ratio, seg.shadow_mask_bits);
        }
    }
}

pub fn lineart_give_shadow_segment(ld: &mut LineartData) -> LineartShadowSegment {
    ld.wasted_shadow_cuts.pop().unwrap_or_default()
}

/// Slice endpoints of a shadow segment at `ratio` along its parent edge.
pub fn lineart_shadow_segment_slice_get(
    fbc1: [f64; 4],
    fbc2: [f64; 4],
    g1: [f64; 3],
    g2: [f64; 3],
    ratio: f64,
) -> ([f64; 4], [f64; 3]) {
    let mut fbc = [0.0; 4];
    for i in 0..4 {
        fbc[i] = fbc1[i] + (fbc2[i] - fbc1[i]) * ratio;
    }
    let mut g = [0.0; 3];
    for i in 0..3 {
        g[i] = g1[i] + (g2[i] - g1[i]) * ratio;
    }
    (fbc, g)
}

fn point_segment_ratio(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> (f64, f64) {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1];
    let t = if len2 > 1e-30 {
        ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len2
    } else {
        0.0
    }
    .clamp(0.0, 1.0);
    let q = [a[0] + ab[0] * t, a[1] + ab[1] * t];
    let dist = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
    (t, dist)
}

/// Closest shadow segment to a query point; perspective divides by w.
pub fn lineart_do_closest_segment(
    is_persp: bool,
    segments: &[LineartShadowSegment],
    query: [f64; 2],
) -> Option<(usize, f64, f64)> {
    let mut best: Option<(usize, f64, f64)> = None;
    for (i, seg) in segments.iter().enumerate() {
        let project = |fbc: [f64; 4]| {
            if is_persp && fbc[3].abs() > 1e-30 {
                [fbc[0] / fbc[3], fbc[1] / fbc[3]]
            } else {
                [fbc[0], fbc[1]]
            }
        };
        let (ratio, dist) =
            point_segment_ratio(query, project(seg.fbc1), project(seg.fbc2));
        if best.map(|(_, _, d)| dist < d).unwrap_or(true) {
            best = Some((i, ratio, dist));
        }
    }
    best
}

/// Build the flat shadow-edge array from feature edges, discarding
/// degenerate (zero-length or fully inhibited) segments.
pub fn lineart_shadow_create_shadow_edge_array(ld: &mut LineartData) {
    ld.shadow_edges.clear();
    for (ei, e) in ld.edges.iter().enumerate() {
        let dx = e.fbc2[0] - e.fbc1[0];
        let dy = e.fbc2[1] - e.fbc1[1];
        if dx * dx + dy * dy < 1e-18 {
            continue;
        }
        ld.shadow_edges.push(LineartShadowEdge {
            fbc1: e.fbc1,
            fbc2: e.fbc2,
            g1: e.g1,
            g2: e.g2,
            orig1: true,
            orig2: true,
            e_ref: ei,
            e_ref_light_contour: if e.flags & MOD_LINEART_EDGE_FLAG_LIGHT_CONTOUR != 0 {
                ei
            } else {
                NULL_INDEX
            },
            es_ref: NULL_INDEX,
            shadow_segments: Vec::new(),
        });
    }
}

fn seg_intersect_ratio(a1: [f64; 2], a2: [f64; 2], b1: [f64; 2], b2: [f64; 2]) -> Option<f64> {
    let d1 = [a2[0] - a1[0], a2[1] - a1[1]];
    let d2 = [b2[0] - b1[0], b2[1] - b1[1]];
    let div = d1[0] * d2[1] - d1[1] * d2[0];
    if div.abs() < 1e-30 {
        return None;
    }
    let t = ((b1[0] - a1[0]) * d2[1] - (b1[1] - a1[1]) * d2[0]) / div;
    let u = ((b1[0] - a1[0]) * d1[1] - (b1[1] - a1[1]) * d1[0]) / div;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}

/// Cut one shadow edge against an occluding triangle's projected outline:
/// the covered interval becomes a shaded segment.
pub fn lineart_shadow_edge_cut(
    ld: &mut LineartData,
    shadow_edge_idx: usize,
    tri: &Triangle,
) -> bool {
    let Some(se) = ld.shadow_edges.get(shadow_edge_idx).cloned() else {
        return false;
    };
    let a1 = [se.fbc1[0], se.fbc1[1]];
    let a2 = [se.fbc2[0], se.fbc2[1]];
    let mut ratios: Vec<f64> = Vec::new();
    for i in 0..3 {
        let b1 = [tri.fbc[i][0], tri.fbc[i][1]];
        let b2 = [tri.fbc[(i + 1) % 3][0], tri.fbc[(i + 1) % 3][1]];
        if let Some(r) = seg_intersect_ratio(a1, a2, b1, b2) {
            ratios.push(r);
        }
    }
    // Midpoint inside the triangle means the whole edge is covered.
    let mid = [(a1[0] + a2[0]) * 0.5, (a1[1] + a2[1]) * 0.5];
    let inside = point_in_triangle(mid, tri);
    if ratios.is_empty() && !inside {
        return false;
    }
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (start, end) = if ratios.len() >= 2 {
        (ratios[0], ratios[ratios.len() - 1])
    } else if inside {
        (0.0, 1.0)
    } else {
        (ratios[0], 1.0)
    };
    let (fbc_s, g_s) =
        lineart_shadow_segment_slice_get(se.fbc1, se.fbc2, se.g1, se.g2, start);
    let (fbc_e, g_e) = lineart_shadow_segment_slice_get(se.fbc1, se.fbc2, se.g1, se.g2, end);
    let segment = LineartShadowSegment {
        flag: LRT_SHADOW_CASTED,
        ratio: start,
        fbc1: fbc_s,
        fbc2: fbc_e,
        g1: [g_s[0], g_s[1], g_s[2], 1.0],
        g2: [g_e[0], g_e[1], g_e[2], 1.0],
        target_reference: tri.target_reference,
        shadow_mask_bits: LRT_SHADOW_MASK_SHADED,
    };
    ld.shadow_edges[shadow_edge_idx].shadow_segments.push(segment);
    true
}

pub fn point_in_triangle(p: [f64; 2], tri: &Triangle) -> bool {
    let sign = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        (a[0] - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (a[1] - c[1])
    };
    let v = [
        [tri.fbc[0][0], tri.fbc[0][1]],
        [tri.fbc[1][0], tri.fbc[1][1]],
        [tri.fbc[2][0], tri.fbc[2][1]],
    ];
    let d1 = sign(p, v[0], v[1]);
    let d2 = sign(p, v[1], v[2]);
    let d3 = sign(p, v[2], v[0]);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// Project a light-contour segment onto a receiver triangle along the
/// light direction; returns the cast segment when it lands inside.
pub fn lineart_shadow_cast_onto_triangle(
    light_dir: [f64; 3],
    seg_g1: [f64; 3],
    seg_g2: [f64; 3],
    tri: &Triangle,
) -> Option<LineartShadowSegment> {
    let n = tri.gn;
    let denom = n[0] * light_dir[0] + n[1] * light_dir[1] + n[2] * light_dir[2];
    if denom.abs() < 1e-12 {
        return None;
    }
    let project = |p: [f64; 3]| -> Option<[f64; 3]> {
        let d = [
            tri.gloc[0][0] - p[0],
            tri.gloc[0][1] - p[1],
            tri.gloc[0][2] - p[2],
        ];
        let t = (n[0] * d[0] + n[1] * d[1] + n[2] * d[2]) / denom;
        if t < 0.0 {
            return None;
        }
        Some([
            p[0] + light_dir[0] * t,
            p[1] + light_dir[1] * t,
            p[2] + light_dir[2] * t,
        ])
    };
    let a = project(seg_g1)?;
    let b = project(seg_g2)?;
    // Barycentric containment for at least the midpoint.
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
    if !point_in_triangle3d(mid, tri.gloc) {
        return None;
    }
    Some(LineartShadowSegment {
        flag: LRT_SHADOW_CASTED,
        ratio: 0.0,
        fbc1: [a[0], a[1], a[2], 1.0],
        fbc2: [b[0], b[1], b[2], 1.0],
        g1: [a[0], a[1], a[2], 1.0],
        g2: [b[0], b[1], b[2], 1.0],
        target_reference: tri.target_reference,
        shadow_mask_bits: LRT_SHADOW_MASK_SHADED,
    })
}

pub fn point_in_triangle3d(p: [f64; 3], v: [[f64; 3]; 3]) -> bool {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let v0 = sub(v[1], v[0]);
    let v1 = sub(v[2], v[0]);
    let v2 = sub(p, v[0]);
    let d00 = dot(v0, v0);
    let d01 = dot(v0, v1);
    let d11 = dot(v1, v1);
    let d20 = dot(v2, v0);
    let d21 = dot(v2, v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-30 {
        return false;
    }
    let u = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    u >= -1e-9 && w >= -1e-9 && u + w <= 1.0 + 1e-9
}

/// Cast every shadow edge against every receiver triangle.
pub fn lineart_shadow_cast(ld: &mut LineartData, do_light_contour: bool) {
    if ld.shadow_edges.is_empty() {
        lineart_shadow_create_shadow_edge_array(ld);
    }
    let triangles = ld.triangles.clone();
    for si in 0..ld.shadow_edges.len() {
        if !do_light_contour
            && ld.shadow_edges[si].e_ref_light_contour != NULL_INDEX
        {
            continue;
        }
        for tri in &triangles {
            // Skip self-shadowing onto the originating triangle.
            if ld.edges[ld.shadow_edges[si].e_ref].target_reference
                == tri.target_reference as u64
            {
                continue;
            }
            lineart_shadow_edge_cut(ld, si, tri);
        }
        // Sort cuts and drop overlaps, keeping the earliest start.
        let segs = &mut ld.shadow_edges[si].shadow_segments;
        segs.sort_by(|a, b| a.ratio.partial_cmp(&b.ratio).unwrap_or(std::cmp::Ordering::Equal));
        segs.dedup_by(|b, a| (a.ratio - b.ratio).abs() < 1e-9);
    }
}

/// Generate projected-shadow edges from cast segments.
pub fn lineart_shadow_cast_generate_edges(ld: &mut LineartData) -> usize {
    let mut generated = Vec::new();
    for se in &ld.shadow_edges {
        for seg in &se.shadow_segments {
            generated.push(LineartEdge {
                v1: NULL_INDEX,
                v2: NULL_INDEX,
                segments: vec![LineartEdgeSegment {
                    ratio: 0.0,
                    occlusion: 0,
                    material_mask_bits: 0,
                    shadow_mask_bits: seg.shadow_mask_bits,
                }],
                flags: MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW,
                edge_identifier: 0,
                target_reference: seg.target_reference as u64,
                object_ref: NULL_INDEX,
                fbc1: seg.fbc1,
                fbc2: seg.fbc2,
                g1: [seg.g1[0], seg.g1[1], seg.g1[2]],
                g2: [seg.g2[0], seg.g2[1], seg.g2[2]],
            });
        }
    }
    let count = generated.len();
    ld.edges.extend(generated);
    count
}

/// Mark silhouette edges erased by group/object selection.
pub fn lineart_shadow_register_silhouette(ld: &mut LineartData, erase_group: bool) {
    let bit = if erase_group {
        LRT_SHADOW_SILHOUETTE_ERASED_GROUP
    } else {
        LRT_SHADOW_SILHOUETTE_ERASED_OBJECT
    };
    for e in &mut ld.edges {
        if e.flags & MOD_LINEART_EDGE_FLAG_CONTOUR != 0
            && e.object_ref != ld.light_contour_object
        {
            for seg in &mut e.segments {
                seg.shadow_mask_bits |= bit;
            }
        }
    }
}

/// Classify segments of enclosed lit shapes using the shadow buffer:
/// segments whose midpoint is covered by a cast segment are shaded,
/// the rest of an enclosed loop is illuminated-shape.
pub fn lineart_shadow_register_enclosed_shapes(
    ld: &mut LineartData,
    shadow_ld: &LineartData,
) {
    let cast: Vec<LineartShadowSegment> = shadow_ld
        .shadow_edges
        .iter()
        .flat_map(|se| se.shadow_segments.iter().copied())
        .collect();
    for e in &mut ld.edges {
        for seg in &mut e.segments {
            let ratio = seg.ratio;
            let p = [
                e.fbc1[0] + (e.fbc2[0] - e.fbc1[0]) * ratio,
                e.fbc1[1] + (e.fbc2[1] - e.fbc1[1]) * ratio,
            ];
            let covered = cast.iter().any(|c| {
                let (_, dist) = point_segment_ratio(
                    p,
                    [c.fbc1[0], c.fbc1[1]],
                    [c.fbc2[0], c.fbc2[1]],
                );
                dist < 1e-6
            });
            if covered {
                seg.shadow_mask_bits |=
                    LRT_SHADOW_MASK_SHADED | LRT_SHADOW_MASK_ENCLOSED_SHAPE;
            } else if seg.shadow_mask_bits & LRT_SHADOW_MASK_SHADED == 0 {
                seg.shadow_mask_bits |=
                    LRT_SHADOW_MASK_ILLUMINATED | LRT_SHADOW_MASK_ILLUMINATED_SHAPE;
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ShadowGeneration {
    pub vert_eln: Option<ElementLinkNode>,
    pub edge_eln: Option<ElementLinkNode>,
    pub calculated_edge_elns: Vec<ElementLinkNode>,
    pub keep_shadow_ld: bool,
}

/// Shadow entry point (v3 settings): cast, generate edges, optionally
/// keep the buffer for enclosed-shape reprojection.
pub fn lineart_main_try_generate_shadow_v3(
    ld: &mut LineartData,
    shadow_selection: i32,
    enclose_shapes: bool,
) -> Option<ShadowGeneration> {
    if shadow_selection == 0 && !enclose_shapes {
        return None;
    }
    ld.shadow_selection = shadow_selection;
    ld.shadow_enclose_shapes = enclose_shapes;
    lineart_shadow_create_shadow_edge_array(ld);
    lineart_shadow_cast(ld, true);
    let generated = lineart_shadow_cast_generate_edges(ld);
    Some(ShadowGeneration {
        vert_eln: None,
        edge_eln: Some(ElementLinkNode {
            obindex: 0,
            object_ref: NULL_INDEX,
            element_count: generated as i32,
            edge_indices: (ld.edges.len() - generated..ld.edges.len()).collect(),
            vert_indices: Vec::new(),
            crease_threshold: 0.0,
        }),
        calculated_edge_elns: Vec::new(),
        keep_shadow_ld: enclose_shapes,
    })
}

pub fn lineart_main_try_generate_shadow(
    ld: &mut LineartData,
    shadow_selection: i32,
) -> Option<ShadowGeneration> {
    lineart_main_try_generate_shadow_v3(ld, shadow_selection, false)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LineartShadowFinalizeData {
    pub start: usize,
    pub count: usize,
}

/// Transform shadow segments by a 4x4 matrix (column-major).
pub fn lineart_shadow_transform_task(
    segments: &mut [LineartShadowSegment],
    mat: [[f64; 4]; 4],
) {
    let apply = |p: [f64; 4]| {
        let mut out = [0.0; 4];
        for row in 0..4 {
            out[row] = mat[0][row] * p[0]
                + mat[1][row] * p[1]
                + mat[2][row] * p[2]
                + mat[3][row] * p[3];
        }
        out
    };
    for seg in segments {
        seg.fbc1 = apply(seg.fbc1);
        seg.fbc2 = apply(seg.fbc2);
        seg.g1 = apply(seg.g1);
        seg.g2 = apply(seg.g2);
    }
}

/// Finalize: sort each shadow edge's segments and merge adjacent equals.
pub fn lineart_shadow_finalize_shadow_edges_task(ld: &mut LineartData) {
    for se in &mut ld.shadow_edges {
        se.shadow_segments
            .sort_by(|a, b| a.ratio.partial_cmp(&b.ratio).unwrap_or(std::cmp::Ordering::Equal));
        se.shadow_segments
            .dedup_by(|b, a| (a.ratio - b.ratio).abs() < 1e-9 && a.flag == b.flag);
    }
}

/// Add transformed shadow edges into the view-space edge list.
pub fn lineart_main_transform_and_add_shadow(
    ld: &mut LineartData,
    veln: Option<&ElementLinkNode>,
    eeln: Option<&ElementLinkNode>,
    mat: [[f64; 4]; 4],
) {
    let _ = veln;
    let Some(eeln) = eeln else { return };
    let indices = eeln.edge_indices.clone();
    for ei in indices {
        if let Some(e) = ld.edges.get_mut(ei) {
            let mut seg = LineartShadowSegment {
                fbc1: e.fbc1,
                fbc2: e.fbc2,
                g1: [e.g1[0], e.g1[1], e.g1[2], 1.0],
                g2: [e.g2[0], e.g2[1], e.g2[2], 1.0],
                ..Default::default()
            };
            lineart_shadow_transform_task(std::slice::from_mut(&mut seg), mat);
            e.fbc1 = seg.fbc1;
            e.fbc2 = seg.fbc2;
            e.g1 = [seg.g1[0], seg.g1[1], seg.g1[2]];
            e.g2 = [seg.g2[0], seg.g2[1], seg.g2[2]];
        }
    }
}

pub fn lineart_main_make_enclosed_shapes(ld: &mut LineartData, shadow_ld: &LineartData) {
    lineart_shadow_register_enclosed_shapes(ld, shadow_ld);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(id: u64) -> LineartEdge {
        LineartEdge {
            segments: vec![LineartEdgeSegment::default()],
            edge_identifier: id,
            fbc1: [-0.5, 0.0, 0.5, 1.0],
            fbc2: [0.5, 0.0, 0.5, 1.0],
            g1: [-0.5, 0.0, 0.0],
            g2: [0.5, 0.0, 0.0],
            ..Default::default()
        }
    }

    #[test]
    fn matching_by_obindex_and_id() {
        let ld = LineartData { edges: vec![edge(42)], ..Default::default() };
        let eln = ElementLinkNode {
            obindex: 3,
            edge_indices: vec![0],
            ..Default::default()
        };
        assert_eq!(lineart_find_matching_eln(&[eln.clone()], 3), Some(0));
        assert_eq!(lineart_find_matching_edge(&ld, &eln, 42), Some(0));
        assert_eq!(lineart_find_matching_edge(&ld, &eln, 7), None);
    }

    #[test]
    fn register_cuts_transfers_bits() {
        let mut shadow = edge(1);
        shadow.segments = vec![
            LineartEdgeSegment { ratio: 0.0, shadow_mask_bits: LRT_SHADOW_MASK_ILLUMINATED, ..Default::default() },
            LineartEdgeSegment { ratio: 0.5, shadow_mask_bits: LRT_SHADOW_MASK_SHADED, ..Default::default() },
        ];
        let mut ld = LineartData { edges: vec![edge(1), shadow], ..Default::default() };
        lineart_register_shadow_cuts(&mut ld, 0, 1);
        assert_eq!(ld.edges[0].segments.len(), 2);
        assert_eq!(ld.edges[0].segments[1].shadow_mask_bits, LRT_SHADOW_MASK_SHADED);
    }

    #[test]
    fn cast_onto_triangle() {
        let tri = Triangle {
            gloc: [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            gn: [0.0, 0.0, 1.0],
            target_reference: 9,
            ..Default::default()
        };
        let seg = lineart_shadow_cast_onto_triangle(
            [0.0, 0.0, -1.0],
            [-0.2, 0.0, 1.0],
            [0.2, 0.0, 1.0],
            &tri,
        );
        assert!(seg.is_some());
        assert_eq!(seg.unwrap().target_reference, 9);
    }

    #[test]
    fn shadow_edge_cut_by_triangle() {
        let mut ld = LineartData { edges: vec![edge(1)], ..Default::default() };
        lineart_shadow_create_shadow_edge_array(&mut ld);
        let tri = Triangle {
            fbc: [[-0.25, -0.5, 0.0, 1.0], [0.25, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
            target_reference: 5,
            ..Default::default()
        };
        assert!(lineart_shadow_edge_cut(&mut ld, 0, &tri));
        assert_eq!(ld.shadow_edges[0].shadow_segments.len(), 1);
    }

    #[test]
    fn closest_segment() {
        let segs = vec![LineartShadowSegment {
            fbc1: [0.0, 0.0, 0.0, 1.0],
            fbc2: [1.0, 0.0, 0.0, 1.0],
            ..Default::default()
        }];
        let (i, ratio, dist) = lineart_do_closest_segment(false, &segs, [0.25, 0.1]).unwrap();
        assert_eq!(i, 0);
        assert!((ratio - 0.25).abs() < 1e-9);
        assert!((dist - 0.1).abs() < 1e-9);
    }
}
