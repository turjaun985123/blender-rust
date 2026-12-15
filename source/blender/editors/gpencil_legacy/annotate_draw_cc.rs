//! Annotation drawing: turns stored annotation strokes (and the live
//! paint buffer) into line/point draw commands per editor space, with
//! onion skins. Mirrors `annotate_draw.cc`; GPU submission recorded as
//! commands, theme colours supplied by the host.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/gpencil_legacy/annotate_draw.cc";
pub const ORIGINAL_LINES: u32 = 958;
pub const STATUS: &str =
    "written-partial: GPU immediate-mode submission, theme colour lookup and scene/clip data sourcing recorded as commands/inputs";

/// `eDrawStrokeFlags`.
pub mod draw_flag {
    pub const NOSTATUS: i32 = 1 << 0;
    pub const ONLY3D: i32 = 1 << 1;
    pub const ONLYV2D: i32 = 1 << 2;
    pub const ONLYI2D: i32 = 1 << 3;
    pub const IEDITHACK: i32 = 1 << 4;
    pub const NO_XRAY: i32 = 1 << 5;
    pub const NO_ONIONS: i32 = 1 << 6;
}

/// Stroke flag bits (`GP_STROKE_*`) read here.
pub mod stroke_flag {
    pub const ERASER: i32 = 1 << 0;
    pub const CYCLIC: i32 = 1 << 1;
    pub const USE_ARROW_START: i32 = 1 << 2;
    pub const USE_ARROW_END: i32 = 1 << 3;
    pub const SPACE_3D: i32 = 1 << 4;
    pub const SPACE_2D: i32 = 1 << 5;
    pub const SPACE_2DIMAGE: i32 = 1 << 6;
}

/// Layer flag bits (`GP_LAYER_*`) read here.
pub mod layer_flag {
    pub const HIDE: i32 = 1 << 0;
    pub const ACTIVE: i32 = 1 << 1;
    pub const NO_XRAY: i32 = 1 << 2;
    pub const ONIONSKIN: i32 = 1 << 3;
    pub const ONIONSKIN_CUSTOM_COLOR: i32 = 1 << 4;
}

/// `GP_FRAME_PAINT`.
pub const FRAME_PAINT: i32 = 1 << 0;

/// Arrow styles (`GP_STROKE_ARROWSTYLE_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ArrowStyle {
    None = 0,
    Segment = 1,
    Closed = 2,
    Open = 3,
    Square = 4,
}

impl ArrowStyle {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Segment,
            2 => Self::Closed,
            3 => Self::Open,
            4 => Self::Square,
            _ => Self::None,
        }
    }
    /// Vertex count reserved for the arrow line strip upstream (the
    /// style value itself is passed as the max vertex count).
    pub fn max_verts(&self) -> i32 {
        *self as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePoint {
    pub co: [f32; 3],
    pub pressure: f32,
}

/// Buffer point (`tGPspoint`) in mouse space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BufferPoint {
    pub m_xy: [f32; 2],
    pub pressure: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub points: Vec<StrokePoint>,
    pub flag: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub framenum: i32,
    pub flag: i32,
    pub strokes: Vec<Stroke>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub info: String,
    pub flag: i32,
    pub onion_flag: i32,
    pub thickness: f32,
    pub color: [f32; 3],
    pub opacity: f32,
    pub gcolor_prev: [f32; 3],
    pub gcolor_next: [f32; 3],
    /// Onion steps before / after; 0 = single neighbour, <0 = none.
    pub gstep: i32,
    pub gstep_next: i32,
    pub frames: Vec<Frame>,
}

impl Layer {
    /// `BKE_annotations_layer_frame_get(..., GP_GETFRAME_USE_PREV)`:
    /// frame at or before `cfra`, latest such.
    pub fn frame_at_or_before(&self, cfra: i32) -> Option<usize> {
        self.frames
            .iter()
            .enumerate()
            .filter(|(_, f)| f.framenum <= cfra)
            .max_by_key(|(_, f)| f.framenum)
            .map(|(i, _)| i)
    }
}

