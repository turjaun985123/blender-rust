//! Rust equivalent of Blender `transform_convert_tracking_curves.cc`:
//! transform tracking markers in the clip curves editor, where the Y value
//! is marker speed (position delta over frame delta, scaled by clip size).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_tracking_curves.cc";
pub const ORIGINAL_LINES: u32 = 310;
pub const STATUS: &str = "written-partial: depsgraph tagging reduced to returned update flags";

pub const TD_SELECTED: u32 = 1 << 0;
pub const MARKER_TRACKED: u32 = 1 << 2;
pub const SELECT: u32 = 1 << 0;
pub const TRACK_LOCKED: u32 = 1 << 1;

#[derive(Clone, Copy, Debug, Default)]
pub struct Marker {
    pub pos: [f32; 2],
    pub flag: u32,
    pub framenr: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub flag: u32,
    pub markers: Vec<Marker>,
    pub view_selected: bool,
}

#[derive(Clone, Debug)]
pub struct TransDataTrackingCurves {
    pub flag: u32,
    pub prev_pos: [f32; 2],
    pub scale: f32,
    pub coord: i16,
    pub track: usize,
    pub marker_index: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    /// [framenr, speed, 0]
    pub loc: [f32; 3],
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub dist: f32,
    /// Axis matrix: only Z is identity, X/Y zeroed as upstream.
    pub axismtx: [[f32; 3]; 3],
}
#[derive(Clone, Debug, Default)]
pub struct CurvesTransData {
    pub data: Vec<TransData>,
    pub custom: Vec<TransDataTrackingCurves>,
}

/// Initialize one element from a marker and its predecessor. Clears the
/// tracked flag on the marker (saved in the custom data for cancel).
pub fn marker_to_trans_curve_data_init(
    track_idx: usize,
    marker_index: usize,
    marker: &mut Marker,
    prev_marker: &Marker,
    coord: i16,
    size: f32,
) -> (TransData, TransDataTrackingCurves) {
    let frames_delta = (marker.framenr - prev_marker.framenr) as f32;
    let saved_flag = marker.flag;
    marker.flag &= !MARKER_TRACKED;
    let c = coord as usize;
    let loc = [
        marker.framenr as f32,
        (marker.pos[c] - prev_marker.pos[c]) * size / frames_delta,
        0.0,
    ];
    let mut axismtx = [[0.0f32; 3]; 3];
    axismtx[2][2] = 1.0;
    (
        TransData { flag: TD_SELECTED, loc, iloc: loc, center: loc, dist: 0.0, axismtx },
        TransDataTrackingCurves {
            flag: saved_flag,
            prev_pos: prev_marker.pos,
            scale: 1.0 / size * frames_delta,
            coord,
            track: track_idx,
            marker_index,
        },
    )
}

/// Create elements for every selected, unlocked track marker that has a
/// predecessor, for both coordinates when both curves are shown.
pub fn create_trans_tracking_curves_data(
    tracks: &mut [Track],
    show_x: bool,
    show_y: bool,
    clip_size: [f32; 2],
) -> CurvesTransData {
    let mut out = CurvesTransData::default();
    for (ti, track) in tracks.iter_mut().enumerate() {
        if !track.view_selected || track.flag & TRACK_LOCKED != 0 {
            continue;
        }
        for mi in 1..track.markers.len() {
            if track.markers[mi].flag & SELECT == 0 && track.flag & SELECT == 0 {
                continue;
            }
            let prev = track.markers[mi - 1];
            for (coord, show, size) in [(0i16, show_x, clip_size[0]), (1i16, show_y, clip_size[1])] {
                if !show || size == 0.0 {
                    continue;
                }
                let (td, tdt) = marker_to_trans_curve_data_init(ti, mi, &mut track.markers[mi], &prev, coord, size);
                out.data.push(td);
                out.custom.push(tdt);
            }
        }
    }
    out
}

pub fn create_trans_tracking_curves(
    tracks: &mut [Track],
    show_x: bool,
    show_y: bool,
    clip_size: [f32; 2],
) -> CurvesTransData {
    if clip_size[0] == 0.0 || clip_size[1] == 0.0 {
        return CurvesTransData::default();
    }
    create_trans_tracking_curves_data(tracks, show_x, show_y, clip_size)
}

/// Cancel restores saved marker flags.
pub fn cancel_trans_tracking_curves(out: &CurvesTransData, tracks: &mut [Track]) {
    for tdt in &out.custom {
        if let Some(track) = tracks.get_mut(tdt.track) {
            if let Some(marker) = track.markers.get_mut(tdt.marker_index) {
                marker.flag = tdt.flag;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState {
    Running,
    Confirm,
    Cancel,
}

/// Flush speed values back to marker positions:
/// `pos[coord] = prev_pos[coord] + loc_y * scale`.
pub fn flush_trans_tracking_curves(out: &CurvesTransData, tracks: &mut [Track], state: TransState) -> bool {
    if state == TransState::Cancel {
        cancel_trans_tracking_curves(out, tracks);
        return true;
    }
    for (td, tdt) in out.data.iter().zip(out.custom.iter()) {
        if let Some(track) = tracks.get_mut(tdt.track) {
            if let Some(marker) = track.markers.get_mut(tdt.marker_index) {
                let c = tdt.coord as usize;
                marker.pos[c] = tdt.prev_pos[c] + td.loc[1] * tdt.scale;
            }
        }
    }
    true
}

pub fn recalc_data_tracking_curves(state: TransState) -> bool {
    state != TransState::Cancel
}
pub fn special_aftertrans_update_movieclip_for_curves() -> bool {
    true
}

pub struct TransConvertTypeInfo {
    pub has_create: bool,
    pub has_flush: bool,
    pub has_recalc: bool,
    pub has_special_aftertrans: bool,
}
pub const TRANS_CONVERT_TRACKING_CURVES: TransConvertTypeInfo = TransConvertTypeInfo {
    has_create: true,
    has_flush: true,
    has_recalc: true,
    has_special_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn track() -> Track {
        Track {
            flag: SELECT,
            markers: vec![
                Marker { pos: [0.5, 0.5], flag: MARKER_TRACKED, framenr: 1 },
                Marker { pos: [0.6, 0.4], flag: MARKER_TRACKED | SELECT, framenr: 3 },
            ],
            view_selected: true,
        }
    }
    #[test]
    fn speed_value_and_flush_round_trip() {
        let mut tracks = vec![track()];
        let mut out = create_trans_tracking_curves(&mut tracks, true, false, [100.0, 100.0]);
        assert_eq!(out.data.len(), 1);
        // (0.6-0.5)*100/2 = 5 px/frame
        assert!((out.data[0].loc[1] - 5.0).abs() < 1e-4);
        assert_eq!(tracks[0].markers[1].flag & MARKER_TRACKED, 0);
        out.data[0].loc[1] = 10.0;
        flush_trans_tracking_curves(&out, &mut tracks, TransState::Confirm);
        // 0.5 + 10 * (2/100) = 0.7
        assert!((tracks[0].markers[1].pos[0] - 0.7).abs() < 1e-6);
        cancel_trans_tracking_curves(&out, &mut tracks);
        assert_eq!(tracks[0].markers[1].flag & MARKER_TRACKED, MARKER_TRACKED);
    }
    #[test]
    fn zero_clip_size_creates_nothing() {
        let mut tracks = vec![track()];
        assert!(create_trans_tracking_curves(&mut tracks, true, true, [0.0, 100.0]).data.is_empty());
    }
}
