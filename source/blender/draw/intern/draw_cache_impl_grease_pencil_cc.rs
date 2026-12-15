//! Grease-pencil draw batch cache over stand-in drawings: geometry
//! verts/colors, edit points/lines/handles, weight overlay and wire
//! lines. GPU uploads are recorded requests; packing and index
//! extraction are real.

pub const ORIGINAL_PATH: &str =
    "source/blender/draw/intern/draw_cache_impl_grease_pencil.cc";
pub const ORIGINAL_LINES: u32 = 2078;
pub const STATUS: &str = "written-partial: stroke/color packing, edit/weight/wire extraction \
    converted; fill triangulation, onion frames and layer transforms are simplified stand-ins";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub const EDIT_CURVES_NURBS_CONTROL_POINT: u32 = 1;
pub const EDIT_CURVES_BEZIER_HANDLE: u32 = 1 << 1;
pub const EDIT_CURVES_ACTIVE_HANDLE: u32 = 1 << 2;
pub const EDIT_CURVES_BEZIER_KNOT: u32 = 1 << 3;
pub const EDIT_CURVES_HANDLE_TYPES_SHIFT: u32 = 4;
pub const GREASE_PENCIL_EDIT_POINT_SELECTED: u32 = 1 << 0;
pub const GREASE_PENCIL_EDIT_STROKE_SELECTED: u32 = 1 << 1;
pub const GREASE_PENCIL_EDIT_MULTIFRAME: u32 = 1 << 2;
pub const GREASE_PENCIL_EDIT_STROKE_START: u32 = 1 << 3;
pub const GREASE_PENCIL_EDIT_STROKE_END: u32 = 1 << 4;
pub const GREASE_PENCIL_EDIT_POINT_DIMMED: u32 = 1 << 5;
pub const GP_CORNER_TYPE_ROUND_BITS: u32 = 0;
pub const GP_CORNER_TYPE_BEVEL_BITS: u32 = 63;
pub const GP_CORNER_TYPE_MITER_NUMBER: u32 = 62;
pub const GP_STROKE_MITER_ANGLE_ROUND: f32 = 0.0;
pub const GP_STROKE_MITER_ANGLE_BEVEL: f32 = std::f32::consts::PI;
pub const GPENCIL_MATERIAL_BUFFER_LEN: i32 = 255;
pub const NO_ACTIVE_WEIGHT: f32 = 666.0;
pub const RESTART_INDEX: u32 = 0xffff_ffff;
pub const BATCH_DIRTY_ALL: i32 = 0;
pub const STROKE_FORMAT: &str =
    "pos:SFLOAT_32_32_32_32,ma:SINT_32_32_32_32,uv:SFLOAT_32_32_32_32";
