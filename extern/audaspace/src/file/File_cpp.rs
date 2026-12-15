//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/file/File.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/file/File.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 53;

/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Interleaved sample format: sample rate in Hz and channel count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Specs { pub rate: u32, pub channels: u32 }
impl Specs {
    pub fn new(rate: u32, channels: u32) -> Self {
        assert!(rate > 0, "sample rate must be positive");
        assert!(channels > 0, "channel count must be positive");
        Self { rate, channels }
    }
    pub fn frame_size(&self) -> usize { self.channels as usize }
}
impl Default for Specs { fn default() -> Self { Self { rate: 48_000, channels: 2 } } }

/// One stream found inside a media file.
#[derive(Clone, Debug, PartialEq)]
pub struct StreamInfo {
    pub index: usize, pub specs: Specs, pub duration_seconds: f64, pub is_audio: bool,
}
/// A media file: path plus the streams a probe found in it.
#[derive(Clone, Debug)]
pub struct File { path: String, streams: Vec<StreamInfo> }
impl File {
    pub fn new(path: impl Into<String>) -> Self { Self { path: path.into(), streams: Vec::new() } }
    pub fn path(&self) -> &str { &self.path }
    pub fn extension(&self) -> Option<&str> {
        self.path.rsplit('.').next().filter(|e| *e != self.path)
    }
    /// Record probed streams (the probing itself lives in FileManager inputs).
    pub fn set_streams(&mut self, streams: Vec<StreamInfo>) { self.streams = streams; }
    pub fn query_streams(&self) -> &[StreamInfo] { &self.streams }
    pub fn audio_streams(&self) -> Vec<&StreamInfo> {
        self.streams.iter().filter(|s| s.is_audio).collect()
    }
    /// Create a reader description for stream `index`, if it is audio.
    pub fn create_reader(&self, index: usize) -> Option<StreamInfo> {
        self.streams.get(index).filter(|s| s.is_audio).cloned()
    }
    pub fn first_audio_reader(&self) -> Option<StreamInfo> {
        self.streams.iter().find(|s| s.is_audio).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn streams() {
        let mut f = File::new("song.ogg");
        assert_eq!(f.extension(), Some("ogg"));
        f.set_streams(vec![
            StreamInfo{index:0,specs:Specs::default(),duration_seconds:3.0,is_audio:false},
            StreamInfo{index:1,specs:Specs::default(),duration_seconds:3.0,is_audio:true}]);
        assert_eq!(f.first_audio_reader().unwrap().index, 1);
        assert!(f.create_reader(0).is_none());
    }
}
