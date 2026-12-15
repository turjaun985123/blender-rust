//! Public movie-writing interface: begin/append/end plus output
//! filepath derivation from render settings.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/MOV_write.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

pub const FILE_MAX: usize = 1024;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
}

#[derive(Clone, Debug, Default)]
pub struct ImageFormatData {
    pub imtype: i32,
    pub depth: i32,
    pub media_type: i8,
}

#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub output_path: String,
    pub frs_sec: i32,
    pub frs_sec_base: f32,
    pub use_file_extension: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frames_per_second: f64,
}

#[derive(Clone, Debug, Default)]
pub struct BlenderProject {
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct ReportList {
    pub messages: Vec<(i32, String)>,
}
impl ReportList {
    pub fn error(&mut self, message: impl Into<String>) {
        self.messages.push((2, message.into()));
    }
    pub fn info(&mut self, message: impl Into<String>) {
        self.messages.push((0, message.into()));
    }
}

/// Opaque writer handle (concrete state in movie_write).
#[derive(Clone, Debug, Default)]
pub struct MovieWriter {
    pub filepath: String,
    pub width: i32,
    pub height: i32,
    pub preview: bool,
    pub suffix: String,
    pub frames_written: i64,
    pub started: bool,
}

pub trait MovieWrite {
    fn write_begin(&self, scene: &Scene, project: Option<&BlenderProject>,
                   rd: &RenderData, imf: &ImageFormatData,
                   rectx: i32, recty: i32, reports: &mut ReportList,
                   preview: bool, suffix: &str) -> Option<MovieWriter>;
    fn write_append(&self, writer: &mut MovieWriter, scene: &Scene,
                    project: Option<&BlenderProject>, rd: &RenderData,
                    imf: &ImageFormatData, start_frame: i32, frame: i32,
                    image: &ImBuf, suffix: &str,
                    reports: &mut ReportList) -> bool;
    fn write_end(&self, writer: MovieWriter);
    fn filepath_from_settings(&self, scene: &Scene,
                              project: Option<&BlenderProject>,
                              rd: &RenderData, preview: bool, suffix: &str,
                              reports: &mut ReportList) -> String;
}

/// Join output directory, optional preview/suffix markers and the
/// extension, truncating to FILE_MAX like the C buffer version.
pub fn build_movie_filepath(output_path: &str, preview: bool, suffix: &str,
                            extension: &str) -> String {
    let mut path = output_path.to_string();
    if preview && !path.contains("_preview") {
        path.push_str("_preview");
    }
    if !suffix.is_empty() {
        path.push_str(suffix);
    }
    if !extension.is_empty() && !path.ends_with(extension) {
        path.push_str(extension);
    }
    path.truncate(FILE_MAX - 1);
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filepath_building() {
        assert_eq!(build_movie_filepath("/tmp/out", false, "", ".mp4"),
                   "/tmp/out.mp4");
        assert_eq!(build_movie_filepath("/tmp/out", true, "_L", ".mkv"),
                   "/tmp/out_preview_L.mkv");
    }
}
