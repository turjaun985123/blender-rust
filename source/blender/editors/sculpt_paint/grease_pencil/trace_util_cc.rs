//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/trace_util.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/trace_util.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written-partial: potrace tracing itself is a stand-in (boundary extraction); bitmap/curve conversion implemented";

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

pub const BM_WORDBITS: usize = 64;
pub const BM_HIBIT: u64 = 1u64 << 63;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum TurnPolicy { Foreground=0, Background=1, Left=2, Right=3,
                      Minority=4, Majority=5, Random=6 }
/// Potrace turn-policy constants (potracelib values).
pub fn to_potrace(policy: TurnPolicy) -> i32 {
    match policy {
        TurnPolicy::Foreground => 0, // POTRACE_TURNPOLICY_BLACK
        TurnPolicy::Background => 1, // WHITE
        TurnPolicy::Left => 2,
        TurnPolicy::Right => 3,
        TurnPolicy::Minority => 4,
        TurnPolicy::Majority => 5,
        TurnPolicy::Random => 6,
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraceParams { pub size_threshold: i32, pub turn_policy: TurnPolicy,
    pub alpha_max: f32, pub optimize_curves: bool, pub optimize_tolerance: f32 }
impl Default for TraceParams {
    fn default() -> Self { Self { size_threshold: 2, turn_policy: TurnPolicy::Minority,
        alpha_max: 1.0, optimize_curves: true, optimize_tolerance: 0.2 } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bitmap { pub w: i32, pub h: i32, pub dy: i32, pub map: Vec<u64> }
impl Bitmap {
    pub fn get(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return false; }
        self.map[(y * self.dy + x / 64) as usize]
            & (BM_HIBIT >> (x as usize & 63)) != 0
    }
    pub fn set(&mut self, x: i32, y: i32, v: bool) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { return; }
        let idx = (y * self.dy + x / 64) as usize;
        let mask = BM_HIBIT >> (x as usize & 63);
        if v { self.map[idx] |= mask; } else { self.map[idx] &= !mask; }
    }
}
pub fn create_bitmap(size: (i32, i32)) -> Option<Bitmap> {
    if size.0 <= 0 || size.1 <= 0 { return None; }
    let dy = (size.0 + 63) / 64;
    Some(Bitmap { w: size.0, h: size.1, dy, map: vec![0; (dy * size.1) as usize] })
}
pub fn bitmap_to_image(bm: &Bitmap) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for y in 0..bm.h { for x in 0..bm.w {
        out.push(if bm.get(x, y) { [0,0,0,255] } else { [255,255,255,255] });
    } }
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentTag { Corner, CurveTo }
#[derive(Clone, Debug, PartialEq)]
pub struct PathSegment { pub tag: SegmentTag, pub points: [(f64, f64); 3] }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TracePath { pub segments: Vec<PathSegment>, pub sign: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trace { pub paths: Vec<TracePath> }
/// Stand-in tracer: one corner path around each foreground component's
/// bounding box, dropping components at/below size_threshold area.
pub fn trace_bitmap(params: &TraceParams, bm: &Bitmap) -> Option<Trace> {
    let mut visited = vec![false; (bm.w * bm.h).max(0) as usize];
    let mut trace = Trace::default();
    for y in 0..bm.h { for x in 0..bm.w {
        let idx = (y * bm.w + x) as usize;
        if !bm.get(x, y) || visited[idx] { continue; }
        // Flood fill component.
        let (mut stack, mut area) = (vec![(x, y)], 0i32);
        let (mut lo, mut hi) = ((x, y), (x, y));
        visited[idx] = true;
        while let Some((cx, cy)) = stack.pop() {
            area += 1;
            lo = (lo.0.min(cx), lo.1.min(cy)); hi = (hi.0.max(cx), hi.1.max(cy));
            for (nx, ny) in [(cx+1,cy),(cx-1,cy),(cx,cy+1),(cx,cy-1)] {
                if nx >= 0 && ny >= 0 && nx < bm.w && ny < bm.h
                    && bm.get(nx, ny) && !visited[(ny * bm.w + nx) as usize] {
                    visited[(ny * bm.w + nx) as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }
        if area <= params.size_threshold { continue; }
        let corners = [(lo.0 as f64, lo.1 as f64), (hi.0 as f64 + 1.0, lo.1 as f64),
                       (hi.0 as f64 + 1.0, hi.1 as f64 + 1.0), (lo.0 as f64, hi.1 as f64 + 1.0)];
        let segments = (0..4).map(|i| PathSegment { tag: SegmentTag::Corner,
            points: [(0.0, 0.0), corners[i], corners[(i + 1) % 4]] }).collect();
        trace.paths.push(TracePath { segments, sign: 1 });
    } }
    Some(trace)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Vector, Free }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub positions: Vec<Vec3>,
    pub offsets: Vec<usize>, // points_by_curve, last = total
    pub cyclic: Vec<bool>,
    pub handle_types_left: Vec<HandleType>,
    pub handle_types_right: Vec<HandleType>,
    pub handle_positions_left: Vec<Vec3>,
    pub handle_positions_right: Vec<Vec3>,
}
impl CurvesGeometry {
    pub fn curves_num(&self) -> usize { self.offsets.len().saturating_sub(1) }
}
/// Corner segments add 2 points, curve-to segments add 1 (upstream).
pub fn trace_to_curves<F: Fn((i32, i32)) -> Vec3>(trace: &Trace, pixel_to_position: F)
    -> CurvesGeometry {
    let mut offsets = vec![0usize];
    for path in &trace.paths {
        let count: usize = path.segments.iter()
            .map(|s| match s.tag { SegmentTag::Corner => 2, SegmentTag::CurveTo => 1 })
            .sum();
        offsets.push(offsets.last().unwrap() + count);
    }
    let total = *offsets.last().unwrap();
    let mut curves = CurvesGeometry {
        positions: vec![Vec3::default(); total], offsets: offsets.clone(),
        cyclic: vec![true; trace.paths.len()],
        handle_types_left: vec![HandleType::Vector; total],
        handle_types_right: vec![HandleType::Vector; total],
        handle_positions_left: vec![Vec3::default(); total],
        handle_positions_right: vec![Vec3::default(); total],
    };
    let project = |p: (f64, f64)| pixel_to_position((p.0 as i32, p.1 as i32));
    for (curve_i, path) in trace.paths.iter().enumerate() {
        let (first, last) = (offsets[curve_i], offsets[curve_i + 1].saturating_sub(1));
        if offsets[curve_i] == offsets[curve_i + 1] { continue; }
        let mut point_i = last;
        let mut next = |point_i: &mut usize| {
            *point_i = if *point_i == last { first } else { *point_i + 1 };
        };
        for segment in &path.segments {
            match segment.tag {
                SegmentTag::Corner => {
                    curves.handle_types_right[point_i] = HandleType::Vector;
                    next(&mut point_i);
                    curves.positions[point_i] = project(segment.points[1]);
                    curves.handle_types_left[point_i] = HandleType::Vector;
                    curves.handle_types_right[point_i] = HandleType::Vector;
                    next(&mut point_i);
                    curves.positions[point_i] = project(segment.points[2]);
                    curves.handle_types_left[point_i] = HandleType::Vector;
                }
                SegmentTag::CurveTo => {
                    curves.handle_types_right[point_i] = HandleType::Free;
                    curves.handle_positions_right[point_i] = project(segment.points[0]);
                    next(&mut point_i);
                    curves.positions[point_i] = project(segment.points[2]);
                    curves.handle_types_left[point_i] = HandleType::Free;
                    curves.handle_positions_left[point_i] = project(segment.points[1]);
                }
            }
        }
    }
    curves
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn traces_block() {
        let mut bm = create_bitmap((4, 4)).unwrap();
        for y in 1..3 { for x in 1..3 { bm.set(x, y, true); } }
        let trace = trace_bitmap(&TraceParams::default(), &bm).unwrap();
        assert_eq!(trace.paths.len(), 1);
        let curves = trace_to_curves(&trace, |(x, y)| Vec3::new(x as f32, y as f32, 0.0));
        assert_eq!(curves.curves_num(), 1);
        assert_eq!(curves.positions.len(), 8);
        assert!(curves.cyclic[0]);
    } }
