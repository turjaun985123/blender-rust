//! Annotation paint operator (`GPENCIL_OT_annotate`): freehand, straight,
//! polyline and eraser strokes into annotation data. Mirrors
//! `annotate_paint.cc`: session setup per editor space, mouse filtering,
//! coordinate conversion, buffer smoothing, arrow heads, stroke
//! finalisation, eraser island splitting, modal state machine and the
//! operator/RNA definition. View3D depth projection, cursor drawing and
//! depsgraph updates recorded as actions/inputs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gpencil_legacy/annotate_paint.cc";
pub const ORIGINAL_LINES: u32 = 3092;
pub const STATUS: &str =
    "written-partial: view3d depth/autodist projection, radial/stabilizer cursor drawing, status text and depsgraph notifiers recorded as actions/inputs";

pub const DEPTH_INVALID: f32 = 1.0;
/// Arrow head length in pixels.
pub const ARROW_LENGTH: i32 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PaintStatus {
    Idling = 0,
    Painting = 1,
    Error = 2,
    Done = 3,
    /// Capture the event but cancel painting.
    Capture = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StrokeAddResult {
    Invalid = -2,
    Overflow = -1,
    Normal = 0,
    Full = 1,
}

/// `eGPencil_PaintFlags`.
pub mod paint_flag {
    pub const FIRSTRUN: i32 = 1 << 0;
    pub const STROKEADDED: i32 = 1 << 1;
    pub const V3D_ERASER_DEPTH: i32 = 1 << 2;
    pub const SELECTMASK: i32 = 1 << 3;
    pub const USE_STABILIZER: i32 = 1 << 7;
    pub const USE_STABILIZER_TEMP: i32 = 1 << 8;
}

/// `eGPencil_PaintModes` (operator `mode` enum order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum PaintMode {
    Draw = 0,
    DrawStraight = 1,
    DrawPoly = 2,
    Eraser = 3,
}

/// Stroke flag bits read/written here (`GP_STROKE_*`).
pub mod stroke_flag {
    pub const ERASER: i32 = 1 << 0;
    pub const USE_ARROW_START: i32 = 1 << 1;
    pub const USE_ARROW_END: i32 = 1 << 2;
    pub const SPACE_3D: i32 = 1 << 3;
    pub const SPACE_2D: i32 = 1 << 4;
    pub const SPACE_2DIMAGE: i32 = 1 << 5;
}

/// Placement flags (`GP_PROJECT_*`).
pub mod project_flag {
    pub const DEPTH_VIEW: i32 = 1 << 0;
    pub const DEPTH_STROKE: i32 = 1 << 1;
    pub const DEPTH_ONLY_SELECTED: i32 = 1 << 2;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ArrowStyle {
    None = 0,
    Closed = 1,
    Open = 2,
    Segment = 3,
    Square = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    RunningModal,
    Finished,
    Cancelled,
    PassThrough,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaintAction {
    /// Create annotation data/layer/frame in the host datablock.
    EnsureLayer { custom_color: Option<[f32; 4]> },
    EnsureFrame { copy_previous: bool },
    /// Tag depsgraph / notifiers after a stroke change.
    TagUpdate,
    /// Radial eraser cursor on/off.
    EraserCursor(bool),
    /// Stabilizer cursor on/off.
    StabilizerCursor(bool),
    /// Store eraser radius back to user preferences (`U.gp_eraser`).
    StoreEraserRadius(i16),
    /// Make annotations visible in the current space.
    MakeVisibleOnSpace,
    /// Record one stroke element into the operator `stroke` collection
    /// (for redo / exec replay).
    RecordStrokeElement { is_start: bool, co: [f32; 2], pressure: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BufferPoint {
    pub m_xy: [f32; 2],
    pub pressure: f32,
    pub time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePoint {
    pub co: [f32; 3],
    pub pressure: f32,
    pub time: f64,
    pub flag: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    pub flag: i32,
}

/// Editor space kinds session init distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType {
    View3d,
    Node,
    Sequence,
    Image,
    Clip,
    Other,
}

/// Inputs for `annotation_session_initdata` validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionInitInput {
    pub space: SpaceType,
    pub has_area: bool,
    pub region_has_data: bool,
    /// Sequence editor showing image preview.
    pub seq_preview_image: bool,
    pub clip_present: bool,
    /// Clip editor annotation source is the track (needs a marker).
    pub clip_source_track: bool,
    pub clip_marker_present: bool,
    pub annotation_data_present: bool,
}

/// Which alignment flag set the space uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlignSource {
    V3d,
    V2d,
}

/// `tGPsdata` session state (host pointers replaced by plain data).
#[derive(Clone, Debug, PartialEq)]
pub struct PaintSession {
    pub space: SpaceType,
    pub align_flag: i32,
    pub status: PaintStatus,
    pub paintmode: PaintMode,
    pub flags: i32,
    pub radius: i16,
    pub stabilizer_factor: f32,
    pub stabilizer_radius: i32,
    pub mval: [f32; 2],
    pub mvalo: [f32; 2],
    pub pressure: f32,
    pub opressure: f32,
    pub inittime: f64,
    pub curtime: f64,
    pub ocurtime: f64,
    /// Inverse view transform for 2D-space strokes.
    pub imat: [[f32; 4]; 4],
    pub mat: [[f32; 4]; 4],
    pub custom_color: [f32; 4],
    /// [0]: 1 = horizontal lock, 2 = vertical lock; [1]: locked coord.
    pub straight: [i16; 2],
    pub keymodifier: i16,
    pub region_size: [i32; 2],
    /// Camera sub-rect in the 3D view, if any.
    pub subrect: Option<[f32; 4]>,
    /// Live stroke buffer (`sbuffer`).
    pub buffer: Vec<BufferPoint>,
    pub buffer_sflag: i32,
    pub arrow_start: [f32; 8],
    pub arrow_end: [f32; 8],
    pub arrow_start_style: ArrowStyle,
    pub arrow_end_style: ArrowStyle,
    /// Sensitivity thresholds (`U.gp_manhattandist/euclideandist`).
    pub min_manhattan_px: i32,
    pub min_euclidean_px: i32,
    /// Whether a stroke was already added to the frame this session.
    pub frame_has_strokes: bool,
    pub layer_locked: bool,
    pub layer_editable: bool,
    pub has_layer: bool,
}

impl Default for PaintSession {
    fn default() -> Self {
        Self {
            space: SpaceType::View3d,
            align_flag: 0,
            status: PaintStatus::Idling,
            paintmode: PaintMode::Draw,
            flags: paint_flag::FIRSTRUN,
            radius: 25,
            stabilizer_factor: 0.75,
            stabilizer_radius: 35,
            mval: [0.0; 2],
            mvalo: [0.0; 2],
            pressure: 1.0,
            opressure: 1.0,
            inittime: 0.0,
            curtime: 0.0,
            ocurtime: 0.0,
            imat: identity4(),
            mat: identity4(),
            custom_color: [0.0; 4],
            straight: [0, 0],
            keymodifier: -1,
            region_size: [0, 0],
            subrect: None,
            buffer: Vec::new(),
            buffer_sflag: 0,
            arrow_start: [0.0; 8],
            arrow_end: [0.0; 8],
            arrow_start_style: ArrowStyle::None,
            arrow_end_style: ArrowStyle::None,
            min_manhattan_px: 1,
            min_euclidean_px: 2,
            frame_has_strokes: false,
            layer_locked: false,
            layer_editable: true,
            has_layer: false,
        }
    }
}

pub fn identity4() -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

fn mul_m4_v3(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = m[3][i] + m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2];
    }
    out
}

