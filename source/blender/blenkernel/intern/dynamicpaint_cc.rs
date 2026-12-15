//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/dynamicpaint.cc` (commit 7d892b4e):
//! dynamic paint canvas/brush simulation over surface points — painting,
//! dissolve/dry, smudge/spread/shrink/drip effects and wave propagation.
//! Self-contained: mesh/UV/image-sequence surfaces are reduced to point
//! clouds with adjacency; brushes act by proximity to those points.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/dynamicpaint.cc";
pub const ORIGINAL_LINES: u32 = 6344;
pub const STATUS: &str = "written-partial: mesh/UV-surface creation and rasterization, image-sequence file output, particle brushes, BVH/grid-accelerated mesh collision, pointcache bake I/O, modifier/depsgraph evaluation and subframe scene updates omitted (need Mesh/ImBuf/pointcache/DEG); surface/canvas/brush data, adjacency, paint/mix, dissolve/dry, smudge/spread/shrink/drip, wave step, border handling, velocity and frame stepping over point clouds implemented";

pub const GAUSSIAN_FACTORS: [f32; 5] = [0.996849, 0.596145, 0.596145, 0.596145, 0.524141];
pub const GAUSSIAN_TOTAL: f32 = 3.309425;
pub const NEIGH_X: [i32; 8] = [1, 1, 0, -1, -1, -1, 0, 1];
pub const NEIGH_Y: [i32; 8] = [0, 1, 1, 1, 0, -1, -1, -1];
pub const NEIGH_STRAIGHT_X: [i32; 8] = [1, 0, -1, 0, 1, -1, -1, 1];
pub const NEIGH_STRAIGHT_Y: [i32; 8] = [0, 1, 0, -1, 1, 1, -1, -1];
pub const EFF_MOVEMENT_PER_FRAME: f32 = 0.05;
pub const WAVE_TIME_FAC: f32 = 1.0 / 24.0;
pub const MIN_WETNESS: f32 = 0.001;
pub const MAX_WETNESS: f32 = 5.0;
pub const ADJ_ON_MESH_EDGE: i32 = 1 << 0;
pub const ADJ_BORDER_PIXEL: i32 = 1 << 1;

pub type Vec3 = [f32; 3];
fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn len(a: Vec3) -> f32 { dot(a, a).sqrt() }
fn clamp01(v: f32) -> f32 { v.clamp(0.0, 1.0) }

