//! Conversion of `source/blender/render/hydra/preview_engine.cc`: the
//! one override — PreviewEngine::notify_status is intentionally empty,
//! so preview renders never update progress/stats.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/preview_engine.cc";
pub const ORIGINAL_LINES: u32 = 16;
pub const STATUS: &str = "written";

/// Status sink the preview engine writes to: nothing. Kept as a type so
/// the suppression is explicit and testable rather than a missing call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewStatus {
    pub progress: f32,
    pub title: String,
    pub info: String,
}

pub fn notify_status(status: &mut PreviewStatus, _progress: f32,
                     _title: &str, _info: &str) {
    // Empty upstream: previews do not report progress or stats.
    let _ = status;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notify_status_changes_nothing() {
        let mut status = PreviewStatus::default();
        notify_status(&mut status, 0.75, "Scene", "Done: 75%");
        assert_eq!(status, PreviewStatus::default());
    }
}
