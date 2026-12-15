// Curve profile widget data: presets, editing, sampling tables, evaluation.
// Omissions (written-partial): blend file IO, IDProperty registration,
// changed-timestamp/undo integration (modelled as a counter only).
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curveprofile.cc";
pub const ORIGINAL_LINES: u32 = 1270;
pub const STATUS: &str = "written-partial";

pub const PROF_TABLE_MAX: usize = 512;
pub const PROF_SELECT: u16 = 1 << 0;
pub const PROF_H1_SELECT: u16 = 1 << 1;
pub const PROF_H2_SELECT: u16 = 1 << 2;
pub const PROF_ACTIVE: u16 = 1 << 3;
pub const PROF_H1_ACTIVE: u16 = 1 << 4;
pub const PROF_H2_ACTIVE: u16 = 1 << 5;
pub const PROF_USE_CLIP: u32 = 1 << 0;
pub const PROF_SAMPLE_STRAIGHT_EDGES: u32 = 1 << 2;
pub const PROF_SAMPLE_EVEN_LENGTHS: u32 = 1 << 3;
pub const PROF_DIRTY_PRESET: u32 = 1 << 4;
pub const PROF_UPDATE_NONE: u32 = 0;
pub const PROF_UPDATE_CLIP: u32 = 1 << 0;
pub const PROF_UPDATE_REMOVE_DOUBLES: u32 = 1 << 1;
// Handle types (DNA_curve_types).
pub const HD_FREE: i8 = 0;
pub const HD_VECT: i8 = 1;
pub const HD_ALIGN: i8 = 2;
pub const HD_AUTO: i8 = 3;
pub const HD_AUTO_ANIM: i8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Preset { Line = 0, Supports = 1, Cornice = 2, Crown = 3, Steps = 4 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rect {
    pub fn unit() -> Self { Self { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 } }
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveProfilePoint {
    pub x: f32, pub y: f32,
    pub h1_loc: [f32; 2], pub h2_loc: [f32; 2],
    pub flag: u16, pub h1: i8, pub h2: i8,
}
impl CurveProfilePoint {
    pub fn new(x: f32, y: f32, flag: u16, h1: i8, h2: i8) -> Self {
        Self { x, y, h1_loc: [x, y], h2_loc: [x, y], flag, h1, h2 }
    }
    pub fn loc(&self) -> [f32; 2] { [self.x, self.y] }
}
fn pt(x: f32, y: f32, h: i8) -> CurveProfilePoint { CurveProfilePoint::new(x, y, 0, h, h) }

#[derive(Clone, Debug, PartialEq)]
pub struct CurveProfile {
    pub path: Vec<CurveProfilePoint>,
    pub table: Vec<CurveProfilePoint>,
    pub segments: Vec<CurveProfilePoint>,
    pub preset: Preset,
    pub flag: u32,
    pub segments_len: i16,
    pub view_rect: Rect,
    pub clip_rect: Rect,
    pub changed_timestamp: u64,
}
impl Default for CurveProfile { fn default() -> Self { Self::add(Preset::Line) } }

impl CurveProfile {
    pub fn add(preset: Preset) -> Self {
        let mut p = Self {
            path: Vec::new(), table: Vec::new(), segments: Vec::new(), preset,
            flag: PROF_USE_CLIP, segments_len: 0,
            view_rect: Rect::unit(), clip_rect: Rect::unit(), changed_timestamp: 0,
        };
        p.set_defaults();
        p.preset = preset;
        p.reset();
        p.update(PROF_UPDATE_NONE);
        p
    }
    pub fn set_defaults(&mut self) {
        self.flag = PROF_USE_CLIP;
        self.view_rect = Rect::unit();
        self.clip_rect = self.view_rect;
        self.path = vec![pt(1.0, 0.0, HD_AUTO), pt(0.0, 1.0, HD_AUTO)];
        self.changed_timestamp = 0;
    }
    pub fn free_data(&mut self) { self.path.clear(); self.table.clear(); self.segments.clear(); }
    pub fn copy_data(&self) -> Self { self.clone() }
    pub fn init(&mut self, segments_len: i16) {
        if segments_len != self.segments_len { self.flag |= PROF_DIRTY_PRESET; }
        self.segments_len = segments_len;
        self.update(PROF_UPDATE_NONE);
    }
    pub fn reset_view(&mut self) { self.view_rect = self.clip_rect; }

    pub fn reset(&mut self) {
        let path_len = match self.preset {
            Preset::Line => 2,
            Preset::Supports => if self.segments_len < 4 { 5 } else { self.segments_len as usize + 1 },
            Preset::Cornice => 13,
            Preset::Crown => 11,
            Preset::Steps => if self.segments_len == 0 { 17 } else { self.segments_len as usize + 1 },
        };
        self.path = vec![pt(0.0, 0.0, HD_AUTO); path_len];
        match self.preset {
            Preset::Line => {
                self.path[0] = pt(1.0, 0.0, HD_AUTO);
                self.path[1] = pt(0.0, 1.0, HD_AUTO);
            }
            Preset::Supports => self.build_supports(),
            Preset::Cornice => {
                let data = [(1.0,0.0,HD_VECT),(1.0,0.125,HD_VECT),(0.92,0.16,HD_AUTO),
                    (0.875,0.25,HD_VECT),(0.8,0.25,HD_VECT),(0.733,0.433,HD_AUTO),
                    (0.582,0.522,HD_AUTO),(0.4,0.6,HD_AUTO),(0.289,0.727,HD_AUTO),
                    (0.25,0.925,HD_VECT),(0.175,0.925,HD_VECT),(0.175,1.0,HD_VECT),(0.0,1.0,HD_VECT)];
                for (i,(x,y,h)) in data.iter().enumerate() { self.path[i] = pt(*x,*y,*h); }
            }
            Preset::Crown => {
                let data = [(1.0,0.0,HD_VECT),(1.0,0.25,HD_VECT),(0.75,0.25,HD_VECT),
                    (0.75,0.325,HD_VECT),(0.925,0.4,HD_AUTO),(0.975,0.5,HD_AUTO),
                    (0.94,0.65,HD_AUTO),(0.85,0.75,HD_AUTO),(0.75,0.875,HD_AUTO),
                    (0.7,1.0,HD_VECT),(0.0,1.0,HD_VECT)];
                for (i,(x,y,h)) in data.iter().enumerate() { self.path[i] = pt(*x,*y,*h); }
            }
            Preset::Steps => self.build_steps(),
        }
        self.flag &= !PROF_DIRTY_PRESET;
        self.table.clear();
    }
    fn build_supports(&mut self) {
        let n = self.path.len();
        if n < 5 { return; }
        self.path[0] = pt(1.0, 0.0, HD_VECT);
        self.path[1] = pt(1.0, 0.5, HD_VECT);
        for i in 1..n-2 {
            let t = i as f32 / (n - 3) as f32;
            let x = 1.0 - 0.5 * (1.0 - (t * std::f32::consts::FRAC_PI_2).cos());
            let y = 0.5 + 0.5 * (t * std::f32::consts::FRAC_PI_2).sin();
            self.path[i] = pt(x, y, HD_AUTO);
        }
        self.path[n-2] = pt(0.5, 1.0, HD_VECT);
        self.path[n-1] = pt(0.0, 1.0, HD_VECT);
    }
    fn build_steps(&mut self) {
        let n = self.path.len();
        if n == 2 {
            self.path[0] = pt(1.0, 0.0, HD_VECT);
            self.path[1] = pt(0.0, 1.0, HD_VECT);
            return;
        }
        let n_steps_x = if n % 2 == 0 { n } else { n - 1 } as f32;
        let n_steps_y = if n % 2 == 0 { n - 2 } else { n - 1 } as f32;
        for i in 0..n {
            let step_x = (i + 1) / 2;
            let step_y = i / 2;
            let x = 1.0 - (2 * step_x) as f32 / n_steps_x;
            let y = (2 * step_y) as f32 / n_steps_y;
            self.path[i] = pt(x, y, HD_VECT);
        }
    }

    // --- Editing ---
    pub fn move_handle(point: &mut CurveProfilePoint, handle_1: bool, snap: bool,
                       delta: Option<[f32;2]>) -> bool {
        let handle_type = if handle_1 { point.h1 } else { point.h2 };
        if handle_type != HD_FREE && handle_type != HD_ALIGN { return false; }
        let start = if handle_1 { point.h1_loc } else { point.h2_loc };
        let d = delta.unwrap_or([0.0,0.0]);
        let loc = if handle_1 { &mut point.h1_loc } else { &mut point.h2_loc };
        loc[0] += d[0]; loc[1] += d[1];
        if snap {
            loc[0] = 0.125 * (8.0 * loc[0]).round();
            loc[1] = 0.125 * (8.0 * loc[1]).round();
        }
        let new_loc = *loc;
        if handle_type == HD_ALIGN {
            let other_type = if handle_1 { point.h2 } else { point.h1 };
            if other_type == HD_ALIGN {
                let other = if handle_1 { &mut point.h2_loc } else { &mut point.h1_loc };
                other[0] = 2.0 * point.x - new_loc[0];
                other[1] = 2.0 * point.y - new_loc[1];
            }
        }
        new_loc != start
    }
    pub fn move_point(&mut self, index: usize, snap: bool, delta: [f32;2]) -> bool {
        if index == 0 || index + 1 >= self.path.len() { return false; }
        let (origx, origy) = (self.path[index].x, self.path[index].y);
        let p = &mut self.path[index];
        p.x += delta[0]; p.y += delta[1];
        if snap {
            p.x = 0.125 * (8.0 * p.x).round();
            p.y = 0.125 * (8.0 * p.y).round();
        }
        if self.flag & PROF_USE_CLIP != 0 {
            p.x = p.x.clamp(self.clip_rect.xmin, self.clip_rect.xmax);
            p.y = p.y.clamp(self.clip_rect.ymin, self.clip_rect.ymax);
        }
        let (dx, dy) = (p.x - origx, p.y - origy);
        if p.h1 == HD_FREE || p.h1 == HD_ALIGN { p.h1_loc[0] += dx; p.h1_loc[1] += dy; }
        if p.h2 == HD_FREE || p.h2 == HD_ALIGN { p.h2_loc[0] += dx; p.h2_loc[1] += dy; }
        dx != 0.0 || dy != 0.0
    }
    pub fn translate_selection(&mut self, offset: [f32;2]) {
        for i in 0..self.path.len() {
            let f = self.path[i].flag;
            let aligned_selected = (f & PROF_H1_SELECT != 0 && self.path[i].h1 == HD_ALIGN)
                && (f & PROF_H2_SELECT != 0 && self.path[i].h2 == HD_ALIGN);
            if f & PROF_SELECT != 0 || aligned_selected {
                self.move_point(i, false, offset);
            } else {
                if f & PROF_H1_SELECT != 0 {
                    let mut p = self.path[i];
                    Self::move_handle(&mut p, true, false, Some(offset));
                    self.path[i] = p;
                }
                if f & PROF_H2_SELECT != 0 {
                    let mut p = self.path[i];
                    Self::move_handle(&mut p, false, false, Some(offset));
                    self.path[i] = p;
                }
            }
        }
    }
    pub fn remove_point(&mut self, index: usize) -> bool {
        if self.path.len() <= 2 || index == 0 || index >= self.path.len() { return false; }
        self.path.remove(index);
        true
    }
    pub fn remove_by_flag(&mut self, flag: u16) {
        if self.path.len() <= 2 { return; }
        let first = self.path[0]; let last = *self.path.last().unwrap();
        let mut new_path = vec![first];
        for p in &self.path[1..self.path.len()-1] {
            if p.flag & flag == 0 { new_path.push(*p); }
        }
        new_path.push(last);
        self.path = new_path;
    }
    /// Insert at closest segment; returns new index.
    pub fn insert(&mut self, x: f32, y: f32) -> Option<usize> {
        if self.path.len() >= PROF_TABLE_MAX - 1 { return None; }
        let mut min_dist = f32::MAX;
        let mut i_insert = 1usize;
        for i in 0..self.path.len()-1 {
            let d = dist_squared_to_segment([x,y], self.path[i].loc(), self.path[i+1].loc());
            if d < min_dist { min_dist = d; i_insert = i + 1; }
        }
        let handle = if self.path[i_insert-1].h2 == HD_VECT && self.path[i_insert].h1 == HD_VECT {
            HD_VECT } else { HD_AUTO };
        for p in &mut self.path {
            p.flag &= !(PROF_SELECT|PROF_H1_SELECT|PROF_H2_SELECT|PROF_ACTIVE|PROF_H1_ACTIVE|PROF_H2_ACTIVE);
        }
        self.path.insert(i_insert, CurveProfilePoint::new(x, y, PROF_SELECT, handle, handle));
        Some(i_insert)
    }
    pub fn selected_handle_set(&mut self, type_1: i8, type_2: i8) {
        for i in 0..self.path.len() {
            if self.path[i].flag & (PROF_SELECT|PROF_H1_SELECT|PROF_H2_SELECT) == 0 { continue; }
            self.path[i].h1 = type_1; self.path[i].h2 = type_2;
            if type_1 == HD_ALIGN && type_2 == HD_ALIGN {
                let f = self.path[i].flag;
                let keep_h1 = f & PROF_H1_ACTIVE != 0
                    || (f & PROF_H1_SELECT != 0 && f & (PROF_H2_SELECT|PROF_H2_ACTIVE) == 0);
                let mut p = self.path[i];
                Self::move_handle(&mut p, keep_h1, false, None);
                self.path[i] = p;
            }
            if type_1 == HD_AUTO || type_1 == HD_VECT {
                if self.path[i].flag & (PROF_H1_ACTIVE|PROF_H2_ACTIVE) != 0 {
                    self.path[i].flag |= PROF_ACTIVE;
                }
                self.path[i].flag |= PROF_SELECT;
                self.path[i].flag &= !(PROF_H1_SELECT|PROF_H2_SELECT|PROF_H1_ACTIVE|PROF_H2_ACTIVE);
            }
        }
    }
    pub fn reverse(&mut self) {
        if self.path.len() == 2 { return; }
        let old = self.path.clone();
        let n = old.len();
        for i in 0..n {
            let src = &old[i];
            let mut p = CurveProfilePoint::new(src.y, src.x, src.flag, src.h2, src.h1);
            if src.h1 == HD_FREE || src.h1 == HD_ALIGN { p.h1_loc = [src.h2_loc[1], src.h2_loc[0]]; }
            if src.h2 == HD_FREE || src.h2 == HD_ALIGN { p.h2_loc = [src.h1_loc[1], src.h1_loc[0]]; }
            self.path[n-1-i] = p;
        }
    }
    pub fn activate_nearest_point(&mut self, i_last: usize) {
        let n = self.path.len() as i64;
        let mut i = 1i64;
        loop {
            let k = (i + 1) / 2;
            let idx = if i & 1 != 0 { i_last as i64 - k } else { i_last as i64 + k };
            if idx < 0 || idx >= n {
                if i_last as i64 - k < 0 && i_last as i64 + k >= n { return; }
                i += 1; continue;
            }
            let p = &mut self.path[idx as usize];
            if p.flag & PROF_SELECT != 0 { p.flag |= PROF_ACTIVE; return; }
            if p.flag & PROF_H1_SELECT != 0 { p.flag |= PROF_H1_ACTIVE; return; }
            if p.flag & PROF_H2_SELECT != 0 { p.flag |= PROF_H2_ACTIVE; return; }
            i += 1;
        }
    }
    pub fn active_get(&mut self) -> Option<usize> {
        self.path.iter().position(|p| p.flag & PROF_ACTIVE != 0)
    }
    pub fn equals(&self, other: &Self) -> bool {
        self.preset == other.preset && self.flag == other.flag
            && self.segments_len == other.segments_len && self.path == other.path
    }

    // --- Sampling / evaluation ---
    pub fn table_size(&self) -> usize {
        let resolution = 16i64;
        (((self.path.len() as i64 - 1) * resolution + 1).clamp(1, PROF_TABLE_MAX as i64)) as usize
    }
    fn calculate_handles(&mut self) {
        let n = self.path.len();
        if n < 2 { return; }
        let orig = self.path.clone();
        for i in 0..n {
            let prev = if i == 0 { None } else { Some(&orig[i-1]) };
            let next = if i+1 >= n { None } else { Some(&orig[i+1]) };
            point_calculate_handle(&mut self.path[i], prev, next);
        }
    }
    fn create_samples(&mut self, n_segments: usize, sample_straight: bool) -> Vec<CurveProfilePoint> {
        let mut samples = vec![pt(0.0,0.0,HD_AUTO); n_segments];
        if n_segments == 0 || self.path.len() < 2 { return samples; }
        self.calculate_handles();
        let totedges = self.path.len() - 1;
        // Curvature (handle angle) per edge, most curved first.
        let mut order: Vec<usize> = (0..totedges).collect();
        let curv: Vec<f32> = (0..totedges).map(|i| bezt_edge_handle_angle(&self.path, i)).collect();
        order.sort_by(|&a,&b| curv[b].partial_cmp(&curv[a]).unwrap().then(a.cmp(&b)));
        let is_curved = |path: &[CurveProfilePoint], i: usize| path[i].h2 != HD_VECT || path[i+1].h1 != HD_VECT;
        let mut n_samples = vec![0usize; totedges];
        let mut n_left: usize;
        if n_segments >= totedges {
            if sample_straight {
                let n_common = n_segments / totedges;
                n_left = n_segments % totedges;
                for s in &mut n_samples { *s = n_common; }
            } else {
                let mut n_curved = (0..totedges).filter(|&i| is_curved(&self.path, i)).count();
                if n_curved == 0 { n_curved = totedges; }
                n_left = n_segments - (totedges - n_curved);
                let n_common = n_left / n_curved;
                for i in 0..totedges {
                    if is_curved(&self.path, i) || n_curved == totedges { n_samples[i] += n_common; }
                    else { n_samples[i] = 1; }
                }
                n_left -= n_common * n_curved;
            }
        } else { n_left = n_segments; }
        for &idx in order.iter().take(n_left.min(totedges)) { n_samples[idx] += 1; }
        let mut i_sample = 0usize;
        for i in 0..totedges {
            if n_samples[i] > 0 {
                samples[i_sample].h1 = self.path[i].h1;
                samples[i_sample].h2 = self.path[i].h2;
                for j in i_sample+1..i_sample+n_samples[i] {
                    samples[j].flag = 0; samples[j].h1 = HD_AUTO; samples[j].h2 = HD_AUTO;
                }
                let (p0, p3) = (self.path[i], self.path[i+1]);
                for j in 0..n_samples[i] {
                    let t = j as f32 / n_samples[i] as f32;
                    let (x, y) = cubic_bezier(p0.loc(), p0.h2_loc, p3.h1_loc, p3.loc(), t);
                    samples[i_sample+j].x = x; samples[i_sample+j].y = y;
                }
            }
            i_sample += n_samples[i];
        }
        samples
    }
    fn total_length(&self) -> f32 {
        self.table.windows(2).map(|w| dist(w[0].loc(), w[1].loc())).sum()
    }
    fn create_samples_even_spacing(&self, n_segments: usize) -> Vec<CurveProfilePoint> {
        let mut samples = vec![pt(0.0,0.0,HD_AUTO); n_segments];
        if n_segments == 0 || self.table.len() < 2 { return samples; }
        let total = self.total_length();
        let seg_len = total / n_segments as f32;
        samples[0].x = self.table[0].x; samples[0].y = self.table[0].y;
        let mut i_table = 0usize;
        let mut dist_next = dist(self.table[0].loc(), self.table[1].loc());
        let mut dist_prev = 0.0f32;
        let mut seg_left = seg_len;
        for i in 1..n_segments {
            while dist_next < seg_left && i_table + 2 < self.table.len() {
                seg_left -= dist_next;
                i_table += 1;
                dist_next = dist(self.table[i_table].loc(), self.table[i_table+1].loc());
                dist_prev = 0.0;
            }
            let denom = dist_prev + dist_next;
            let factor = if denom > 0.0 { (dist_prev + seg_left) / denom } else { 0.0 };
            let a = self.table[i_table]; let b = self.table[i_table+1];
            samples[i].x = a.x + (b.x - a.x) * factor;
            samples[i].y = a.y + (b.y - a.y) * factor;
            dist_next -= seg_left;
            dist_prev += seg_left;
            seg_left = seg_len;
        }
        samples
    }
    fn make_table(&mut self) {
        let n = self.table_size();
        let mut table = if n > 1 { self.create_samples(n - 1, false) } else { Vec::new() };
        table.push(pt(0.0, 1.0, HD_AUTO));
        self.table = table;
    }
    fn make_segments_table(&mut self) {
        let n = self.segments_len;
        if n <= 0 { return; }
        let n = n as usize;
        self.segments = if self.flag & PROF_SAMPLE_EVEN_LENGTHS != 0 {
            self.create_samples_even_spacing(n)
        } else {
            self.create_samples(n, self.flag & PROF_SAMPLE_STRAIGHT_EDGES != 0)
        };
        // Upstream allocates n+1 with last = end point.
        self.segments.push(pt(0.0, 1.0, HD_AUTO));
    }
    pub fn update(&mut self, update_flags: u32) {
        self.changed_timestamp += 1;
        if self.flag & PROF_USE_CLIP != 0 {
            if update_flags & PROF_UPDATE_CLIP != 0 {
                for p in &mut self.path {
                    p.x = p.x.clamp(self.clip_rect.xmin, self.clip_rect.xmax);
                    p.y = p.y.clamp(self.clip_rect.ymin, self.clip_rect.ymax);
                }
            }
            if self.view_rect.size_x() > self.clip_rect.size_x() {
                self.view_rect.xmin = self.clip_rect.xmin;
                self.view_rect.xmax = self.clip_rect.xmax;
            }
            if self.view_rect.size_y() > self.clip_rect.size_y() {
                self.view_rect.ymin = self.clip_rect.ymin;
                self.view_rect.ymax = self.clip_rect.ymax;
            }
        }
        if update_flags & PROF_UPDATE_REMOVE_DOUBLES != 0 && self.path.len() > 2 {
            let thresh = (0.01 * self.clip_rect.size_x()).powi(2);
            for i in 0..self.path.len()-1 {
                if dist2(self.path[i].loc(), self.path[i+1].loc()) < thresh {
                    if i == 0 {
                        self.path[0].flag |= self.path[1].flag & (PROF_SELECT|PROF_ACTIVE);
                        self.remove_point(1);
                    } else {
                        self.path[i+1].flag |= self.path[i].flag & (PROF_SELECT|PROF_ACTIVE);
                        self.remove_point(i);
                    }
                    break;
                }
            }
        }
        self.make_table();
        if self.segments_len > 0 { self.make_segments_table(); }
    }
    /// Position at a fraction of total table length.
    pub fn evaluate_length_portion(&self, portion: f32) -> [f32;2] {
        if self.table.is_empty() { return [0.0, 0.0]; }
        if self.table.len() == 1 { return self.table[0].loc(); }
        // Endpoints are exact; accumulated segment lengths would
        // otherwise leave portion 1.0 an epsilon short of the end.
        if portion <= 0.0 { return self.table[0].loc(); }
        if portion >= 1.0 { return self.table.last().unwrap().loc(); }
        let target = portion * self.total_length();
        let mut acc = 0.0f32;
        for w in self.table.windows(2) {
            let d = dist(w[0].loc(), w[1].loc());
            if acc + d >= target {
                let t = if d > 0.0 { ((target - acc) / d).clamp(0.0, 1.0) } else { 0.0 };
                return [w[0].x + (w[1].x-w[0].x)*t, w[0].y + (w[1].y-w[0].y)*t];
            }
            acc += d;
        }
        self.table.last().unwrap().loc()
    }
}

fn dist(a: [f32;2], b: [f32;2]) -> f32 { dist2(a,b).sqrt() }
fn dist2(a: [f32;2], b: [f32;2]) -> f32 { (a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) }
fn dist_squared_to_segment(p: [f32;2], a: [f32;2], b: [f32;2]) -> f32 {
    let ab = [b[0]-a[0], b[1]-a[1]];
    let len2 = ab[0]*ab[0] + ab[1]*ab[1];
    let t = if len2 > 0.0 { (((p[0]-a[0])*ab[0] + (p[1]-a[1])*ab[1]) / len2).clamp(0.0,1.0) } else { 0.0 };
    dist2(p, [a[0]+ab[0]*t, a[1]+ab[1]*t])
}
fn cubic_bezier(p0: [f32;2], p1: [f32;2], p2: [f32;2], p3: [f32;2], t: f32) -> (f32,f32) {
    let u = 1.0 - t;
    let (a,b,c,d) = (u*u*u, 3.0*u*u*t, 3.0*u*t*t, t*t*t);
    (a*p0[0]+b*p1[0]+c*p2[0]+d*p3[0], a*p0[1]+b*p1[1]+c*p2[1]+d*p3[1])
}
fn bezt_edge_handle_angle(path: &[CurveProfilePoint], i: usize) -> f32 {
    let a = [path[i].h2_loc[0]-path[i].x, path[i].h2_loc[1]-path[i].y];
    let b = [path[i+1].x-path[i+1].h1_loc[0], path[i+1].y-path[i+1].h1_loc[1]];
    let la = (a[0]*a[0]+a[1]*a[1]).sqrt(); let lb = (b[0]*b[0]+b[1]*b[1]).sqrt();
    if la == 0.0 || lb == 0.0 { return 0.0; }
    ((a[0]*b[0]+a[1]*b[1])/(la*lb)).clamp(-1.0,1.0).acos()
}
fn point_calculate_handle(point: &mut CurveProfilePoint,
                          prev: Option<&CurveProfilePoint>, next: Option<&CurveProfilePoint>) {
    if point.h1 == HD_FREE && point.h2 == HD_FREE { return; }
    let loc = point.loc();
    let prev_loc = match prev {
        Some(p) => p.loc(),
        None => { let n = next.unwrap().loc(); [2.0*loc[0]-n[0], 2.0*loc[1]-n[1]] }
    };
    let next_loc = match next {
        Some(p) => p.loc(),
        None => { let p = prev.unwrap().loc(); [2.0*loc[0]-p[0], 2.0*loc[1]-p[1]] }
    };
    let dvec_a = [loc[0]-prev_loc[0], loc[1]-prev_loc[1]];
    let dvec_b = [next_loc[0]-loc[0], next_loc[1]-loc[1]];
    let mut len_a = (dvec_a[0]*dvec_a[0]+dvec_a[1]*dvec_a[1]).sqrt();
    let mut len_b = (dvec_b[0]*dvec_b[0]+dvec_b[1]*dvec_b[1]).sqrt();
    if len_a == 0.0 { len_a = 1.0; }
    if len_b == 0.0 { len_b = 1.0; }
    if point.h1 == HD_AUTO || point.h2 == HD_AUTO {
        let tvec = [dvec_b[0]/len_b + dvec_a[0]/len_a, dvec_b[1]/len_b + dvec_a[1]/len_a];
        let len = (tvec[0]*tvec[0]+tvec[1]*tvec[1]).sqrt() * 2.5614;
        if len != 0.0 {
            if point.h1 == HD_AUTO {
                let s = len_a / len;
                point.h1_loc = [loc[0]-tvec[0]*s, loc[1]-tvec[1]*s];
            }
            if point.h2 == HD_AUTO {
                let s = len_b / len;
                point.h2_loc = [loc[0]+tvec[0]*s, loc[1]+tvec[1]*s];
            }
        }
    }
    if point.h1 == HD_VECT { point.h1_loc = [loc[0]-dvec_a[0]/3.0, loc[1]-dvec_a[1]/3.0]; }
    if point.h2 == HD_VECT { point.h2_loc = [loc[0]+dvec_b[0]/3.0, loc[1]+dvec_b[1]/3.0]; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_endpoints() {
        for preset in [Preset::Line, Preset::Supports, Preset::Cornice, Preset::Crown, Preset::Steps] {
            let p = CurveProfile::add(preset);
            assert_eq!(p.path.first().unwrap().loc(), [1.0, 0.0], "{preset:?}");
            assert_eq!(p.path.last().unwrap().loc(), [0.0, 1.0], "{preset:?}");
            assert!(!p.table.is_empty());
            assert_eq!(p.table.last().unwrap().loc(), [0.0, 1.0]);
        }
        assert_eq!(CurveProfile::add(Preset::Cornice).path.len(), 13);
        assert_eq!(CurveProfile::add(Preset::Crown).path.len(), 11);
        assert_eq!(CurveProfile::add(Preset::Steps).path.len(), 17);
    }
    #[test]
    fn table_size_clamped() {
        let p = CurveProfile::add(Preset::Line);
        assert_eq!(p.table_size(), 17);
    }
    #[test]
    fn editing_rules() {
        let mut p = CurveProfile::add(Preset::Cornice);
        assert!(!p.move_point(0, false, [0.1,0.1])); // first fixed
        let last = p.path.len()-1;
        assert!(!p.move_point(last, false, [0.1,0.1])); // last fixed
        assert!(p.move_point(2, false, [0.01,0.0]));
        assert!(!p.remove_point(0));
        let before = p.path.len();
        assert!(p.remove_point(2));
        assert_eq!(p.path.len(), before-1);
        let idx = p.insert(0.5, 0.5).unwrap();
        assert_eq!(p.path[idx].flag & PROF_SELECT, PROF_SELECT);
    }
    #[test]
    fn move_handle_snap_and_align() {
        let mut point = CurveProfilePoint::new(0.5,0.5,0,HD_ALIGN,HD_ALIGN);
        point.h1_loc = [0.4,0.4]; point.h2_loc = [0.6,0.6];
        assert!(CurveProfile::move_handle(&mut point, true, true, Some([0.03,0.0])));
        assert_eq!(point.h1_loc[0], 0.375); // snapped to 1/8 grid: 0.43 -> 0.375
        assert!((point.h2_loc[0] - (1.0-0.375)).abs() < 1e-6);
        let mut auto = CurveProfilePoint::new(0.5,0.5,0,HD_AUTO,HD_AUTO);
        assert!(!CurveProfile::move_handle(&mut auto, true, false, Some([0.1,0.0])));
    }
    #[test]
    fn reverse_mirrors() {
        let mut p = CurveProfile::add(Preset::Cornice);
        let orig_first_mid = p.path[1].loc();
        p.reverse();
        let n = p.path.len();
        assert_eq!(p.path[n-2].loc(), [orig_first_mid[1], orig_first_mid[0]]);
    }
    #[test]
    fn evaluate_length_portion_ends() {
        let p = CurveProfile::add(Preset::Line);
        let a = p.evaluate_length_portion(0.0);
        let b = p.evaluate_length_portion(1.0);
        assert!((a[0]-1.0).abs()<0.05 && a[1].abs()<0.05);
        assert_eq!(b, [0.0,1.0]);
    }
    #[test]
    fn segments_table_built() {
        let mut p = CurveProfile::add(Preset::Supports);
        p.init(8);
        assert_eq!(p.segments.len(), 9);
    }
}