/// `value_dissolve`: linear or logarithmic decay of a wetness/value.
pub fn value_dissolve(value: &mut f32, time: f32, scale: f32, is_log: bool) {
    if time <= 0.0 { return; }
    *value = if is_log {
        *value * MIN_WETNESS.powf(1.0 / (1.2 * time / scale.max(1e-6)))
    } else {
        *value - scale / time
    };
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds2D { pub min: [f32; 2], pub max: [f32; 2] }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds3D { pub min: Vec3, pub max: Vec3, pub valid: bool }
impl Default for Bounds3D {
    fn default() -> Self { Self { min: [f32::MAX; 3], max: [f32::MIN; 3], valid: false } }
}
impl Bounds3D {
    pub fn insert(&mut self, p: Vec3) {
        for a in 0..3 { self.min[a] = self.min[a].min(p[a]); self.max[a] = self.max[a].max(p[a]); }
        self.valid = true;
    }
    pub fn intersects(&self, o: &Bounds3D) -> bool {
        self.valid && o.valid && (0..3).all(|a| self.min[a] <= o.max[a] && o.min[a] <= self.max[a])
    }
    pub fn intersects_dist(&self, o: &Bounds3D, dist: f32) -> bool {
        self.valid && o.valid && (0..3).all(|a| {
            self.min[a] - dist <= o.max[a] && o.min[a] - dist <= self.max[a]
        })
    }
    pub fn contains_point(&self, p: Vec3, radius: f32) -> bool {
        self.valid && (0..3).all(|a| p[a] >= self.min[a] - radius && p[a] <= self.max[a] + radius)
    }
    pub fn dimension(&self) -> f32 {
        if self.valid { (0..3).map(|a| self.max[a] - self.min[a]).fold(0.0, f32::max) } else { 0.0 }
    }
}

/* ---------------- surface data ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceType { #[default] Paint = 0, Displace = 1, Weight = 2, Wave = 3 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceFormat { #[default] Ptex = 0, Vertex = 1, ImageSeq = 2 }

pub const SURFACE_ACTIVE: i32 = 1 << 0;
pub const SURFACE_ANTIALIAS: i32 = 1 << 1;
pub const SURFACE_DISSOLVE: i32 = 1 << 2;
pub const SURFACE_DISSOLVE_LOG: i32 = 1 << 4;
pub const SURFACE_DRY_LOG: i32 = 1 << 5;
pub const SURFACE_WAVE_OPEN_BORDERS: i32 = 1 << 7;
pub const SURFACE_USE_DRYING: i32 = 1 << 9;

/// Per-point paint state (upstream PaintPoint/PaintWavePoint merged).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintPoint {
    pub color: [f32; 4],
    pub wetness: f32,
    pub height: f32,     // wave/displace height
    pub velocity: f32,   // wave vertical velocity
    pub weight: f32,
}
impl Default for PaintPoint {
    fn default() -> Self {
        Self { color: [0.0, 0.0, 0.0, 1.0], wetness: 0.0, height: 0.0,
               velocity: 0.0, weight: 0.0 }
    }
}

/// Adjacency (`PaintAdjData`): neighbour lists plus edge/border flags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AdjData {
    pub neighbors: Vec<Vec<usize>>,
    pub flags: Vec<i32>,
    pub border: Vec<usize>,
}
impl AdjData {
    pub fn point_has_neighbor(&self, index: usize, neighbor: usize) -> bool {
        self.neighbors.get(index).map(|n| n.contains(&neighbor)).unwrap_or(false)
    }
    /// `dynamicPaint_symmetrizeAdjData`: make every link two-way.
    pub fn symmetrize(&mut self, active_points: usize) -> bool {
        let mut changed = false;
        for i in 0..active_points.min(self.neighbors.len()) {
            for k in 0..self.neighbors[i].len() {
                let j = self.neighbors[i][k];
                if j < self.neighbors.len() && !self.neighbors[j].contains(&i) {
                    self.neighbors[j].push(i);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// Build adjacency from triangles (vertex-format surface).
pub fn adjacency_from_triangles(num_points: usize, tris: &[[usize; 3]]) -> AdjData {
    let mut neighbors = vec![Vec::new(); num_points];
    let mut edge_count: HashMap<(usize, usize), usize> = HashMap::new();
    for tri in tris {
        for e in 0..3 {
            let (a, b) = (tri[e], tri[(e + 1) % 3]);
            if a >= num_points || b >= num_points || a == b { continue; }
            if !neighbors[a].contains(&b) { neighbors[a].push(b); }
            if !neighbors[b].contains(&a) { neighbors[b].push(a); }
            *edge_count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    let mut flags = vec![0; num_points];
    let mut border = Vec::new();
    for ((a, b), count) in edge_count {
        if count == 1 {
            for v in [a, b] {
                if flags[v] & ADJ_ON_MESH_EDGE == 0 {
                    flags[v] |= ADJ_ON_MESH_EDGE;
                    border.push(v);
                }
            }
        }
    }
    border.sort_unstable();
    AdjData { neighbors, flags, border }
}

/// Regular-grid adjacency (image-format surface), 8-neighbourhood.
pub fn adjacency_from_grid(width: usize, height: usize) -> AdjData {
    let n = width * height;
    let mut neighbors = vec![Vec::new(); n];
    let mut flags = vec![0; n];
    let mut border = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if x == 0 || y == 0 || x + 1 == width || y + 1 == height {
                flags[i] |= ADJ_BORDER_PIXEL;
                border.push(i);
            }
            for k in 0..8 {
                let (nx, ny) = (x as i32 + NEIGH_X[k], y as i32 + NEIGH_Y[k]);
                if nx >= 0 && ny >= 0 && (nx as usize) < width && (ny as usize) < height {
                    neighbors[i].push(ny as usize * width + nx as usize);
                }
            }
        }
    }
    AdjData { neighbors, flags, border }
}

#[derive(Clone, Debug)]
pub struct Surface {
    pub name: String,
    pub output_name: String,
    pub output_name2: String,
    pub typ: SurfaceType,
    pub format: SurfaceFormat,
    pub flag: i32,
    pub effect_flag: i32,
    pub dissolve_speed: i32,
    pub dry_speed: i32,
    pub wave_damping: f32,
    pub wave_speed: f32,
    pub wave_timescale: f32,
    pub wave_spring: f32,
    pub wave_smoothness: f32,
    pub init_color: [f32; 4],
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub points: Vec<PaintPoint>,
    pub prev_positions: Vec<Vec3>,
    pub velocity: Vec<Vec3>,
    pub adj: AdjData,
    pub bounds: Bounds3D,
    pub frame: i32,
}
impl Default for Surface {
    fn default() -> Self {
        Self { name: String::new(), output_name: String::new(), output_name2: String::new(),
               typ: SurfaceType::Paint, format: SurfaceFormat::Vertex,
               flag: SURFACE_ACTIVE, effect_flag: 0, dissolve_speed: 250, dry_speed: 50,
               wave_damping: 0.05, wave_speed: 1.0, wave_timescale: 1.0,
               wave_spring: 0.2, wave_smoothness: 0.5, init_color: [0.0, 0.0, 0.0, 1.0],
               positions: Vec::new(), normals: Vec::new(), points: Vec::new(),
               prev_positions: Vec::new(), velocity: Vec::new(),
               adj: AdjData::default(), bounds: Bounds3D::default(), frame: 0 }
    }
}
impl Surface {
    pub fn num_points(&self) -> usize {
        match self.format {
            SurfaceFormat::Ptex => 0, // unsupported upstream too
            _ => self.points.len(),
        }
    }
    pub fn is_active(&self) -> bool { self.flag & SURFACE_ACTIVE != 0 }
    /// Allocate point data for `positions` and (re)build bounds.
    pub fn allocate(&mut self, positions: Vec<Vec3>, normals: Vec<Vec3>, adj: AdjData) {
        self.bounds = Bounds3D::default();
        for p in &positions { self.bounds.insert(*p); }
        self.points = vec![PaintPoint { color: self.init_color, ..Default::default() };
                           positions.len()];
        self.prev_positions = positions.clone();
        self.velocity = vec![[0.0; 3]; positions.len()];
        self.positions = positions;
        self.normals = normals;
        self.adj = adj;
    }
    pub fn clear(&mut self) {
        for p in &mut self.points {
            *p = PaintPoint { color: self.init_color, ..Default::default() };
        }
    }
    pub fn reset(&mut self, frame: i32) -> bool {
        self.clear();
        self.frame = frame;
        true
    }
    fn uses_adj_data(&self) -> bool {
        self.effect_flag != 0 || self.typ == SurfaceType::Wave
            || self.flag & SURFACE_USE_DRYING != 0
    }
    /// Per-point velocities from position delta (`brush velocity` core).
    pub fn update_velocity(&mut self, new_positions: &[Vec3]) {
        for i in 0..self.positions.len().min(new_positions.len()) {
            self.velocity[i] = sub(new_positions[i], self.prev_positions[i]);
        }
        self.prev_positions = self.positions.clone();
        self.positions = new_positions.to_vec();
        self.bounds = Bounds3D::default();
        for p in &self.positions { self.bounds.insert(*p); }
    }
    pub fn has_moved(&self, epsilon: f32) -> bool {
        self.positions.iter().zip(&self.prev_positions)
            .any(|(a, b)| len(sub(*a, *b)) > epsilon)
    }
}

/* ---------------- canvas / brush ---------------- */

#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub surfaces: Vec<Surface>,
    pub active_sur: i32,
    pub error: String,
}
impl Canvas {
    pub fn active_surface(&mut self) -> Option<&mut Surface> {
        self.surfaces.get_mut(self.active_sur.max(0) as usize)
    }
    pub fn set_error(&mut self, msg: &str) -> bool {
        self.error = msg.chars().take(255).collect();
        false
    }
}

