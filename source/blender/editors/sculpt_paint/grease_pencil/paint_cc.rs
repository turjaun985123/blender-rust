//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/paint.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/paint.cc";
pub const ORIGINAL_LINES: u32 = 1839;
pub const STATUS: &str = "written-partial: drawing placement/projection, attribute system and curve fitting internals are stand-ins; stroke building and post-processing logic implemented";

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

pub const CORNER_MIN_RADIUS_PX: f32 = 5.0;
pub const CORNER_MAX_RADIUS_PX: f32 = 30.0;
pub const CORNER_ANGLE_THRESHOLD: f32 = 0.6;
pub const MAX_ERROR_THRESHOLD_PX: f32 = 5.0;
pub const CONVERGING_THRESHOLD_PX: f32 = 0.1;
pub const SMOOTHING_RATE_FACTOR: f32 = 0.3;
pub const POINT_OVERRIDE_THRESHOLD_PX: f32 = 2.0;
pub const MAX_POINTS_PER_PIXEL: i32 = 4;
pub const MIN_ACTIVE_SMOOTHING_POINTS: usize = 8;
pub const TRIM_EPSILON: f32 = 1e-5;
pub const FILL_GUIDE_BRUSH_NAME: &str = "Draw Fill Guides";
pub const ATTR_IS_FILL_GUIDE: &str = ".is_fill_guide";
pub fn brush_radius_to_pixel_radius(lock_size: bool, unprojected_radius: f32,
                                    pixel_size: f32, brush_radius_px: f32) -> f32 {
    if lock_size && pixel_size > 0.0 { unprojected_radius / pixel_size }
    else { brush_radius_px }
}
pub fn linear_interpolation<T: Copy>(a: T, b: T, dst: &mut [T],
                                     mix: &dyn Fn(f32, T, T) -> T) {
    if dst.is_empty() { return; }
    let step = 1.0 / dst.len() as f32;
    for (i, slot) in dst.iter_mut().enumerate() {
        *slot = mix((i + 1) as f32 * step, a, b);
    }
}
pub fn arithmetic_mean(values: &[Vec2]) -> Vec2 {
    if values.is_empty() { return Vec2::default(); }
    values.iter().fold(Vec2::default(), |acc, v| acc.add(*v))
        .scale(1.0 / values.len() as f32)
}
/// Sample cubic bezier segments; positions are [handle, point, handle]*
/// triples. Each segment yields `resolution` points.
pub fn sample_curve_2d(positions: &[Vec2], resolution: usize) -> Vec<Vec2> {
    let num_handles = positions.len() / 3;
    if num_handles == 0 || resolution == 0 { return Vec::new(); }
    if num_handles == 1 { return vec![positions[1]; resolution]; }
    let mut points = Vec::with_capacity((num_handles - 1) * resolution);
    for segment in 0..num_handles - 1 {
        let base = segment * 3;
        let (p0, p1, p2, p3) = (positions[base + 1], positions[base + 2],
                                positions[base + 3], positions[base + 4]);
        for i in 0..resolution {
            let t = i as f32 / resolution as f32;
            let u = 1.0 - t;
            points.push(p0.scale(u*u*u).add(p1.scale(3.0*u*u*t))
                .add(p2.scale(3.0*u*t*t)).add(p3.scale(t*t*t)));
        }
    }
    points
}
fn accumulated_lengths(points: &[Vec2]) -> Vec<f32> {
    let mut out = Vec::with_capacity(points.len().saturating_sub(1));
    let mut sum = 0.0;
    for w in points.windows(2) { sum += w[0].distance(w[1]); out.push(sum); }
    out
}
/// Morph src onto target keeping src spacing (last point = src last).
pub fn morph_points_to_curve(src: &[Vec2], target: &[Vec2], dst: &mut [Vec2]) {
    if src.is_empty() || target.is_empty() || dst.len() != src.len() { return; }
    let src_lengths = accumulated_lengths(src);
    let target_lengths = accumulated_lengths(target);
    for (i, slot) in dst.iter_mut().enumerate() {
        if i == 0 { *slot = target[0]; continue; }
        if i == src.len() - 1 { *slot = src[src.len() - 1]; continue; }
        let want = src_lengths[i - 1];
        let seg = target_lengths.iter().position(|&l| want <= l)
            .unwrap_or(target_lengths.len().saturating_sub(1));
        let l0 = if seg == 0 { 0.0 } else { target_lengths[seg - 1] };
        let l1 = target_lengths[seg];
        let f = if l1 > l0 { (want - l0) / (l1 - l0) } else { 0.0 };
        *slot = target[seg].add(target[seg + 1].sub(target[seg]).scale(f.clamp(0.0, 1.0)));
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FillGuideBrush {
    pub name: &'static str, pub size: i32, pub color: [f32; 3],
    pub vertex_factor: f32, pub active_smooth: f32, pub hardness: f32,
    pub spacing: i32, pub simplify_px: f32,
    pub use_pressure: bool, pub use_strength_pressure: bool,
    pub vertex_color_mode: bool, pub use_stroke: bool,
}
pub fn create_fill_guide_brush() -> FillGuideBrush {
    FillGuideBrush { name: FILL_GUIDE_BRUSH_NAME, size: 2,
        color: [0.0, 1.0, 1.0], vertex_factor: 1.0, active_smooth: 0.35,
        hardness: 1.0, spacing: 100, simplify_px: 0.4,
        use_pressure: false, use_strength_pressure: false,
        vertex_color_mode: true, use_stroke: true }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeSnapMode { AllPoints, EndPoints, FirstPoint }
pub fn get_snap_mode(align_endpoints: bool, align_first: bool) -> StrokeSnapMode {
    if align_endpoints { StrokeSnapMode::EndPoints }
    else if align_first { StrokeSnapMode::FirstPoint }
    else { StrokeSnapMode::AllPoints }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stroke {
    pub positions: Vec<Vec3>, pub radii: Vec<f32>, pub opacities: Vec<f32>,
    pub rotations: Vec<f32>, pub vertex_colors: Vec<Color4>,
    pub screen_coords: Vec<Vec2>, pub cyclic: bool,
}
#[derive(Clone, Debug)]
pub struct PaintSettings {
    pub spacing_percent: f32, pub active_smooth: f32, pub draw_jitter: f32,
    pub draw_angle: f32, pub draw_angle_factor: f32, pub aspect_ratio: [f32; 2],
    pub draw_subdivide: i32, pub simplify_px: f32,
    pub draw_smoothfac: f32, pub draw_smoothlvl: i32,
    pub trim_stroke: bool, pub outline_stroke: bool, pub outline_fac: f32,
    pub group_settings: bool, pub use_fill: bool,
}
impl Default for PaintSettings {
    fn default() -> Self { Self { spacing_percent: 10.0, active_smooth: 0.0,
        draw_jitter: 0.0, draw_angle: 0.0, draw_angle_factor: 0.0,
        aspect_ratio: [1.0, 1.0], draw_subdivide: 0, simplify_px: 0.0,
        draw_smoothfac: 0.0, draw_smoothlvl: 0, trim_stroke: false,
        outline_stroke: false, outline_fac: 1.0, group_settings: true,
        use_fill: false } }
}
impl PaintSettings {
    pub fn aspect(&self) -> f32 {
        self.aspect_ratio[0] / self.aspect_ratio[1].max(1e-8)
    }
    /// Points to add for a movement: spacing from brush radius, capped
    /// at MAX_POINTS_PER_PIXEL per pixel travelled.
    pub fn points_for_distance(&self, distance_px: f32, brush_radius_px: f32) -> usize {
        let max_spacing = (self.spacing_percent / 100.0) * brush_radius_px * 2.0;
        if max_spacing <= 0.0 { return 1; }
        let by_spacing = (distance_px / max_spacing).floor() as i32;
        let cap = (distance_px * MAX_POINTS_PER_PIXEL as f32).ceil() as i32;
        by_spacing.clamp(1, cap.max(1)) as usize
    }
}
#[derive(Clone, Debug, Default)]
pub struct PaintOperation {
    pub stroke: Stroke,
    pub fill_opacity_sum: f32, pub fill_opacity_count: i32,
    pub smoothed_pen_direction: Vec2,
    pub accum_distance: f32,
    pub do_fill_guides: bool,
    pub last_placement_depth: Option<f32>,
    pub rng_state: u64,
}
impl PaintOperation {
    pub fn new(do_fill_guides: bool) -> Self {
        Self { do_fill_guides, rng_state: 0x2545F4914F6CDD1D, ..Self::default() }
    }
    fn next_rand(&mut self) -> f32 {
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 7;
        self.rng_state ^= self.rng_state << 17;
        (self.rng_state >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn on_stroke_begin(&mut self, screen: Vec2, position: Vec3,
                           radius: f32, opacity: f32, color: Color4) {
        self.stroke = Stroke::default();
        self.smoothed_pen_direction = Vec2::default();
        self.accum_distance = 0.0;
        self.push_point(screen, position, radius, opacity, color);
    }
    fn push_point(&mut self, screen: Vec2, position: Vec3, radius: f32,
                  opacity: f32, color: Color4) {
        self.stroke.screen_coords.push(screen);
        self.stroke.positions.push(position);
        self.stroke.radii.push(radius.max(0.0));
        self.stroke.opacities.push(opacity.clamp(0.0, 1.0));
        self.stroke.rotations.push(0.0);
        self.stroke.vertex_colors.push(color);
    }
    /// Extend stroke; tiny movements override the last point taking max
    /// radius/opacity, larger ones add interpolated points.
    #[allow(clippy::too_many_arguments)]
    pub fn on_stroke_extended(&mut self, settings: &PaintSettings,
        screen: Vec2, position: Vec3, radius: f32, opacity: f32,
        color: Color4, brush_radius_px: f32) -> usize {
        let Some(&prev_screen) = self.stroke.screen_coords.last() else {
            self.on_stroke_begin(screen, position, radius, opacity, color);
            return 1;
        };
        let distance_px = screen.distance(prev_screen);
        self.accum_distance += distance_px;
        // Smoothed pen direction.
        if distance_px > 0.0 {
            let dir = screen.sub(prev_screen).scale(1.0 / distance_px);
            self.smoothed_pen_direction = self.smoothed_pen_direction
                .add(dir.sub(self.smoothed_pen_direction).scale(SMOOTHING_RATE_FACTOR));
        }
        // Angle-based radius factor.
        let angle_vec = Vec2::new(settings.draw_angle.cos(), settings.draw_angle.sin());
        let dir_len = self.smoothed_pen_direction.length();
        let angle_factor = if dir_len > 0.0 {
            angle_vec.dot(self.smoothed_pen_direction.scale(1.0 / dir_len)).abs()
        } else { 1.0 };
        let radius_factor = 1.0 + (angle_factor - 1.0) * settings.draw_angle_factor;
        let radius = radius * radius_factor;
        if distance_px < POINT_OVERRIDE_THRESHOLD_PX {
            let last = self.stroke.radii.len() - 1;
            self.stroke.radii[last] = self.stroke.radii[last].max(radius);
            self.stroke.opacities[last] = self.stroke.opacities[last].max(opacity);
            return 0;
        }
        let count = settings.points_for_distance(distance_px, brush_radius_px);
        let prev_position = *self.stroke.positions.last().unwrap();
        let jitter = settings.draw_jitter;
        for i in 1..=count {
            let f = i as f32 / count as f32;
            let mut pos = prev_position.add(position.sub(prev_position).scale(f));
            if jitter > 0.0 {
                let rand = self.next_rand() * 2.0 - 1.0;
                pos.x += rand * jitter;
            }
            let scr = prev_screen.add(screen.sub(prev_screen).scale(f));
            self.push_point(scr, pos, radius, opacity, color);
        }
        count
    }
    pub fn interpolate_stroke_depth(&mut self, from_depth: f32, to_depth: f32,
                                    start_point: usize) {
        let n = self.stroke.positions.len();
        if start_point >= n { return; }
        let active = n - start_point;
        let step = 1.0 / (active.saturating_sub(1)).max(1) as f32;
        for i in 0..active {
            self.stroke.positions[start_point + i].z =
                from_depth + (to_depth - from_depth) * i as f32 * step;
        }
        self.last_placement_depth = Some(to_depth);
    }
    pub fn average_fill_opacity(&self) -> Option<f32> {
        if self.fill_opacity_count > 0 {
            Some(self.fill_opacity_sum / self.fill_opacity_count as f32)
        } else { None }
    }
    /// Post-processing on stroke done, in upstream order. Returns actions.
    pub fn on_stroke_done(&mut self, settings: &PaintSettings, on_back: bool,
                          create_weights: bool) -> Vec<&'static str> {
        let mut actions = Vec::new();
        trim_end_points(&mut self.stroke, TRIM_EPSILON);
        actions.push("trim_end_points");
        if settings.group_settings {
            if settings.draw_subdivide > 0 && settings.simplify_px == 0.0 {
                subdivide_stroke(&mut self.stroke, settings.draw_subdivide);
                actions.push("subdivide");
            }
            if settings.draw_smoothfac > 0.0 && settings.draw_smoothlvl > 0 {
                smooth_stroke(&mut self.stroke, settings.draw_smoothfac,
                              settings.draw_smoothlvl);
                actions.push("smooth");
            }
            if settings.simplify_px > 0.0 {
                simplify_stroke(&mut self.stroke, settings.simplify_px);
                actions.push("simplify");
            }
            if settings.trim_stroke { actions.push("trim_stroke_ends"); }
            if create_weights { actions.push("process_stroke_weights"); }
            if settings.outline_stroke { actions.push("outline"); }
        }
        actions.push("deselect");
        if on_back { actions.push("on_back"); }
        actions
    }
}
/// Remove end points whose radius is below epsilon (keep at least 1).
pub fn trim_end_points(stroke: &mut Stroke, epsilon: f32) -> usize {
    let mut removed = 0;
    while stroke.radii.len() > 1 && *stroke.radii.last().unwrap() < epsilon {
        stroke.positions.pop(); stroke.radii.pop(); stroke.opacities.pop();
        stroke.rotations.pop(); stroke.vertex_colors.pop();
        stroke.screen_coords.pop();
        removed += 1;
    }
    removed
}
pub fn subdivide_stroke(stroke: &mut Stroke, cuts: i32) {
    if cuts <= 0 || stroke.positions.len() < 2 { return; }
    let mut out = Stroke::default();
    for i in 0..stroke.positions.len() {
        out.positions.push(stroke.positions[i]);
        out.radii.push(stroke.radii[i]);
        out.opacities.push(stroke.opacities[i]);
        out.rotations.push(stroke.rotations[i]);
        out.vertex_colors.push(stroke.vertex_colors[i]);
        out.screen_coords.push(stroke.screen_coords[i]);
        if i + 1 < stroke.positions.len() {
            for c in 1..=cuts {
                let f = c as f32 / (cuts + 1) as f32;
                out.positions.push(stroke.positions[i]
                    .add(stroke.positions[i+1].sub(stroke.positions[i]).scale(f)));
                out.radii.push(stroke.radii[i]
                    + (stroke.radii[i+1] - stroke.radii[i]) * f);
                out.opacities.push(stroke.opacities[i]
                    + (stroke.opacities[i+1] - stroke.opacities[i]) * f);
                out.rotations.push(stroke.rotations[i]);
                out.vertex_colors.push(stroke.vertex_colors[i]);
                out.screen_coords.push(stroke.screen_coords[i]
                    .add(stroke.screen_coords[i+1].sub(stroke.screen_coords[i]).scale(f)));
            }
        }
    }
    *stroke = out;
}
pub fn smooth_stroke(stroke: &mut Stroke, factor: f32, levels: i32) {
    for _ in 0..levels.max(0) {
        let src = stroke.positions.clone();
        for i in 1..src.len().saturating_sub(1) {
            let avg = src[i-1].add(src[i+1]).scale(0.5);
            stroke.positions[i] = src[i].add(avg.sub(src[i]).scale(factor.clamp(0.0, 1.0)));
        }
    }
}
/// Drop points closer (screen space) than simplify_px to the last kept.
pub fn simplify_stroke(stroke: &mut Stroke, simplify_px: f32) {
    if stroke.positions.len() < 3 { return; }
    let mut keep = vec![true; stroke.positions.len()];
    let mut last_kept = 0usize;
    for i in 1..stroke.positions.len() - 1 {
        if stroke.screen_coords[i].distance(stroke.screen_coords[last_kept])
            < simplify_px {
            keep[i] = false;
        } else {
            last_kept = i;
        }
    }
    let mut out = Stroke::default();
    for i in 0..stroke.positions.len() {
        if keep[i] {
            out.positions.push(stroke.positions[i]);
            out.radii.push(stroke.radii[i]);
            out.opacities.push(stroke.opacities[i]);
            out.rotations.push(stroke.rotations[i]);
            out.vertex_colors.push(stroke.vertex_colors[i]);
            out.screen_coords.push(stroke.screen_coords[i]);
        }
    }
    *stroke = out;
}
pub fn new_paint_operation(do_fill_guides: bool) -> PaintOperation {
    PaintOperation::new(do_fill_guides)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn stroke_building() {
        let settings = PaintSettings::default();
        let mut op = new_paint_operation(false);
        op.on_stroke_begin(Vec2::default(), Vec3::default(), 0.01, 1.0,
                           Color4::new(0.0,0.0,0.0,1.0));
        // Tiny move overrides.
        assert_eq!(op.on_stroke_extended(&settings, Vec2::new(1.0,0.0),
            Vec3::default(), 0.02, 1.0, Color4::default(), 25.0), 0);
        assert_eq!(op.stroke.radii[0], 0.02);
        let added = op.on_stroke_extended(&settings, Vec2::new(101.0,0.0),
            Vec3::new(1.0,0.0,0.0), 0.01, 1.0, Color4::default(), 25.0);
        assert!(added > 0);
        let brush = create_fill_guide_brush();
        assert_eq!(brush.size, 2); assert_eq!(brush.color, [0.0,1.0,1.0]);
        assert_eq!(get_snap_mode(true, true), StrokeSnapMode::EndPoints);
        let actions = op.on_stroke_done(&settings, false, false);
        assert_eq!(actions[0], "trim_end_points");
    } }