/// `annotation_draw_poll`.
pub fn draw_poll(region_active: bool, has_annotation_data: bool) -> Result<(), &'static str> {
    if !region_active {
        return Err("Active region not set");
    }
    if !has_annotation_data {
        return Err("Failed to find Annotation data to draw into");
    }
    Ok(())
}

/// `annotation_session_initdata` validation: returns the alignment
/// source, or sets error status. Mirrors the per-space checks.
pub fn session_initdata(input: &SessionInitInput) -> Result<AlignSource, PaintStatus> {
    if !input.has_area {
        return Err(PaintStatus::Error);
    }
    let align = match input.space {
        SpaceType::View3d => {
            if !input.region_has_data {
                return Err(PaintStatus::Error);
            }
            AlignSource::V3d
        }
        SpaceType::Node | SpaceType::Image => AlignSource::V2d,
        SpaceType::Sequence => {
            if !input.seq_preview_image {
                return Err(PaintStatus::Error);
            }
            AlignSource::V2d
        }
        SpaceType::Clip => {
            if !input.clip_present {
                return Err(PaintStatus::Error);
            }
            if input.clip_source_track && !input.clip_marker_present {
                return Err(PaintStatus::Error);
            }
            AlignSource::V2d
        }
        SpaceType::Other => return Err(PaintStatus::Error),
    };
    if !input.annotation_data_present {
        return Err(PaintStatus::Error);
    }
    Ok(align)
}

impl PaintSession {
    /// `annotation_stroke_added_check`.
    pub fn stroke_added_check(&self) -> bool {
        self.frame_has_strokes && self.flags & paint_flag::STROKEADDED != 0
    }

    pub fn stroke_added_enable(&mut self) {
        debug_assert!(self.frame_has_strokes);
        self.flags |= paint_flag::STROKEADDED;
    }

    /// `annotation_project_check`.
    pub fn project_check(&self) -> bool {
        self.buffer_sflag & stroke_flag::SPACE_3D != 0
            && self.align_flag & (project_flag::DEPTH_VIEW | project_flag::DEPTH_STROKE) != 0
    }

    /// `annotation_stroke_filtermval`: is the mouse move big enough for
    /// a new point? Stabilizer mode uses its radius and snaps the
    /// stored mouse position back when rejecting.
    pub fn stroke_filtermval(&mut self, mval: [f32; 2], pmval: [f32; 2]) -> bool {
        let dx = (mval[0] - pmval[0]).abs() as i32;
        let dy = (mval[1] - pmval[1]).abs() as i32;
        if self.buffer.is_empty() {
            return true;
        }
        if self.flags & paint_flag::USE_STABILIZER_TEMP != 0 {
            if dx * dx + dy * dy > self.stabilizer_radius * self.stabilizer_radius {
                return true;
            }
            self.mval = self.mvalo;
            return false;
        }
        if dx > self.min_manhattan_px && dy > self.min_manhattan_px {
            return true;
        }
        dx * dx + dy * dy > self.min_euclidean_px * self.min_euclidean_px
    }