fn unique_name(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let base: String = base.chars().take(63).collect();
    if !taken(&base) { return base; }
    for i in 1..1000 {
        let cand = format!("{base}.{i:03}");
        if !taken(&cand) { return cand; }
    }
    base
}

/// `dynamicPaint_createNewSurface` + unique naming.
pub fn create_new_surface(canvas: &mut Canvas, basename: &str, typ: SurfaceType) -> usize {
    let name = unique_name(basename, |c| canvas.surfaces.iter().any(|s| s.name == c));
    let mut surface = Surface { name: name.clone(), typ, ..Default::default() };
    surface.output_name = unique_name(&name, |c| {
        canvas.surfaces.iter().any(|s| s.typ == typ && s.format == surface.format
            && (s.output_name == c || s.output_name2 == c))
    });
    canvas.surfaces.push(surface);
    canvas.active_sur = canvas.surfaces.len() as i32 - 1;
    canvas.surfaces.len() - 1
}

pub fn surface_set_unique_name(canvas: &mut Canvas, idx: usize, basename: &str) {
    let name = unique_name(basename, |c| {
        canvas.surfaces.iter().enumerate().any(|(i, s)| i != idx && s.name == c)
    });
    if let Some(s) = canvas.surfaces.get_mut(idx) { s.name = name; }
}

