//! Example: Tetris theme as a Sequence; pauses become muted entries.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/tetris2.py` (64 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/tetris2.py";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

pub const DEFAULT_NOTECHARS: &str = "XXXCXDXEFXGXAXHcXdXefXgXaXhp";
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note { pub frequency: f64, pub length: f64, pub pause: bool, pub position: f64 }
/// Parse the example's note string: note char, optional #/b, optional
/// duration digit (in beats). Frequency is semitones from the base note.
pub fn parse_notes(notes: &str, bpm: f64, basefreq: f64, notechars: &str) -> Vec<Note> {
    let chars: Vec<char> = notes.chars().collect();
    let mut pos = 0usize;
    let mut position = 0.0f64;
    let mut out = Vec::new();
    while pos < chars.len() {
        let ch = chars[pos];
        pos += 1;
        if !notechars.contains(ch) { continue; }
        let mut modifier = 0i32;
        let mut duration = 1.0f64;
        while pos < chars.len() && !notechars.contains(chars[pos]) {
            match chars[pos] {
                '#' => modifier = 1,
                'b' => modifier = -1,
                c @ '2'..='8' => duration = c.to_digit(10).unwrap() as f64,
                _ => {}
            }
            pos += 1;
        }
        let semitones = notechars.find(ch).unwrap() as i32 + modifier;
        let frequency = 2f64.powf(semitones as f64 / 12.0) * basefreq;
        let length = duration * 60.0 / bpm;
        out.push(Note { frequency, length, pause: ch == 'p', position });
        position += length;
    }
    out
}
pub const MELODY: [&str; 4] = [
    "e2Hcd2cH A2Ace2dc H3cd2e2 c2A2A4 pd2fa2gf e3ce2dc H2Hcd2e2 c2A2A2p2",
    "e4c4 d4H4 c4A4 G#4p4 e4c4 d4H4 A2c2a4 g#4p4",
    "EeEeEeEe AaAaAaAa AbabAbabAbabAbab AaAaAAHC DdDdDdDd CcCcCcCc HhHhHhHh AaAaA2p2",
    "aeaeaeae g#dg#dg#dg#d aeaeaeae g#dg#dg#2p2 aeaeaeae g#dg#dg#dg#d aeaeaeae g#dg#dg#2p2",
];
pub const ALT_NOTECHARS: &str = "AXHCXDXEFXGXaXhcXdXefXgXp";

/// One sequence entry per note; pauses are added but muted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SequenceEntryPlan { pub frequency: f64, pub begin: f64, pub end: f64, pub muted: bool }
pub fn parse_to_sequence(notes: &str, bpm: f64, basefreq: f64, notechars: &str)
    -> Vec<SequenceEntryPlan> {
    parse_notes(notes, bpm, basefreq, notechars).into_iter().map(|n| SequenceEntryPlan {
        frequency: n.frequency, begin: n.position, end: n.position + n.length, muted: n.pause,
    }).collect()
}
pub fn sequence_length(entries: &[SequenceEntryPlan]) -> f64 {
    entries.iter().map(|e| e.end).fold(0.0, f64::max)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn muted_pauses() {
        let entries = parse_to_sequence(MELODY[0], 300.0, 220.0, DEFAULT_NOTECHARS);
        assert!(entries.iter().any(|e| e.muted));
        assert!(sequence_length(&entries) > 0.0);
        // Entries are contiguous.
        for pair in entries.windows(2) { assert!((pair[0].end - pair[1].begin).abs() < 1e-9); }
    }
}