    /// `annotation_stroke_convertcoords` for the non-depth paths. For
    /// 3D-space strokes the host supplies `projected_3d` (autodist or
    /// cursor-plane projection); canvas strokes become percentages.
    pub fn convertcoords(
        &self,
        mval: [f32; 2],
        projected_3d: Option<[f32; 3]>,
        view2d_co: Option<[f32; 2]>,
    ) -> [f32; 3] {
        if self.buffer_sflag & stroke_flag::SPACE_3D != 0 {
            return projected_3d.unwrap_or([0.0; 3]);
        }
        if self.buffer_sflag & stroke_flag::SPACE_2D != 0 {
            if let Some(co) = view2d_co {
                return mul_m4_v3(&self.imat, [co[0], co[1], 0.0]);
            }
        }
        match self.subrect {
            None => [
                mval[0] / self.region_size[0] as f32 * 100.0,
                mval[1] / self.region_size[1] as f32 * 100.0,
                0.0,
            ],
            Some(r) => [
                (mval[0] - r[0]) / (r[2] - r[0]) * 100.0,
                (mval[1] - r[1]) / (r[3] - r[1]) * 100.0,
                0.0,
            ],
        }
    }

    /// `annotation_smooth_buffer`: pull point idx-2 toward the average
    /// of the last (up to) four points by `inf`.
    pub fn smooth_buffer(&mut self, inf: f32, idx: usize) {
        let num_points = self.buffer.len();
        if num_points < 3 || idx < 3 || inf == 0.0 {
            return;
        }
        let mut steps = 4.0f32;
        if idx < 4 {
            steps -= 1.0;
        }
        let average_fac = 1.0 / steps;
        let mut sco = [0.0f32; 2];
        for back in [4usize, 3, 2, 1] {
            if idx >= back {
                let p = self.buffer[idx - back].m_xy;
                sco[0] += p[0] * average_fac;
                sco[1] += p[1] * average_fac;
            }
        }
        let c = self.buffer[idx - 2].m_xy;
        self.buffer[idx - 2].m_xy = [
            c[0] + (sco[0] - c[0]) * inf,
            c[1] + (sco[1] - c[1]) * inf,
        ];
    }

    /// `annotation_paint_initstroke` decisions: layer/frame creation,
    /// locked-layer error, eraser capture when nothing to erase.
    pub fn paint_initstroke(
        &mut self,
        mode: PaintMode,
        retain_last_frame: bool,
    ) -> Vec<PaintAction> {
        self.paintmode = mode;
        let mut actions = Vec::new();
        if !self.has_layer {
            actions.push(PaintAction::EnsureLayer {
                custom_color: if self.custom_color[3] != 0.0 {
                    Some(self.custom_color)
                } else {
                    None
                },
            });
            self.has_layer = true;
        }
        if self.layer_locked {
            self.status = PaintStatus::Error;
            return actions;
        }
        if mode == PaintMode::Eraser {
            let has_layer_to_erase =
                self.layer_editable && self.frame_has_strokes;
            if !has_layer_to_erase {
                self.status = PaintStatus::Capture;
            }
            return actions;
        }
        actions.push(PaintAction::EnsureFrame {
            copy_previous: retain_last_frame,
        });
        actions
    }

    /// `annotation_stroke_addpoint`. `convert` maps a buffer mouse
    /// position to stroke coordinates (host projection). For polyline
    /// mode the returned stroke point appends to the existing stroke.
    pub fn stroke_addpoint(
        &mut self,
        mval: [f32; 2],
        pressure: f32,
        convert: impl Fn(&PaintSession, [f32; 2]) -> [f32; 3],
    ) -> (StrokeAddResult, Option<StrokePoint>) {
        match self.paintmode {
            PaintMode::DrawStraight => {
                // Only start and end points are stored.
                if self.buffer.is_empty() {
                    self.buffer.push(BufferPoint {
                        m_xy: mval,
                        pressure: 1.0,
                        time: self.curtime,
                    });
                } else {
                    if self.buffer.len() < 2 {
                        self.buffer.push(BufferPoint {
                            m_xy: mval,
                            pressure: 1.0,
                            time: self.curtime,
                        });
                    } else {
                        self.buffer[1].m_xy = mval;
                    }
                    if self.buffer_sflag
                        & (stroke_flag::USE_ARROW_START | stroke_flag::USE_ARROW_END)
                        != 0
                    {
                        let start = self.buffer[0].m_xy;
                        let end = self.buffer[1].m_xy;
                        if self.buffer_sflag & stroke_flag::USE_ARROW_END != 0 {
                            let heading = [end[0] - start[0], end[1] - start[1]];
                            self.arrow_end =
                                arrow_calc_points(heading, end, self.arrow_end_style);
                        }
                        if self.buffer_sflag & stroke_flag::USE_ARROW_START != 0 {
                            let heading = [start[0] - end[0], start[1] - end[1]];
                            self.arrow_start =
                                arrow_calc_points(heading, start, self.arrow_start_style);
                        }
                    }
                }
                (StrokeAddResult::Normal, None)
            }
            PaintMode::Draw => {
                self.buffer.push(BufferPoint {
                    m_xy: mval,
                    pressure,
                    time: self.curtime,
                });
                if self.flags & paint_flag::USE_STABILIZER_TEMP == 0 {
                    // Smooth the last few points with decreasing weight.
                    for s in 1..=3usize {
                        let idx = self.buffer.len().saturating_sub(s);
                        self.smooth_buffer(0.5 * ((3.0 - s as f32) / 3.0), idx + s);
                    }
                }
                (StrokeAddResult::Normal, None)
            }
            PaintMode::DrawPoly => {
                if self.stroke_added_check() {
                    let co = convert(self, mval);
                    (
                        StrokeAddResult::Normal,
                        Some(StrokePoint {
                            co,
                            pressure: 1.0,
                            time: self.curtime,
                            flag: 0,
                        }),
                    )
                } else {
                    if self.buffer.is_empty() {
                        self.buffer.push(BufferPoint {
                            m_xy: mval,
                            pressure: 1.0,
                            time: self.curtime,
                        });
                    } else {
                        self.buffer[0].m_xy = mval;
                    }
                    (StrokeAddResult::Normal, None)
                }
            }
            PaintMode::Eraser => (StrokeAddResult::Invalid, None),
        }
    }