/// `dynamicPaintSurface_updateType`: defaults per surface type.
pub fn surface_update_type(surface: &mut Surface) {
    match surface.typ {
        SurfaceType::Wave => {
            surface.flag |= SURFACE_WAVE_OPEN_BORDERS;
            if surface.wave_speed == 0.0 { surface.wave_speed = 1.0; }
        }
        SurfaceType::Paint => { surface.flag |= SURFACE_USE_DRYING; }
        _ => {}
    }
}

pub const BRUSH_ERASE: i32 = 1 << 3;
pub const BRUSH_NEGATE_VOLUME: i32 = 1 << 7;
pub const BRUSH_DO_SMUDGE: i32 = 1 << 8;
pub const BRUSH_VELOCITY_ALPHA: i32 = 1 << 9;
pub const BRUSH_VELOCITY_COLOR: i32 = 1 << 10;
pub const BRUSH_VELOCITY_DEPTH: i32 = 1 << 11;
pub const BRUSH_USES_VELOCITY: i32 =
    BRUSH_DO_SMUDGE | BRUSH_VELOCITY_ALPHA | BRUSH_VELOCITY_COLOR | BRUSH_VELOCITY_DEPTH;

#[derive(Clone, Debug)]
pub struct Brush {
    pub flag: i32,
    pub paint_color: [f32; 3],
    pub paint_alpha: f32,
    pub paint_distance: f32,
    pub proximity_falloff: i32, // 0 constant, 1 smooth, 2 ramp
    pub wave_type: i32,         // 0 depth, 1 force, 2 reflect, 3 change
    pub wave_factor: f32,
    pub smudge_strength: f32,
    pub center: Vec3,
    pub prev_center: Vec3,
    pub radius: f32,
}
impl Default for Brush {
    fn default() -> Self {
        Self { flag: 0, paint_color: [1.0, 1.0, 1.0], paint_alpha: 1.0,
               paint_distance: 0.2, proximity_falloff: 1, wave_type: 0,
               wave_factor: 1.0, smudge_strength: 0.5,
               center: [0.0; 3], prev_center: [0.0; 3], radius: 1.0 }
    }
}
impl Brush {
    pub fn uses_velocity(&self) -> bool { self.flag & BRUSH_USES_VELOCITY != 0 }
    pub fn velocity(&self) -> Vec3 { sub(self.center, self.prev_center) }
    fn falloff(&self, dist: f32) -> f32 {
        let range = self.paint_distance.max(1e-6);
        if dist >= range { return 0.0; }
        match self.proximity_falloff {
            0 => 1.0,
            2 => { let t = 1.0 - dist / range; t * t * (3.0 - 2.0 * t) }
            _ => 1.0 - dist / range,
        }
    }
}

