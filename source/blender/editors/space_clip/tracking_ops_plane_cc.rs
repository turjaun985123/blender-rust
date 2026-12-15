//! Rust port of `source/blender/editors/space_clip/tracking_ops_plane.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_plane.cc";
pub const ORIGINAL_LINES: u32 = 358;
pub const STATUS: &str = "written-partial: homography estimation from point tracks is external; corner slide/modal and creation validation ported";

// DNA_tracking_types.h, verified.
pub const PLANE_MARKER_DISABLED: i32 = 1 << 0;
pub const PLANE_TRACK_SELECT: i32 = 1 << 0;
pub const PLANE_TRACK_HIDDEN: i32 = 1 << 1;
pub const PLANE_TRACK_LOCKED: i32 = 1 << 2;
pub const PLANE_TRACK_AUTOKEY: i32 = 1 << 3;
pub const OPERATORS: &[(&str, &str)] = &[("CLIP_OT_create_plane_track", "Create Plane Track"),
    ("CLIP_OT_slide_plane_marker", "Slide Plane Marker")];
#[derive(Clone, Copy, Debug, Default)]
pub struct PlaneMarker { pub frame: i32, pub corners: [[f32; 2]; 4], pub flag: i32 }
#[derive(Clone, Debug)]
pub struct PlaneTrack { pub name: String, pub flag: i32, pub markers: Vec<PlaneMarker>,
    pub point_track_names: [String; 4] }
impl PlaneTrack {
    pub fn marker_at(&self, frame: i32) -> Option<&PlaneMarker> {
        self.markers.iter().find(|m| m.frame == frame) }
    pub fn marker_at_mut(&mut self, frame: i32) -> Option<&mut PlaneMarker> {
        self.markers.iter_mut().find(|m| m.frame == frame) }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CreateError { NeedFourSelected, DuplicateName }
/// Creating a plane track needs exactly four selected point tracks; the
/// initial marker corners come from those tracks' positions at the frame.
pub fn create_plane_track_tracks_exec(existing: &[PlaneTrack], selected: &[(String, [f32; 2])],
    frame: i32, name: &str) -> Result<PlaneTrack, CreateError> {
    if selected.len() != 4 { return Err(CreateError::NeedFourSelected); }
    if existing.iter().any(|p| p.name == name) { return Err(CreateError::DuplicateName); }
    let mut corners = [[0.0; 2]; 4];
    let mut names: [String; 4] = Default::default();
    for i in 0..4 { corners[i] = selected[i].1; names[i] = selected[i].0.clone(); }
    Ok(PlaneTrack { name: name.to_string(), flag: PLANE_TRACK_SELECT | PLANE_TRACK_AUTOKEY,
        markers: vec![PlaneMarker { frame, corners, flag: 0 }], point_track_names: names })
}
/// Slide state: which corner (or whole marker, -1) is being dragged.
#[derive(Clone, Debug)]
pub struct SlidePlaneMarkerData { pub plane_track: usize, pub corner: i32,
    pub original: PlaneMarker, pub cancelled: bool }
pub fn tracking_plane_marker_check_slide(track: &PlaneTrack, frame: i32) -> bool {
    track.flag & PLANE_TRACK_LOCKED == 0 && track.marker_at(frame).is_some() }
pub fn slide_plane_marker_invoke(track: &PlaneTrack, index: usize, frame: i32, corner: i32)
    -> Option<SlidePlaneMarkerData> {
    if !tracking_plane_marker_check_slide(track, frame) { return None; }
    Some(SlidePlaneMarkerData { plane_track: index, corner,
        original: *track.marker_at(frame)?, cancelled: false })
}
/// Apply a mouse delta: one corner moves, or all four for a whole-marker slide.
pub fn slide_plane_marker_modal(data: &SlidePlaneMarkerData, track: &mut PlaneTrack,
    frame: i32, delta: [f32; 2]) {
    if let Some(m) = track.marker_at_mut(frame) {
        if (0..4).contains(&data.corner) {
            let c = &mut m.corners[data.corner as usize];
            c[0] = data.original.corners[data.corner as usize][0] + delta[0];
            c[1] = data.original.corners[data.corner as usize][1] + delta[1];
        } else {
            for i in 0..4 { m.corners[i] = [data.original.corners[i][0] + delta[0],
                                            data.original.corners[i][1] + delta[1]]; }
        }
    }
}
pub fn cancel_mouse_slide_plane_marker(data: &SlidePlaneMarkerData, track: &mut PlaneTrack, frame: i32) {
    if let Some(m) = track.marker_at_mut(frame) { *m = data.original; }
}
/// Bilinear map of a unit-square point through the marker corners; this is
/// the stand-in for the homography refresh after a slide.
pub fn slide_plane_marker_update_homographies(marker: &PlaneMarker, uv: [f32; 2]) -> [f32; 2] {
    let [a, b, c, d] = marker.corners; // BL, BR, TR, TL order as stored
    let (u, v) = (uv[0], uv[1]);
    [ (1.0-u)*(1.0-v)*a[0] + u*(1.0-v)*b[0] + u*v*c[0] + (1.0-u)*v*d[0],
      (1.0-u)*(1.0-v)*a[1] + u*(1.0-v)*b[1] + u*v*c[1] + (1.0-u)*v*d[1] ]
}
/// Signed area sign detects a self-intersecting (bow-tie) corner order.
pub fn corners_are_convex(marker: &PlaneMarker) -> bool {
    let mut sign = 0.0f32;
    for i in 0..4 {
        let p = marker.corners[i]; let q = marker.corners[(i + 1) % 4]; let r = marker.corners[(i + 2) % 4];
        let cross = (q[0]-p[0])*(r[1]-q[1]) - (q[1]-p[1])*(r[0]-q[0]);
        if cross != 0.0 { if sign == 0.0 { sign = cross; } else if cross.signum() != sign.signum() { return false; } }
    } true
}
#[cfg(test)]
mod tests { use super::*;
    fn sel() -> Vec<(String,[f32;2])> { vec![("a".into(),[0.0,0.0]),("b".into(),[1.0,0.0]),
        ("c".into(),[1.0,1.0]),("d".into(),[0.0,1.0])] }
    #[test] fn create_slide_cancel() {
        assert_eq!(create_plane_track_tracks_exec(&[], &sel()[..3], 1, "P").unwrap_err(),
            CreateError::NeedFourSelected);
        let mut p = create_plane_track_tracks_exec(&[], &sel(), 1, "P").unwrap();
        let data = slide_plane_marker_invoke(&p, 0, 1, 2).unwrap();
        slide_plane_marker_modal(&data, &mut p, 1, [0.5, 0.0]);
        assert_eq!(p.marker_at(1).unwrap().corners[2], [1.5, 1.0]);
        cancel_mouse_slide_plane_marker(&data, &mut p, 1);
        assert_eq!(p.marker_at(1).unwrap().corners[2], [1.0, 1.0]);
        assert!(corners_are_convex(p.marker_at(1).unwrap()));
        assert_eq!(slide_plane_marker_update_homographies(p.marker_at(1).unwrap(), [0.5,0.5]), [0.5,0.5]);
    }
}