    /// `annotation_stroke_newfrombuffer`: build the finished stroke(s),
    /// including arrow-head strokes. Returns empty when nothing to add
    /// (or polyline already appended points directly).
    pub fn stroke_newfrombuffer(
        &mut self,
        convert: impl Fn(&PaintSession, [f32; 2]) -> [f32; 3],
    ) -> Vec<Stroke> {
        let totelem = if self.paintmode == PaintMode::DrawStraight {
            self.buffer.len().min(2)
        } else {
            self.buffer.len()
        };
        if totelem == 0 {
            return Vec::new();
        }
        if self.paintmode == PaintMode::DrawPoly && self.stroke_added_check() {
            return Vec::new();
        }
        let mut points: Vec<StrokePoint> = Vec::with_capacity(totelem);
        if self.paintmode == PaintMode::DrawStraight {
            points.push(StrokePoint {
                co: convert(self, self.buffer[0].m_xy),
                pressure: self.buffer[0].pressure,
                time: self.buffer[0].time,
                flag: 0,
            });
            if totelem == 2 {
                let last = self.buffer[self.buffer.len() - 1];
                points.push(StrokePoint {
                    co: convert(self, last.m_xy),
                    pressure: last.pressure,
                    time: last.time,
                    flag: 0,
                });
            }
        } else {
            for pt in &self.buffer[..totelem] {
                points.push(StrokePoint {
                    co: convert(self, pt.m_xy),
                    pressure: pt.pressure,
                    time: pt.time,
                    flag: 0,
                });
            }
        }
        let mut strokes = vec![Stroke {
            points,
            flag: self.buffer_sflag,
        }];
        // Arrow heads become separate strokes at the corners.
        if totelem >= 2 {
            if self.buffer_sflag & stroke_flag::USE_ARROW_END != 0
                && self.arrow_end_style != ArrowStyle::None
            {
                let corner = self.buffer[self.buffer.len() - 1].m_xy;
                strokes.push(arrow_create(
                    self,
                    corner,
                    &self.arrow_end,
                    self.arrow_end_style,
                    &convert,
                ));
            }
            if self.buffer_sflag & stroke_flag::USE_ARROW_START != 0
                && self.arrow_start_style != ArrowStyle::None
            {
                let corner = self.buffer[0].m_xy;
                strokes.push(arrow_create(
                    self,
                    corner,
                    &self.arrow_start,
                    self.arrow_start_style,
                    &convert,
                ));
            }
        }
        self.frame_has_strokes = true;
        self.stroke_added_enable();
        strokes
    }

    /// `annotation_session_validatebuffer`: ensure buffer exists, clear
    /// the stroke flag for the next stroke.
    pub fn session_validatebuffer(&mut self) {
        self.buffer.clear();
        self.buffer_sflag = 0;
    }

    /// `annotation_session_cleanup`: drop buffer, keep session.
    pub fn session_cleanup(&mut self) {
        self.buffer.clear();
        self.buffer_sflag = 0;
    }

    /// Straight-line modifier handling from `annotation_draw_apply`:
    /// Ctrl/Alt locks the dominant axis; Shift toggles the stabilizer
    /// in freehand mode. Returns whether the stabilizer state changed.
    pub fn apply_modifiers(&mut self, shift: bool, ctrl_or_alt: bool) {
        if shift && self.paintmode == PaintMode::Draw {
            if self.flags & paint_flag::USE_STABILIZER != 0 {
                self.flags &= !paint_flag::USE_STABILIZER_TEMP;
            } else {
                self.flags |= paint_flag::USE_STABILIZER_TEMP;
            }
        } else if ctrl_or_alt {
            if self.straight[0] == 0 {
                // Lock the axis with the smaller movement so far.
                let dx = (self.mval[0] - self.mvalo[0]).abs();
                let dy = (self.mval[1] - self.mvalo[1]).abs();
                if dx > dy {
                    self.straight = [1, self.mval[1] as i16];
                } else {
                    self.straight = [2, self.mval[0] as i16];
                }
            }
        } else {
            self.straight[0] = 0;
            if self.flags & paint_flag::USE_STABILIZER != 0 {
                self.flags |= paint_flag::USE_STABILIZER_TEMP;
            } else {
                self.flags &= !paint_flag::USE_STABILIZER_TEMP;
            }
        }
        if self.paintmode != PaintMode::Eraser && self.straight[0] != 0 {
            if self.straight[0] == 1 {
                self.mval[1] = self.straight[1] as f32;
            } else {
                self.mval[0] = self.straight[1] as f32;
            }
        }
    }
}