/// Live paint buffer state (`bGPdata_Runtime` fields read here).
#[derive(Clone, Debug, PartialEq)]
pub struct StrokeBuffer {
    pub points: Vec<BufferPoint>,
    pub sflag: i32,
    pub arrow_start: [f32; 8],
    pub arrow_end: [f32; 8],
    pub arrow_start_style: ArrowStyle,
    pub arrow_end_style: ArrowStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    /// One line strip segment run at a constant width.
    LineStrip {
        points: Vec<[f32; 3]>,
        line_width: f32,
        color: [f32; 4],
    },
    Point {
        co: [f32; 3],
        size: f32,
        color: [f32; 4],
    },
    /// Arrow head line strip in 2D buffer space.
    ArrowStrip { points: Vec<[f32; 2]> },
    /// Depth state for no-xray 3D strokes.
    DepthLessEqualWithPolygonOffset,
    DepthNone,
}

/// `annotation_draw_stroke_arrow_buffer` vertex order per style.
pub fn arrow_buffer_points(
    corner: [f32; 2],
    arrow_coords: &[f32; 8],
    style: ArrowStyle,
) -> Vec<[f32; 2]> {
    let p = |i: usize| [arrow_coords[i], arrow_coords[i + 1]];
    match style {
        ArrowStyle::Segment => vec![p(0), p(2)],
        ArrowStyle::Closed => vec![p(0), p(2), p(4), p(0)],
        ArrowStyle::Open => vec![p(0), corner, p(2)],
        ArrowStyle::Square => vec![corner, p(0), p(4), p(6), p(2), corner],
        ArrowStyle::None => Vec::new(),
    }
}

/// Split a point run into constant-width strips at significant pressure
/// changes, duplicating the boundary point so strips join without gaps.
/// `threshold` is 0.2 (2D/buffer) or 0.2/thickness (3D).
fn pressure_strips(
    coords: &[[f32; 3]],
    pressures: &[f32],
    thickness: f32,
    threshold: f32,
    pixel_size: f32,
    color: [f32; 4],
) -> Vec<DrawCommand> {
    if coords.is_empty() {
        return Vec::new();
    }
    let width = |pressure: f32| (pressure * thickness).max(1.0) * pixel_size;
    let mut out = Vec::new();
    let mut strip: Vec<[f32; 3]> = Vec::new();
    let mut cur_pressure = pressures[0];
    for i in 0..coords.len() {
        if (pressures[i] - cur_pressure).abs() > threshold && i > 0 {
            if strip.len() < 2 {
                strip.push(coords[i - 1]);
            }
            out.push(DrawCommand::LineStrip {
                points: std::mem::take(&mut strip),
                line_width: width(cur_pressure),
                color,
            });
            cur_pressure = pressures[i];
            strip.push(coords[i - 1]);
        }
        strip.push(coords[i]);
    }
    if strip.len() < 2 {
        strip.push(*coords.last().unwrap());
    }
    out.push(DrawCommand::LineStrip {
        points: strip,
        line_width: width(cur_pressure),
        color,
    });
    out
}

/// `annotation_calc_2d_stroke_fxy`.
pub fn calc_2d_stroke_fxy(
    pt: [f32; 3],
    sflag: i32,
    offs: [i32; 2],
    win: [i32; 2],
) -> [f32; 2] {
    if sflag & stroke_flag::SPACE_2D != 0 {
        [pt[0], pt[1]]
    } else if sflag & stroke_flag::SPACE_2DIMAGE != 0 {
        [
            pt[0] * win[0] as f32 + offs[0] as f32,
            pt[1] * win[1] as f32 + offs[1] as f32,
        ]
    } else {
        // Canvas strokes are stored as percentages of the region.
        [
            pt[0] / 100.0 * win[0] as f32 + offs[0] as f32,
            pt[1] / 100.0 * win[1] as f32 + offs[1] as f32,
        ]
    }
}

