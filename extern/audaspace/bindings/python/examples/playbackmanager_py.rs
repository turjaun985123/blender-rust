//! Example: four sounds in two categories, volume/pause/stop choreography.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/examples/playbackmanager.py` (27 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/examples/playbackmanager.py";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action { Play { sound: usize, category: i32 }, SetVolume { volume: f32, category: i32 },
    Pause(i32), Resume(i32), Stop(i32) }
/// The example's timeline as (time, action) pairs.
pub fn timeline() -> Vec<(f64, Action)> {
    vec![
        (0.0, Action::Play { sound: 1, category: 0 }),
        (0.0, Action::Play { sound: 2, category: 0 }),
        (0.0, Action::Play { sound: 3, category: 1 }),
        (0.0, Action::Play { sound: 4, category: 1 }),
        (0.0, Action::SetVolume { volume: 0.2, category: 0 }),
        (5.0, Action::SetVolume { volume: 0.0, category: 1 }),
        (5.0, Action::Pause(0)),
        (10.0, Action::SetVolume { volume: 0.5, category: 1 }),
        (10.0, Action::SetVolume { volume: 1.0, category: 0 }),
        (15.0, Action::Stop(1)),
        (15.0, Action::Resume(0)),
    ]
}
pub fn actions_at(t: f64) -> Vec<Action> {
    timeline().into_iter().filter(|(when, _)| *when == t).map(|(_, a)| a).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn choreography() {
        assert_eq!(actions_at(0.0).len(), 5);
        assert_eq!(actions_at(15.0), vec![Action::Stop(1), Action::Resume(0)]);
    }
}