/// `annotation_stroke_arrow_calc_points_segment`.
fn arrow_segment(
    points: &mut [f32; 8],
    ref_point: [f32; 2],
    dir_cw: [f32; 2],
    dir_ccw: [f32; 2],
    length: f32,
    sign: f32,
) {
    points[0] = ref_point[0] + dir_cw[0] * length * sign;
    points[1] = ref_point[1] + dir_cw[1] * length * sign;
    points[2] = ref_point[0] + dir_ccw[0] * length * sign;
    points[3] = ref_point[1] + dir_ccw[1] * length * sign;
}

/// `annotation_stroke_arrow_calc_points`: arrow head vertices in mouse
/// space for a corner with the given stroke heading.
pub fn arrow_calc_points(
    stroke_dir: [f32; 2],
    corner: [f32; 2],
    style: ArrowStyle,
) -> [f32; 8] {
    let len = (stroke_dir[0] * stroke_dir[0] + stroke_dir[1] * stroke_dir[1]).sqrt();
    let norm = if len == 0.0 {
        [0.0, 0.0]
    } else {
        [stroke_dir[0] / len, stroke_dir[1] / len]
    };
    let cw = [norm[1], -norm[0]];
    let ccw = [-norm[1], norm[0]];
    let l = ARROW_LENGTH as f32;
    let mut points = [0.0f32; 8];
    match style {
        ArrowStyle::Open => {
            points[0] = corner[0] + cw[0] * l + norm[0] * l;
            points[1] = corner[1] + cw[1] * l + norm[1] * l;
            points[2] = corner[0] + ccw[0] * l + norm[0] * l;
            points[3] = corner[1] + ccw[1] * l + norm[1] * l;
        }
        ArrowStyle::Segment => {
            arrow_segment(&mut points, corner, cw, ccw, l, 1.0);
        }
        ArrowStyle::Closed => {
            arrow_segment(&mut points, corner, cw, ccw, l, 1.0);
            // Tip pulled back along the heading.
            points[4] = corner[0] - norm[0] * l;
            points[5] = corner[1] - norm[1] * l;
            for i in 0..4 {
                points[i] += norm[i % 2] * l;
            }
        }
        ArrowStyle::Square => {
            arrow_segment(&mut points, corner, cw, ccw, l, 1.0);
            points[4] = corner[0] + norm[0] * l + cw[0] * l;
            points[5] = corner[1] + norm[1] * l + cw[1] * l;
            points[6] = corner[0] + norm[0] * l + ccw[0] * l;
            points[7] = corner[1] + norm[1] * l + ccw[1] * l;
        }
        ArrowStyle::None => {}
    }
    points
}

/// `annotation_arrow_create*`: build the arrow-head stroke in stroke
/// coordinates, vertex order per style.
pub fn arrow_create(
    session: &PaintSession,
    corner: [f32; 2],
    arrow_points: &[f32; 8],
    style: ArrowStyle,
    convert: &impl Fn(&PaintSession, [f32; 2]) -> [f32; 3],
) -> Stroke {
    let p = |i: usize| [arrow_points[i], arrow_points[i + 1]];
    let order: Vec<[f32; 2]> = match style {
        ArrowStyle::Open => vec![p(0), corner, p(2)],
        ArrowStyle::Segment => vec![p(0), p(2)],
        ArrowStyle::Closed => vec![p(0), p(2), p(4), p(0)],
        ArrowStyle::Square => vec![corner, p(0), p(4), p(6), p(2), corner],
        ArrowStyle::None => Vec::new(),
    };
    Stroke {
        points: order
            .iter()
            .map(|co| StrokePoint {
                co: convert(session, *co),
                pressure: 1.0,
                time: session.curtime,
                flag: 0,
            })
            .collect(),
        flag: session.buffer_sflag,
    }
}

/// Eraser occlusion test (`annotation_stroke_eraser_is_occluded`): in
/// the 3D view with depth enabled, points behind the surface under the
/// cursor are not erased.
pub fn eraser_is_occluded(
    in_view3d: bool,
    depth_enabled: bool,
    depth_at_cursor: Option<f32>,
    depth_of_point: f32,
) -> bool {
    if in_view3d && depth_enabled {
        if let Some(depth_mval) = depth_at_cursor {
            return depth_of_point > depth_mval;
        }
    }
    false
}

/// `stroke_delete_tagged_points`: split a stroke into islands of
/// untagged points. Islands with at most `limit` points are dropped
/// (when limit > 0); cyclic strokes join first/last islands.
pub fn delete_tagged_points(
    stroke: &Stroke,
    tag_flags: i32,
    limit: usize,
    cyclic: bool,
) -> Vec<Stroke> {
    let mut islands: Vec<(usize, usize)> = Vec::new();
    let mut in_island = false;
    for (i, pt) in stroke.points.iter().enumerate() {
        if pt.flag & tag_flags != 0 {
            in_island = false;
        } else if in_island {
            islands.last_mut().unwrap().1 = i;
        } else {
            in_island = true;
            islands.push((i, i));
        }
    }
    if islands.is_empty() {
        return Vec::new();
    }
    // Cyclic: first island starting at 0 and last ending at the final
    // point are one island wrapping around.
    let mut ranges: Vec<Vec<StrokePoint>> = islands
        .iter()
        .map(|&(start, end)| stroke.points[start..=end].to_vec())
        .collect();
    if cyclic
        && ranges.len() > 1
        && islands[0].0 == 0
        && islands[islands.len() - 1].1 == stroke.points.len() - 1
    {
        let last = ranges.pop().unwrap();
        let first = ranges.remove(0);
        let mut joined = last;
        joined.extend(first);
        ranges.insert(0, joined);
    }
    ranges
        .into_iter()
        .filter(|pts| limit == 0 || pts.len() > limit)
        .map(|points| Stroke {
            points,
            flag: stroke.flag,
        })
        .collect()
}