/// `annotation_draw_stroke_buffer`: live stroke preview. Not drawn in
/// 3D/canvas-only passes, nor while erasing.
pub fn draw_stroke_buffer(
    buffer: &StrokeBuffer,
    thickness: i16,
    dflag: i32,
    ink: [f32; 4],
    pixel_size: f32,
) -> Vec<DrawCommand> {
    if buffer.points.is_empty() {
        return Vec::new();
    }
    if dflag & (draw_flag::ONLY3D | draw_flag::ONLYV2D) != 0 {
        return Vec::new();
    }
    if buffer.sflag & stroke_flag::ERASER != 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if buffer.points.len() == 1 {
        let pt = buffer.points[0];
        out.push(DrawCommand::Point {
            co: [pt.m_xy[0], pt.m_xy[1], 0.0],
            size: (thickness as f32 + 2.0) * pt.pressure,
            color: ink,
        });
    } else {
        let coords: Vec<[f32; 3]> = buffer
            .points
            .iter()
            .map(|p| [p.m_xy[0], p.m_xy[1], 0.0])
            .collect();
        let pressures: Vec<f32> = buffer.points.iter().map(|p| p.pressure).collect();
        out.extend(pressure_strips(
            &coords,
            &pressures,
            thickness as f32,
            0.2,
            pixel_size,
            ink,
        ));
    }
    if buffer.points.len() > 1 {
        // Note upstream quirk: end arrow corner uses points[1].
        if buffer.sflag & stroke_flag::USE_ARROW_END != 0
            && buffer.arrow_end_style != ArrowStyle::None
        {
            out.push(DrawCommand::ArrowStrip {
                points: arrow_buffer_points(
                    buffer.points[1].m_xy,
                    &buffer.arrow_end,
                    buffer.arrow_end_style,
                ),
            });
        }
        if buffer.sflag & stroke_flag::USE_ARROW_START != 0
            && buffer.arrow_start_style != ArrowStyle::None
        {
            out.push(DrawCommand::ArrowStrip {
                points: arrow_buffer_points(
                    buffer.points[0].m_xy,
                    &buffer.arrow_start,
                    buffer.arrow_start_style,
                ),
            });
        }
    }
    out
}

/// `annotation_can_draw_stroke`: space flags must match the pass exactly.
pub fn can_draw_stroke(stroke: &Stroke, dflag: i32) -> bool {
    let only3d = dflag & draw_flag::ONLY3D != 0;
    if only3d != (stroke.flag & stroke_flag::SPACE_3D != 0) {
        return false;
    }
    let onlyv2d = dflag & draw_flag::ONLYV2D != 0;
    if onlyv2d != (stroke.flag & stroke_flag::SPACE_2D != 0) {
        return false;
    }
    let onlyi2d = dflag & draw_flag::ONLYI2D != 0;
    if onlyi2d != (stroke.flag & stroke_flag::SPACE_2DIMAGE != 0) {
        return false;
    }
    !stroke.points.is_empty()
}

/// One stored stroke (`annotation_draw_stroke_3d` / `_2d` / `_point`).
pub fn draw_stroke(
    stroke: &Stroke,
    thickness: i16,
    dflag: i32,
    offs: [i32; 2],
    win: [i32; 2],
    color: [f32; 4],
    pixel_size: f32,
) -> Vec<DrawCommand> {
    let is_3d = dflag & draw_flag::ONLY3D != 0;
    if stroke.points.len() == 1 {
        let pt = stroke.points[0];
        let co = if stroke.flag & stroke_flag::SPACE_3D != 0 {
            pt.co
        } else {
            let xy = calc_2d_stroke_fxy(pt.co, stroke.flag, offs, win);
            [xy[0], xy[1], 0.0]
        };
        return vec![DrawCommand::Point {
            co,
            size: (thickness as f32 + 2.0) * pt.pressure,
            color,
        }];
    }
    let pressures: Vec<f32> = stroke.points.iter().map(|p| p.pressure).collect();
    if is_3d {
        let mut coords: Vec<[f32; 3]> = stroke.points.iter().map(|p| p.co).collect();
        let mut pressures = pressures;
        if stroke.flag & stroke_flag::CYCLIC != 0 {
            coords.push(coords[0]);
            pressures.push(pressures[0]);
        }
        pressure_strips(
            &coords,
            &pressures,
            thickness as f32,
            0.2 / thickness as f32,
            pixel_size,
            color,
        )
    } else {
        let coords: Vec<[f32; 3]> = stroke
            .points
            .iter()
            .map(|p| {
                let xy = calc_2d_stroke_fxy(p.co, stroke.flag, offs, win);
                [xy[0], xy[1], 0.0]
            })
            .collect();
        pressure_strips(
            &coords,
            &pressures,
            thickness as f32,
            0.2,
            pixel_size,
            color,
        )
    }
}