/* ---------------- painting core ---------------- */

/// `blendColors`/`mixColors`: alpha-weighted colour mixing.
pub fn mix_colors(dst: &mut [f32; 4], src: [f32; 3], alpha: f32) -> f32 {
    let a = clamp01(alpha);
    for i in 0..3 { dst[i] = dst[i] * (1.0 - a) + src[i] * a; }
    dst[3] = dst[3] * (1.0 - a) + a;
    a
}

/// `dynamicPaint_mixWaveHeight` reduced: blend height toward target.
pub fn mix_wave_height(point: &mut PaintPoint, target: f32, factor: f32) {
    point.height += (target - point.height) * clamp01(factor);
}

/// Paint one brush sphere onto the surface (`paintSinglePoint` +
/// mesh-proximity painting reduced to point distance).
/// Returns the number of affected points.
pub fn paint_brush(surface: &mut Surface, brush: &Brush) -> usize {
    if !surface.is_active() { return 0; }
    let brush_bounds = Bounds3D {
        min: [brush.center[0] - brush.radius, brush.center[1] - brush.radius,
              brush.center[2] - brush.radius],
        max: [brush.center[0] + brush.radius, brush.center[1] + brush.radius,
              brush.center[2] + brush.radius],
        valid: true,
    };
    if !surface.bounds.intersects_dist(&brush_bounds, brush.paint_distance) { return 0; }
    let vel = brush.velocity();
    let vel_fac = if brush.flag & BRUSH_VELOCITY_ALPHA != 0 {
        clamp01(len(vel) * 10.0)
    } else { 1.0 };
    let mut affected = 0;
    for i in 0..surface.points.len() {
        let dist = len(sub(surface.positions[i], brush.center));
        let reach = brush.radius + brush.paint_distance;
        if dist > reach { continue; }
        let prox = brush.falloff((dist - brush.radius).max(0.0));
        if prox <= 0.0 { continue; }
        let alpha = clamp01(brush.paint_alpha * prox * vel_fac);
        let point = &mut surface.points[i];
        match surface.typ {
            SurfaceType::Paint => {
                if brush.flag & BRUSH_ERASE != 0 {
                    point.wetness = (point.wetness - alpha).max(0.0);
                    point.color[3] = (point.color[3] - alpha).max(0.0);
                } else {
                    mix_colors(&mut point.color, brush.paint_color, alpha);
                    point.wetness = (point.wetness + alpha).min(MAX_WETNESS);
                }
            }
            SurfaceType::Weight => {
                point.weight = clamp01(point.weight + alpha
                    * if brush.flag & BRUSH_ERASE != 0 { -1.0 } else { 1.0 });
            }
            SurfaceType::Displace => {
                let sign = if brush.flag & BRUSH_NEGATE_VOLUME != 0 { -1.0 } else { 1.0 };
                point.height += sign * alpha * brush.wave_factor;
            }
            SurfaceType::Wave => {
                let depth = (brush.radius - dist).max(0.0);
                match brush.wave_type {
                    1 => point.velocity += brush.wave_factor * alpha,
                    2 => { point.height = 0.0; point.velocity = 0.0; }
                    _ => mix_wave_height(point, -depth * brush.wave_factor, alpha),
                }
                point.wetness = (point.wetness + alpha).min(MAX_WETNESS);
            }
        }
        affected += 1;
    }
    affected
}

/* ---------------- effects / dissolve / wave ---------------- */

pub const EFFECT_SPREAD: i32 = 1 << 0;
pub const EFFECT_DRIP: i32 = 1 << 1;
pub const EFFECT_SHRINK: i32 = 1 << 2;