pub const COLOR_FORMAT: &str = "col:SFLOAT_32_32_32_32,fcol:SFLOAT_32_32_32_32";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType {
    CatmullRom,
    Poly,
    Bezier,
    Nurbs,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: &'static str, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

/// Geometry vertex: position+radius, material/stroke/point/packed,
/// fill UV + stroke coordinate + opacity.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GreasePencilStrokeVert {
    pub pos: Vec3,
    pub radius: f32,
    pub mat: i32,
    pub stroke_id: i32,
    pub point_id: i32,
    pub packed_asp_hard_rot: i32,
    pub uv_fill: [f32; 2],
    pub u_stroke: f32,
    pub opacity: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GreasePencilColorVert {
    pub vcol: Vec4,
    pub fcol: Vec4,
}

/// Stand-in drawing: strokes as offset ranges over point arrays.
#[derive(Clone, Debug, Default)]
pub struct Drawing {
    pub offsets: Vec<i32>,
    pub types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub positions: Vec<Vec3>,
    pub radii: Vec<f32>,
    pub opacities: Vec<f32>,
    pub rotations: Vec<f32>,
    pub softness: Vec<f32>,
    pub miter_angles: Vec<f32>,
    pub vertex_colors: Vec<Vec4>,
    pub selection: Option<Vec<f32>>,
    pub weights: Option<Vec<f32>>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub handle_type_left: Vec<i8>,
    pub handle_type_right: Vec<i8>,
    // Per-curve data.
    pub material_index: Vec<i32>,
    pub aspect_ratio: Vec<f32>,
    pub fill_colors: Vec<Vec4>,
    pub fill_opacity: Vec<f32>,
    pub visible: Vec<bool>,
    pub editable: Vec<bool>,
}

impl Drawing {
    pub fn curves_num(&self) -> usize {
        self.types.len()
    }
    pub fn points_num(&self) -> usize {
        self.positions.len()
    }
    pub fn points_range(&self, curve: usize) -> (usize, usize) {
        let s = self.offsets.get(curve).copied().unwrap_or(0).max(0) as usize;
        let e = self.offsets.get(curve + 1).copied().unwrap_or(s as i32).max(0) as usize;
        (s, e.min(self.points_num()))
    }
    fn flag(&self, flags: &[bool], curve: usize) -> bool {
        flags.get(curve).copied().unwrap_or(true)
    }
    pub fn visible_curves(&self, nurbs: bool) -> Vec<usize> {
        (0..self.curves_num())
            .filter(|&c| self.flag(&self.visible, c) && (self.types[c] == CurveType::Nurbs) == nurbs)
            .collect()
    }
    pub fn editable_curves(&self, nurbs: bool) -> Vec<usize> {
        (0..self.curves_num())
            .filter(|&c| {
                self.flag(&self.editable, c) && (self.types[c] == CurveType::Nurbs) == nurbs
            })
            .collect()
    }
}

#[derive(Clone, Debug, Default)]
pub struct GreasePencil {
    pub drawing: Drawing,
    pub eval_frame: i32,
    pub cache: Option<GreasePencilBatchCache>,
}

#[derive(Clone, Debug, Default)]
pub struct GreasePencilBatchCache {
    pub vbo: Option<Vec<GreasePencilStrokeVert>>,
    pub vbo_col: Option<Vec<GreasePencilColorVert>>,
    pub ibo: Option<Vec<u32>>,
    pub geom_batch: Option<Batch>,
    pub lines_batch: Option<Batch>,
    pub edit_points: Option<Batch>,
    pub edit_lines: Option<Batch>,
    pub edit_handles: Option<Batch>,
    pub edit_points_pos: Option<Vec<Vec3>>,
    pub edit_points_rad: Option<Vec<f32>>,
    pub edit_points_selection: Option<Vec<f32>>,
    pub edit_points_vflag: Option<Vec<u32>>,
    pub edit_points_indices: Option<Vec<u32>>,
    pub edit_line_pos: Option<Vec<Vec3>>,
    pub edit_line_selection: Option<Vec<f32>>,
    pub edit_line_indices: Option<Vec<u32>>,
    pub edit_points_info: Option<Vec<u32>>,
    pub edit_handles_ibo: Option<Vec<u32>>,
    pub is_dirty: bool,
    pub cache_frame: i32,
    pub uploads: Vec<UploadRequest>,
}

fn unit_to_uchar_clamp(value: f32) -> i32 {
    (value.clamp(0.0, 1.0) * 255.0).round() as i32
}

/// Pack aspect (9 bits), rotation cosine+sign (9), hardness (8) and
/// miter corner type (6) into one word.
pub fn pack_rotation_aspect_hardness_miter(
    rot: f32,
    asp: f32,
    softness: f32,
    miter_angle: f32,
) -> i32 {
    let mut packed = 0i32;
    let mut asp_normalized = if asp > 1.0 { 1.0 / asp } else { asp };
    if asp_normalized <= 0.0 {
        asp_normalized = 1.0;
    }
    packed |= unit_to_uchar_clamp(asp_normalized);
    if asp > 1.0 {
        packed |= 1 << 8;
    }
    packed |= unit_to_uchar_clamp(rot.cos()) << 9;
    if rot < 0.0 {
        packed |= 1 << 17;
    }
    packed |= unit_to_uchar_clamp(1.0 - softness) << 18;
    if miter_angle <= GP_STROKE_MITER_ANGLE_ROUND {
        packed |= (GP_CORNER_TYPE_ROUND_BITS as i32) << 26;
    } else if miter_angle >= GP_STROKE_MITER_ANGLE_BEVEL {
        packed |= (GP_CORNER_TYPE_BEVEL_BITS as i32) << 26;
    } else {
        let miter_norm = miter_angle / std::f32::consts::PI;
        let bits = ((miter_norm * GP_CORNER_TYPE_MITER_NUMBER as f32) as i32)
            .clamp(1, GP_CORNER_TYPE_MITER_NUMBER as i32);
        packed |= bits << 26;
    }
    packed
}

pub fn bezier_data_value(handle_type: i8, is_active: bool) -> u32 {
    ((handle_type as u32) << EDIT_CURVES_HANDLE_TYPES_SHIFT)
        | EDIT_CURVES_BEZIER_HANDLE
        | if is_active { EDIT_CURVES_ACTIVE_HANDLE } else { 0 }
}

fn cache_valid(gp: &GreasePencil) -> bool {
    matches!(&gp.cache, Some(c) if !c.is_dirty && c.cache_frame == gp.eval_frame)
}

fn cache_clear(gp: &mut GreasePencil) {
    if let Some(c) = &mut gp.cache {
        let uploads = std::mem::take(&mut c.uploads);
        let frame = c.cache_frame;
        *c = GreasePencilBatchCache { is_dirty: true, cache_frame: frame, uploads, ..Default::default() };
        c.uploads.push(UploadRequest::Discard { name: "grease_pencil_cache" });
    }
}

fn cache_init(gp: &mut GreasePencil) {
    let uploads = gp.cache.take().map(|c| c.uploads).unwrap_or_default();
    gp.cache = Some(GreasePencilBatchCache {
        is_dirty: false,
        cache_frame: gp.eval_frame,
        uploads,
        ..Default::default()
    });
}

pub fn drw_grease_pencil_batch_cache_validate(gp: &mut GreasePencil) {
    if !cache_valid(gp) {
        cache_clear(gp);
        cache_init(gp);
    }
}

fn cache_get(gp: &mut GreasePencil) -> &mut GreasePencilBatchCache {
    drw_grease_pencil_batch_cache_validate(gp);
    gp.cache.as_mut().expect("validated cache")
}

pub fn drw_grease_pencil_batch_cache_dirty_tag(gp: &mut GreasePencil, mode: i32) -> bool {
    match &mut gp.cache {
        Some(c) if mode == BATCH_DIRTY_ALL => {
            c.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_grease_pencil_batch_cache_free(gp: &mut GreasePencil) {
    cache_clear(gp);
    gp.cache = None;
}

fn at<T: Copy>(values: &[T], i: usize, default: T) -> T {
    values.get(i).copied().unwrap_or(default)
}

/// Cumulative stroke length at each point (the `u_stroke` coordinate),
/// with segment length scaled by mean radius.
pub fn segment_radius_length(length: f32, r1: f32, r2: f32) -> f32 {
    length * (r1 + r2) * 0.5
}

pub fn radii_lengths(drawing: &Drawing, curve: usize) -> Vec<f32> {
    let (s, e) = drawing.points_range(curve);
    let mut out = Vec::with_capacity(e - s);
    let mut acc = 0.0f32;
    for i in s..e {
        if i > s {
            let a = drawing.positions[i - 1];
            let b = drawing.positions[i];
            let dist = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2))
                .sqrt();
            acc += segment_radius_length(
                dist,
                at(&drawing.radii, i - 1, 0.0),
                at(&drawing.radii, i, 0.0),
            );
        }
        out.push(acc);
    }
    out
}

/// Build geometry verts/colors for visible strokes. Cyclic strokes get
/// negative point ids; material indices are clamped and wrapped into
/// the material buffer; fill alpha packs opacity behind the alpha.
pub fn build_geom(
    drawing: &Drawing,
) -> (Vec<GreasePencilStrokeVert>, Vec<GreasePencilColorVert>, Vec<u32>) {
    let mut verts = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for curve in drawing.visible_curves(false).into_iter().chain(drawing.visible_curves(true)) {
        let (s, e) = drawing.points_range(curve);
        if e <= s {
            continue;
        }
        let first_vert = verts.len() as i32;
        let cyclic = at(&drawing.cyclic, curve, false);
        let lengths = radii_lengths(drawing, curve);
        for (k, i) in (s..e).enumerate() {
            let pos = drawing.positions[i];
            verts.push(GreasePencilStrokeVert {
                pos,
                radius: at(&drawing.radii, i, 0.0).max(0.0),
                mat: at(&drawing.material_index, curve, 0).max(0)
                    % GPENCIL_MATERIAL_BUFFER_LEN,
                stroke_id: first_vert,
                point_id: if cyclic {
                    -(first_vert + k as i32)
                } else {
                    first_vert + k as i32
                },
                packed_asp_hard_rot: pack_rotation_aspect_hardness_miter(
                    at(&drawing.rotations, i, 0.0),
                    at(&drawing.aspect_ratio, curve, 1.0),
                    at(&drawing.softness, i, 0.0),
                    at(&drawing.miter_angles, i, GP_STROKE_MITER_ANGLE_ROUND),
                ),
                uv_fill: [pos[0], pos[1]],
                u_stroke: lengths.get(k).copied().unwrap_or(0.0),
                opacity: at(&drawing.opacities, i, 1.0),
            });
            let fill = at(&drawing.fill_colors, curve, [0.0; 4]);
            colors.push(GreasePencilColorVert {
                vcol: at(&drawing.vertex_colors, i, [0.0; 4]),
                fcol: [
                    fill[0],
                    fill[1],
                    fill[2],
                    ((fill[3] * 10000.0) as i32 as f32 * 10.0)
                        + at(&drawing.fill_opacity, curve, 1.0),
                ],
            });
        }
        // Triangle strip expanded to triangles over consecutive points.
        let base = first_vert as u32;
        let count = (e - s) as u32;
        for k in 0..count.saturating_sub(1) {
            indices.extend([base + k, base + k + 1, base + k]);
        }
        if cyclic && count > 2 {
            indices.extend([base + count - 1, base, base + count - 1]);
        }
    }
    (verts, colors, indices)
}

pub fn geom_batch_ensure(gp: &mut GreasePencil) {
    drw_grease_pencil_batch_cache_validate(gp);
    if gp.cache.as_ref().map(|c| c.geom_batch.is_some()).unwrap_or(false) {
        return;
    }
    let (verts, colors, indices) = build_geom(&gp.drawing);
    let cache = gp.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: "vbo",
        format: STROKE_FORMAT,
        vert_count: verts.len(),
    });
    cache.uploads.push(UploadRequest::VertBuf {
        name: "vbo_col",
        format: COLOR_FORMAT,
        vert_count: colors.len(),
    });
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "ibo",
        prim: "tris",
        index_count: indices.len(),
    });
    cache.geom_batch = Some(Batch {
        name: "geom",
        prim: "tris",
        vert_count: verts.len(),
        index_count: indices.len(),
    });
    cache.vbo = Some(verts);
    cache.vbo_col = Some(colors);
    cache.ibo = Some(indices);
    cache.is_dirty = false;
}

