//! Curves draw batch cache over stand-in curve geometry: edit points,
//! handles, lines, sculpt cage and evaluated-attribute requests.
//! GPU uploads are recorded requests; index/flag extraction is real.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_curves.cc";
pub const ORIGINAL_LINES: u32 = 1205;
pub const STATUS: &str = "written-partial: edit-data, line/handle index and attribute-request \
    extraction converted; compute-shader evaluation is recorded requests";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub const EDIT_CURVES_NURBS_CONTROL_POINT: u32 = 1;
pub const EDIT_CURVES_BEZIER_HANDLE: u32 = 1 << 1;
pub const EDIT_CURVES_ACTIVE_HANDLE: u32 = 1 << 2;
pub const EDIT_CURVES_BEZIER_KNOT: u32 = 1 << 3;
pub const EDIT_CURVES_HANDLE_TYPES_SHIFT: u32 = 4;
pub const RESTART_INDEX: u32 = 0xffff_ffff;
pub const GPU_MAX_ATTR: usize = 15;
pub const BATCH_DIRTY_ALL: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType {
    CatmullRom,
    Poly,
    Bezier,
    Nurbs,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: String, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Compute { name: &'static str, elements: usize },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

/// Stand-in curves geometry. `offsets` has one more entry than curves.
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub positions: Vec<Vec3>,
    pub radii: Vec<f32>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub handle_type_left: Vec<i8>,
    pub handle_type_right: Vec<i8>,
    pub selection: Option<Vec<f32>>,
    pub selection_left: Option<Vec<f32>>,
    pub selection_right: Option<Vec<f32>>,
    pub attributes: Vec<(String, bool, Vec<Vec4>)>, // name, point domain, values
}

impl CurvesGeometry {
    pub fn curves_num(&self) -> usize {
        self.types.len()
    }
    pub fn points_num(&self) -> usize {
        self.positions.len()
    }
    pub fn points_range(&self, curve: usize) -> (usize, usize) {
        let start = self.offsets.get(curve).copied().unwrap_or(0).max(0) as usize;
        let end = self
            .offsets
            .get(curve + 1)
            .copied()
            .unwrap_or(start as i32)
            .max(0) as usize;
        (start, end.min(self.points_num()))
    }
    pub fn curves_of_type(&self, ty: CurveType) -> Vec<usize> {
        self.types
            .iter()
            .enumerate()
            .filter(|(_, t)| **t == ty)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn has_type(&self, ty: CurveType) -> bool {
        self.types.contains(&ty)
    }
    pub fn has_cyclic(&self) -> bool {
        self.cyclic.iter().any(|c| *c)
    }
    /// Bezier point indices, in curve order.
    pub fn bezier_points(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for curve in self.curves_of_type(CurveType::Bezier) {
            let (s, e) = self.points_range(curve);
            out.extend(s..e);
        }
        out
    }
    pub fn attribute(&self, name: &str) -> Option<&(String, bool, Vec<Vec4>)> {
        self.attributes.iter().find(|(n, _, _)| n == name)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesEvalCache {
    pub attr_used: Vec<String>,
    pub attr_used_over_time: Vec<String>,
    pub attributes_point_domain: Vec<bool>,
    pub evaluated_attributes: Vec<Option<Vec<Vec4>>>,
    pub curve_attributes: Vec<Option<Vec<Vec4>>>,
    pub last_attr_matching_time: i32,
    pub positions_ensured: bool,
    pub common_ensured: bool,
}

impl CurvesEvalCache {
    pub fn discard_attributes(&mut self) {
        for slot in self.evaluated_attributes.iter_mut().chain(self.curve_attributes.iter_mut()) {
            *slot = None;
        }
        self.attr_used.clear();
        self.attributes_point_domain.clear();
    }
    pub fn clear(&mut self) {
        self.positions_ensured = false;
        self.common_ensured = false;
        self.discard_attributes();
    }
}

#[derive(Clone, Debug, Default)]
pub struct CurvesBatchCache {
    pub eval_cache: CurvesEvalCache,
    pub edit_points: Option<Batch>,
    pub edit_handles: Option<Batch>,
    pub sculpt_cage: Option<Batch>,
    pub sculpt_cage_ibo: Option<Vec<u32>>,
    pub edit_points_pos: Option<Vec<Vec3>>,
    pub edit_points_rad: Option<Vec<f32>>,
    pub edit_points_data: Option<Vec<u32>>,
    pub edit_points_selection: Option<Vec<f32>>,
    pub edit_handles_ibo: Option<Vec<u32>>,
    pub edit_curves_lines: Option<Batch>,
    pub edit_curves_lines_pos: Option<Vec<Vec3>>,
    pub edit_curves_lines_ibo: Option<Vec<u32>>,
    pub is_dirty: bool,
    pub uploads: Vec<UploadRequest>,
}

#[derive(Clone, Debug, Default)]
pub struct Curves {
    pub geometry: CurvesGeometry,
    pub cache: Option<CurvesBatchCache>,
}

fn cache_is_valid(curves: &Curves) -> bool {
    matches!(&curves.cache, Some(c) if !c.is_dirty)
}

fn clear_edit_data(cache: &mut CurvesBatchCache) {
    cache.edit_points_pos = None;
    cache.edit_points_rad = None;
    cache.edit_points_data = None;
    cache.edit_points_selection = None;
    cache.edit_handles_ibo = None;
    cache.edit_points = None;
    cache.edit_handles = None;
    cache.sculpt_cage_ibo = None;
    cache.sculpt_cage = None;
    cache.edit_curves_lines_pos = None;
    cache.edit_curves_lines_ibo = None;
    cache.edit_curves_lines = None;
}

fn clear_batch_cache(curves: &mut Curves) {
    if let Some(cache) = &mut curves.cache {
        cache.eval_cache.clear();
        clear_edit_data(cache);
    }
}

fn init_batch_cache(curves: &mut Curves) {
    let uploads = curves.cache.take().map(|c| c.uploads).unwrap_or_default();
    curves.cache = Some(CurvesBatchCache {
        eval_cache: CurvesEvalCache {
            evaluated_attributes: vec![None; GPU_MAX_ATTR],
            curve_attributes: vec![None; GPU_MAX_ATTR],
            ..Default::default()
        },
        is_dirty: false,
        uploads,
        ..Default::default()
    });
}

pub fn drw_curves_batch_cache_validate(curves: &mut Curves) {
    if !cache_is_valid(curves) {
        clear_batch_cache(curves);
        init_batch_cache(curves);
    }
}

fn cache_get(curves: &mut Curves) -> &mut CurvesBatchCache {
    drw_curves_batch_cache_validate(curves);
    curves.cache.as_mut().expect("validated cache")
}

pub fn drw_curves_batch_cache_dirty_tag(curves: &mut Curves, mode: i32) -> bool {
    match &mut curves.cache {
        Some(c) if mode == BATCH_DIRTY_ALL => {
            c.is_dirty = true;
            true
        }
        _ => false,
    }
}

pub fn drw_curves_batch_cache_free(curves: &mut Curves) {
    clear_batch_cache(curves);
    curves.cache = None;
}

pub fn drw_curves_batch_cache_free_old(curves: &mut Curves, ctime: i32, vbo_timeout: i32) {
    let cache = cache_get(curves);
    let overlap = cache
        .eval_cache
        .attr_used_over_time
        .iter()
        .any(|n| cache.eval_cache.attr_used.contains(n));
    if overlap {
        cache.eval_cache.last_attr_matching_time = ctime;
    }
    let discard = ctime - cache.eval_cache.last_attr_matching_time > vbo_timeout;
    cache.eval_cache.attr_used_over_time.clear();
    if discard {
        cache.eval_cache.discard_attributes();
    }
}

/// Data word for a bezier handle point: handle type in the high bits.
pub fn bezier_data_value(handle_type: i8, is_active: bool) -> u32 {
    ((handle_type as u32) << EDIT_CURVES_HANDLE_TYPES_SHIFT)
        | EDIT_CURVES_BEZIER_HANDLE
        | if is_active { EDIT_CURVES_ACTIVE_HANDLE } else { 0 }
}

pub fn handles_and_points_num(points_num: usize, bezier_points: usize) -> usize {
    points_num + bezier_points * 2
}

pub fn handle_range_left(points_num: usize, bezier_points: usize) -> (usize, usize) {
    (points_num, points_num + bezier_points)
}

pub fn handle_range_right(points_num: usize, bezier_points: usize) -> (usize, usize) {
    (points_num + bezier_points, points_num + bezier_points * 2)
}

fn selection_at(values: &Option<Vec<f32>>, i: usize) -> f32 {
    values
        .as_ref()
        .and_then(|v| v.get(i).copied())
        .unwrap_or(1.0)
}

/// Edit-point data words for every control point plus bezier handles.
/// Layout: points first, then left handles, then right handles.
pub fn create_edit_points_data(geom: &CurvesGeometry) -> Vec<u32> {
    let bezier = geom.bezier_points();
    let mut data = vec![0u32; handles_and_points_num(geom.points_num(), bezier.len())];
    // NURBS control points, marked active when any point is selected.
    for curve in geom.curves_of_type(CurveType::Nurbs) {
        let (s, e) = geom.points_range(curve);
        let active = (s..e).any(|i| selection_at(&geom.selection, i) > 0.0);
        let value = EDIT_CURVES_NURBS_CONTROL_POINT
            | if active { EDIT_CURVES_ACTIVE_HANDLE } else { 0 };
        for slot in data.iter_mut().take(e).skip(s) {
            *slot = value;
        }
    }
    // Bezier knots and their handles.
    let (left_start, _) = handle_range_left(geom.points_num(), bezier.len());
    let (right_start, _) = handle_range_right(geom.points_num(), bezier.len());
    for (k, &point) in bezier.iter().enumerate() {
        let selected = selection_at(&geom.selection, point) > 0.0
            || selection_at(&geom.selection_left, point) > 0.0
            || selection_at(&geom.selection_right, point) > 0.0;
        let tl = geom.handle_type_left.get(point).copied().unwrap_or(0) as u32;
        let tr = geom.handle_type_right.get(point).copied().unwrap_or(0) as u32;
        data[point] = (tl << EDIT_CURVES_HANDLE_TYPES_SHIFT)
            | (tr << (EDIT_CURVES_HANDLE_TYPES_SHIFT + 2))
            | EDIT_CURVES_BEZIER_KNOT
            | if selected { EDIT_CURVES_ACTIVE_HANDLE } else { 0 };
        data[left_start + k] =
            bezier_data_value(tl as i8, selection_at(&geom.selection_left, point) > 0.0);
        data[right_start + k] =
            bezier_data_value(tr as i8, selection_at(&geom.selection_right, point) > 0.0);
    }
    data
}

/// Positions for points plus bezier handle positions.
pub fn create_edit_points_position(geom: &CurvesGeometry) -> Vec<Vec3> {
    let bezier = geom.bezier_points();
    let mut out = geom.positions.clone();
    out.extend(bezier.iter().map(|&p| geom.handle_left.get(p).copied().unwrap_or([0.0; 3])));
    out.extend(bezier.iter().map(|&p| geom.handle_right.get(p).copied().unwrap_or([0.0; 3])));
    out
}

pub fn create_edit_points_radius(geom: &CurvesGeometry) -> Vec<f32> {
    let bezier = geom.bezier_points();
    let mut out: Vec<f32> = (0..geom.points_num())
        .map(|i| geom.radii.get(i).copied().unwrap_or(0.0))
        .collect();
    // Handles repeat the knot radius.
    for _ in 0..2 {
        out.extend(bezier.iter().map(|&p| geom.radii.get(p).copied().unwrap_or(0.0)));
    }
    out
}

pub fn create_edit_points_selection(geom: &CurvesGeometry) -> Vec<f32> {
    let bezier = geom.bezier_points();
    let mut out: Vec<f32> = (0..geom.points_num())
        .map(|i| selection_at(&geom.selection, i))
        .collect();
    out.extend(bezier.iter().map(|&p| selection_at(&geom.selection_left, p)));
    out.extend(bezier.iter().map(|&p| selection_at(&geom.selection_right, p)));
    out
}

/// Line-strip indices: one restart slot after every curve; cyclic
/// curves wrap to their first point instead of restarting.
pub fn create_lines_ibo(geom: &CurvesGeometry) -> Vec<u32> {
    let mut out = Vec::with_capacity(geom.points_num() + geom.curves_num());
    for curve in 0..geom.curves_num() {
        let (s, e) = geom.points_range(curve);
        out.extend((s..e).map(|i| i as u32));
        let cyclic = geom.cyclic.get(curve).copied().unwrap_or(false);
        out.push(if cyclic && e > s { s as u32 } else { RESTART_INDEX });
    }
    out
}

/// Segment pairs for non-bezier curves (cyclic wraps), followed by
/// bezier handle segments (knot to each handle).
pub fn calc_edit_handles_ibo(geom: &CurvesGeometry) -> Vec<u32> {
    let mut out = Vec::new();
    for curve in 0..geom.curves_num() {
        if geom.types[curve] == CurveType::Bezier {
            continue;
        }
        let (s, e) = geom.points_range(curve);
        for i in s..e.saturating_sub(1) {
            out.push(i as u32);
            out.push((i + 1) as u32);
        }
        if geom.cyclic.get(curve).copied().unwrap_or(false) && e > s + 1 {
            out.push((e - 1) as u32);
            out.push(s as u32);
        }
    }
    let bezier = geom.bezier_points();
    let (left_start, _) = handle_range_left(geom.points_num(), bezier.len());
    let (right_start, _) = handle_range_right(geom.points_num(), bezier.len());
    for (k, &point) in bezier.iter().enumerate() {
        out.push(point as u32);
        out.push((left_start + k) as u32);
        out.push(point as u32);
        out.push((right_start + k) as u32);
    }
    out
}

/// First UV-like attribute name, if any (name contains "uv").
pub fn get_first_uv_name(geom: &CurvesGeometry) -> Option<String> {
    geom.attributes
        .iter()
        .map(|(n, _, _)| n.clone())
        .find(|n| n.to_ascii_lowercase().contains("uv"))
}

/// Sampler name for an attribute: `a` prefix plus a sanitized name,
/// truncated to the upstream 32-byte buffer.
pub fn attribute_sampler_name(layer_name: &str) -> String {
    let mut name = String::from("a");
    for ch in layer_name.chars() {
        name.push(if ch.is_ascii_alphanumeric() || ch == '_' { ch } else { '_' });
    }
    name.truncate(31);
    name
}

/// Request an attribute for evaluated upload; returns its slot.
pub fn request_attribute(curves: &mut Curves, name: &str) -> Option<usize> {
    let attr = curves.geometry.attribute(name)?.clone();
    let cache = cache_get(curves);
    if !cache.eval_cache.attr_used.iter().any(|n| n == name) {
        if cache.eval_cache.attr_used.len() >= GPU_MAX_ATTR {
            return None;
        }
        cache.eval_cache.attr_used.push(name.to_string());
        cache.eval_cache.attributes_point_domain.push(attr.1);
    }
    cache.eval_cache.attr_used.iter().position(|n| n == name)
}

/// Ensure one requested attribute: point-domain data goes through the
/// evaluation compute step (recorded), curve-domain data is direct.
pub fn ensure_attribute(curves: &mut Curves, slot: usize) -> bool {
    let name = match curves.cache.as_ref().and_then(|c| c.eval_cache.attr_used.get(slot).cloned()) {
        Some(n) => n,
        None => return false,
    };
    let attr = match curves.geometry.attribute(&name) {
        Some(a) => a.clone(),
        None => return false,
    };
    let point_domain = attr.1;
    let cache = curves.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: attribute_sampler_name(&name),
        format: "SFLOAT_32_32_32_32",
        vert_count: attr.2.len(),
    });
    if point_domain {
        cache.uploads.push(UploadRequest::Compute {
            name: "evaluate_curve_attribute",
            elements: attr.2.len(),
        });
        if slot < cache.eval_cache.evaluated_attributes.len() {
            cache.eval_cache.evaluated_attributes[slot] = Some(attr.2);
        }
    } else if slot < cache.eval_cache.curve_attributes.len() {
        cache.eval_cache.curve_attributes[slot] = Some(attr.2);
    }
    true
}

/// Texture/buffer slot for an evaluated attribute, with domain flag.
pub fn drw_curves_texture_for_evaluated_attribute(
    curves: &mut Curves,
    name: &str,
) -> Option<(usize, bool)> {
    let slot = request_attribute(curves, name)?;
    let point_domain = curves
        .cache
        .as_ref()
        .and_then(|c| c.eval_cache.attributes_point_domain.get(slot).copied())
        .unwrap_or(false);
    Some((slot, point_domain))
}

fn ensure_edit_points(curves: &mut Curves) {
    drw_curves_batch_cache_validate(curves);
    if curves.cache.as_ref().map(|c| c.edit_points_pos.is_some()).unwrap_or(false) {
        return;
    }
    let pos = create_edit_points_position(&curves.geometry);
    let rad = create_edit_points_radius(&curves.geometry);
    let data = create_edit_points_data(&curves.geometry);
    let sel = create_edit_points_selection(&curves.geometry);
    let cache = curves.cache.as_mut().expect("validated");
    for (name, format, count) in [
        ("edit_points_pos", "pos:SFLOAT_32_32_32", pos.len()),
        ("edit_points_rad", "rad:SFLOAT_32", rad.len()),
        ("edit_points_data", "data:UINT_32", data.len()),
        ("edit_points_selection", "selection:SFLOAT_32", sel.len()),
    ] {
        cache.uploads.push(UploadRequest::VertBuf {
            name: name.to_string(),
            format,
            vert_count: count,
        });
    }
    cache.edit_points = Some(Batch {
        name: "edit_points",
        prim: "points",
        vert_count: pos.len(),
        index_count: 0,
    });
    cache.edit_points_pos = Some(pos);
    cache.edit_points_rad = Some(rad);
    cache.edit_points_data = Some(data);
    cache.edit_points_selection = Some(sel);
}

pub fn drw_curves_batch_cache_get_edit_points(curves: &mut Curves) -> Batch {
    ensure_edit_points(curves);
    curves.cache.as_ref().unwrap().edit_points.clone().unwrap()
}

pub fn drw_curves_batch_cache_get_edit_curves_handles(curves: &mut Curves) -> Batch {
    ensure_edit_points(curves);
    if curves.cache.as_ref().map(|c| c.edit_handles_ibo.is_none()).unwrap_or(true) {
        let ibo = calc_edit_handles_ibo(&curves.geometry);
        let cache = curves.cache.as_mut().expect("validated");
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "edit_handles_ibo",
            prim: "lines",
            index_count: ibo.len(),
        });
        cache.edit_handles = Some(Batch {
            name: "edit_handles",
            prim: "lines",
            vert_count: cache.edit_points_pos.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: ibo.len(),
        });
        cache.edit_handles_ibo = Some(ibo);
    }
    curves.cache.as_ref().unwrap().edit_handles.clone().unwrap()
}