/// `annotation_draw_strokes` for one frame.
pub fn draw_strokes(
    frame: &Frame,
    offs: [i32; 2],
    win: [i32; 2],
    dflag: i32,
    thickness: i16,
    color: [f32; 4],
    pixel_size: f32,
) -> Vec<DrawCommand> {
    let mut out = Vec::new();
    for stroke in &frame.strokes {
        if !can_draw_stroke(stroke, dflag) {
            continue;
        }
        let no_xray = dflag & draw_flag::ONLY3D != 0 && dflag & draw_flag::NO_XRAY != 0;
        if no_xray {
            out.push(DrawCommand::DepthLessEqualWithPolygonOffset);
        }
        out.extend(draw_stroke(stroke, thickness, dflag, offs, win, color, pixel_size));
        if no_xray {
            out.push(DrawCommand::DepthNone);
        }
    }
    out
}

/// Onion-skin alpha for a neighbour frame at `distance` with `step`
/// configured steps: `fac * 0.66`, or fixed 1/7 (prev) / 1/4 (next)
/// when step is 0. `None` when out of range / disabled.
pub fn onion_alpha(step: i32, distance: i32, is_prev: bool) -> Option<f32> {
    if step > 0 {
        if distance <= step {
            let fac = 1.0 - distance as f32 / (step + 1) as f32;
            Some(fac * 0.66)
        } else {
            None
        }
    } else if step == 0 {
        Some(if is_prev { 1.0 / 7.0 } else { 1.0 / 4.0 })
    } else {
        None
    }
}

/// `annotation_draw_onionskins`.
pub fn draw_onionskins(
    layer: &Layer,
    frame_index: usize,
    offs: [i32; 2],
    win: [i32; 2],
    dflag: i32,
    theme_prev: [f32; 3],
    theme_next: [f32; 3],
    pixel_size: f32,
) -> Vec<DrawCommand> {
    let frame = &layer.frames[frame_index];
    let thickness = layer.thickness.max(1.0) as i16;
    let mut out = Vec::new();
    let prev_rgb = if layer.onion_flag & layer_flag::ONIONSKIN_CUSTOM_COLOR != 0 {
        layer.gcolor_prev
    } else {
        theme_prev
    };
    // Previous frames, nearest first, stopping beyond the step range.
    let mut prevs: Vec<&Frame> = layer.frames[..frame_index].iter().collect();
    prevs.sort_by_key(|f| -f.framenum);
    for gf in prevs {
        let distance = frame.framenum - gf.framenum;
        match onion_alpha(layer.gstep, distance, true) {
            Some(alpha) => {
                let color = [prev_rgb[0], prev_rgb[1], prev_rgb[2], alpha];
                out.extend(draw_strokes(gf, offs, win, dflag, thickness, color, pixel_size));
                if layer.gstep == 0 {
                    break;
                }
            }
            None => break,
        }
    }
    let next_rgb = if layer.onion_flag & layer_flag::ONIONSKIN_CUSTOM_COLOR != 0 {
        layer.gcolor_next
    } else {
        theme_next
    };
    let mut nexts: Vec<&Frame> = layer.frames[frame_index + 1..].iter().collect();
    nexts.sort_by_key(|f| f.framenum);
    for gf in nexts {
        let distance = gf.framenum - frame.framenum;
        match onion_alpha(layer.gstep_next, distance, false) {
            Some(alpha) => {
                let color = [next_rgb[0], next_rgb[1], next_rgb[2], alpha];
                out.extend(draw_strokes(gf, offs, win, dflag, thickness, color, pixel_size));
                if layer.gstep_next == 0 {
                    break;
                }
            }
            None => break,
        }
    }
    out
}