pub fn drw_cache_grease_pencil_get(gp: &mut GreasePencil) -> Batch {
    geom_batch_ensure(gp);
    gp.cache.as_ref().unwrap().geom_batch.clone().unwrap()
}

pub fn drw_cache_grease_pencil_position_buffer_get(gp: &mut GreasePencil) -> usize {
    geom_batch_ensure(gp);
    gp.cache.as_ref().unwrap().vbo.as_ref().unwrap().len()
}

pub fn drw_cache_grease_pencil_color_buffer_get(gp: &mut GreasePencil) -> usize {
    geom_batch_ensure(gp);
    gp.cache.as_ref().unwrap().vbo_col.as_ref().unwrap().len()
}

fn selection_at(drawing: &Drawing, i: usize) -> f32 {
    drawing
        .selection
        .as_ref()
        .and_then(|s| s.get(i).copied())
        .unwrap_or(1.0)
}

/// Edit overlay: points (with bezier handles appended), line strip
/// indices with restart separators, handle segments, vflags and info.
pub fn edit_batch_ensure(gp: &mut GreasePencil) {
    drw_grease_pencil_batch_cache_validate(gp);
    if gp.cache.as_ref().map(|c| c.edit_points.is_some()).unwrap_or(false) {
        return;
    }
    let drawing = &gp.drawing;
    let bezier_points: Vec<usize> = drawing
        .editable_curves(false)
        .into_iter()
        .filter(|&c| drawing.types[c] == CurveType::Bezier)
        .flat_map(|c| {
            let (s, e) = drawing.points_range(c);
            s..e
        })
        .collect();
    let mut pos = drawing.positions.clone();
    pos.extend(bezier_points.iter().map(|&p| at(&drawing.handle_left, p, [0.0; 3])));
    pos.extend(bezier_points.iter().map(|&p| at(&drawing.handle_right, p, [0.0; 3])));
    let mut rad: Vec<f32> = (0..drawing.points_num()).map(|i| at(&drawing.radii, i, 0.0)).collect();
    for _ in 0..2 {
        rad.extend(bezier_points.iter().map(|&p| at(&drawing.radii, p, 0.0)));
    }
    let mut selection: Vec<f32> =
        (0..drawing.points_num()).map(|i| selection_at(drawing, i)).collect();
    selection.extend(bezier_points.iter().map(|&p| selection_at(drawing, p)));
    selection.extend(bezier_points.iter().map(|&p| selection_at(drawing, p)));

    let mut vflag = vec![0u32; drawing.points_num()];
    let mut info = vec![0u32; pos.len()];
    for curve in 0..drawing.curves_num() {
        let (s, e) = drawing.points_range(curve);
        let stroke_selected = (s..e).any(|i| selection_at(drawing, i) > 0.0);
        for i in s..e {
            if selection_at(drawing, i) > 0.0 {
                vflag[i] |= GREASE_PENCIL_EDIT_POINT_SELECTED;
            }
            if stroke_selected {
                vflag[i] |= GREASE_PENCIL_EDIT_STROKE_SELECTED;
            }
            if i == s {
                vflag[i] |= GREASE_PENCIL_EDIT_STROKE_START;
            }
            if i + 1 == e {
                vflag[i] |= GREASE_PENCIL_EDIT_STROKE_END;
            }
            info[i] = match drawing.types[curve] {
                CurveType::Nurbs => EDIT_CURVES_NURBS_CONTROL_POINT,
                CurveType::Bezier => {
                    let tl = at(&drawing.handle_type_left, i, 0) as u32;
                    let tr = at(&drawing.handle_type_right, i, 0) as u32;
                    (tl << EDIT_CURVES_HANDLE_TYPES_SHIFT)
                        | (tr << (EDIT_CURVES_HANDLE_TYPES_SHIFT + 2))
                        | EDIT_CURVES_BEZIER_KNOT
                }
                _ => 0,
            };
        }
    }
    let left_start = drawing.points_num();
    let right_start = left_start + bezier_points.len();
    let mut handle_ibo = Vec::new();
    for (k, &p) in bezier_points.iter().enumerate() {
        info[left_start + k] = bezier_data_value(at(&drawing.handle_type_left, p, 0), false);
        info[right_start + k] = bezier_data_value(at(&drawing.handle_type_right, p, 0), false);
        handle_ibo.extend([p as u32, (left_start + k) as u32, p as u32, (right_start + k) as u32]);
    }

    // Line points are the control points; indices restart per stroke.
    let mut line_indices = Vec::new();
    let mut point_indices = Vec::new();
    for curve in drawing.editable_curves(false).into_iter().chain(drawing.editable_curves(true)) {
        let (s, e) = drawing.points_range(curve);
        point_indices.extend((s..e).map(|i| i as u32));
        line_indices.extend((s..e).map(|i| i as u32));
        if at(&drawing.cyclic, curve, false) && e > s {
            line_indices.push(s as u32);
        }
        line_indices.push(RESTART_INDEX);
    }

    let cache = gp.cache.as_mut().expect("validated");
    for (name, format, count) in [
        ("edit_points_pos", "pos:SFLOAT_32_32_32", pos.len()),
        ("edit_points_rad", "rad:SFLOAT_32", rad.len()),
        ("edit_points_selection", "selection:SFLOAT_32", selection.len()),
        ("edit_points_vflag", "vflag:UINT_32", vflag.len()),
        ("edit_points_info", "info:UINT_32", info.len()),
    ] {
        cache.uploads.push(UploadRequest::VertBuf { name, format, vert_count: count });
    }
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "edit_line_indices",
        prim: "line_strip",
        index_count: line_indices.len(),
    });
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "edit_handles_ibo",
        prim: "lines",
        index_count: handle_ibo.len(),
    });
    cache.edit_points = Some(Batch {
        name: "edit_points",
        prim: "points",
        vert_count: pos.len(),
        index_count: point_indices.len(),
    });
    cache.edit_lines = Some(Batch {
        name: "edit_lines",
        prim: "line_strip",
        vert_count: drawing.points_num(),
        index_count: line_indices.len(),
    });
    cache.edit_handles = Some(Batch {
        name: "edit_handles",
        prim: "lines",
        vert_count: pos.len(),
        index_count: handle_ibo.len(),
    });
    cache.edit_line_pos = Some(drawing.positions.clone());
    cache.edit_line_selection = Some(
        (0..drawing.points_num()).map(|i| selection_at(drawing, i)).collect(),
    );
    cache.edit_points_pos = Some(pos);
    cache.edit_points_rad = Some(rad);
    cache.edit_points_selection = Some(selection);
    cache.edit_points_vflag = Some(vflag);
    cache.edit_points_indices = Some(point_indices);
    cache.edit_line_indices = Some(line_indices);
    cache.edit_points_info = Some(info);
    cache.edit_handles_ibo = Some(handle_ibo);
}