/// Neighbour-averaged copy of colours/wetness for effect steps.
fn neighbour_average(surface: &Surface) -> Vec<([f32; 4], f32)> {
    surface.points.iter().enumerate().map(|(i, p)| {
        let neigh = surface.adj.neighbors.get(i).cloned().unwrap_or_default();
        if neigh.is_empty() { return (p.color, p.wetness); }
        let mut color = [0.0f32; 4];
        let mut wet = 0.0;
        for &j in &neigh {
            for a in 0..4 { color[a] += surface.points[j].color[a]; }
            wet += surface.points[j].wetness;
        }
        let n = neigh.len() as f32;
        for a in 0..4 { color[a] /= n; }
        (color, wet / n)
    }).collect()
}

/// Spread: wet paint bleeds into neighbours.
pub fn effect_spread(surface: &mut Surface, strength: f32) {
    let avg = neighbour_average(surface);
    for (i, p) in surface.points.iter_mut().enumerate() {
        if avg[i].1 > p.wetness {
            let t = clamp01(strength * (avg[i].1 - p.wetness));
            mix_colors(&mut p.color, [avg[i].0[0], avg[i].0[1], avg[i].0[2]], t);
            p.wetness = (p.wetness + t * avg[i].1).min(MAX_WETNESS);
        }
    }
}
/// Shrink: wetness retreats toward local maxima.
pub fn effect_shrink(surface: &mut Surface, strength: f32) {
    let avg = neighbour_average(surface);
    for (i, p) in surface.points.iter_mut().enumerate() {
        if avg[i].1 < p.wetness {
            p.wetness = (p.wetness - strength * (p.wetness - avg[i].1)).max(0.0);
        }
    }
}
/// Drip: wetness/colour move along gravity-projected adjacency.
pub fn effect_drip(surface: &mut Surface, gravity: Vec3, strength: f32) {
    let g_len = len(gravity).max(1e-6);
    let g = [gravity[0] / g_len, gravity[1] / g_len, gravity[2] / g_len];
    let mut delta = vec![0.0f32; surface.points.len()];
    let mut color_delta = vec![[0.0f32; 3]; surface.points.len()];
    for i in 0..surface.points.len() {
        if surface.points[i].wetness <= MIN_WETNESS { continue; }
        // Steepest downhill neighbour.
        let mut best: Option<(usize, f32)> = None;
        for &j in surface.adj.neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]) {
            let dir = sub(surface.positions[j], surface.positions[i]);
            let d = len(dir);
            if d < 1e-8 { continue; }
            let slope = dot(dir, g) / d;
            if slope > 0.0 && best.map(|(_, s)| slope > s).unwrap_or(true) {
                best = Some((j, slope));
            }
        }
        if let Some((j, slope)) = best {
            let amount = surface.points[i].wetness * clamp01(strength * slope)
                * EFF_MOVEMENT_PER_FRAME * 20.0;
            delta[i] -= amount;
            delta[j] += amount;
            for a in 0..3 { color_delta[j][a] += surface.points[i].color[a] * amount; }
        }
    }
    for i in 0..surface.points.len() {
        surface.points[i].wetness = (surface.points[i].wetness + delta[i]).clamp(0.0, MAX_WETNESS);
        if delta[i] > 0.0 {
            let t = clamp01(delta[i]);
            mix_colors(&mut surface.points[i].color,
                       [color_delta[i][0] / delta[i].max(1e-6),
                        color_delta[i][1] / delta[i].max(1e-6),
                        color_delta[i][2] / delta[i].max(1e-6)], t);
        }
    }
}
/// Smudge: drag colour along brush velocity through adjacency.
pub fn do_smudge(surface: &mut Surface, brush: &Brush) {
    let vel = brush.velocity();
    if len(vel) < 1e-8 { return; }
    let snapshot: Vec<[f32; 4]> = surface.points.iter().map(|p| p.color).collect();
    for i in 0..surface.points.len() {
        if len(sub(surface.positions[i], brush.center)) > brush.radius { continue; }
        // Source neighbour most opposite the motion direction.
        let mut best: Option<(usize, f32)> = None;
        for &j in surface.adj.neighbors.get(i).map(|v| v.as_slice()).unwrap_or(&[]) {
            let dir = sub(surface.positions[j], surface.positions[i]);
            let score = -dot(dir, vel);
            if best.map(|(_, s)| score > s).unwrap_or(true) { best = Some((j, score)); }
        }
        if let Some((j, _)) = best {
            let src = snapshot[j];
            mix_colors(&mut surface.points[i].color, [src[0], src[1], src[2]],
                       brush.smudge_strength);
            surface.points[i].wetness = surface.points[i].wetness.max(MIN_WETNESS * 10.0);
        }
    }
}