/// `annotation_stroke_doeraser` core: tag points inside the eraser
/// radius (screen space via host-projected points) and split strokes.
/// `projected` gives each stroke's points in mouse space; occluded
/// points are skipped by the caller marking them `None`.
pub fn eraser_apply(
    strokes: Vec<Stroke>,
    projected: &[Vec<Option<[f32; 2]>>],
    mval: [f32; 2],
    radius: i16,
) -> Vec<Stroke> {
    let rect = [
        mval[0] - radius as f32,
        mval[1] - radius as f32,
        mval[0] + radius as f32,
        mval[1] + radius as f32,
    ];
    let mut out = Vec::new();
    for (stroke, proj) in strokes.into_iter().zip(projected.iter()) {
        let mut tagged = stroke.clone();
        let mut any_tagged = false;
        for (pt, p) in tagged.points.iter_mut().zip(proj.iter()) {
            if let Some(p) = p {
                if p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3] {
                    let d = [p[0] - mval[0], p[1] - mval[1]];
                    if d[0] * d[0] + d[1] * d[1] <= (radius as f32).powi(2) {
                        pt.flag |= 1;
                        any_tagged = true;
                    }
                }
            }
        }
        if any_tagged {
            out.extend(delete_tagged_points(&tagged, 1, 1, false));
        } else {
            out.push(stroke);
        }
    }
    out
}

/// Events the modal handler distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintEvent {
    MouseMove,
    LeftPress,
    LeftRelease,
    RightPress,
    MiddlePress,
    EscPress,
    EnterPress,
    BKeyRelease,
    NdofMotion,
    Other,
}

/// `annotation_draw_modal` state machine (simplified event mapping):
/// idling waits for a press (or B-key release ends), painting applies
/// points until release, polyline keeps going across clicks until
/// Esc/Enter, right mouse erases temporarily.
pub fn modal_event(
    session: &mut PaintSession,
    event: PaintEvent,
    operator_mode: PaintMode,
) -> OperatorStatus {
    match session.status {
        PaintStatus::Idling => match event {
            PaintEvent::NdofMotion => OperatorStatus::PassThrough,
            PaintEvent::LeftPress | PaintEvent::RightPress => {
                if event == PaintEvent::RightPress {
                    session.paintmode = PaintMode::Eraser;
                }
                session.status = PaintStatus::Painting;
                OperatorStatus::RunningModal
            }
            PaintEvent::BKeyRelease | PaintEvent::EscPress => {
                session.status = PaintStatus::Done;
                OperatorStatus::Finished
            }
            _ => OperatorStatus::RunningModal,
        },
        PaintStatus::Painting => match event {
            PaintEvent::MouseMove => OperatorStatus::RunningModal,
            PaintEvent::LeftRelease | PaintEvent::RightPress => {
                if session.paintmode == PaintMode::DrawPoly
                    && event == PaintEvent::LeftRelease
                {
                    // Polyline continues with the next click.
                    OperatorStatus::RunningModal
                } else {
                    if session.paintmode == PaintMode::Eraser {
                        session.paintmode = operator_mode;
                    }
                    session.status = PaintStatus::Done;
                    OperatorStatus::Finished
                }
            }
            PaintEvent::EscPress | PaintEvent::EnterPress => {
                session.status = PaintStatus::Done;
                OperatorStatus::Finished
            }
            PaintEvent::MiddlePress => OperatorStatus::PassThrough,
            _ => OperatorStatus::RunningModal,
        },
        PaintStatus::Error => OperatorStatus::Cancelled,
        PaintStatus::Done => OperatorStatus::Finished,
        PaintStatus::Capture => OperatorStatus::Finished,
    }
}

/// `annotation_draw_invoke` decisions.
pub fn invoke(
    session: &mut PaintSession,
    mode: PaintMode,
    wait_for_input: bool,
    use_stabilizer: bool,
    shift_held: bool,
    tablet_eraser_active: bool,
) -> (OperatorStatus, Vec<PaintAction>) {
    if tablet_eraser_active {
        // Caller re-invokes with mode=Eraser.
        return (OperatorStatus::Cancelled, Vec::new());
    }
    session.paintmode = mode;
    let mut actions = Vec::new();
    match mode {
        PaintMode::Eraser => actions.push(PaintAction::EraserCursor(true)),
        PaintMode::Draw => {
            if use_stabilizer {
                session.flags |=
                    paint_flag::USE_STABILIZER | paint_flag::USE_STABILIZER_TEMP;
            } else if shift_held {
                session.flags |= paint_flag::USE_STABILIZER_TEMP;
            }
        }
        _ => {}
    }
    if session.status == PaintStatus::Capture {
        return (OperatorStatus::Finished, actions);
    }
    if !wait_for_input {
        session.status = PaintStatus::Painting;
    } else {
        session.status = PaintStatus::Idling;
    }
    (OperatorStatus::RunningModal, actions)
}