pub fn drw_cache_grease_pencil_edit_points_get(gp: &mut GreasePencil) -> Option<Batch> {
    edit_batch_ensure(gp);
    gp.cache.as_ref().unwrap().edit_points.clone()
}

pub fn drw_cache_grease_pencil_edit_lines_get(gp: &mut GreasePencil) -> Option<Batch> {
    edit_batch_ensure(gp);
    gp.cache.as_ref().unwrap().edit_lines.clone()
}

pub fn drw_cache_grease_pencil_edit_handles_get(gp: &mut GreasePencil) -> Option<Batch> {
    edit_batch_ensure(gp);
    gp.cache.as_ref().unwrap().edit_handles.clone()
}

/// Weight overlay reuses the edit batches with weights in the
/// selection lane; missing group data reads as the sentinel, real
/// weights are clamped to [0, 1].
pub fn weight_batch_ensure(gp: &mut GreasePencil) {
    edit_batch_ensure(gp);
    let weights: Vec<f32> = (0..gp.drawing.points_num())
        .map(|i| {
            gp.drawing
                .weights
                .as_ref()
                .and_then(|w| w.get(i).copied())
                .map(|w| if w == NO_ACTIVE_WEIGHT { w } else { w.clamp(0.0, 1.0) })
                .unwrap_or(NO_ACTIVE_WEIGHT)
        })
        .collect();
    let cache = gp.cache.as_mut().expect("validated");
    cache.edit_line_selection = Some(weights.clone());
    if let Some(sel) = &mut cache.edit_points_selection {
        for (dst, src) in sel.iter_mut().zip(weights.iter()) {
            *dst = *src;
        }
    }
}