/// Dissolve + drying step (`surface_pre_step` core).
pub fn dissolve_dry_step(surface: &mut Surface, timescale: f32) {
    let needs = surface.flag & (SURFACE_DISSOLVE | SURFACE_USE_DRYING) != 0
        || surface.typ == SurfaceType::Paint;
    if !needs { return; }
    for p in &mut surface.points {
        if surface.flag & SURFACE_DISSOLVE != 0 && surface.dissolve_speed > 0 {
            let mut a = p.color[3];
            value_dissolve(&mut a, surface.dissolve_speed as f32 / timescale.max(1e-6),
                           1.0, surface.flag & SURFACE_DISSOLVE_LOG != 0);
            p.color[3] = a.max(0.0);
        }
        if surface.flag & SURFACE_USE_DRYING != 0 && surface.dry_speed > 0 {
            value_dissolve(&mut p.wetness, surface.dry_speed as f32 / timescale.max(1e-6),
                           1.0, surface.flag & SURFACE_DRY_LOG != 0);
            if p.wetness < MIN_WETNESS { p.wetness = 0.0; }
        }
    }
}

/// Border step: closed borders absorb waves/paint at edge points.
pub fn border_step(surface: &mut Surface) {
    if surface.flag & SURFACE_WAVE_OPEN_BORDERS != 0 { return; }
    for &i in &surface.adj.border.clone() {
        if let Some(p) = surface.points.get_mut(i) {
            p.height = 0.0;
            p.velocity = 0.0;
        }
    }
}

/// Wave propagation (`dynamicPaint_doWaveStep`): spring toward neighbour
/// average height with damping, then integrate.
pub fn wave_step(surface: &mut Surface, timescale: f32) {
    let heights: Vec<f32> = surface.points.iter().map(|p| p.height).collect();
    let dt = WAVE_TIME_FAC * timescale * surface.wave_timescale;
    for i in 0..surface.points.len() {
        let neigh = surface.adj.neighbors.get(i).cloned().unwrap_or_default();
        let avg = if neigh.is_empty() { heights[i] } else {
            neigh.iter().map(|&j| heights[j]).sum::<f32>() / neigh.len() as f32
        };
        let p = &mut surface.points[i];
        let force = (avg - p.height) * surface.wave_spring * surface.wave_speed
            - p.height * surface.wave_smoothness * 0.1;
        p.velocity += force * dt * 24.0;
        p.velocity *= (1.0 - surface.wave_damping).clamp(0.0, 1.0);
        p.height += p.velocity * dt * 24.0;
    }
    border_step(surface);
}

/// One simulation step (`dynamicPaint_doStep` reduced): paint, effects,
/// dissolve/dry, wave.
pub fn do_step(surface: &mut Surface, brushes: &[Brush], gravity: Vec3,
               timescale: f32) -> bool {
    if !surface.is_active() || surface.points.is_empty() { return false; }
    for brush in brushes {
        paint_brush(surface, brush);
        if brush.flag & BRUSH_DO_SMUDGE != 0 && surface.uses_adj_data() {
            do_smudge(surface, brush);
        }
    }
    if surface.effect_flag & EFFECT_SPREAD != 0 { effect_spread(surface, 0.5); }
    if surface.effect_flag & EFFECT_SHRINK != 0 { effect_shrink(surface, 0.5); }
    if surface.effect_flag & EFFECT_DRIP != 0 { effect_drip(surface, gravity, 0.5); }
    dissolve_dry_step(surface, timescale);
    if surface.typ == SurfaceType::Wave { wave_step(surface, timescale); }
    surface.frame += 1;
    true
}

