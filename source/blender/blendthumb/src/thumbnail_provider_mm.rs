//! Rust port of upstream Blender file `source/blender/blendthumb/src/thumbnail_provider.mm` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/thumbnail_provider.mm";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: AppKit/QuickLook NSImage, NSError, QLThumbnailReply and NSLog recorded as actions; sizing and error flow implemented";


pub const ERROR_DOMAIN: &str = "org.blenderfoundation.blender.thumbnailer";
pub const ERROR_CODE: i32 = -1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Log(String),                       // NSLog
    OpenReadOnly { path: String },     // BLI_open(O_BINARY|O_RDONLY)
    NewFileReader,
    ExtractThumb,
    CreatePngData,
    MakeNsDataAndImage,                // NSData + NSImage initWithData
    CloseFd,
    MakeError { domain: &'static str, code: i32, message: &'static str },
    ReplyWithContext { width: f64, height: f64 }, // QLThumbnailReply, draws image in rect
    ReplyError,
}

/// FileDescriptorRAII: good() is fd > 0 upstream (fd 0 counts as bad).
#[derive(Debug, Clone, Copy)]
pub struct FileDescriptorRaii { pub fd: i32 }
impl FileDescriptorRaii {
    pub fn new(fd: i32) -> Self { Self { fd } }
    pub fn good(&self) -> bool { self.fd > 0 }
    pub fn get(&self) -> i32 { self.fd }
    /// Destructor: close when good; log on close failure (close() != 0).
    pub fn drop_actions(&self, close_result: i32) -> Vec<Action> {
        if !self.good() { return vec![]; }
        let mut a = vec![Action::CloseFd];
        if close_result != 0 {
            a.push(Action::Log("Blender Thumbnailer Error: Failed to close the blend file.".into()));
        }
        a
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage { Open, Reader, Extract, Png, Image }
pub const STAGE_ERRORS: [(Stage, &str); 4] = [
    (Stage::Open, "Failed to open blend"),
    (Stage::Reader, "Failed to read from blend"),
    (Stage::Extract, "Failed to create thumbnail from file"),
    (Stage::Png, "Failed to create png data from thumbnail"),
];

/// generate_nsimage_for_file control flow given each stage's success.
pub fn generate_image_plan(path: &str, ok: [bool; 4]) -> (bool, Vec<Action>) {
    let steps = [Action::OpenReadOnly { path: path.into() }, Action::NewFileReader,
                 Action::ExtractThumb, Action::CreatePngData];
    let mut acts = Vec::new();
    for (i, step) in steps.into_iter().enumerate() {
        acts.push(step);
        if !ok[i] {
            let msg = STAGE_ERRORS[i].1;
            acts.push(Action::Log(format!("Blender Thumbnailer Error: {msg}")));
            acts.push(Action::MakeError { domain: ERROR_DOMAIN, code: ERROR_CODE, message: msg });
            return (false, acts);
        }
    }
    acts.push(Action::MakeNsDataAndImage);
    (true, acts)
}

/// Fit image inside maximumSize preserving aspect (MIN of the two ratios).
pub fn context_size(image: (f64, f64), maximum: (f64, f64)) -> Option<(f64, f64)> {
    if image.0 <= 0.0 || image.1 <= 0.0 { return None; }
    let scale = (maximum.0 / image.0).min(maximum.1 / image.1);
    Some((image.0 * scale, image.1 * scale))
}

/// provideThumbnailForFileRequest: reply or error, with start/finish logs.
pub fn provide_thumbnail_plan(path: &str, image: Option<(f64, f64)>, maximum: (f64, f64)) -> Vec<Action> {
    let mut acts = vec![Action::Log(format!("Generating thumbnail for {path}"))];
    match image.and_then(|im| context_size(im, maximum)) {
        Some((w, h)) => acts.push(Action::ReplyWithContext { width: w, height: h }),
        None => acts.push(Action::ReplyError),
    }
    acts.push(Action::Log("Thumbnail generation successfully completed".into()));
    acts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fd_and_sizing() {
        assert!(!FileDescriptorRaii::new(0).good());
        assert!(FileDescriptorRaii::new(3).good());
        assert_eq!(context_size((200.0, 100.0), (50.0, 50.0)), Some((50.0, 25.0)));
        assert_eq!(context_size((0.0, 10.0), (50.0, 50.0)), None);
    }
    #[test] fn stage_failure() {
        let (ok, acts) = generate_image_plan("a.blend", [true, true, false, true]);
        assert!(!ok);
        assert!(matches!(acts.last(), Some(Action::MakeError { message: "Failed to create thumbnail from file", .. })));
        assert!(generate_image_plan("a.blend", [true; 4]).0);
    }
}
