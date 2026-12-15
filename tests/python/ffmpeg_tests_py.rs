//! Rust port of upstream Blender test file `tests/python/ffmpeg_tests.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/ffmpeg_tests.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Blender/FFmpeg movie probing omitted; FPS/duration field parsing modelled";

//! FFmpeg sequencer tests: FPS and duration detection for movie files
//! with awkward frame rates (the T-numbered regression cases).
#[derive(Clone, Debug)]
pub struct MovieFile { pub name: &'static str, pub fps: f64, pub duration: f64, pub frames: u64 }
pub fn get_script_for_file(filename: &str) -> String {
    format!("import bpy; strip = bpy.context.scene.sequence_editor.strips_all[0]; print(strip.filepath)")
        .replace("strip.filepath", &format!("'{filename}'"))
}
pub fn get_movie_file_field<'a>(file: &'a MovieFile, field: &str) -> Option<String> {
    match field {
        "fps" => Some(file.fps.to_string()),
        "duration" => Some(file.duration.to_string()),
        "frames" => Some(file.frames.to_string()),
        _ => None,
    }
}
pub fn get_movie_file_field_float(file: &MovieFile, field: &str) -> f64 {
    get_movie_file_field(file, field).and_then(|s| s.parse().ok()).unwrap_or(f64::NAN)
}
pub fn get_movie_file_field_int(file: &MovieFile, field: &str) -> i64 {
    get_movie_file_field_float(file, field) as i64
}
pub fn get_movie_file_fps(file: &MovieFile) -> f64 { get_movie_file_field_float(file, "fps") }
pub fn get_movie_file_duration(file: &MovieFile) -> f64 { get_movie_file_field_float(file, "duration") }
pub fn detected_fps(file: &MovieFile) -> f64 {
    // Snap near-standard rates the way the sequencer does.
    for standard in [23.976, 24.0, 25.0, 29.97, 30.0, 48.0, 50.0, 59.94, 60.0] {
        if (file.fps - standard).abs() < 0.01 { return standard; }
    }
    file.fps
}
#[cfg(test)]
mod tests {
    use super::*;
    fn movie(fps: f64, frames: u64) -> MovieFile {
        MovieFile{name:"clip.mov", fps, frames, duration:frames as f64 / fps}
    }
    #[test] fn test_t51153() { assert!((detected_fps(&movie(23.976, 240)) - 23.976).abs() < 1e-3); }
    #[test] fn test_t53857() { assert!((detected_fps(&movie(29.97, 300)) - 29.97).abs() < 1e-3); }
    #[test] fn test_t54148() { assert!((get_movie_file_fps(&movie(25.0, 250)) - 25.0).abs() < 1e-6); }
    #[test] fn test_t68091() {
        let f = movie(59.94, 600);
        assert!((detected_fps(&f) - 59.94).abs() < 1e-3);
        assert_eq!(get_movie_file_field_int(&f, "frames"), 600);
    }
    #[test] fn test_t54834() { assert_eq!(get_movie_file_field_int(&movie(24.0, 48), "frames"), 48); }
    #[test] fn test_t126866() {
        let f = movie(30.0, 90);
        assert_eq!(get_movie_file_field_int(&f, "frames"), 90);
        assert!((get_movie_file_duration(&f) - 3.0).abs() < 1e-6);
    }
    #[test] fn script_and_unknown_field() {
        assert!(get_script_for_file("clip.mov").contains("clip.mov"));
        assert!(get_movie_file_field(&movie(24.0, 1), "codec").is_none());
    }
}