/// `annotation_draw_data_layers` (+ `annotation_draw_data` state wrap,
/// which is host GPU state: alpha blend, line smooth, depth mask off).
pub fn draw_data_layers(
    layers: &[Layer],
    buffer: Option<&StrokeBuffer>,
    offs: [i32; 2],
    win: [i32; 2],
    cfra: i32,
    dflag: i32,
    theme_prev: [f32; 3],
    theme_next: [f32; 3],
    pixel_size: f32,
) -> Vec<DrawCommand> {
    let mut out = Vec::new();
    for layer in layers {
        if layer.flag & layer_flag::HIDE != 0 {
            continue;
        }
        let Some(frame_index) = layer.frame_at_or_before(cfra) else {
            continue;
        };
        let frame = &layer.frames[frame_index];
        let thickness = layer.thickness.max(1.0) as i16;
        let ink = [layer.color[0], layer.color[1], layer.color[2], layer.opacity];
        let mut layer_dflag = dflag;
        if layer.flag & layer_flag::NO_XRAY != 0 {
            layer_dflag |= draw_flag::NO_XRAY;
        } else {
            layer_dflag &= !draw_flag::NO_XRAY;
        }
        if layer.onion_flag & layer_flag::ONIONSKIN != 0
            && layer_dflag & draw_flag::NO_ONIONS == 0
        {
            out.extend(draw_onionskins(
                layer,
                frame_index,
                offs,
                win,
                layer_dflag,
                theme_prev,
                theme_next,
                pixel_size,
            ));
        }
        out.extend(draw_strokes(
            frame,
            offs,
            win,
            layer_dflag,
            thickness,
            ink,
            pixel_size,
        ));
        if layer.flag & layer_flag::ACTIVE != 0 && frame.flag & FRAME_PAINT != 0 {
            if let Some(buffer) = buffer {
                out.extend(draw_stroke_buffer(buffer, thickness, layer_dflag, ink, pixel_size));
            }
        }
    }
    out
}

/// Editor space kinds the entry points distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType {
    View3d,
    Image,
    Clip,
    Sequence,
    Node,
    Other,
}

/// Draw-flag assembly for `ED_annotation_draw_2dimage`.
pub fn dflag_2dimage(space: SpaceType, has_annotations: bool) -> i32 {
    let mut dflag = draw_flag::NOSTATUS;
    match space {
        SpaceType::Image | SpaceType::Clip => {
            dflag |= draw_flag::ONLYV2D | draw_flag::IEDITHACK;
        }
        SpaceType::Sequence | SpaceType::Node => {
            dflag |= draw_flag::ONLYV2D;
        }
        _ => {
            dflag |= draw_flag::ONLYI2D;
        }
    }
    if !has_annotations {
        dflag |= draw_flag::NO_ONIONS;
    }
    dflag
}

/// Draw-flag assembly for `ED_annotation_draw_view2d`.
pub fn dflag_view2d(space: SpaceType, onlyv2d: bool, has_annotations: bool) -> i32 {
    let mut dflag = 0;
    if matches!(space, SpaceType::Image | SpaceType::Clip) {
        dflag |= draw_flag::IEDITHACK;
    }
    if onlyv2d {
        dflag |= draw_flag::ONLYV2D | draw_flag::NOSTATUS;
    }
    if !has_annotations {
        dflag |= draw_flag::NO_ONIONS;
    }
    dflag
}

/// Draw-flag assembly for `ED_annotation_draw_view3d` (3D strokes pass;
/// the canvas pass uses only NOSTATUS).
pub fn dflag_view3d() -> (i32, i32) {
    (
        draw_flag::ONLY3D | draw_flag::NOSTATUS,
        draw_flag::NOSTATUS,
    )
}

