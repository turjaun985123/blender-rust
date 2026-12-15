//! Rust conversion of upstream Blender tool `tools/utils/make_cursor_gui.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/make_cursor_gui.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 307;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Tkinter GUI construction and event loop recorded as actions, not executed";

pub const COLOR: [&str; 4] = ["black", "white", "darkgreen", "gray"];
/// Pixel states: 0 black, 1 white, 2 transparent.
pub const TRANSPARENT: u8 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    CreateGui { title: String },
    MainLoop,
    Print(String),
    DrawCell { index: usize, color: &'static str },
    DrawPreview { index: usize, color: &'static str },
}

/// Cursor editor state (the GUI-free core of the original `App`).
#[derive(Debug, Clone)]
pub struct App {
    pub state: Vec<u8>,
    pub states: usize,
    pub laststate: u8,
    pub size: usize,
    pub gridsz: usize,
    pub large: bool,
}

impl Default for App { fn default() -> Self { Self::new() } }

impl App {
    pub fn new() -> Self {
        Self { state: vec![TRANSPARENT; 1024], states: 256, laststate: 2,
               size: 16, gridsz: 20, large: false }
    }

    /// Toggle between 16x16 and 32x32, resampling as the original did.
    pub fn changesize(&mut self) {
        self.large = !self.large;
        if self.large {
            self.size = 32; self.gridsz = 10; self.states = 1024;
            let old = std::mem::take(&mut self.state);
            self.state = (0..1024).map(|n| {
                let (col, row) = ((n / 2) % 16, n / 64);
                old[16 * row + col]
            }).collect();
        } else {
            self.size = 16; self.gridsz = 20; self.states = 256;
            let old = std::mem::take(&mut self.state);
            let mut state: Vec<u8> = (0..1024)
                .filter(|n| n % 2 == 0 && (n / 32) % 2 == 0)
                .map(|n| old[n]).collect();
            state.resize(1024, TRANSPARENT);
            self.state = state;
        }
    }

    fn cell_at(&self, x: i32, y: i32) -> Option<usize> {
        if !(0..=319).contains(&x) || !(0..=319).contains(&y) { return None; }
        Some((x as usize / self.gridsz) + self.size * (y as usize / self.gridsz))
    }

    /// Left click cycles +1, right click -1 (mod 3).
    pub fn scrnclick(&mut self, x: i32, y: i32, direction: i32) -> Option<Action> {
        let n = self.cell_at(x, y)?;
        self.state[n] = (self.state[n] as i32 + direction).rem_euclid(3) as u8;
        self.laststate = self.state[n];
        Some(Action::DrawCell { index: n, color: COLOR[self.state[n] as usize] })
    }

    pub fn scrndrag(&mut self, x: i32, y: i32) -> Option<Action> {
        let n = self.cell_at(x, y)?;
        self.state[n] = self.laststate;
        Some(Action::DrawCell { index: n, color: COLOR[self.state[n] as usize] })
    }

    pub fn clearit(&mut self) {
        for n in 0..self.states { self.state[n] = TRANSPARENT; }
    }

    /// Parse pasted bitmap/mask hex bytes into pixel states.
    pub fn parsetext(&mut self, bitmap_text: &str, mask_text: &str) -> Result<(), String> {
        let bm: Vec<&str> = bitmap_text.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        let msk: Vec<&str> = mask_text.split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty()).collect();
        if bm.len() != msk.len() {
            return Err("Mismatched data. Bitmap and mask must be same size,".to_string());
        }
        if bm.len() != 32 && bm.len() != 128 {
            return Err("Size Error, input must be 32 or 128 hex bytes. ".to_string());
        }
        for n in 0..self.states { self.state[n] = 0; }
        let mut m = 0;
        for entry in &bm {
            let mut e = u32::from_str_radix(entry.trim_start_matches("0x"), 16).unwrap_or(0);
            for _ in 0..8 { self.state[m] = (e & 1) as u8; e >>= 1; m += 1; }
        }
        let mut m = 0;
        for entry in &msk {
            let mut e = u32::from_str_radix(entry.trim_start_matches("0x"), 16).unwrap_or(0);
            for _ in 0..8 {
                if e & 1 == 0 { self.state[m] = TRANSPARENT; }
                e >>= 1; m += 1;
            }
        }
        Ok(())
    }

    /// (bitmap, mask) byte arrays for the current state.
    pub fn bitmap_mask(&self) -> (Vec<u8>, Vec<u8>) {
        let numbytes = self.size * self.size / 8;
        let (mut mask, mut bitmap) = (Vec::new(), Vec::new());
        for i in 0..numbytes {
            let (mut m, mut b) = (0u8, 0u8);
            for j in 0..8 {
                m <<= 1; b <<= 1;
                let s = self.state[i * 8 + (7 - j)];
                if s != TRANSPARENT { m |= 1; }
                if s == 1 { b |= 1; }
            }
            mask.push(m); bitmap.push(b);
        }
        (bitmap, mask)
    }

    pub fn doit(&self) -> String {
        let (bitmap, mask) = self.bitmap_mask();
        let render = |name: &str, bytes: &[u8]| {
            let mut out = format!("\n\nstatic char {name}[] = {{ ");
            for (i, byte) in bytes.iter().enumerate() {
                if i % 8 == 0 { out.push_str("\n\t "); }
                out.push_str(&format!("0x{byte:02x}, "));
            }
            out.push_str("\n};");
            out
        };
        format!("{}{}", render("bitmap", &bitmap), render("mask", &mask))
    }
}

pub fn strip_tabs(text: &str) -> String { text.replace('\t', "") }

pub fn main_plan() -> Vec<Action> {
    vec![Action::CreateGui { title: "Cursor Maker".to_string() }, Action::MainLoop]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn click_and_bytes() {
        let mut app = App::new();
        app.scrnclick(0, 0, 1); // transparent -> black
        assert_eq!(app.state[0], 0);
        app.scrnclick(0, 0, 1); // -> white
        let (bitmap, mask) = app.bitmap_mask();
        assert_eq!(bitmap[0], 0x80);
        assert_eq!(mask[0], 0x80);
        assert!(app.doit().contains("static char bitmap[]"));
    }
    #[test] fn parse_round_trip() {
        let mut app = App::new();
        let zeros = vec!["0x00"; 32].join(", ");
        let ones = vec!["0xff"; 32].join(", ");
        app.parsetext(&ones, &ones).unwrap();
        assert!(app.state[..256].iter().all(|s| *s == 1));
        app.parsetext(&zeros, &zeros).unwrap();
        assert!(app.state[..256].iter().all(|s| *s == TRANSPARENT));
        assert!(app.parsetext("0x00", &ones).is_err());
    }
}