/// `annotation_draw_exit` / cancel cleanup.
pub fn exit(session: &mut PaintSession, cancel: bool) -> Vec<PaintAction> {
    let mut actions = Vec::new();
    if session.paintmode == PaintMode::Eraser {
        actions.push(PaintAction::EraserCursor(false));
    }
    // Eraser size is always stored back for next time.
    actions.push(PaintAction::StoreEraserRadius(session.radius));
    session.session_cleanup();
    if cancel {
        session.status = PaintStatus::Done;
    }
    actions
}

/// Operator definition (`GPENCIL_OT_annotate`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub callbacks: &'static [&'static str],
    pub flag_undo: bool,
    pub flag_blocking: bool,
}

pub const OPERATOR: OperatorDef = OperatorDef {
    name: "Annotation Draw",
    idname: "GPENCIL_OT_annotate",
    description: "Make annotations on the active data",
    callbacks: &["exec", "invoke", "modal", "cancel", "poll"],
    flag_undo: true,
    flag_blocking: true,
};

pub const MODE_ITEMS: &[(i32, &str, &str, &str)] = &[
    (0, "DRAW", "Draw Freehand", "Draw freehand stroke(s)"),
    (
        1,
        "DRAW_STRAIGHT",
        "Draw Straight Lines",
        "Draw straight line segment(s)",
    ),
    (
        2,
        "DRAW_POLY",
        "Draw Poly Line",
        "Click to place endpoints of straight line segments (connected)",
    ),
    (3, "ERASER", "Eraser", "Erase Annotation strokes"),
];