/// `dynamicPaint_calculateFrame`: step from current frame to `frame`,
/// resetting when scrubbing backwards.
pub fn calculate_frame(surface: &mut Surface, frame: i32, brushes: &[Brush],
                       gravity: Vec3) -> i32 {
    if frame < surface.frame { surface.reset(frame); return frame; }
    while surface.frame < frame {
        if !do_step(surface, brushes, gravity, 1.0) { break; }
    }
    surface.frame
}

/// Output image buffer (`dynamicPaint_outputSurfaceImage` reduced to a
/// grid surface): RGBA bytes, wetmap/displace/wave in the red channel.
pub fn output_surface_image(surface: &Surface) -> Vec<u8> {
    let mut out = Vec::with_capacity(surface.points.len() * 4);
    for p in &surface.points {
        let px = match surface.typ {
            SurfaceType::Paint => p.color,
            SurfaceType::Weight => [p.weight, p.weight, p.weight, 1.0],
            SurfaceType::Displace | SurfaceType::Wave => {
                let v = clamp01(0.5 + p.height);
                [v, v, v, 1.0]
            }
        };
        for a in 0..4 { out.push((clamp01(px[a]) * 255.0).round() as u8); }
    }
    out
}

/// Displaced positions for modifier apply (`applySurfaceDisplace`).
pub fn apply_surface_displace(surface: &Surface) -> Vec<Vec3> {
    surface.positions.iter().enumerate().map(|(i, p)| {
        let n = surface.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
        let h = surface.points.get(i).map(|pt| pt.height).unwrap_or(0.0);
        [p[0] + n[0] * h, p[1] + n[1] * h, p[2] + n[2] * h]
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid_surface(typ: SurfaceType) -> Surface {
        let mut s = Surface { typ, ..Default::default() };
        let mut pos = Vec::new();
        for y in 0..5 { for x in 0..5 { pos.push([x as f32 * 0.25, y as f32 * 0.25, 0.0]); } }
        let adj = adjacency_from_grid(5, 5);
        s.allocate(pos, vec![[0.0, 0.0, 1.0]; 25], adj);
        s
    }
    #[test]
    fn paint_and_dissolve() {
        let mut s = grid_surface(SurfaceType::Paint);
        let brush = Brush { center: [0.5, 0.5, 0.0], radius: 0.3,
                            paint_color: [1.0, 0.0, 0.0], ..Default::default() };
        assert!(paint_brush(&mut s, &brush) > 0);
        assert!(s.points[12].color[0] > 0.5);
        assert!(s.points[12].wetness > 0.0);
        s.flag |= SURFACE_DISSOLVE;
        s.dissolve_speed = 2;
        let before = s.points[12].color[3];
        dissolve_dry_step(&mut s, 1.0);
        assert!(s.points[12].color[3] < before);
    }
    #[test]
    fn wave_propagates_and_canvas_names() {
        let mut s = grid_surface(SurfaceType::Wave);
        s.points[12].height = 1.0;
        wave_step(&mut s, 1.0);
        assert!(s.points[11].height != 0.0 || s.points[12].height != 1.0);
        let mut canvas = Canvas::default();
        create_new_surface(&mut canvas, "Canvas", SurfaceType::Paint);
        create_new_surface(&mut canvas, "Canvas", SurfaceType::Paint);
        assert_ne!(canvas.surfaces[0].name, canvas.surfaces[1].name);
        assert!(canvas.active_surface().is_some());
        let adj = adjacency_from_triangles(4, &[[0, 1, 2], [0, 2, 3]]);
        assert!(adj.point_has_neighbor(0, 2));
        assert!(!adj.border.is_empty());
    }
}
