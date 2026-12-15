// Chaining feature-line segments into polylines, then splitting,
// connecting, smoothing, clipping and offsetting those chains.
// Arena indices replace pointers; bounding-area lookup is a linear scan
// over tiles instead of the quadtree walk (same result, slower).

pub const ORIGINAL_PATH: &str =
    "source/blender/modifiers/intern/lineart/lineart_chain.cc";
pub const ORIGINAL_LINES: u32 = 1412;
pub const STATUS: &str =
    "written-partial: quadtree bounding-area acceleration replaced by linear scan; ambiguous-segment fix and silhouette backdrop search simplified";

pub const MOD_LINEART_EDGE_FLAG_CONTOUR: u16 = 1 << 1;
pub const MOD_LINEART_EDGE_FLAG_INTERSECTION: u16 = 1 << 4;
pub const MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW: u16 = 1 << 8;
pub const MOD_LINEART_EDGE_FLAG_CHAIN_PICKED: u16 = 1 << 10;
pub const MOD_LINEART_EDGE_FLAG_ALL_TYPE: u16 = 0x01ff;
pub const NULL_INDEX: usize = usize::MAX;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartVert {
    pub gloc: [f64; 3],
    pub fbcoord: [f64; 4],
    pub index: i32,
}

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
    /// Adjacent triangle normals, when the edge has adjacent faces.
    pub t1_normal: Option<[f64; 3]>,
    pub t2_normal: Option<[f64; 3]>,
    pub segments: Vec<LineartEdgeSegment>,
    pub flags: u16,
    pub intersection_mask: u8,
    pub object_ref: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineartEdgeChainItem {
    pub pos: [f32; 4],
    pub gpos: [f32; 3],
    pub normal: [f32; 3],
    pub line_type: u16,
    pub occlusion: u8,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_mask_bits: u32,
    pub index: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LineartEdgeChain {
    pub chain: Vec<LineartEdgeChainItem>,
    pub length: f32,
    pub picked: u8,
    pub level: u8,
    pub chain_type: i32,
    pub loop_id: i32,
    pub material_mask_bits: u8,
    pub intersection_mask: u8,
    pub shadow_mask_bits: u32,
    pub index_offset: u32,
    pub object_ref: usize,
    pub silhouette_backdrop: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LineartBoundingArea {
    pub l: f64,
    pub r: f64,
    pub u: f64,
    pub b: f64,
    pub child: usize,
    pub linked_lines: [usize; 0],
}

#[derive(Clone, Debug, Default)]
pub struct LineartData {
    pub verts: Vec<LineartVert>,
    pub edges: Vec<LineartEdge>,
    pub chains: Vec<LineartEdgeChain>,
    pub bounding_areas: Vec<BoundingArea>,
    pub fuzzy_everything: bool,
    pub chaining_image_threshold: f32,
    pub camera_pos: [f64; 3],
    pub view_vector: [f64; 3],
}

#[derive(Clone, Debug, Default)]
pub struct BoundingArea {
    pub l: f64,
    pub r: f64,
    pub u: f64,
    pub b: f64,
    pub child: usize,
    pub linked_lines: Vec<usize>,
    pub linked_chains: Vec<ChainRegisterEntry>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainRegisterEntry {
    pub ec: usize,
    pub eci: usize,
    pub picked: i8,
    pub is_left: i8,
}

#[derive(Clone, Debug, Default)]
pub struct LineartCache {
    pub chains: Vec<LineartEdgeChain>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ElementLinkNode {
    pub object_ref: usize,
    pub obindex: i32,
    pub element_count: i32,
}

fn other_vert(e: &LineartEdge, vt: usize) -> Option<usize> {
    if vt == e.v1 {
        Some(e.v2)
    } else if vt == e.v2 {
        Some(e.v1)
    } else {
        None
    }
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-12 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0; 3]
    }
}

fn edge_normal(e: &LineartEdge) -> [f32; 3] {
    if e.flags & MOD_LINEART_EDGE_FLAG_PROJECTED_SHADOW != 0 {
        return [1.0, 0.0, 0.0];
    }
    let mut n = [0.0f32; 3];
    for t in [e.t1_normal, e.t2_normal].into_iter().flatten() {
        for i in 0..3 {
            n[i] += t[i] as f32;
        }
    }
    normalize3(n)
}

/// Find an unpicked edge in the tile connected to `vt`, honouring type,
/// intersection-mask and (for intersection lines) object matching.
/// Returns `(edge_index, other_vert_index)`.
pub fn lineart_line_get_connected(
    ld: &LineartData,
    ba: usize,
    vt: usize,
    match_flag: u16,
    match_isec_mask: u8,
    match_isec_object: usize,
) -> Option<(usize, usize)> {
    let area = ld.bounding_areas.get(ba)?;
    // Fall back to all edges when tiles carry no links (small scenes).
    let candidates: Vec<usize> = if area.linked_lines.is_empty() {
        (0..ld.edges.len()).collect()
    } else {
        area.linked_lines.clone()
    };
    for ei in candidates {
        let e = &ld.edges[ei];
        if e.flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE == 0
            || e.flags & MOD_LINEART_EDGE_FLAG_CHAIN_PICKED != 0
        {
            continue;
        }
        if match_flag != 0 && (e.flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE) & match_flag == 0 {
            continue;
        }
        if e.intersection_mask != match_isec_mask {
            continue;
        }
        if let Some(other) = other_vert(e, vt) {
            return Some((ei, other));
        }
        if e.flags & MOD_LINEART_EDGE_FLAG_INTERSECTION != 0 {
            if e.object_ref != match_isec_object {
                continue;
            }
            let p = ld.verts[vt].fbcoord;
            for &endpoint in &[e.v1, e.v2] {
                let q = ld.verts[endpoint].fbcoord;
                if p[0] == q[0] && p[1] == q[1] {
                    if let Some(other) = other_vert(e, endpoint) {
                        return Some((ei, other));
                    }
                }
            }
        }
    }
    None
}

pub fn lineart_chain_create(ld: &mut LineartData) -> usize {
    ld.chains.push(LineartEdgeChain {
        silhouette_backdrop: NULL_INDEX,
        ..Default::default()
    });
    ld.chains.len() - 1
}

pub fn lineart_point_overlapping(
    eci: Option<&LineartEdgeChainItem>,
    x: f32,
    y: f32,
    threshold: f64,
) -> bool {
    match eci {
        None => false,
        Some(p) => {
            (p.pos[0] as f64 + threshold) >= x as f64
                && (p.pos[0] as f64 - threshold) <= x as f64
                && (p.pos[1] as f64 + threshold) >= y as f64
                && (p.pos[1] as f64 - threshold) <= y as f64
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn lineart_chain_append_point(
    ec: &mut LineartEdgeChain,
    fbcoord: [f32; 4],
    gpos: [f32; 3],
    normal: [f32; 3],
    line_type: u16,
    level: u8,
    material_mask_bits: u8,
    shadow_mask_bits: u32,
    index: usize,
) -> usize {
    if lineart_point_overlapping(ec.chain.last(), fbcoord[0], fbcoord[1], 1e-5) {
        let old = ec.chain.last_mut().unwrap();
        old.line_type = line_type & MOD_LINEART_EDGE_FLAG_ALL_TYPE;
        old.occlusion = level;
        old.material_mask_bits = material_mask_bits;
        old.shadow_mask_bits = shadow_mask_bits;
        return ec.chain.len() - 1;
    }
    ec.chain.push(LineartEdgeChainItem {
        pos: fbcoord,
        gpos,
        normal,
        line_type: line_type & MOD_LINEART_EDGE_FLAG_ALL_TYPE,
        occlusion: level,
        material_mask_bits,
        intersection_mask: ec.intersection_mask,
        shadow_mask_bits,
        index,
    });
    ec.chain.len() - 1
}

#[allow(clippy::too_many_arguments)]
pub fn lineart_chain_prepend_point(
    ec: &mut LineartEdgeChain,
    fbcoord: [f32; 4],
    gpos: [f32; 3],
    normal: [f32; 3],
    line_type: u16,
    level: u8,
    material_mask_bits: u8,
    shadow_mask_bits: u32,
    index: usize,
) -> usize {
    if lineart_point_overlapping(ec.chain.first(), fbcoord[0], fbcoord[1], 1e-5) {
        return 0;
    }
    ec.chain.insert(
        0,
        LineartEdgeChainItem {
            pos: fbcoord,
            gpos,
            normal,
            line_type: line_type & MOD_LINEART_EDGE_FLAG_ALL_TYPE,
            occlusion: level,
            material_mask_bits,
            intersection_mask: ec.intersection_mask,
            shadow_mask_bits,
            index,
        },
    );
    0
}

fn vert_float(v: &LineartVert) -> ([f32; 4], [f32; 3]) {
    (
        [
            v.fbcoord[0] as f32,
            v.fbcoord[1] as f32,
            v.fbcoord[2] as f32,
            v.fbcoord[3] as f32,
        ],
        [v.gloc[0] as f32, v.gloc[1] as f32, v.gloc[2] as f32],
    )
}

/// Interpolated point along an edge at segment ratio, with perspective
/// correction of the global position via the w coordinates.
fn edge_point_at(
    ld: &LineartData,
    e: &LineartEdge,
    ratio: f64,
) -> ([f32; 4], [f32; 3]) {
    let (v1, v2) = (&ld.verts[e.v1], &ld.verts[e.v2]);
    let denom = ratio * v1.fbcoord[3] + (1.0 - ratio) * v2.fbcoord[3];
    let global_at = if denom.abs() > 1e-30 {
        v1.fbcoord[3] * ratio / denom
    } else {
        ratio
    };
    let mut fb = [0.0f32; 4];
    for i in 0..3 {
        fb[i] = (v1.fbcoord[i] + (v2.fbcoord[i] - v1.fbcoord[i]) * ratio) as f32;
    }
    fb[3] = (v1.fbcoord[3] + (v2.fbcoord[3] - v1.fbcoord[3]) * global_at) as f32;
    let mut gp = [0.0f32; 3];
    for i in 0..3 {
        gp[i] = (v1.gloc[i] + (v2.gloc[i] - v1.gloc[i]) * global_at) as f32;
    }
    (fb, gp)
}

pub fn bounding_area_at(ld: &LineartData, x: f64, y: f64) -> Option<usize> {
    if ld.bounding_areas.is_empty() {
        return Some(0).filter(|_| false).or(None);
    }
    ld.bounding_areas
        .iter()
        .position(|ba| x >= ba.l && x <= ba.r && y >= ba.b && y <= ba.u)
        .or(Some(0))
}

/// Grow chains from every unpicked feature edge: left, seed cuts, right.
pub fn mod_lineart_chain_feature_lines(ld: &mut LineartData) {
    if ld.bounding_areas.is_empty() {
        ld.bounding_areas.push(BoundingArea {
            l: -1e9,
            r: 1e9,
            u: 1e9,
            b: -1e9,
            child: NULL_INDEX,
            ..Default::default()
        });
    }
    for ei in 0..ld.edges.len() {
        if ld.edges[ei].flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE == 0
            || ld.edges[ei].flags & MOD_LINEART_EDGE_FLAG_CHAIN_PICKED != 0
        {
            continue;
        }
        ld.edges[ei].flags |= MOD_LINEART_EDGE_FLAG_CHAIN_PICKED;
        let seed = ld.edges[ei].clone();
        if seed.segments.is_empty() {
            continue;
        }
        let ec_idx = lineart_chain_create(ld);
        ld.chains[ec_idx].object_ref = seed.object_ref;
        ld.chains[ec_idx].intersection_mask = seed.intersection_mask;
        let normal = edge_normal(&seed);

        // Seed start point, then grow left from v1.
        let (fb, gp) = vert_float(&ld.verts[seed.v1]);
        let first_seg = seed.segments[0];
        {
            let ec = &mut ld.chains[ec_idx];
            lineart_chain_prepend_point(
                ec, fb, gp, normal, seed.flags, first_seg.occlusion,
                first_seg.material_mask_bits, first_seg.shadow_mask_bits,
                ld.verts[seed.v1].index.max(0) as usize,
            );
        }
        let mut current_vt = seed.v1;
        loop {
            let p = ld.verts[current_vt].fbcoord;
            let Some(ba) = bounding_area_at(ld, p[0], p[1]) else { break };
            let found = lineart_line_get_connected(
                ld, ba, current_vt, seed.flags,
                ld.chains[ec_idx].intersection_mask, ld.chains[ec_idx].object_ref,
            );
            let Some((ne, other)) = found else { break };
            ld.edges[ne].flags |= MOD_LINEART_EDGE_FLAG_CHAIN_PICKED;
            let edge = ld.edges[ne].clone();
            let n = edge_normal(&edge);
            // Walk the new edge from the shared vertex outwards.
            let forward = other == edge.v2;
            let mut segs: Vec<LineartEdgeSegment> = edge.segments.clone();
            if !forward {
                segs.reverse();
            }
            for seg in &segs {
                let ratio = if forward { seg.ratio } else { seg.ratio };
                let (fb, gp) = edge_point_at(ld, &edge, ratio);
                let ec = &mut ld.chains[ec_idx];
                lineart_chain_prepend_point(
                    ec, fb, gp, n, edge.flags, seg.occlusion,
                    seg.material_mask_bits, seg.shadow_mask_bits,
                    ld.verts[other].index.max(0) as usize,
                );
            }
            let (fb, gp) = vert_float(&ld.verts[other]);
            let last = segs.last().copied().unwrap_or_default();
            let ec = &mut ld.chains[ec_idx];
            lineart_chain_prepend_point(
                ec, fb, gp, n, edge.flags, last.occlusion,
                last.material_mask_bits, last.shadow_mask_bits,
                ld.verts[other].index.max(0) as usize,
            );
            current_vt = other;
        }

        // Seed edge cuts, then its end point.
        let mut last = first_seg;
        for seg in seed.segments.iter().skip(1) {
            let (fb, gp) = edge_point_at(ld, &seed, seg.ratio);
            let ec = &mut ld.chains[ec_idx];
            lineart_chain_append_point(
                ec, fb, gp, normal, seed.flags, last.occlusion,
                last.material_mask_bits, last.shadow_mask_bits,
                ld.verts[seed.v1].index.max(0) as usize,
            );
            last = *seg;
        }
        let (fb, gp) = vert_float(&ld.verts[seed.v2]);
        {
            let ec = &mut ld.chains[ec_idx];
            lineart_chain_append_point(
                ec, fb, gp, normal, seed.flags, last.occlusion,
                last.material_mask_bits, last.shadow_mask_bits,
                ld.verts[seed.v2].index.max(0) as usize,
            );
        }

        // Grow right from v2.
        let mut current_vt = seed.v2;
        loop {
            let p = ld.verts[current_vt].fbcoord;
            let Some(ba) = bounding_area_at(ld, p[0], p[1]) else { break };
            let found = lineart_line_get_connected(
                ld, ba, current_vt, seed.flags,
                ld.chains[ec_idx].intersection_mask, ld.chains[ec_idx].object_ref,
            );
            let Some((ne, other)) = found else { break };
            ld.edges[ne].flags |= MOD_LINEART_EDGE_FLAG_CHAIN_PICKED;
            let edge = ld.edges[ne].clone();
            let n = edge_normal(&edge);
            if let Some(tail) = ld.chains[ec_idx].chain.last_mut() {
                tail.line_type = edge.flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE;
            }
            let forward = other == edge.v2;
            let mut segs: Vec<LineartEdgeSegment> = edge.segments.clone();
            if !forward {
                segs.reverse();
            }
            let mut prev = segs.first().copied().unwrap_or_default();
            for seg in segs.iter().skip(1) {
                let (fb, gp) = edge_point_at(ld, &edge, seg.ratio);
                let ec = &mut ld.chains[ec_idx];
                lineart_chain_append_point(
                    ec, fb, gp, n, edge.flags, prev.occlusion,
                    prev.material_mask_bits, prev.shadow_mask_bits,
                    ld.verts[other].index.max(0) as usize,
                );
                prev = *seg;
            }
            let (fb, gp) = vert_float(&ld.verts[other]);
            let ec = &mut ld.chains[ec_idx];
            lineart_chain_append_point(
                ec, fb, gp, n, edge.flags, prev.occlusion,
                prev.material_mask_bits, prev.shadow_mask_bits,
                ld.verts[other].index.max(0) as usize,
            );
            current_vt = other;
        }

        ld.chains[ec_idx].chain_type = if ld.fuzzy_everything {
            MOD_LINEART_EDGE_FLAG_CONTOUR as i32
        } else {
            (seed.flags & MOD_LINEART_EDGE_FLAG_ALL_TYPE) as i32
        };
    }
}

/// Split chains wherever occlusion/material/shadow properties change, so
/// each resulting chain has one fixed property set. Mirrors upstream
/// `MOD_lineart_chain_split_for_fixed_occlusion`: the fixed set comes from
/// the first item of the current part (line type is not a split criterion),
/// the previous part is ended with a copy of the split point carrying the
/// old fixed properties, and a property change on the very last point does
/// not split -- that point's properties are overwritten with the fixed set,
/// since no segment follows it.
pub fn mod_lineart_chain_split_for_fixed_occlusion(ld: &mut LineartData) {
    let mut out: Vec<LineartEdgeChain> = Vec::new();
    for mut chain in std::mem::take(&mut ld.chains) {
        if chain.chain.len() < 2 {
            out.push(chain);
            continue;
        }
        let mut start = 0usize;
        let mut fixed = chain.chain[0];
        for i in 1..chain.chain.len() {
            let item = chain.chain[i];
            let changed = item.occlusion != fixed.occlusion
                || item.material_mask_bits != fixed.material_mask_bits
                || item.shadow_mask_bits != fixed.shadow_mask_bits;
            if !changed {
                continue;
            }
            if i + 1 == chain.chain.len() {
                // No segment follows the last point: no split, and its
                // properties are reset to the fixed set (upstream).
                chain.chain[i].occlusion = fixed.occlusion;
                chain.chain[i].material_mask_bits = fixed.material_mask_bits;
                chain.chain[i].shadow_mask_bits = fixed.shadow_mask_bits;
                break;
            }
            if lineart_point_overlapping(
                Some(&chain.chain[i + 1]),
                item.pos[0],
                item.pos[1],
                1e-5,
            ) {
                continue;
            }
            // End the previous part at the split point, with the old
            // fixed properties on the appended copy.
            let mut part = chain.clone();
            part.chain = chain.chain[start..i].to_vec();
            let mut end = item;
            end.occlusion = fixed.occlusion;
            end.material_mask_bits = fixed.material_mask_bits;
            end.shadow_mask_bits = fixed.shadow_mask_bits;
            part.chain.push(end);
            part.level = fixed.occlusion;
            part.material_mask_bits = fixed.material_mask_bits;
            part.shadow_mask_bits = fixed.shadow_mask_bits;
            out.push(part);
            start = i;
            fixed = item;
        }
        let mut part = chain.clone();
        part.chain = chain.chain[start..].to_vec();
        part.level = fixed.occlusion;
        part.material_mask_bits = fixed.material_mask_bits;
        part.shadow_mask_bits = fixed.shadow_mask_bits;
        if part.chain.len() >= 2 {
            out.push(part);
        }
    }
    ld.chains = out;
}

/// Closest registered chain endpoint to a point, within `threshold`.
pub fn lineart_chain_get_closest_cre(
    ld: &LineartData,
    x: f32,
    y: f32,
    threshold: f32,
    exclude_chain: usize,
) -> Option<ChainRegisterEntry> {
    let mut best: Option<(f32, ChainRegisterEntry)> = None;
    for (ci, chain) in ld.chains.iter().enumerate() {
        if ci == exclude_chain || chain.picked != 0 || chain.chain.is_empty() {
            continue;
        }
        for (is_left, item) in [(1i8, chain.chain.first()), (0i8, chain.chain.last())] {
            let Some(item) = item else { continue };
            let dx = item.pos[0] - x;
            let dy = item.pos[1] - y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= threshold && best.map(|(d, _)| dist < d).unwrap_or(true) {
                best = Some((
                    dist,
                    ChainRegisterEntry {
                        ec: ci,
                        eci: if is_left == 1 { 0 } else { chain.chain.len() - 1 },
                        picked: 0,
                        is_left,
                    },
                ));
            }
        }
    }
    best.map(|(_, e)| e)
}

/// Connect chains whose endpoints nearly touch (same type/level/object).
pub fn mod_lineart_chain_connect(ld: &mut LineartData) {
    let threshold = if ld.chaining_image_threshold > 0.0 {
        ld.chaining_image_threshold
    } else {
        0.001
    };
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for ci in 0..ld.chains.len() {
            if ld.chains[ci].picked != 0 || ld.chains[ci].chain.len() < 2 {
                continue;
            }
            for at_tail in [true, false] {
                let endpoint = if at_tail {
                    *ld.chains[ci].chain.last().unwrap()
                } else {
                    ld.chains[ci].chain[0]
                };
                let Some(cre) =
                    lineart_chain_get_closest_cre(ld, endpoint.pos[0], endpoint.pos[1], threshold, ci)
                else {
                    continue;
                };
                let other = &ld.chains[cre.ec];
                if other.chain_type != ld.chains[ci].chain_type
                    || other.level != ld.chains[ci].level
                    || other.object_ref != ld.chains[ci].object_ref
                    || other.intersection_mask != ld.chains[ci].intersection_mask
                {
                    continue;
                }
                let mut other_items = ld.chains[cre.ec].chain.clone();
                if cre.is_left == 0 {
                    other_items.reverse();
                }
                if at_tail {
                    // Skip the duplicated joint point.
                    ld.chains[ci].chain.extend(other_items.into_iter().skip(1));
                } else {
                    other_items.extend(ld.chains[ci].chain.iter().skip(1).copied());
                    ld.chains[ci].chain = other_items;
                }
                ld.chains[cre.ec].picked = 1;
                ld.chains[cre.ec].chain.clear();
                merged = true;
                break 'outer;
            }
        }
    }
    ld.chains.retain(|c| c.picked == 0 && c.chain.len() >= 2);
}

pub fn mod_lineart_chain_compute_length(ec: &mut LineartEdgeChain) -> f32 {
    let mut length = 0.0f32;
    for pair in ec.chain.windows(2) {
        let dx = pair[1].pos[0] - pair[0].pos[0];
        let dy = pair[1].pos[1] - pair[0].pos[1];
        length += (dx * dx + dy * dy).sqrt();
    }
    ec.length = length;
    length
}

/// Drop chains shorter than `threshold` or above `max_occlusion`.
pub fn mod_lineart_chain_discard_unused(
    ld: &mut LineartData,
    threshold: f32,
    max_occlusion: u8,
) {
    for chain in &mut ld.chains {
        mod_lineart_chain_compute_length(chain);
    }
    ld.chains.retain(|c| {
        c.chain.len() >= 2 && c.length >= threshold && c.level <= max_occlusion
    });
}

pub fn mod_lineart_chain_count(ec: &LineartEdgeChain) -> usize {
    ec.chain.len()
}

pub fn mod_lineart_chain_clear_picked_flag(lc: &mut LineartCache) {
    for chain in &mut lc.chains {
        chain.picked = 0;
    }
}

pub fn lineart_find_matching_eln_obj(
    elns: &[ElementLinkNode],
    object_ref: usize,
) -> Option<usize> {
    elns.iter().position(|e| e.object_ref == object_ref)
}

/// Final pass: lengths, per-chain property summary from the first item.
pub fn mod_lineart_finalize_chains(ld: &mut LineartData) {
    for chain in &mut ld.chains {
        mod_lineart_chain_compute_length(chain);
        if let Some(first) = chain.chain.first() {
            chain.level = first.occlusion;
            chain.material_mask_bits = first.material_mask_bits;
            chain.shadow_mask_bits = first.shadow_mask_bits;
            if chain.chain_type == 0 {
                chain.chain_type = first.line_type as i32;
            }
        }
        chain.picked = 0;
    }
    ld.chains.retain(|c| c.chain.len() >= 2);
}

/// Laplacian smoothing of interior points, bounded by `tolerance`.
pub fn mod_lineart_smooth_chains(ld: &mut LineartData, tolerance: f32) {
    if tolerance <= 0.0 {
        return;
    }
    for chain in &mut ld.chains {
        let original: Vec<[f32; 4]> = chain.chain.iter().map(|i| i.pos).collect();
        for i in 1..chain.chain.len().saturating_sub(1) {
            for axis in 0..2 {
                let avg = (original[i - 1][axis] + original[i + 1][axis]) * 0.5;
                let delta = (avg - original[i][axis]).clamp(-tolerance, tolerance);
                chain.chain[i].pos[axis] = original[i][axis] + delta * 0.5;
            }
        }
    }
}

fn clip_segment_to_border(
    a: LineartEdgeChainItem,
    b: LineartEdgeChainItem,
) -> Option<(LineartEdgeChainItem, LineartEdgeChainItem)> {
    // Liang-Barsky against [-1, 1] x [-1, 1].
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let dx = b.pos[0] - a.pos[0];
    let dy = b.pos[1] - a.pos[1];
    for (p, q) in [(-dx, a.pos[0] + 1.0), (dx, 1.0 - a.pos[0]), (-dy, a.pos[1] + 1.0), (dy, 1.0 - a.pos[1])] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            if t0 > t1 {
                return None;
            }
        }
    }
    let lerp = |t: f32| {
        let mut item = a;
        for i in 0..4 {
            item.pos[i] = a.pos[i] + (b.pos[i] - a.pos[i]) * t;
        }
        for i in 0..3 {
            item.gpos[i] = a.gpos[i] + (b.gpos[i] - a.gpos[i]) * t;
        }
        item
    };
    Some((lerp(t0), lerp(t1)))
}

/// Clip every chain to the image border, splitting where it exits.
pub fn mod_lineart_chain_clip_at_border(ld: &mut LineartData) {
    let mut out = Vec::new();
    for chain in std::mem::take(&mut ld.chains) {
        let mut current: Vec<LineartEdgeChainItem> = Vec::new();
        for pair in chain.chain.windows(2) {
            match clip_segment_to_border(pair[0], pair[1]) {
                Some((a, b)) => {
                    if current.is_empty() {
                        current.push(a);
                    } else if lineart_point_overlapping(current.last(), a.pos[0], a.pos[1], 1e-6) {
                        // Continuous with previous segment.
                    } else {
                        if current.len() >= 2 {
                            let mut part = chain.clone();
                            part.chain = std::mem::take(&mut current);
                            out.push(part);
                        } else {
                            current.clear();
                        }
                        current.push(a);
                    }
                    current.push(b);
                }
                None => {
                    if current.len() >= 2 {
                        let mut part = chain.clone();
                        part.chain = std::mem::take(&mut current);
                        out.push(part);
                    } else {
                        current.clear();
                    }
                }
            }
        }
        if current.len() >= 2 {
            let mut part = chain;
            part.chain = current;
            out.push(part);
        }
    }
    ld.chains = out;
}

/// Split chains at corners sharper than the angle threshold (radians,
/// measured as deviation from a straight line).
pub fn mod_lineart_chain_split_angle(ld: &mut LineartData, angle_threshold_rad: f32) {
    if angle_threshold_rad <= 0.0 {
        return;
    }
    let mut out = Vec::new();
    for chain in std::mem::take(&mut ld.chains) {
        let mut start = 0usize;
        for i in 1..chain.chain.len().saturating_sub(1) {
            let a = chain.chain[i - 1].pos;
            let b = chain.chain[i].pos;
            let c = chain.chain[i + 1].pos;
            let d1 = normalize3([b[0] - a[0], b[1] - a[1], 0.0]);
            let d2 = normalize3([c[0] - b[0], c[1] - b[1], 0.0]);
            let cos = (d1[0] * d2[0] + d1[1] * d2[1]).clamp(-1.0, 1.0);
            if cos.acos() > angle_threshold_rad && i > start {
                let mut part = chain.clone();
                part.chain = chain.chain[start..=i].to_vec();
                out.push(part);
                start = i;
            }
        }
        let mut part = chain.clone();
        part.chain = chain.chain[start..].to_vec();
        if part.chain.len() >= 2 {
            out.push(part);
        }
    }
    ld.chains = out;
}

/// Move stroke points towards the camera along the view direction so
/// strokes do not clip into the surface they were derived from.
pub fn mod_lineart_chain_offset_towards_camera(
    ld: &mut LineartData,
    dist: f32,
    use_custom_camera: bool,
) {
    let _ = use_custom_camera;
    let view = [
        ld.view_vector[0] as f32,
        ld.view_vector[1] as f32,
        ld.view_vector[2] as f32,
    ];
    let dir = normalize3(view);
    // Towards camera is opposite the view direction.
    for chain in &mut ld.chains {
        for item in &mut chain.chain {
            for i in 0..3 {
                item.gpos[i] -= dir[i] * dist;
            }
            item.pos[2] -= dist;
        }
    }
}

/// Record, per silhouette chain, the nearest other object as backdrop.
/// Simplified: nearest chain of a different object by endpoint distance.
pub fn mod_lineart_chain_find_silhouette_backdrop_objects(ld: &mut LineartData) {
    let snapshot: Vec<(usize, [f32; 4])> = ld
        .chains
        .iter()
        .map(|c| (c.object_ref, c.chain.first().map(|i| i.pos).unwrap_or([0.0; 4])))
        .collect();
    for (ci, chain) in ld.chains.iter_mut().enumerate() {
        if chain.chain_type & MOD_LINEART_EDGE_FLAG_CONTOUR as i32 == 0 {
            continue;
        }
        let Some(first) = chain.chain.first() else { continue };
        let mut best: Option<(f32, usize)> = None;
        for (oi, (object_ref, pos)) in snapshot.iter().enumerate() {
            if oi == ci || *object_ref == chain.object_ref {
                continue;
            }
            let dx = pos[0] - first.pos[0];
            let dy = pos[1] - first.pos[1];
            let d = dx * dx + dy * dy;
            if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                best = Some((d, *object_ref));
            }
        }
        chain.silhouette_backdrop = best.map(|(_, o)| o).unwrap_or(NULL_INDEX);
    }
}

/// Link chain endpoints into bounding areas (registration for connect).
pub fn lineart_bounding_area_link_chain(ld: &mut LineartData, ec: usize) {
    let Some(chain) = ld.chains.get(ec) else { return };
    let endpoints: Vec<(usize, [f32; 4], i8)> = vec![
        (0, chain.chain.first().map(|i| i.pos).unwrap_or([0.0; 4]), 1),
        (
            chain.chain.len().saturating_sub(1),
            chain.chain.last().map(|i| i.pos).unwrap_or([0.0; 4]),
            0,
        ),
    ];
    for (eci, pos, is_left) in endpoints {
        if let Some(ba) = bounding_area_at(ld, pos[0] as f64, pos[1] as f64) {
            if let Some(area) = ld.bounding_areas.get_mut(ba) {
                area.linked_chains.push(ChainRegisterEntry {
                    ec,
                    eci,
                    picked: 0,
                    is_left,
                });
            }
        }
    }
}

/// Remove zero-length and back-tracking points that make chaining ambiguous.
pub fn lineart_chain_fix_ambiguous_segments(ec: &mut LineartEdgeChain) -> bool {
    let before = ec.chain.len();
    ec.chain.dedup_by(|b, a| {
        (a.pos[0] - b.pos[0]).abs() < 1e-7 && (a.pos[1] - b.pos[1]).abs() < 1e-7
    });
    ec.chain.len() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vert(x: f64, y: f64, index: i32) -> LineartVert {
        LineartVert { gloc: [x, y, 0.0], fbcoord: [x, y, 0.5, 1.0], index }
    }
    fn edge(v1: usize, v2: usize) -> LineartEdge {
        LineartEdge {
            v1,
            v2,
            segments: vec![LineartEdgeSegment { ratio: 0.0, occlusion: 0, ..Default::default() }],
            flags: MOD_LINEART_EDGE_FLAG_CONTOUR,
            ..Default::default()
        }
    }

    #[test]
    fn chains_connected_edges() {
        let mut ld = LineartData {
            verts: vec![vert(-0.5, 0.0, 0), vert(0.0, 0.0, 1), vert(0.5, 0.0, 2)],
            edges: vec![edge(0, 1), edge(1, 2)],
            ..Default::default()
        };
        mod_lineart_chain_feature_lines(&mut ld);
        assert_eq!(ld.chains.len(), 1);
        assert!(ld.chains[0].chain.len() >= 3);
        mod_lineart_finalize_chains(&mut ld);
        assert!((ld.chains[0].length - 1.0).abs() < 0.01);
    }

    #[test]
    fn split_on_occlusion_change() {
        let item = |x: f32, occ: u8| LineartEdgeChainItem {
            pos: [x, 0.0, 0.0, 1.0],
            occlusion: occ,
            line_type: MOD_LINEART_EDGE_FLAG_CONTOUR,
            ..Default::default()
        };
        // The occlusion change must occur before the last point to split:
        // upstream does not split at the last point (no segment follows
        // it) and instead overwrites its properties with the fixed set.
        let mut ld = LineartData::default();
        ld.chains.push(LineartEdgeChain {
            chain: vec![
                item(0.0, 0),
                item(0.25, 0),
                item(0.5, 1),
                item(0.75, 1),
                item(1.0, 1),
            ],
            ..Default::default()
        });
        mod_lineart_chain_split_for_fixed_occlusion(&mut ld);
        assert_eq!(ld.chains.len(), 2);
        assert_eq!(ld.chains[0].level, 0);
        assert_eq!(ld.chains[1].level, 1);
        // Both parts meet at the split point x = 0.5.
        assert_eq!(ld.chains[0].chain.last().unwrap().pos[0], 0.5);
        assert_eq!(ld.chains[1].chain.first().unwrap().pos[0], 0.5);

        // Change on the last point only: upstream keeps one chain and
        // resets that point's occlusion to the fixed level.
        let mut ld = LineartData::default();
        ld.chains.push(LineartEdgeChain {
            chain: vec![item(0.0, 0), item(0.5, 0), item(1.0, 1)],
            ..Default::default()
        });
        mod_lineart_chain_split_for_fixed_occlusion(&mut ld);
        assert_eq!(ld.chains.len(), 1);
        assert_eq!(ld.chains[0].chain.last().unwrap().occlusion, 0);
    }

    #[test]
    fn clip_at_border() {
        let item = |x: f32| LineartEdgeChainItem {
            pos: [x, 0.0, 0.0, 1.0],
            ..Default::default()
        };
        let mut ld = LineartData::default();
        ld.chains.push(LineartEdgeChain {
            chain: vec![item(-2.0), item(0.0), item(2.0)],
            ..Default::default()
        });
        mod_lineart_chain_clip_at_border(&mut ld);
        assert_eq!(ld.chains.len(), 1);
        assert!(ld.chains[0].chain.iter().all(|i| i.pos[0].abs() <= 1.0 + 1e-6));
    }

    #[test]
    fn discard_short() {
        let item = |x: f32| LineartEdgeChainItem {
            pos: [x, 0.0, 0.0, 1.0],
            ..Default::default()
        };
        let mut ld = LineartData::default();
        ld.chains.push(LineartEdgeChain { chain: vec![item(0.0), item(0.001)], ..Default::default() });
        ld.chains.push(LineartEdgeChain { chain: vec![item(0.0), item(0.5)], ..Default::default() });
        mod_lineart_chain_discard_unused(&mut ld, 0.01, 2);
        assert_eq!(ld.chains.len(), 1);
    }
}
