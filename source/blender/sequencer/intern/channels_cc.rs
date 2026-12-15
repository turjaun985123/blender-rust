//! Rust port of upstream Blender file `source/blender/sequencer/intern/channels.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/channels.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

//! Timeline channel list handling.

pub const MAX_CHANNELS: i32 = 128;
pub const SEQ_CHANNEL_NONE: u32 = 0;
pub const SEQ_CHANNEL_LOCK: u32 = 1 << 0;
pub const SEQ_CHANNEL_MUTE: u32 = 1 << 1;
pub const STRIP_TYPE_META: u32 = 1;

/// Stand-in for `SeqTimelineChannel` (name buffer is 64 bytes upstream).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqTimelineChannel {
    pub name: String,
    pub index: i32,
    pub flag: u32,
}
impl SeqTimelineChannel {
    pub fn new(index: i32) -> Self {
        Self { name: format!("Channel {index}"), index, flag: SEQ_CHANNEL_NONE }
    }
    pub fn is_locked(&self) -> bool { self.flag & SEQ_CHANNEL_LOCK != 0 }
    pub fn is_muted(&self) -> bool { self.flag & SEQ_CHANNEL_MUTE != 0 }
}

/// Stand-in strip: only identity, type, and owned meta channels matter here.
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub channels: Vec<SeqTimelineChannel>,
    pub children: Vec<Strip>,
}

/// Stand-in `Editing`: root channels plus the meta stack's parent names.
#[derive(Clone, Debug, Default)]
pub struct Editing {
    pub channels: Vec<SeqTimelineChannel>,
    pub seqbase: Vec<Strip>,
    /// Name of the meta strip currently tabbed into, if any.
    pub current_meta_name: Option<String>,
}

fn find_strip<'a>(strips: &'a [Strip], name: &str) -> Option<&'a Strip> {
    for s in strips {
        if s.name == name { return Some(s); }
        if let Some(found) = find_strip(&s.children, name) { return Some(found); }
    }
    None
}
fn find_strip_mut<'a>(strips: &'a mut [Strip], name: &str) -> Option<&'a mut Strip> {
    for s in strips {
        if s.name == name { return Some(s); }
        if let Some(found) = find_strip_mut(&mut s.children, name) { return Some(found); }
    }
    None
}

/// Channels of the currently displayed seqbase (meta strip if tabbed in).
pub fn channels_displayed_get(ed: Option<&Editing>) -> Option<&[SeqTimelineChannel]> {
    let ed = ed?;
    match &ed.current_meta_name {
        Some(name) => find_strip(&ed.seqbase, name).map(|s| s.channels.as_slice()),
        None => Some(&ed.channels),
    }
}

/// Allocate channels 0..=MAX_CHANNELS; channel 0 is unused but kept so
/// that list position equals channel index.
pub fn channels_ensure(channels: &mut Vec<SeqTimelineChannel>) {
    for i in 0..=MAX_CHANNELS {
        channels.push(SeqTimelineChannel::new(i));
    }
}

pub fn channels_duplicate(dst: &mut Vec<SeqTimelineChannel>, src: &[SeqTimelineChannel]) {
    dst.extend(src.iter().cloned());
}

/// Dropping the vector frees the channels; kept as a named operation.
pub fn channels_free(channels: &mut Vec<SeqTimelineChannel>) {
    channels.clear();
    channels.shrink_to_fit();
}

pub fn channel_get_by_index(
    channels: &[SeqTimelineChannel],
    channel_index: i32,
) -> Option<&SeqTimelineChannel> {
    if channel_index < 0 { return None; }
    channels.get(channel_index as usize)
}

/// Channels owning `strip_name`: its parent meta strip's channels, else root.
pub fn get_channels_by_strip<'a>(ed: &'a mut Editing, strip_name: &str) -> &'a mut Vec<SeqTimelineChannel> {
    fn parent_of<'a>(strips: &'a [Strip], name: &str) -> Option<&'a str> {
        for s in strips {
            if s.children.iter().any(|c| c.name == name) { return Some(&s.name); }
            if let Some(p) = parent_of(&s.children, name) { return Some(p); }
        }
        None
    }
    let parent = parent_of(&ed.seqbase, strip_name).map(str::to_owned);
    match parent {
        Some(p) => &mut find_strip_mut(&mut ed.seqbase, &p).expect("parent exists").channels,
        None => &mut ed.channels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ensure_allocates_indexed_channels() {
        let mut ch = Vec::new();
        channels_ensure(&mut ch);
        assert_eq!(ch.len(), (MAX_CHANNELS + 1) as usize);
        assert_eq!(channel_get_by_index(&ch, 3).unwrap().name, "Channel 3");
        assert!(channel_get_by_index(&ch, -1).is_none());
        let mut copy = Vec::new();
        channels_duplicate(&mut copy, &ch);
        assert_eq!(copy, ch);
        channels_free(&mut copy);
        assert!(copy.is_empty());
    }
    #[test]
    fn lock_and_mute_flags() {
        let mut c = SeqTimelineChannel::new(1);
        c.flag |= SEQ_CHANNEL_LOCK | SEQ_CHANNEL_MUTE;
        assert!(c.is_locked() && c.is_muted());
    }
}