pub fn drw_curves_batch_cache_get_edit_curves_lines(curves: &mut Curves) -> Batch {
    drw_curves_batch_cache_validate(curves);
    if curves.cache.as_ref().map(|c| c.edit_curves_lines_ibo.is_none()).unwrap_or(true) {
        let pos = curves.geometry.positions.clone();
        let ibo = create_lines_ibo(&curves.geometry);
        let cache = curves.cache.as_mut().expect("validated");
        cache.uploads.push(UploadRequest::VertBuf {
            name: "edit_curves_lines_pos".to_string(),
            format: "pos:SFLOAT_32_32_32",
            vert_count: pos.len(),
        });
        cache.uploads.push(UploadRequest::IndexBuf {
            name: "edit_curves_lines_ibo",
            prim: "line_strip",
            index_count: ibo.len(),
        });
        cache.edit_curves_lines = Some(Batch {
            name: "edit_curves_lines",
            prim: "line_strip",
            vert_count: pos.len(),
            index_count: ibo.len(),
        });
        cache.edit_curves_lines_pos = Some(pos);
        cache.edit_curves_lines_ibo = Some(ibo);
    }
    curves.cache.as_ref().unwrap().edit_curves_lines.clone().unwrap()
}

pub fn drw_curves_batch_cache_get_sculpt_curves_cage(curves: &mut Curves) -> Batch {
    // The cage reuses the edit-lines index layout over control points.
    let lines = drw_curves_batch_cache_get_edit_curves_lines(curves);
    let cache = curves.cache.as_mut().expect("validated");
    if cache.sculpt_cage.is_none() {
        cache.sculpt_cage_ibo = cache.edit_curves_lines_ibo.clone();
        cache.sculpt_cage = Some(Batch { name: "sculpt_cage", ..lines });
    }
    cache.sculpt_cage.clone().unwrap()
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Requested {
    pub edit_points: bool,
    pub sculpt_cage: bool,
    pub edit_handles: bool,
    pub edit_lines: bool,
    pub evaluated_positions: bool,
}

pub fn drw_curves_batch_cache_create_requested(curves: &mut Curves, requested: Requested) {
    drw_curves_batch_cache_validate(curves);
    if requested.edit_points {
        let _ = drw_curves_batch_cache_get_edit_points(curves);
    }
    if requested.sculpt_cage {
        let _ = drw_curves_batch_cache_get_sculpt_curves_cage(curves);
    }
    if requested.edit_handles {
        let _ = drw_curves_batch_cache_get_edit_curves_handles(curves);
    }
    if requested.edit_lines {
        let _ = drw_curves_batch_cache_get_edit_curves_lines(curves);
    }
    if requested.evaluated_positions {
        let cache = curves.cache.as_mut().expect("validated");
        cache.eval_cache.common_ensured = true;
        cache.eval_cache.positions_ensured = true;
        cache.uploads.push(UploadRequest::Compute {
            name: "evaluate_curves_positions",
            elements: curves.geometry.points_num(),
        });
    }
    let slots: Vec<usize> = curves
        .cache
        .as_ref()
        .map(|c| (0..c.eval_cache.attr_used.len()).collect())
        .unwrap_or_default();
    for slot in slots {
        ensure_attribute(curves, slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Curves {
        Curves {
            geometry: CurvesGeometry {
                offsets: vec![0, 3, 5],
                types: vec![CurveType::Bezier, CurveType::Nurbs],
                cyclic: vec![false, true],
                positions: vec![[0.0; 3]; 5],
                radii: vec![0.1; 5],
                handle_left: vec![[-1.0, 0.0, 0.0]; 5],
                handle_right: vec![[1.0, 0.0, 0.0]; 5],
                handle_type_left: vec![1; 5],
                handle_type_right: vec![2; 5],
                attributes: vec![("UVMap".to_string(), true, vec![[0.0; 4]; 5])],
                ..Default::default()
            },
            cache: None,
        }
    }

    #[test]
    fn edit_data_layout() {
        let c = sample();
        let data = create_edit_points_data(&c.geometry);
        assert_eq!(data.len(), 5 + 3 * 2);
        assert!(data[0] & EDIT_CURVES_BEZIER_KNOT != 0);
        assert!(data[3] & EDIT_CURVES_NURBS_CONTROL_POINT != 0);
        assert!(data[5] & EDIT_CURVES_BEZIER_HANDLE != 0);
        assert_eq!(bezier_data_value(1, true), (1 << 4) | 2 | 4);
    }

    #[test]
    fn lines_restart_and_cyclic() {
        let c = sample();
        let ibo = create_lines_ibo(&c.geometry);
        assert_eq!(ibo, vec![0, 1, 2, RESTART_INDEX, 3, 4, 3]);
    }

    #[test]
    fn handles_ibo_segments() {
        let c = sample();
        let ibo = calc_edit_handles_ibo(&c.geometry);
        // NURBS segment + cyclic wrap, then 3 knots x 2 handle segments.
        assert_eq!(ibo.len(), 4 + 12);
    }

    #[test]
    fn attribute_request_and_sampler() {
        let mut c = sample();
        assert_eq!(get_first_uv_name(&c.geometry).as_deref(), Some("UVMap"));
        assert_eq!(attribute_sampler_name("UVMap"), "aUVMap");
        assert_eq!(drw_curves_texture_for_evaluated_attribute(&mut c, "UVMap"), Some((0, true)));
        drw_curves_batch_cache_create_requested(&mut c, Requested { edit_points: true, ..Default::default() });
        assert!(c.cache.as_ref().unwrap().eval_cache.evaluated_attributes[0].is_some());
    }
}
