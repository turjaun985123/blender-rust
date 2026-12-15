//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/fill.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/fill.cc";
pub const ORIGINAL_LINES: u32 = 1919;
pub const STATUS: &str = "written-partial: GPU stroke rendering, view fitting and CDT triangulation are stand-ins; pixel fill and triangle-weight logic implemented";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y).sqrt()}
    pub fn distance(self,o:Self)->f32{self.sub(o).length()}
    pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y}
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
    pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
    pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
    pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
    pub fn length(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}
}
pub const GRAIN_SIZE: usize = 4096;
/// Screen delta -> layer-space delta stand-in (identity in XY).
pub fn project_delta(delta: Vec2) -> Vec3 { Vec3::new(delta.x, delta.y, 0.0) }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color4 { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }
impl Color4 {
    pub fn new(r:f32,g:f32,b:f32,a:f32)->Self{Self{r,g,b,a}}
    pub fn interpolate(self, o: Self, f: f32) -> Self {
        Self::new(self.r+(o.r-self.r)*f, self.g+(o.g-self.g)*f,
                  self.b+(o.b-self.b)*f, self.a+(o.a-self.a)*f)
    }
    pub fn premultiply(self) -> Self {
        Self::new(self.r*self.a, self.g*self.a, self.b*self.a, self.a)
    }
    pub fn unpremultiply(self) -> Self {
        if self.a > 0.0 { Self::new(self.r/self.a, self.g/self.a, self.b/self.a, self.a) }
        else { self }
    }
}
pub const FILL_GRAIN_SIZE: usize = 1024;