/// `ED_annotation_draw_ex` flags.
pub fn dflag_ex() -> i32 {
    draw_flag::NOSTATUS | draw_flag::ONLYV2D
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(flag: i32, n: usize) -> Stroke {
        Stroke {
            points: (0..n)
                .map(|i| StrokePoint {
                    co: [i as f32, 0.0, 0.0],
                    pressure: 1.0,
                })
                .collect(),
            flag,
        }
    }

    #[test]
    fn can_draw_space_matching() {
        let s3d = stroke(stroke_flag::SPACE_3D, 2);
        assert!(can_draw_stroke(&s3d, draw_flag::ONLY3D));
        assert!(!can_draw_stroke(&s3d, 0));
        let canvas = stroke(0, 2);
        assert!(can_draw_stroke(&canvas, 0));
        assert!(!can_draw_stroke(&canvas, draw_flag::ONLYV2D));
        assert!(!can_draw_stroke(&stroke(0, 0), 0));
    }

    #[test]
    fn fxy_modes() {
        assert_eq!(
            calc_2d_stroke_fxy([5.0, 6.0, 0.0], stroke_flag::SPACE_2D, [0, 0], [100, 100]),
            [5.0, 6.0]
        );
        assert_eq!(
            calc_2d_stroke_fxy([0.5, 0.25, 0.0], stroke_flag::SPACE_2DIMAGE, [10, 20], [100, 200]),
            [60.0, 70.0]
        );
        assert_eq!(
            calc_2d_stroke_fxy([50.0, 25.0, 0.0], 0, [10, 20], [100, 200]),
            [60.0, 70.0]
        );
    }

    #[test]
    fn pressure_strips_split() {
        let mut s = stroke(0, 4);
        s.points[2].pressure = 0.5;
        s.points[3].pressure = 0.5;
        let cmds = draw_stroke(&s, 2, 0, [0, 0], [100, 100], [1.0; 4], 1.0);
        assert_eq!(cmds.len(), 2);
        if let DrawCommand::LineStrip { points, line_width, .. } = &cmds[1] {
            assert_eq!(points.len(), 3); // boundary point duplicated
            assert_eq!(*line_width, 1.0); // max(0.5*2, 1)
        } else {
            panic!("expected strip");
        }
    }

    #[test]
    fn buffer_eraser_and_arrows() {
        let mut buffer = StrokeBuffer {
            points: vec![
                BufferPoint { m_xy: [0.0, 0.0], pressure: 1.0 },
                BufferPoint { m_xy: [10.0, 0.0], pressure: 1.0 },
            ],
            sflag: stroke_flag::USE_ARROW_END,
            arrow_start: [0.0; 8],
            arrow_end: [1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 0.0, 0.0],
            arrow_start_style: ArrowStyle::None,
            arrow_end_style: ArrowStyle::Closed,
        };
        let cmds = draw_stroke_buffer(&buffer, 2, 0, [1.0; 4], 1.0);
        assert!(cmds.iter().any(|c| matches!(c, DrawCommand::ArrowStrip { .. })));
        buffer.sflag |= stroke_flag::ERASER;
        assert!(draw_stroke_buffer(&buffer, 2, 0, [1.0; 4], 1.0).is_empty());
        assert!(draw_stroke_buffer(&buffer, 2, draw_flag::ONLY3D, [1.0; 4], 1.0).is_empty());
    }

    #[test]
    fn onion_alpha_rules() {
        assert_eq!(onion_alpha(0, 5, true), Some(1.0 / 7.0));
        assert_eq!(onion_alpha(0, 5, false), Some(1.0 / 4.0));
        assert_eq!(onion_alpha(-1, 1, true), None);
        let a = onion_alpha(3, 1, true).unwrap();
        assert!((a - 0.75 * 0.66).abs() < 1e-6);
        assert_eq!(onion_alpha(3, 4, true), None);
    }

    #[test]
    fn layers_skip_hidden_and_pick_prev_frame() {
        let layer = Layer {
            info: "L".into(),
            flag: layer_flag::ACTIVE,
            onion_flag: 0,
            thickness: 2.0,
            color: [1.0, 0.0, 0.0],
            opacity: 1.0,
            gcolor_prev: [0.0; 3],
            gcolor_next: [0.0; 3],
            gstep: 0,
            gstep_next: 0,
            frames: vec![
                Frame { framenum: 1, flag: 0, strokes: vec![stroke(0, 2)] },
                Frame { framenum: 10, flag: 0, strokes: vec![stroke(0, 3)] },
            ],
        };
        assert_eq!(layer.frame_at_or_before(5), Some(0));
        assert_eq!(layer.frame_at_or_before(0), None);
        let cmds = draw_data_layers(
            &[layer],
            None,
            [0, 0],
            [100, 100],
            5,
            0,
            [0.0; 3],
            [0.0; 3],
            1.0,
        );
        assert_eq!(cmds.len(), 1);
    }
}
