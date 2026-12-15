//! Example: Tetris theme built by joining square-wave notes and mixing two voices.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/tetris.py` (66 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/tetris.py";
pub const ORIGINAL_LINES: u32 = 66;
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

/// Voice structure: melody (s11 s12 s11) at 0.5 mixed with bass at 0.3.
#[derive(Debug, Clone, PartialEq)]
pub struct TetrisScore { pub melody: Vec<Note>, pub bass: Vec<Note> }
pub fn tetris(bpm: f64, freq: f64) -> TetrisScore {
    let s11 = parse_notes(MELODY[0], bpm, freq, DEFAULT_NOTECHARS);
    let s12 = parse_notes(MELODY[1], bpm, freq, DEFAULT_NOTECHARS);
    let s21 = parse_notes(MELODY[2], bpm, freq, ALT_NOTECHARS);
    let s22 = parse_notes(MELODY[3], bpm, freq / 2.0, DEFAULT_NOTECHARS);
    let join = |parts: &[&Vec<Note>]| -> Vec<Note> {
        let mut out = Vec::new(); let mut offset = 0.0;
        for part in parts {
            for n in part.iter() { out.push(Note { position: n.position + offset, ..*n }); }
            offset += part.iter().map(|n| n.length).sum::<f64>();
        }
        out
    };
    TetrisScore { melody: join(&[&s11, &s12, &s11]), bass: join(&[&s21, &s22, &s21]) }
}
pub fn fade_length(bpm: f64) -> f64 { 60.0 / bpm / 10.0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parse_and_score() {
        let notes = parse_notes("e2H p2", 300.0, 220.0, DEFAULT_NOTECHARS);
        assert_eq!(notes.len(), 3);
        assert_eq!(notes[0].length, 0.4);
        assert!(notes[2].pause);
        let score = tetris(300.0, 220.0);
        assert!(!score.melody.is_empty() && !score.bass.is_empty());
        assert!(score.melody.iter().all(|n| n.frequency > 0.0));
    }
}