pub const DRAW_BOUNDARY_COLOR: Color4 = Color4 { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
pub const DRAW_SEED_COLOR: Color4 = Color4 { r: 0.0, g: 1.0, b: 0.0, a: 1.0 };
pub const FLAG_BORDER: u8 = 1 << 0;
pub const FLAG_STROKE: u8 = 1 << 1;
pub const FLAG_FILL: u8 = 1 << 2;
pub const FLAG_SEED: u8 = 1 << 3;
pub const FLAG_DEBUG: u8 = 1 << 7;
pub const LEAK_FILTER_WIDTH: i32 = 3;
pub const MAX_ZOOM_FACTOR: f32 = 5.0;
pub const FIT_MARGIN: f32 = 20.0;
pub const MIN_IMAGE_SIZE: (i32, i32) = (128, 128);
pub const MOUSE_DOT_SIZE: f32 = 4.0;
pub const ATTR_MATERIAL_INDEX: &str = "material_index";
pub const ATTR_IS_FILL_GUIDE: &str = ".is_fill_guide";
pub const NUM_DIRECTIONS: usize = 8;
pub const OFFSET_BY_DIRECTION: [(i32, i32); 8] = [
    (-1,-1),(0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0)];
#[derive(Clone, Debug, PartialEq)]
pub struct ImageBuffer { pub size: (i32, i32), pub data: Vec<[u8; 4]> }
impl ImageBuffer {
    pub fn new(width: i32, height: i32) -> Self {
        Self { size: (width, height),
               data: vec![[0; 4]; (width.max(0) * height.max(0)) as usize] }
    }
    pub fn width(&self) -> i32 { self.size.0 }
    pub fn height(&self) -> i32 { self.size.1 }
    pub fn is_valid_coord(&self, c: (i32, i32)) -> bool {
        c.0 >= 0 && c.0 < self.size.0 && c.1 >= 0 && c.1 < self.size.1
    }
    pub fn coord_from_index(&self, index: i32) -> (i32, i32) {
        (index % self.size.0, index / self.size.0)
    }
    pub fn index_from_coord(&self, c: (i32, i32)) -> i32 { c.0 + c.1 * self.size.0 }
    pub fn get_flag(&self, index: usize, flag: u8) -> bool {
        self.data[index][0] & flag != 0
    }
    pub fn set_flag(&mut self, index: usize, flag: u8, value: bool) {
        if value { self.data[index][0] |= flag; }
        else { self.data[index][0] &= !flag; }
    }
}
pub fn convert_colors_to_flags(buffer: &mut ImageBuffer) {
    for color in &mut buffer.data {
        let is_stroke = color[0] > 0;
        let is_seed = color[1] > 0;
        color[0] = (if is_stroke { FLAG_STROKE } else { 0 })
                 | (if is_seed { FLAG_SEED } else { 0 });
        color[1] = 0; color[2] = 0; color[3] = 0;
    }
}
pub fn convert_flags_to_colors(buffer: &mut ImageBuffer) {
    const STROKE: [u8;4] = [255,0,0,255];
    const SEED: [u8;4] = [127,127,0,255];
    const BORDER: [u8;4] = [0,0,255,255];
    const FILL: [u8;4] = [127,255,0,255];
    const DEBUG: [u8;4] = [255,127,0,255];
    for color in &mut buffer.data {
        let flags = color[0];
        let mut out = [0u8; 4];
        for (flag, add) in [(FLAG_DEBUG, DEBUG), (FLAG_FILL, FILL),
                            (FLAG_STROKE, STROKE), (FLAG_BORDER, BORDER),
                            (FLAG_SEED, SEED)] {
            if flags & flag != 0 {
                for i in 0..4 { out[i] = (out[i] as u16 + add[i] as u16).min(255) as u8; }
            }
        }
        *color = out;
    }
}
pub fn mark_borders(buffer: &mut ImageBuffer) {
    let (w, h) = (buffer.width(), buffer.height());
    if w <= 0 || h <= 0 { return; }
    for x in 0..w {
        let top = buffer.index_from_coord((x, 0)) as usize;
        buffer.set_flag(top, FLAG_BORDER, true);
        let bottom = buffer.index_from_coord((x, h - 1)) as usize;
        buffer.set_flag(bottom, FLAG_BORDER, true);
    }
    for y in 1..h - 1 {
        let left = buffer.index_from_coord((0, y)) as usize;
        buffer.set_flag(left, FLAG_BORDER, true);
        let right = buffer.index_from_coord((w - 1, y)) as usize;
        buffer.set_flag(right, FLAG_BORDER, true);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillResult { Success, BorderContact }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillBorderMode { Cancel, Ignore }
/// Flood fill from seed pixels with directional leak filtering: a stroke
/// within `leak_filter_width` vertically blocks horizontal spread and
/// vice versa (gap detection upstream).
pub fn flood_fill(buffer: &mut ImageBuffer, mode: FillBorderMode,
                  leak_filter_width: i32) -> FillResult {
    let (w, h) = (buffer.width(), buffer.height());
    let mut active: Vec<i32> = (0..buffer.data.len() as i32)
        .filter(|&i| buffer.get_flag(i as usize, FLAG_SEED)).collect();
    let mut border_contact = false;
    while let Some(index) = active.pop() {
        let coord = buffer.coord_from_index(index);
        if buffer.get_flag(index as usize, FLAG_BORDER) {
            border_contact = true;
            if mode == FillBorderMode::Cancel { break; }
        }
        if buffer.get_flag(index as usize, FLAG_FILL)
            || buffer.get_flag(index as usize, FLAG_STROKE) { continue; }
        buffer.set_flag(index as usize, FLAG_FILL, true);
        let stroke_at = |buffer: &ImageBuffer, c: (i32, i32)| {
            buffer.is_valid_coord(c)
                && buffer.get_flag(buffer.index_from_coord(c) as usize, FLAG_STROKE)
        };
        let mut boundary_h = false;
        let mut boundary_v = false;
        for i in 1..=leak_filter_width.min(coord.1) {
            boundary_h |= stroke_at(buffer, (coord.0, coord.1 - i));
        }
        for i in 1..=leak_filter_width.min(h - 1 - coord.1) {
            boundary_h |= stroke_at(buffer, (coord.0, coord.1 + i));
        }
        for i in 1..=leak_filter_width.min(coord.0) {
            boundary_v |= stroke_at(buffer, (coord.0 - i, coord.1));
        }
        for i in 1..=leak_filter_width.min(w - 1 - coord.0) {
            boundary_v |= stroke_at(buffer, (coord.0 + i, coord.1));
        }
        if coord.0 > 0 && !boundary_h { active.push(index - 1); }
        if coord.0 < w - 1 && !boundary_h { active.push(index + 1); }
        if coord.1 > 0 && !boundary_v { active.push(index - w); }
        if coord.1 < h - 1 && !boundary_v { active.push(index + w); }
    }
    if border_contact { FillResult::BorderContact } else { FillResult::Success }
}
pub fn invert_fill(buffer: &mut ImageBuffer) {
    for i in 0..buffer.data.len() {
        let filled = buffer.get_flag(i, FLAG_FILL);
        buffer.set_flag(i, FLAG_FILL, !filled);
    }
}
fn morph(buffer: &mut ImageBuffer, iterations: i32, dilate: bool) {
    for _ in 0..iterations.max(0) {
        let mut active = Vec::new();
        for i in 0..buffer.data.len() {
            if buffer.get_flag(i, FLAG_FILL) == dilate { continue; }
            let coord = buffer.coord_from_index(i as i32);
            for offset in OFFSET_BY_DIRECTION {
                let c = (coord.0 + offset.0, coord.1 + offset.1);
                if buffer.is_valid_coord(c)
                    && buffer.get_flag(buffer.index_from_coord(c) as usize, FLAG_FILL)
                        == dilate {
                    active.push(i);
                    break;
                }
            }
        }
        for i in active { buffer.set_flag(i, FLAG_FILL, dilate); }
    }
}
pub fn dilate(buffer: &mut ImageBuffer, iterations: i32) { morph(buffer, iterations, true); }
pub fn erode(buffer: &mut ImageBuffer, iterations: i32) { morph(buffer, iterations, false); }
pub fn wrap_dir_3n(dir: i32) -> i32 {
    dir - 8 * ((dir >= 8) as i32 + (dir >= 16) as i32)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FillBoundary { pub pixels: Vec<i32>, pub offset_indices: Vec<usize> }
/// Moore-neighbourhood boundary tracing (start direction 3 = +x).
pub fn build_fill_boundary(buffer: &ImageBuffer) -> FillBoundary {
    use std::collections::BTreeMap;
    let (w, h) = (buffer.width(), buffer.height());
    let mut starts: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for y in 0..h {
        for x in 0..w - 1 {
            let left = buffer.index_from_coord((x, y));
            let right = buffer.index_from_coord((x + 1, y));
            if !buffer.get_flag(left as usize, FLAG_FILL)
                && buffer.get_flag(right as usize, FLAG_FILL)
                && !buffer.get_flag(right as usize, FLAG_BORDER) {
                starts.insert(right, Vec::new());
            }
        }
    }
    let keys: Vec<i32> = starts.keys().copied().collect();
    for start in keys {
        if !starts.contains_key(&start) { continue; }
        let mut section = vec![start];
        let (mut index, mut direction) = (start, 3i32);
        loop {
            let coord = buffer.coord_from_index(index);
            let mut found = false;
            for i in 0..NUM_DIRECTIONS as i32 {
                let dir = wrap_dir_3n(direction + 5 + i);
                let offset = OFFSET_BY_DIRECTION[dir as usize];
                let c = (coord.0 + offset.0, coord.1 + offset.1);
                if !buffer.is_valid_coord(c) { continue; }
                let neighbor = buffer.index_from_coord(c);
                if buffer.get_flag(neighbor as usize, FLAG_BORDER) { continue; }
                if buffer.get_flag(neighbor as usize, FLAG_FILL) {
                    index = neighbor; direction = dir; found = true; break;
                }
            }
            if !found || index == start { break; }
            if let Some(next) = starts.remove(&index) {
                if !next.is_empty() {
                    section.extend(next);
                    break;
                }
            }
            section.push(index);
            if section.len() > buffer.data.len() { break; }
        }
        if index == start {
            starts.insert(start, section);
        } else {
            starts.remove(&start);
        }
    }
    let mut boundary = FillBoundary::default();
    for section in starts.values() {
        if section.is_empty() { continue; }
        boundary.offset_indices.push(boundary.pixels.len());
        boundary.pixels.extend(section);
    }
    boundary.offset_indices.push(boundary.pixels.len());
    boundary
}
pub fn boundary_to_curves<F: Fn(Vec2) -> Vec3>(boundary: &FillBoundary,
    buffer: &ImageBuffer, project: F) -> (Vec<Vec3>, Vec<usize>) {
    if boundary.pixels.is_empty() { return (Vec::new(), Vec::new()); }
    let positions = boundary.pixels.iter().map(|&p| {
        let c = buffer.coord_from_index(p);
        project(Vec2::new(c.0 as f32, c.1 as f32))
    }).collect();
    (positions, boundary.offset_indices.clone())
}
/// Full pixel pipeline: flags, borders, flood fill, dilate/erode, boundary.
pub fn process_image(buffer: &mut ImageBuffer, invert: bool, dilate_pixels: i32)
    -> Option<FillBoundary> {
    convert_colors_to_flags(buffer);
    mark_borders(buffer);
    if invert {
        flood_fill(buffer, FillBorderMode::Ignore, LEAK_FILTER_WIDTH);
        invert_fill(buffer);
    } else if flood_fill(buffer, FillBorderMode::Cancel, LEAK_FILTER_WIDTH)
        != FillResult::Success {
        return None;
    }
    if dilate_pixels > 0 { dilate(buffer, dilate_pixels); }
    else if dilate_pixels < 0 { erode(buffer, -dilate_pixels); }
    Some(build_fill_boundary(buffer))
}
/// Visible boundary stroke: not hidden material, and (fill guide or
/// stroke material shown) — simplified predicate stand-in.
pub fn is_visible_curve(hidden_material: bool, is_fill_guide: bool,
                        show_stroke: bool) -> bool {
    !hidden_material && (is_fill_guide || show_stroke)
}
pub fn stroke_alpha(material_alpha: f32, opacity: f32,
                    opacity_threshold: Option<f32>) -> f32 {
    match opacity_threshold {
        Some(t) => if material_alpha * opacity > t { 1.0 } else { 0.0 },
        None => material_alpha * opacity,
    }
}
// ---- Delaunay fill helpers ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { Start = 0, End = 1 }
pub const EDGE_CONNECTION_NULL: i32 = 0;
pub const NULL_INDEX: i32 = -1;
pub fn encode_index_and_side(index: i32, side: Side) -> i32 {
    if side == Side::Start { index + 1 } else { -(index + 1) }
}
pub fn decode_index(encoded: i32) -> i32 { encoded.abs() - 1 }
pub fn decode_side(encoded: i32) -> Side {
    if encoded < 0 { Side::End } else { Side::Start }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EdgeCurves { pub edges: Vec<i32>, pub offset_data: Vec<usize>,
                        pub reversed: Vec<bool> }
pub fn get_all_triangle_edges(edges: &[(i32, i32)], tris: &[[i32; 3]])
    -> Vec<[i32; 3]> {
    tris.iter().map(|tri| {
        let mut tri_edges = [NULL_INDEX; 3];
        for j in 0..3 {
            let (a, b) = (tri[j], tri[(j + 1) % 3]);
            for (i, e) in edges.iter().enumerate() {
                if (e.0 == a && e.1 == b) || (e.0 == b && e.1 == a) {
                    tri_edges[j] = i as i32; break;
                }
            }
        }
        tri_edges
    }).collect()
}
pub fn get_all_triangle_adjacency(num_edges: usize, tri_edges: &[[i32; 3]])
    -> Vec<[i32; 3]> {
    let mut edge_to_tris: Vec<Vec<i32>> = vec![Vec::new(); num_edges];
    for (tri, edges) in tri_edges.iter().enumerate() {
        for &e in edges {
            if e >= 0 && (e as usize) < num_edges {
                edge_to_tris[e as usize].push(tri as i32);
            }
        }
    }
    tri_edges.iter().enumerate().map(|(tri, edges)| {
        let mut adj = [NULL_INDEX; 3];
        for (j, &e) in edges.iter().enumerate() {
            if e >= 0 && (e as usize) < num_edges {
                for &other in &edge_to_tris[e as usize] {
                    if other != tri as i32 { adj[j] = other; break; }
                }
            }
        }
        adj
    }).collect()
}
pub fn get_edge_weights(edges: &[(i32, i32)], verts: &[Vec2]) -> Vec<f32> {
    edges.iter().map(|e| {
        match (verts.get(e.0 as usize), verts.get(e.1 as usize)) {
            (Some(a), Some(b)) => a.distance(*b),
            _ => 0.0,
        }
    }).collect()
}
/// Max edge weight reachable per triangle (for gap-factor comparison).
pub fn get_tri_max_weight(tri_edges: &[[i32; 3]], edge_weights: &[f32],
                          is_source_edge: &[bool]) -> Vec<f32> {
    tri_edges.iter().map(|edges| {
        edges.iter().filter(|&&e| e >= 0
            && is_source_edge.get(e as usize).copied().unwrap_or(false))
            .map(|&e| edge_weights.get(e as usize).copied().unwrap_or(0.0))
            .fold(0.0f32, f32::max)
    }).collect()
}
/// Propagate fill weights across triangle adjacency, limited by edge
/// weights (widest-path), seeded from hint triangles.
pub fn propagate_tri_weights(adjacency: &[[i32; 3]], tri_edges: &[[i32; 3]],
    edge_weights: &[f32], hint_tris: &[i32]) -> Vec<f32> {
    let mut weights = vec![0.0f32; adjacency.len()];
    let mut queue: Vec<i32> = Vec::new();
    for &hint in hint_tris {
        if hint >= 0 && (hint as usize) < weights.len() {
            weights[hint as usize] = f32::MAX;
            queue.push(hint);
        }
    }
    while let Some(tri) = queue.pop() {
        for j in 0..3 {
            let next = adjacency[tri as usize][j];
            if next < 0 { continue; }
            let edge = tri_edges[tri as usize][j];
            let edge_w = if edge >= 0 {
                edge_weights.get(edge as usize).copied().unwrap_or(0.0)
            } else { 0.0 };
            let candidate = weights[tri as usize].min(edge_w);
            if candidate > weights[next as usize] {
                weights[next as usize] = candidate;
                queue.push(next);
            }
        }
    }
    weights
}
pub fn tri_is_full(weight: f32, max_weight: f32, gap_factor: f32) -> bool {
    weight >= max_weight * gap_factor
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn flood_inside_box() {
        let mut buf = ImageBuffer::new(9, 9);
        // Stroke rectangle at 2..=6, seed at centre.
        for i in 2..=6 {
            for c in [(i,2),(i,6),(2,i),(6,i)] {
                let idx = buf.index_from_coord(c) as usize;
                buf.data[idx] = [255,0,0,255];
            }
        }
        let seed = buf.index_from_coord((4,4)) as usize;
        buf.data[seed] = [0,255,0,255];
        let boundary = process_image(&mut buf, false, 0).unwrap();
        assert!(buf.get_flag(seed, FLAG_FILL));
        assert!(!boundary.pixels.is_empty());
        assert_eq!(decode_index(encode_index_and_side(3, Side::End)), 3);
        assert_eq!(decode_side(encode_index_and_side(3, Side::End)), Side::End);
    }
    #[test] fn border_contact_cancels() {
        let mut buf = ImageBuffer::new(5, 5);
        let seed = buf.index_from_coord((2,2)) as usize;
        buf.data[seed] = [0,255,0,255];
        assert!(process_image(&mut buf, false, 0).is_none());
    } }