pub fn drw_cache_grease_pencil_weight_points_get(gp: &mut GreasePencil) -> Option<Batch> {
    weight_batch_ensure(gp);
    gp.cache.as_ref().unwrap().edit_points.clone()
}

pub fn drw_cache_grease_pencil_weight_lines_get(gp: &mut GreasePencil) -> Option<Batch> {
    weight_batch_ensure(gp);
    gp.cache.as_ref().unwrap().edit_lines.clone()
}

/// Wireframe lines over geometry verts, restart-separated per stroke.
pub fn wire_batch_ensure(gp: &mut GreasePencil) {
    geom_batch_ensure(gp);
    if gp.cache.as_ref().map(|c| c.lines_batch.is_some()).unwrap_or(false) {
        return;
    }
    let mut indices = Vec::new();
    let mut base = 0u32;
    for curve in gp.drawing.visible_curves(false).into_iter().chain(gp.drawing.visible_curves(true)) {
        let (s, e) = gp.drawing.points_range(curve);
        let count = (e - s) as u32;
        indices.extend((0..count).map(|k| base + k));
        if at(&gp.drawing.cyclic, curve, false) && count > 2 {
            indices.push(base);
        }
        indices.push(RESTART_INDEX);
        base += count;
    }
    let cache = gp.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "wire_ibo",
        prim: "line_strip",
        index_count: indices.len(),
    });
    cache.lines_batch = Some(Batch {
        name: "lines",
        prim: "line_strip",
        vert_count: cache.vbo.as_ref().map(|v| v.len()).unwrap_or(0),
        index_count: indices.len(),
    });
    cache.is_dirty = false;
}