pub const ARROW_TYPE_ITEMS: &[(i32, &str, &str, &str)] = &[
    (0, "NONE", "None", "Don't use any arrow/style in corner"),
    (1, "ARROW", "Arrow", "Use closed arrow style"),
    (2, "ARROW_OPEN", "Open Arrow", "Use open arrow style"),
    (
        3,
        "ARROW_OPEN_INVERTED",
        "Segment",
        "Use perpendicular segment style",
    ),
    (4, "DIAMOND", "Square", "Use square style"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RnaProp {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub default_f32: f32,
    pub range: (f32, f32),
    pub hidden_skip_save: bool,
}

pub const RNA_PROPS: &[RnaProp] = &[
    RnaProp {
        name: "mode",
        label: "Mode",
        kind: "enum",
        default_f32: 0.0,
        range: (0.0, 3.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "arrowstyle_start",
        label: "Start Arrow Style",
        kind: "enum_arrow",
        default_f32: 0.0,
        range: (0.0, 4.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "arrowstyle_end",
        label: "End Arrow Style",
        kind: "enum_arrow",
        default_f32: 0.0,
        range: (0.0, 4.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "use_stabilizer",
        label: "Stabilize Stroke",
        kind: "bool",
        default_f32: 0.0,
        range: (0.0, 1.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "stabilizer_factor",
        label: "Stabilizer Stroke Factor",
        kind: "float",
        default_f32: 0.75,
        range: (0.0, 1.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "stabilizer_radius",
        label: "Stabilizer Stroke Radius",
        kind: "int_pixel",
        default_f32: 35.0,
        range: (0.0, 200.0),
        hidden_skip_save: false,
    },
    RnaProp {
        name: "stroke",
        label: "Stroke",
        kind: "collection_operator_stroke_element",
        default_f32: 0.0,
        range: (0.0, 0.0),
        hidden_skip_save: true,
    },
    RnaProp {
        name: "wait_for_input",
        label: "Wait for Input",
        kind: "bool",
        default_f32: 1.0,
        range: (0.0, 1.0),
        hidden_skip_save: true,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(_: &PaintSession, m: [f32; 2]) -> [f32; 3] {
        [m[0], m[1], 0.0]
    }

    #[test]
    fn poll_and_session_init() {
        assert!(draw_poll(true, true).is_ok());
        assert_eq!(draw_poll(false, true), Err("Active region not set"));
        let mut input = SessionInitInput {
            space: SpaceType::Sequence,
            has_area: true,
            region_has_data: true,
            seq_preview_image: false,
            clip_present: false,
            clip_source_track: false,
            clip_marker_present: false,
            annotation_data_present: true,
        };
        assert_eq!(session_initdata(&input), Err(PaintStatus::Error));
        input.seq_preview_image = true;
        assert_eq!(session_initdata(&input), Ok(AlignSource::V2d));
        input.space = SpaceType::View3d;
        assert_eq!(session_initdata(&input), Ok(AlignSource::V3d));
    }

    #[test]
    fn filtermval_thresholds() {
        let mut s = PaintSession::default();
        assert!(s.stroke_filtermval([0.0, 0.0], [0.0, 0.0])); // empty buffer
        s.buffer.push(BufferPoint {
            m_xy: [0.0, 0.0],
            pressure: 1.0,
            time: 0.0,
        });
        assert!(!s.stroke_filtermval([1.0, 1.0], [0.0, 0.0]));
        assert!(s.stroke_filtermval([5.0, 0.0], [0.0, 0.0]));
        s.flags |= paint_flag::USE_STABILIZER_TEMP;
        s.mvalo = [0.0, 0.0];
        assert!(!s.stroke_filtermval([10.0, 0.0], [0.0, 0.0]));
        assert!(s.stroke_filtermval([40.0, 0.0], [0.0, 0.0]));
    }

    #[test]
    fn straight_stroke_with_arrow() {
        let mut s = PaintSession::default();
        s.paintmode = PaintMode::DrawStraight;
        s.buffer_sflag = stroke_flag::USE_ARROW_END;
        s.arrow_end_style = ArrowStyle::Closed;
        s.stroke_addpoint([0.0, 0.0], 1.0, convert);
        s.stroke_addpoint([100.0, 0.0], 1.0, convert);
        s.stroke_addpoint([100.0, 50.0], 1.0, convert); // end moves
        assert_eq!(s.buffer.len(), 2);
        let strokes = s.stroke_newfrombuffer(convert);
        assert_eq!(strokes.len(), 2); // main + arrow head
        assert_eq!(strokes[0].points.len(), 2);
        assert_eq!(strokes[1].points.len(), 4);
        assert!(s.stroke_added_check());
    }

    #[test]
    fn freehand_and_smooth() {
        let mut s = PaintSession::default();
        s.paintmode = PaintMode::Draw;
        for i in 0..6 {
            s.stroke_addpoint([i as f32 * 10.0, (i % 2) as f32 * 4.0], 0.8, convert);
        }
        let strokes = s.stroke_newfrombuffer(convert);
        assert_eq!(strokes[0].points.len(), 6);
        assert_eq!(strokes[0].points[0].pressure, 0.8);
    }

    #[test]
    fn eraser_islands() {
        let stroke = Stroke {
            points: (0..7)
                .map(|i| StrokePoint {
                    co: [i as f32, 0.0, 0.0],
                    pressure: 1.0,
                    time: 0.0,
                    flag: if i == 3 { 1 } else { 0 },
                })
                .collect(),
            flag: 0,
        };
        let parts = delete_tagged_points(&stroke, 1, 1, false);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].points.len(), 3);
        // All tagged: stroke deleted entirely.
        let mut all = stroke.clone();
        for p in &mut all.points {
            p.flag = 1;
        }
        assert!(delete_tagged_points(&all, 1, 1, false).is_empty());
        // Limit drops single-point islands.
        let mut sparse = stroke.clone();
        for (i, p) in sparse.points.iter_mut().enumerate() {
            p.flag = if i % 2 == 0 { 0 } else { 1 };
        }
        assert!(delete_tagged_points(&sparse, 1, 1, false).is_empty());
    }

    #[test]
    fn eraser_apply_radius() {
        let stroke = Stroke {
            points: (0..5)
                .map(|i| StrokePoint {
                    co: [i as f32 * 10.0, 0.0, 0.0],
                    pressure: 1.0,
                    time: 0.0,
                    flag: 0,
                })
                .collect(),
            flag: 0,
        };
        let projected = vec![(0..5)
            .map(|i| Some([i as f32 * 10.0, 0.0]))
            .collect::<Vec<_>>()];
        let out = eraser_apply(vec![stroke], &projected, [20.0, 0.0], 5);
        assert_eq!(out.len(), 2);
        assert!(eraser_is_occluded(true, true, Some(0.5), 0.9));
        assert!(!eraser_is_occluded(true, true, Some(0.5), 0.1));
        assert!(!eraser_is_occluded(false, true, Some(0.5), 0.9));
    }

    #[test]
    fn initstroke_locked_and_eraser_capture() {
        let mut s = PaintSession::default();
        s.layer_locked = true;
        s.paint_initstroke(PaintMode::Draw, false);
        assert_eq!(s.status, PaintStatus::Error);
        let mut s = PaintSession::default();
        s.paint_initstroke(PaintMode::Eraser, false);
        assert_eq!(s.status, PaintStatus::Capture);
        let mut s = PaintSession::default();
        let actions = s.paint_initstroke(PaintMode::Draw, true);
        assert!(actions.contains(&PaintAction::EnsureFrame { copy_previous: true }));
    }

    #[test]
    fn modal_flow_and_invoke() {
        let mut s = PaintSession::default();
        let (status, _) = invoke(&mut s, PaintMode::Draw, true, false, false, false);
        assert_eq!(status, OperatorStatus::RunningModal);
        assert_eq!(s.status, PaintStatus::Idling);
        assert_eq!(
            modal_event(&mut s, PaintEvent::NdofMotion, PaintMode::Draw),
            OperatorStatus::PassThrough
        );
        modal_event(&mut s, PaintEvent::RightPress, PaintMode::Draw);
        assert_eq!(s.paintmode, PaintMode::Eraser);
        assert_eq!(
            modal_event(&mut s, PaintEvent::LeftRelease, PaintMode::Draw),
            OperatorStatus::Finished
        );
        assert_eq!(s.paintmode, PaintMode::Draw); // eraser was temporary
        let actions = exit(&mut s, false);
        assert!(actions.contains(&PaintAction::StoreEraserRadius(s.radius)));
    }

    #[test]
    fn convertcoords_canvas_and_subrect() {
        let mut s = PaintSession::default();
        s.region_size = [200, 100];
        assert_eq!(s.convertcoords([100.0, 50.0], None, None), [50.0, 50.0, 0.0]);
        s.subrect = Some([50.0, 0.0, 150.0, 100.0]);
        assert_eq!(s.convertcoords([100.0, 50.0], None, None), [50.0, 50.0, 0.0]);
        s.buffer_sflag = stroke_flag::SPACE_3D;
        assert_eq!(
            s.convertcoords([0.0, 0.0], Some([1.0, 2.0, 3.0]), None),
            [1.0, 2.0, 3.0]
        );
    }
}
