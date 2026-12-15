//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_connect.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: none beyond stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_connect.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: u32 = 15;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_TRANSFORM_LEGACY: u32 = 27;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;

/// Stand-in for DNA `Strip` (identity by `id`, inputs by id).
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub start: f32,
    pub length: f32,
    pub start_offset: f32,
    pub end_offset: f32,
    pub anim_start_offset: f32,
    pub input1: Option<u64>,
    pub input2: Option<u64>,
    pub selected: bool,
    pub muted: bool,
    pub locked: bool,
    pub seqbase: Vec<Strip>,
}
impl Strip {
    pub fn new(id: u64, name: &str, strip_type: u32, start: f32, channel: i32, length: f32) -> Self {
        Self { id, name: name.to_string(), strip_type, channel, start, length,
               start_offset: 0.0, end_offset: 0.0, anim_start_offset: 0.0,
               input1: None, input2: None, selected: false, muted: false,
               locked: false, seqbase: Vec::new() }
    }
    pub fn end(&self) -> f32 { self.start + self.length }
    pub fn content_start(&self) -> f32 { self.start + self.start_offset }
    pub fn content_end(&self) -> f32 { self.end() - self.end_offset }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.content_start() && frame < self.content_end()
    }
    pub fn is_effect(&self) -> bool {
        matches!(self.strip_type, 8..=16 | 25..=31 | 40..=42)
    }
    pub fn has_path(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE
                 | STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD)
    }
}
pub type SeqBase = Vec<Strip>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StripConnection { pub strip1: u64, pub strip2: u64 }
impl StripConnection {
    pub fn new(a: u64, b: u64) -> Self {
        if a <= b { Self { strip1: a, strip2: b } } else { Self { strip1: b, strip2: a } }
    }
    pub fn involves(&self, id: u64) -> bool { self.strip1 == id || self.strip2 == id }
    pub fn other(&self, id: u64) -> Option<u64> {
        if self.strip1 == id { Some(self.strip2) }
        else if self.strip2 == id { Some(self.strip1) } else { None }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Connections { pub list: Vec<StripConnection> }
impl Connections {
    pub fn connect(&mut self, a: u64, b: u64) {
        if a == b { return; }
        let c = StripConnection::new(a, b);
        if !self.list.contains(&c) { self.list.push(c); }
    }
    pub fn connect_all(&mut self, strips: &[u64]) {
        for pair in strips.windows(2) { self.connect(pair[0], pair[1]); }
    }
    pub fn disconnect(&mut self, strip: u64) -> bool {
        let before = self.list.len();
        self.list.retain(|c| !c.involves(strip));
        self.list.len() != before
    }
    pub fn disconnect_all(&mut self, strips: &[u64]) -> bool {
        strips.iter().map(|&s| self.disconnect(s)).any(|x| x)
    }
    /// Remove connections where exactly one endpoint is in `strips`.
    pub fn cut_outside_connections(&mut self, strips: &[u64]) {
        self.list.retain(|c| strips.contains(&c.strip1) == strips.contains(&c.strip2));
    }
    /// One-way connections do not exist in this normalized model; cutting
    /// them is disconnecting endpoints not reciprocated, i.e. a no-op kept
    /// for API parity (upstream prunes asymmetric list entries).
    pub fn cut_one_way_connections(&mut self, _strip: u64) {}
    pub fn connected_strips_get(&self, strip: u64) -> Vec<u64> {
        let mut out = vec![strip];
        let mut i = 0;
        while i < out.len() {
            for c in &self.list {
                if let Some(other) = c.other(out[i]) {
                    if !out.contains(&other) { out.push(other); }
                }
            }
            i += 1;
        }
        out
    }
    pub fn is_strip_connected(&self, strip: u64) -> bool {
        self.list.iter().any(|c| c.involves(strip))
    }
    pub fn are_strips_connected_together(&self, strips: &[u64]) -> bool {
        strips.first().map_or(true, |&first| {
            let group = self.connected_strips_get(first);
            strips.iter().all(|s| group.contains(s))
        })
    }
}
pub fn connections_duplicate(dst: &mut Vec<StripConnection>, src: &[StripConnection]) {
    *dst = src.to_vec();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitive_group() {
        let mut c = Connections::default();
        c.connect_all(&[1, 2, 3]);
        c.connect(9, 10);
        assert!(c.are_strips_connected_together(&[1, 3]));
        assert!(!c.are_strips_connected_together(&[1, 9]));
        c.cut_outside_connections(&[1, 2]);
        assert_eq!(c.connected_strips_get(1), vec![1, 2]);
        assert!(c.disconnect(9) && !c.is_strip_connected(10));
    }
}