pub fn drw_cache_grease_pencil_face_wireframe_get(gp: &mut GreasePencil) -> Batch {
    wire_batch_ensure(gp);
    gp.cache.as_ref().unwrap().lines_batch.clone().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GreasePencil {
        GreasePencil {
            drawing: Drawing {
                offsets: vec![0, 3, 5],
                types: vec![CurveType::Bezier, CurveType::Poly],
                cyclic: vec![false, true],
                positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
                radii: vec![0.1; 5],
                material_index: vec![-3, 300],
                fill_colors: vec![[1.0, 0.0, 0.0, 0.5], [0.0; 4]],
                handle_left: vec![[-1.0, 0.0, 0.0]; 5],
                handle_right: vec![[1.0, 0.0, 0.0]; 5],
                ..Default::default()
            },
            eval_frame: 1,
            cache: None,
        }
    }

    #[test]
    fn packing_bits() {
        let round = pack_rotation_aspect_hardness_miter(0.0, 1.0, 0.0, 0.0);
        assert_eq!(round & 0xff, 255); // aspect
        assert_eq!((round >> 26) & 0x3f, GP_CORNER_TYPE_ROUND_BITS as i32);
        let bevel = pack_rotation_aspect_hardness_miter(0.0, 2.0, 1.0, std::f32::consts::PI);
        assert!(bevel & (1 << 8) != 0); // inverted aspect
        assert_eq!((bevel >> 26) & 0x3f, 63);
        let neg = pack_rotation_aspect_hardness_miter(-0.5, 1.0, 0.0, 1.0);
        assert!(neg & (1 << 17) != 0); // sine sign
    }

    #[test]
    fn geom_material_and_fill_packing() {
        let mut gp = sample();
        let batch = drw_cache_grease_pencil_get(&mut gp);
        assert_eq!(batch.vert_count, 5);
        let cache = gp.cache.as_ref().unwrap();
        let verts = cache.vbo.as_ref().unwrap();
        assert_eq!(verts[0].mat, 0); // negative clamped
        assert_eq!(verts[3].mat, 300 % GPENCIL_MATERIAL_BUFFER_LEN);
        assert!(verts[3].point_id < 0); // cyclic
        assert_eq!(cache.vbo_col.as_ref().unwrap()[0].fcol[3], 50000.0 + 1.0);
    }

    #[test]
    fn edit_and_weight_batches() {
        let mut gp = sample();
        let points = drw_cache_grease_pencil_edit_points_get(&mut gp).unwrap();
        assert_eq!(points.vert_count, 5 + 3 * 2);
        let _ = drw_cache_grease_pencil_weight_lines_get(&mut gp);
        let sel = gp.cache.as_ref().unwrap().edit_line_selection.as_ref().unwrap();
        assert!(sel.iter().all(|w| *w == NO_ACTIVE_WEIGHT));
    }

    #[test]
    fn frame_change_invalidates() {
        let mut gp = sample();
        let _ = drw_cache_grease_pencil_get(&mut gp);
        gp.eval_frame = 2;
        drw_grease_pencil_batch_cache_validate(&mut gp);
        assert!(gp.cache.as_ref().unwrap().geom_batch.is_none());
        assert_eq!(gp.cache.as_ref().unwrap().cache_frame, 2);
    }
}
