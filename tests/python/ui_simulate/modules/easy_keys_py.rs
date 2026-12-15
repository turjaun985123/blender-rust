//! Easy keys: chained key-event builder, text typing, timer-driven event stepping.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/modules/easy_keys.py";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: window.event_simulate/timers modelled as recorded events and a step driver";
use std::collections::BTreeSet;
/// Lowercase event type identifiers (subset of bpy Event enum used here;
/// the original enumerates the full RNA enum).
pub const EVENT_TYPES: &[&str] = &[
    "left_ctrl", "right_ctrl", "left_shift", "right_shift", "left_alt",
    "right_alt", "oskey", "hyper", "del", "ret", "tab", "space", "esc",
    "f24", "zero", "one", "two", "three", "four", "five", "six", "seven",
    "eight", "nine", "minus", "equal", "accent_grave", "left_bracket",
    "right_bracket", "semi_colon", "period", "comma", "quote", "slash",
    "back_slash", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k",
    "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z",
];
pub fn event_type_alias(attr: &str) -> &str {
    match attr {
        "ctrl" => "left_ctrl",
        "shift" => "left_shift",
        "alt" => "left_alt",
        "delete" => "del", // collides with Python keywords
        other => other,
    }
}
/// (event type, character, needs shift) for typeable characters.
pub fn event_types_text() -> Vec<(&'static str, char, bool)> {
    let mut table = vec![
        ("ZERO", '0', false), ("ONE", '1', false), ("TWO", '2', false),
        ("THREE", '3', false), ("FOUR", '4', false), ("FIVE", '5', false),
        ("SIX", '6', false), ("SEVEN", '7', false), ("EIGHT", '8', false),
        ("NINE", '9', false),
        ("ONE", '!', true), ("TWO", '@', true), ("THREE", '#', true),
        ("FOUR", '$', true), ("FIVE", '%', true), ("SIX", '^', true),
        ("SEVEN", '&', true), ("EIGHT", '*', true), ("NINE", '(', true),
        ("ZERO", ')', true),
        ("MINUS", '-', false), ("MINUS", '_', true),
        ("EQUAL", '=', false), ("EQUAL", '+', true),
        ("ACCENT_GRAVE", '`', false), ("ACCENT_GRAVE", '~', true),
        ("LEFT_BRACKET", '[', false), ("LEFT_BRACKET", '{', true),
        ("RIGHT_BRACKET", ']', false), ("RIGHT_BRACKET", '}', true),
        ("SEMI_COLON", ';', false), ("SEMI_COLON", ':', true),
        ("PERIOD", '.', false), ("PERIOD", '>', true),
        ("COMMA", ',', false), ("COMMA", '<', true),
        ("QUOTE", '\'', false), ("QUOTE", '"', true),
        ("SLASH", '/', false), ("SLASH", '?', true),
        ("BACK_SLASH", '\\', false), ("BACK_SLASH", '|', true),
    ];
    // Letters are generated from leaked single-char strings to keep the
    // table &'static; in practice only the char mapping is used.
    for ch in 'a'..='z' {
        table.push((Box::leak(ch.to_uppercase().to_string().into_boxed_str()),
                    ch, false));
    }
    for ch in 'A'..='Z' {
        table.push((Box::leak(ch.to_string().into_boxed_str()), ch, true));
    }
    table.push(("SPACE", ' ', false));
    table.push(("RET", '\n', false));
    table.push(("TAB", '\t', false));
    table
}
pub fn text_from_char(ch: char) -> Option<(&'static str, bool)> {
    event_types_text().into_iter()
        .find(|(_, c, _)| *c == ch).map(|(ty, _, shift)| (ty, shift))
}
pub fn text_from_event(ty: &str, shift: bool) -> Option<char> {
    let table = event_types_text();
    table.iter().find(|(t, _, s)| *t == ty && *s == shift)
        .or_else(|| if shift {
            table.iter().find(|(t, _, s)| *t == ty && !s)
        } else { None })
        .map(|(_, c, _)| *c)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimulatedEvent { pub event_type: String, pub value: String,
    pub unicode: Option<char>, pub shift: bool, pub ctrl: bool,
    pub alt: bool, pub oskey: bool, pub hyper: bool, pub x: i32, pub y: i32 }
#[derive(Clone, Debug)]
pub struct Window { pub width: i32, pub height: i32,
    pub events: Vec<SimulatedEvent> }
impl Window {
    pub fn event_simulate(&mut self, event: SimulatedEvent) -> SimulatedEvent {
        self.events.push(event.clone());
        event
    }
}
pub struct EventGenerate { pub window: Window, pub mouse_co: [i32; 2],
    pub event_types_held: BTreeSet<String> }
impl EventGenerate {
    pub fn new(window: Window) -> Self {
        let mut gen = Self { mouse_co: [0, 0],
            event_types_held: BTreeSet::new(), window };
        let (x, y) = (gen.window.width / 2, gen.window.height / 2);
        gen.cursor_position_set(x, y, false);
        gen
    }
    pub fn cursor_position_set(&mut self, x: i32, y: i32, move_cursor: bool) {
        self.mouse_co = [x, y];
        if move_cursor {
            self.window.event_simulate(SimulatedEvent {
                event_type: "MOUSEMOVE".into(), value: "NOTHING".into(),
                unicode: None, shift: false, ctrl: false, alt: false,
                oskey: false, hyper: false, x, y });
        }
    }
    /// __getattr__: resolve an attribute name to an event builder.
    pub fn key(&self, attr: &str) -> Result<EventBuilder, String> {
        let attr = event_type_alias(attr);
        if EVENT_TYPES.contains(&attr) {
            Ok(EventBuilder { event_type: attr.to_string(), parent: None })
        } else {
            Err(format!("{attr:?} not found in event_types"))
        }
    }
    pub fn text(&mut self, text: &str) {
        for ch in text.chars() {
            let (ty, shift) = text_from_char(ch)
                .unwrap_or_else(|| panic!("no key for {ch:?}"));
            let builder = if shift {
                EventBuilder { event_type: ty.to_lowercase(),
                    parent: Some(Box::new(EventBuilder {
                        event_type: "left_shift".into(), parent: None })) }
            } else {
                EventBuilder { event_type: ty.to_lowercase(), parent: None }
            };
            builder.tap(self);
        }
    }
    /// Type arbitrary unicode via a dummy F24 key with unicode override.
    pub fn text_unicode(&mut self, text: &str) {
        for ch in text.chars() {
            let builder = EventBuilder { event_type: "f24".into(),
                                         parent: None };
            builder.key_press_release(self, true, true, Some(ch));
        }
    }
    pub fn held_warning(&self) -> Option<String> {
        if self.event_types_held.is_empty() { None } else {
            Some(format!("'__del__' with keys held: {:?}",
                         self.event_types_held))
        }
    }
}
#[derive(Clone, Debug)]
pub struct EventBuilder { pub event_type: String,
    pub parent: Option<Box<EventBuilder>> }
impl EventBuilder {
    pub fn chain(&self, attr: &str) -> Result<EventBuilder, String> {
        let attr = event_type_alias(attr);
        if EVENT_TYPES.contains(&attr) {
            Ok(EventBuilder { event_type: attr.to_string(),
                parent: Some(Box::new(self.clone())) })
        } else {
            Err(format!("{attr:?} not found in event_types"))
        }
    }
    fn build_keys(&self) -> Vec<String> {
        let mut keys = vec![self.event_type.to_uppercase()];
        let mut parent = &self.parent;
        while let Some(p) = parent {
            keys.push(p.event_type.to_uppercase());
            parent = &p.parent;
        }
        keys.reverse();
        keys
    }
    /// Press/release the whole chain: press in order, release reversed;
    /// modifiers and unicode derive from the held set.
    pub fn key_press_release(&self, gen: &mut EventGenerate,
                             do_press: bool, do_release: bool,
                             unicode_override: Option<char>)
        -> (Option<SimulatedEvent>, Option<SimulatedEvent>) {
        assert!(do_press || do_release);
        let mut build_keys = self.build_keys();
        let mut events = (None, None);
        for (i, value) in ["PRESS", "RELEASE"].iter().enumerate() {
            if *value == "RELEASE" { build_keys.reverse(); }
            for event_type in &build_keys {
                if *value == "PRESS" {
                    gen.event_types_held.insert(event_type.clone());
                } else {
                    gen.event_types_held.remove(event_type);
                }
                if (!do_press && *value == "PRESS")
                    || (!do_release && *value == "RELEASE") { continue; }
                let held = &gen.event_types_held;
                let shift = held.contains("LEFT_SHIFT")
                    || held.contains("RIGHT_SHIFT");
                let ctrl = held.contains("LEFT_CTRL")
                    || held.contains("RIGHT_CTRL");
                let alt = held.contains("LEFT_ALT")
                    || held.contains("RIGHT_ALT");
                let oskey = held.contains("OSKEY");
                let hyper = held.contains("HYPER");
                let unicode = if *value == "PRESS" && !ctrl && !alt && !oskey {
                    unicode_override
                        .or_else(|| text_from_event(event_type, shift))
                } else { None };
                let event = gen.window.event_simulate(SimulatedEvent {
                    event_type: event_type.clone(), value: value.to_string(),
                    unicode, shift, ctrl, alt, oskey, hyper,
                    x: gen.mouse_co[0], y: gen.mouse_co[1] });
                if i == 0 { events.0 = Some(event); }
                else { events.1 = Some(event); }
            }
        }
        events
    }
    pub fn tap(&self, gen: &mut EventGenerate) {
        self.key_press_release(gen, true, true, None);
    }
    pub fn call(&self, gen: &mut EventGenerate, count: usize) {
        for _ in 0..count { self.tap(gen); }
    }
    pub fn press(&self, gen: &mut EventGenerate) -> Option<SimulatedEvent> {
        self.key_press_release(gen, true, false, None).0
    }
    pub fn release(&self, gen: &mut EventGenerate) -> Option<SimulatedEvent> {
        self.key_press_release(gen, false, true, None).1
    }
    /// Generator steps: move to first coord, press, mousemove through
    /// coords with modifiers held, release.
    pub fn cursor_motion(&self, gen: &mut EventGenerate,
                         coords: &[(i32, i32)]) {
        gen.cursor_position_set(coords[0].0, coords[0].1, true);
        let event = self.press(gen).expect("press event");
        for &(x, y) in coords {
            gen.window.event_simulate(SimulatedEvent {
                event_type: "MOUSEMOVE".into(), value: "NOTHING".into(),
                unicode: None, shift: event.shift, ctrl: event.ctrl,
                alt: event.alt, oskey: event.oskey, hyper: event.hyper,
                x, y });
        }
        let (x, y) = *coords.last().unwrap();
        gen.cursor_position_set(x, y, false);
        self.release(gen);
    }
}
pub const TICKS: usize = 4; // 3 works, 4 to be on the safe side
pub const TICKS_HANDLING_BREAK_MAX: usize = 256;
#[derive(Clone, Debug, PartialEq)]
pub enum StepValue { Continue, Wait(f64), Done }
/// Timer step driver: advance the event iterator every TICKS calls,
/// wait out event-handling breaks, bail after 256 consecutive breaks.
pub struct EventStepper {
    pub ticks: usize, pub ticks_handling_break_consecutive: usize,
    pub steps: std::collections::VecDeque<StepValue>,
    pub errored: bool, pub exited: bool,
}
impl EventStepper {
    pub fn new(steps: Vec<StepValue>) -> Self {
        Self { ticks: 0, ticks_handling_break_consecutive: 0,
               steps: steps.into(), errored: false, exited: false }
    }
    /// Returns the timer interval: Some(0.0) reschedule, Some(secs) wait,
    /// None stop (on_exit called).
    pub fn event_step(&mut self, is_event_handling_break: bool)
        -> Result<Option<f64>, String> {
        if is_event_handling_break {
            if self.ticks_handling_break_consecutive > TICKS_HANDLING_BREAK_MAX {
                return Err(format!(
                    "window_manager.is_event_handling_break set {} times, \
                     may be an event handling bug!", TICKS_HANDLING_BREAK_MAX));
            }
            self.ticks_handling_break_consecutive += 1;
        } else {
            self.ticks_handling_break_consecutive = 0;
        }
        if self.ticks < TICKS {
            self.ticks += 1;
            return Ok(Some(0.0));
        }
        self.ticks = 0;
        if is_event_handling_break { return Ok(Some(0.0)); }
        match self.steps.pop_front() {
            None => { self.exited = true; Ok(None) }
            Some(StepValue::Continue) => Ok(Some(0.0)),
            Some(StepValue::Wait(secs)) => Ok(Some(secs)),
            Some(StepValue::Done) => { self.exited = true; Ok(None) }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preferences { pub show_splash: bool, pub smooth_view: i32,
    pub use_save_prompt: bool, pub use_auto_save_temporary_files: bool }
pub fn setup_default_preferences(preferences: &mut Preferences) {
    preferences.show_splash = false;
    preferences.smooth_view = 0;
    preferences.use_save_prompt = false;
    preferences.use_auto_save_temporary_files = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gen() -> EventGenerate {
        EventGenerate::new(Window { width: 800, height: 600, events: vec![] })
    }
    #[test] fn aliases_and_unknown_keys() {
        let g = gen();
        assert_eq!(g.key("ctrl").unwrap().event_type, "left_ctrl");
        assert_eq!(g.key("delete").unwrap().event_type, "del");
        assert!(g.key("no_such_key").is_err());
        assert_eq!(g.mouse_co, [400, 300]);
    }
    #[test] fn tap_press_release_and_modifiers() {
        let mut g = gen();
        g.key("a").unwrap().tap(&mut g);
        assert_eq!(g.window.events.len(), 2);
        assert_eq!(g.window.events[0].unicode, Some('a'));
        assert!(g.event_types_held.is_empty());
        // ctrl+a: no unicode, ctrl flag set, release in reverse order
        let combo = g.key("ctrl").unwrap().chain("a").unwrap();
        combo.tap(&mut g);
        let press_a = g.window.events.iter()
            .find(|e| e.event_type == "A" && e.value == "PRESS").unwrap();
        assert!(press_a.ctrl && press_a.unicode.is_none());
        let releases: Vec<&str> = g.window.events.iter()
            .filter(|e| e.value == "RELEASE")
            .map(|e| e.event_type.as_str()).collect();
        assert_eq!(&releases[releases.len() - 2..], &["A", "LEFT_CTRL"]);
    }
    #[test] fn text_typing_with_shift() {
        let mut g = gen();
        g.text("Hi!");
        let unicodes: Vec<char> = g.window.events.iter()
            .filter_map(|e| e.unicode).collect();
        assert_eq!(unicodes, vec!['H', 'i', '!']);
        g.text_unicode("é");
        assert!(g.window.events.iter()
            .any(|e| e.event_type == "F24" && e.unicode == Some('é')));
    }
    #[test] fn cursor_motion_holds_modifiers() {
        let mut g = gen();
        let builder = g.key("shift").unwrap().chain("a").unwrap();
        builder.cursor_motion(&mut g, &[(10, 10), (50, 50), (90, 90)]);
        let moves: Vec<_> = g.window.events.iter()
            .filter(|e| e.event_type == "MOUSEMOVE").collect();
        assert!(moves.iter().any(|e| e.shift && e.x == 90));
        assert_eq!(g.mouse_co, [90, 90]);
        assert!(g.held_warning().is_none());
    }
    #[test] fn stepper_ticks_waits_and_breaks() {
        let mut stepper = EventStepper::new(vec![
            StepValue::Continue, StepValue::Wait(0.5), StepValue::Done]);
        // TICKS warm-up calls before the first step advances.
        for _ in 0..TICKS {
            assert_eq!(stepper.event_step(false).unwrap(), Some(0.0));
        }
        assert_eq!(stepper.event_step(false).unwrap(), Some(0.0));
        for _ in 0..TICKS { stepper.event_step(false).unwrap(); }
        assert_eq!(stepper.event_step(false).unwrap(), Some(0.5));
        for _ in 0..TICKS { stepper.event_step(false).unwrap(); }
        assert_eq!(stepper.event_step(false).unwrap(), None);
        assert!(stepper.exited);
        // Handling-break flood is an error.
        let mut stuck = EventStepper::new(vec![StepValue::Continue]);
        let mut result = Ok(Some(0.0));
        for _ in 0..300 { result = stuck.event_step(true); }
        assert!(result.is_err());
    }
    #[test] fn default_preferences() {
        let mut prefs = Preferences { show_splash: true, smooth_view: 200,
            use_save_prompt: true, use_auto_save_temporary_files: true };
        setup_default_preferences(&mut prefs);
        assert_eq!(prefs, Preferences::default());
    }
}
