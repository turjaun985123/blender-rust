//! Rust port of upstream Blender/audaspace file `extern/audaspace/src/file/FileManager.cpp`.
//!
//! Upstream audaspace is Copyright Jörg Müller and contributors, licensed
//! under the Apache License, Version 2.0 (see the upstream file header);
//! this is an independent reimplementation of its public behaviour, not
//! a verbatim translation. Self-contained: shared audaspace types are
//! defined locally until module wiring dedupes them.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/audaspace/src/file/FileManager.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 116;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: codec plugin loading (ffmpeg/libsndfile) not ported; input/output registry, extension matching and stream query logic ported";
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

/// A registered file-format input (decoder).
#[derive(Clone, Debug)]
pub struct FileInput { pub name: String, pub extensions: Vec<String> }
/// A registered file-format output (encoder).
#[derive(Clone, Debug)]
pub struct FileOutput { pub name: String, pub extensions: Vec<String>, pub specs: Specs }
fn extension_of(path: &str) -> String {
    path.rsplit('.').next().unwrap_or("").to_ascii_lowercase()
}
/// Registry dispatching readers/writers by file extension.
#[derive(Clone, Debug, Default)]
pub struct FileManager { inputs: Vec<FileInput>, outputs: Vec<FileOutput> }
impl FileManager {
    pub fn new() -> Self { Self::default() }
    pub fn register_input(&mut self, name: impl Into<String>, extensions: &[&str]) {
        self.inputs.push(FileInput { name: name.into(),
            extensions: extensions.iter().map(|e| e.to_ascii_lowercase()).collect() });
    }
    pub fn register_output(&mut self, name: impl Into<String>, extensions: &[&str], specs: Specs) {
        self.outputs.push(FileOutput { name: name.into(),
            extensions: extensions.iter().map(|e| e.to_ascii_lowercase()).collect(), specs });
    }
    pub fn inputs(&self) -> &[FileInput] { &self.inputs }
    pub fn outputs(&self) -> &[FileOutput] { &self.outputs }
    /// First input claiming this path's extension.
    pub fn create_reader(&self, path: &str) -> Option<&FileInput> {
        let ext = extension_of(path);
        self.inputs.iter().find(|i| i.extensions.contains(&ext))
    }
    pub fn create_writer(&self, path: &str) -> Option<&FileOutput> {
        let ext = extension_of(path);
        self.outputs.iter().find(|o| o.extensions.contains(&ext))
    }
    /// Streams a path would expose: one audio stream if an input matches.
    pub fn query_streams(&self, path: &str) -> Vec<String> {
        match self.create_reader(path) {
            Some(input) => vec![format!("{}:audio", input.name)],
            None => Vec::new(),
        }
    }
    pub fn supported_extensions(&self) -> Vec<String> {
        let mut all: Vec<String> = self.inputs.iter()
            .flat_map(|i| i.extensions.clone()).collect();
        all.sort(); all.dedup(); all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn dispatch_by_extension() {
        let mut m = FileManager::new();
        m.register_input("sndfile", &["wav","flac"]);
        m.register_output("sndfile", &["wav"], Specs::default());
        assert_eq!(m.create_reader("A.WAV").unwrap().name, "sndfile");
        assert!(m.create_reader("a.mp3").is_none());
        assert_eq!(m.query_streams("a.flac"), vec!["sndfile:audio".to_string()]);
    }
}
