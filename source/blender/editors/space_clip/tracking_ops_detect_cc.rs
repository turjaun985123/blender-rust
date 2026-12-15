// Rust port of `source/blender/editors/space_clip/tracking_ops_detect.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_detect.cc";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: Harris detector itself (BKE_tracking_detect_harris) and grease-pencil mask rasterisation are external; candidate filtering/placement logic ported";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement { Frame = 0, InsideGpencil = 1, OutsideGpencil = 2 }
pub const PLACEMENT_ITEMS: &[(i32, &str, &str)] = &[(0,"FRAME","Whole Frame"),
    (1,"INSIDE_GPENCIL","Inside Annotated Area"), (2,"OUTSIDE_GPENCIL","Outside Annotated Area")];
#[derive(Clone, Copy, Debug)]
pub struct DetectProps { pub placement: Placement, pub margin: i32, pub threshold: f32, pub min_distance: i32 }
impl Default for DetectProps { fn default() -> Self {
    Self { placement: Placement::Frame, margin: 16, threshold: 0.5, min_distance: 120 } } }
pub const OPERATOR: (&str, &str, &str) = ("CLIP_OT_detect_features", "Detect Features",
    "Automatically detect features and place markers to track");
pub const OP_FLAG_REGISTER_UNDO: u32 = 0b11;
/// A detector candidate in pixel coordinates with a Harris response.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate { pub x: f32, pub y: f32, pub response: f32, pub inside_annotation: bool }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DetectError { NoClipFrame }
/// Active annotation layer = first layer flagged active (GP_LAYER_ACTIVE = 1<<0 upstream legacy).
pub fn detect_get_layer(active_flags: &[bool]) -> Option<usize> { active_flags.iter().position(|&a| a) }
/// Port of the exec filtering: valid frame required, existing tracks are
/// deselected by the caller, threshold is scaled by 1/100000 for the detector,
/// candidates must clear margin, threshold and pairwise min-distance
/// (strongest response first), and honour annotation placement.
pub fn detect_features_exec(props: &DetectProps, frame: Option<(i32, i32)>,
    mut candidates: Vec<Candidate>, has_active_layer: bool) -> Result<Vec<Candidate>, DetectError> {
    let (w, h) = frame.ok_or(DetectError::NoClipFrame)?;
    let scaled = props.threshold / 100_000.0;
    candidates.retain(|c| c.response >= scaled
        && c.x >= props.margin as f32 && c.y >= props.margin as f32
        && c.x <= (w - props.margin) as f32 && c.y <= (h - props.margin) as f32
        && match props.placement {
            Placement::Frame => true,
            // Without an annotation layer upstream passes a null layer and
            // detection is unconstrained by it.
            Placement::InsideGpencil => !has_active_layer || c.inside_annotation,
            Placement::OutsideGpencil => !has_active_layer || !c.inside_annotation,
        });
    candidates.sort_by(|a, b| b.response.partial_cmp(&a.response).unwrap_or(std::cmp::Ordering::Equal));
    let mut kept: Vec<Candidate> = Vec::new();
    let min2 = (props.min_distance as f32).powi(2);
    for c in candidates {
        if kept.iter().all(|k| (k.x - c.x).powi(2) + (k.y - c.y).powi(2) >= min2) { kept.push(c); }
    }
    Ok(kept)
}
#[cfg(test)]
mod tests { use super::*;
    fn cand(x: f32, y: f32, r: f32) -> Candidate { Candidate { x, y, response: r, inside_annotation: false } }
    #[test] fn margin_and_distance_filter() {
        let p = DetectProps::default();
        let out = detect_features_exec(&p, Some((1000, 1000)),
            vec![cand(10.0, 500.0, 1.0), cand(500.0, 500.0, 1.0), cand(520.0, 500.0, 0.9)], false).unwrap();
        assert_eq!(out.len(), 1); assert_eq!(out[0].x, 500.0);
    }
    #[test] fn no_frame_cancels() {
        assert_eq!(detect_features_exec(&DetectProps::default(), None, vec![], false),
            Err(DetectError::NoClipFrame));
    }
}
