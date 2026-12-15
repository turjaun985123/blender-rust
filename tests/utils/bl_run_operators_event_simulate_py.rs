//! Event-simulation driver: a mini-language of actions (area maximize,
//! menu search, key events, cursor motion, operators) expanded into
//! simulated input events for a stand-in window.

pub const ORIGINAL_PATH: &str = "tests/utils/bl_run_operators_event_simulate.py";
pub const ORIGINAL_LINES: u32 = 615;
pub const STATUS: &str = "written-partial: bpy window/event_simulate and RNA enum tables replaced by stand-in window and event value sets; action expansion, parsing and validation preserved";

use std::collections::BTreeMap;

pub const EVENT_VALUES: &[&str] = &["PRESS", "RELEASE", "CLICK", "DOUBLE_CLICK", "NOTHING"];
pub const EVENT_VALUES_EXTRA: &[&str] = &["PRESS", "RELEASE", "CLICK", "DOUBLE_CLICK", "NOTHING", "TAP"];
pub const ACTION_DIR: &[&str] = &["area_maximize", "cursor_motion", "event", "menu", "operator"];

#[derive(Clone, Debug, PartialEq)]
pub enum ArgValue { Text(String), Int(i64), Float(f64), Bool(bool), None }
impl ArgValue {
    pub fn as_text(&self) -> Option<&str> { if let ArgValue::Text(s) = self { Some(s) } else { None } }
    pub fn as_int(&self) -> Option<i64> { if let ArgValue::Int(i) = self { Some(*i) } else { None } }
    pub fn as_bool(&self) -> bool { matches!(self, ArgValue::Bool(true)) }
    pub fn repr(&self) -> String {
        match self {
            ArgValue::Text(s) => format!("{:?}", s),
            ArgValue::Int(i) => i.to_string(),
            ArgValue::Float(f) => f.to_string(),
            ArgValue::Bool(b) => if *b { "True".into() } else { "False".into() },
            ArgValue::None => "None".into(),
        }
    }
}
pub type Kwargs = BTreeMap<String, ArgValue>;

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub event_type: String,
    pub value: String,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub hyper: bool,
    pub unicode: Option<char>,
}
impl Event {
    pub fn new(event_type: &str, value: &str) -> Self {
        Self { event_type: event_type.into(), value: value.into(), x: None, y: None,
            ctrl: false, alt: false, shift: false, hyper: false, unicode: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Area { pub ui_type: String, pub x: i64, pub y: i64, pub width: i64, pub height: i64 }
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub width: i64,
    pub height: i64,
    pub areas: Vec<Area>,
    pub operators: Vec<String>,
    pub operator_properties: BTreeMap<String, Vec<String>>,
}
impl Default for Window {
    fn default() -> Self {
        Self { width: 800, height: 600,
            areas: vec![Area { ui_type: "VIEW_3D".into(), x: 0, y: 0, width: 800, height: 600 }],
            operators: Vec::new(), operator_properties: BTreeMap::new() }
    }
}

pub fn find_main_area<'a>(win: &'a Window, ui_type: Option<&str>) -> Option<&'a Area> {
    let mut best: Option<&Area> = None;
    let mut size_best = -1i64;
    for area in &win.areas {
        if let Some(wanted) = ui_type {
            if wanted != area.ui_type { continue; }
        }
        let size = area.width * area.height;
        if size > size_best {
            size_best = size;
            best = Some(area);
        }
    }
    best
}

pub fn gen_events_type_text(text: &str) -> Vec<Event> {
    let mut events = Vec::new();
    for ch in text.chars() {
        let (event_type, unicode) = match ch {
            '\t' => ("TAB", None),
            '\n' => ("RET", None),
            _ => ("SPACE", Some(ch)),
        };
        let mut press = Event::new(event_type, "PRESS");
        press.unicode = unicode;
        events.push(press);
        events.push(Event::new(event_type, "RELEASE"));
    }
    events
}

pub fn repr_action(name: &str, args: &[ArgValue], kwargs: &Kwargs) -> String {
    let mut parts: Vec<String> = args.iter().map(|a| a.repr()).collect();
    for (key, value) in kwargs {
        parts.push(format!("{}={}", key, value.repr()));
    }
    format!("{}({})", name, parts.join(", "))
}

#[derive(Clone, Debug, Default)]
pub struct Simulator {
    pub last_x: i64,
    pub last_y: i64,
}
impl Simulator {
    pub fn new(win: &Window) -> Self { Self { last_x: win.width / 2, last_y: win.height / 2 } }
    pub fn mouse_location_get(&self) -> (i64, i64) { (self.last_x, self.last_y) }
    /// Expand TAP into PRESS+RELEASE and fill missing coordinates from
    /// the last known mouse location, forwarding to `sink`.
    pub fn run_event_simulate<F: FnMut(&Event)>(&mut self, events: &[Event], sink: &mut F) {
        for event in events {
            let mut event = event.clone();
            match event.x { Some(x) => self.last_x = x, None => event.x = Some(self.last_x) }
            match event.y { Some(y) => self.last_y = y, None => event.y = Some(self.last_y) }
            if event.value == "TAP" {
                let mut press = event.clone();
                press.value = "PRESS".into();
                sink(&press);
                let mut release = event;
                release.value = "RELEASE".into();
                sink(&release);
            } else {
                sink(&event);
            }
        }
        println!("Finished simulation");
    }
}

fn kw_text<'a>(kwargs: &'a Kwargs, key: &str) -> Option<&'a str> { kwargs.get(key).and_then(|v| v.as_text()) }
fn kw_int(kwargs: &Kwargs, key: &str, default: i64) -> i64 { kwargs.get(key).and_then(|v| v.as_int()).unwrap_or(default) }
fn kw_bool(kwargs: &Kwargs, key: &str) -> bool { kwargs.get(key).map(|v| v.as_bool()).unwrap_or(false) }
fn require_positive(kwargs: &Kwargs, key: &str, default: i64) -> Result<i64, String> {
    let value = kw_int(kwargs, key, default);
    if value < 1 { return Err(format!("'{}' argument {:?} not in range(1, maxsize)", key, value)); }
    Ok(value)
}

pub struct ActionHandlers;
impl ActionHandlers {
    pub fn area_maximize(win: &Window, kwargs: &Kwargs, only_validate: bool) -> Result<Vec<Event>, String> {
        let ui_type = match kwargs.get("ui_type") {
            None | Some(ArgValue::None) => None,
            Some(ArgValue::Text(s)) => Some(s.as_str()),
            Some(other) => return Err(format!("'type' argument {:?} not None or a string type", other)),
        };
        if only_validate { return Ok(Vec::new()); }
        let area = find_main_area(win, ui_type)
            .ok_or_else(|| format!("Area with ui_type={:?} not found", ui_type))?;
        let mut events = Vec::new();
        let mut move_event = Event::new("MOUSEMOVE", "NOTHING");
        move_event.x = Some(area.x + area.width / 2);
        move_event.y = Some(area.y + area.height / 2);
        events.push(move_event);
        let mut space = Event::new("SPACE", "TAP");
        space.ctrl = true;
        space.alt = true;
        events.push(space);
        let mut center = Event::new("MOUSEMOVE", "NOTHING");
        center.x = Some(win.width / 2);
        center.y = Some(win.height / 2);
        events.push(center);
        Ok(events)
    }
    pub fn menu(args: &[ArgValue], only_validate: bool) -> Result<Vec<Event>, String> {
        let text = args.first().and_then(|a| a.as_text())
            .ok_or_else(|| "'text' argument not a string".to_string())?;
        if only_validate { return Ok(Vec::new()); }
        let mut events = vec![Event::new("F3", "TAP")];
        events.extend(gen_events_type_text(text));
        events.push(Event::new("RET", "TAP"));
        Ok(events)
    }
    pub fn event(kwargs: &Kwargs, event_types: &[&str], only_validate: bool) -> Result<Vec<Event>, String> {
        let event_type = kw_text(kwargs, "type").ok_or("missing 'type' argument")?;
        let value = kw_text(kwargs, "value").ok_or("missing 'value' argument")?;
        if !EVENT_VALUES_EXTRA.contains(&value) {
            return Err(format!("'value' argument {:?} not in {:?}", value, EVENT_VALUES_EXTRA));
        }
        if !event_types.is_empty() && !event_types.contains(&event_type) {
            return Err(format!("'type' argument {:?} not in event types", event_type));
        }
        let repeat = require_positive(kwargs, "repeat", 1)?;
        if only_validate { return Ok(Vec::new()); }
        let mut events = Vec::new();
        for _ in 0..repeat {
            let mut event = Event::new(event_type, value);
            event.ctrl = kw_bool(kwargs, "ctrl");
            event.alt = kw_bool(kwargs, "alt");
            event.shift = kw_bool(kwargs, "shift");
            event.hyper = kw_bool(kwargs, "hyper");
            events.push(event);
        }
        Ok(events)
    }
    pub fn cursor_motion(sim: &Simulator, kwargs: &Kwargs, only_validate: bool) -> Result<Vec<Event>, String> {
        let steps = require_positive(kwargs, "steps", 0)?;
        let radius = require_positive(kwargs, "radius", 100)?;
        let path = kw_text(kwargs, "path").unwrap_or("");
        if path != "CIRCLE" {
            return Err(format!("'path' argument {:?} not in ('CIRCLE',)", path));
        }
        let repeat = require_positive(kwargs, "repeat", 1)?;
        if only_validate { return Ok(Vec::new()); }
        let (x_init, y_init) = sim.mouse_location_get();
        let mut events = Vec::new();
        let mut first = Event::new("MOUSEMOVE", "NOTHING");
        first.x = Some(x_init);
        first.y = Some(y_init + radius);
        events.push(first);
        for _ in 0..repeat {
            for i in 1..=steps {
                let phi = (i as f64 / steps as f64) * 2.0 * std::f64::consts::PI;
                let mut event = Event::new("MOUSEMOVE", "NOTHING");
                event.x = Some(x_init + (-(radius as f64) * phi.sin()) as i64);
                event.y = Some(y_init + ((radius as f64) * phi.cos()) as i64);
                events.push(event);
            }
        }
        let mut last = Event::new("MOUSEMOVE", "NOTHING");
        last.x = Some(x_init);
        last.y = Some(y_init);
        events.push(last);
        Ok(events)
    }
    pub fn operator(win: &Window, args: &[ArgValue], kwargs: &Kwargs, only_validate: bool) -> Result<Vec<Event>, String> {
        let idname = args.first().and_then(|a| a.as_text())
            .ok_or_else(|| "missing operator idname".to_string())?;
        if only_validate {
            if !win.operators.is_empty() && !win.operators.iter().any(|op| op == idname) {
                return Err(format!("Operator {:?} does not exist", idname));
            }
            if let Some(properties) = win.operator_properties.get(idname) {
                for key in kwargs.keys() {
                    if !properties.contains(key) {
                        return Err(format!("Operator {:?} does not have a {:?} property", idname, key));
                    }
                }
            }
            return Ok(Vec::new());
        }
        // Execution binds the operator to a temporary key and taps it.
        Ok(vec![Event::new("F24", "TAP")])
    }
}

pub fn handle_action(
    win: &Window, sim: &Simulator, op: &str, args: &[ArgValue], kwargs: &Kwargs,
    event_types: &[&str], only_validate: bool,
) -> Result<Vec<Event>, String> {
    match op {
        "area_maximize" => ActionHandlers::area_maximize(win, kwargs, only_validate),
        "menu" => ActionHandlers::menu(args, only_validate),
        "event" => ActionHandlers::event(kwargs, event_types, only_validate),
        "cursor_motion" => ActionHandlers::cursor_motion(sim, kwargs, only_validate),
        "operator" => ActionHandlers::operator(win, args, kwargs, only_validate),
        _ => Err(format!("Action {:?} is not found in {:?}", op, ACTION_DIR)),
    }
}

// ---------- action-string parsing ----------
fn split_top_level(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for ch in text.chars() {
        match quote {
            Some(q) => {
                current.push(ch);
                if ch == q { quote = None; }
            }
            None => match ch {
                '\'' | '"' => { quote = Some(ch); current.push(ch); }
                '(' | '[' => { depth += 1; current.push(ch); }
                ')' | ']' => { depth -= 1; current.push(ch); }
                ',' if depth == 0 => { parts.push(current.trim().to_string()); current = String::new(); }
                _ => current.push(ch),
            },
        }
    }
    if !current.trim().is_empty() { parts.push(current.trim().to_string()); }
    parts
}
fn parse_value(text: &str) -> ArgValue {
    let text = text.trim();
    if (text.starts_with('"') && text.ends_with('"')) || (text.starts_with('\'') && text.ends_with('\'')) {
        return ArgValue::Text(text[1..text.len() - 1].to_string());
    }
    match text {
        "True" | "true" => return ArgValue::Bool(true),
        "False" | "false" => return ArgValue::Bool(false),
        "None" => return ArgValue::None,
        _ => {}
    }
    if let Ok(i) = text.parse::<i64>() { return ArgValue::Int(i); }
    if let Ok(f) = text.parse::<f64>() { return ArgValue::Float(f); }
    ArgValue::Text(text.to_string())
}
pub fn parse_action(value: &str, index: usize) -> Result<(String, Vec<ArgValue>, Kwargs), String> {
    let Some(split) = value.find('(') else {
        return Ok((value.to_string(), Vec::new(), Kwargs::new()));
    };
    if !value.ends_with(')') {
        return Err(format!("Unable to parse {:?} at index {}", value, index));
    }
    let op = value[..split].to_string();
    let inner = &value[split + 1..value.len() - 1];
    let mut args = Vec::new();
    let mut kwargs = Kwargs::new();
    for part in split_top_level(inner) {
        if let Some((key, raw)) = part.split_once('=') {
            let key = key.trim();
            if key.chars().all(|c| c.is_alphanumeric() || c == '_') && !key.is_empty() {
                kwargs.insert(key.to_string(), parse_value(raw));
                continue;
            }
        }
        args.push(parse_value(&part));
    }
    Ok((op, args, kwargs))
}
pub fn validate_action(win: &Window, value: &str, index: usize, event_types: &[&str])
    -> Result<(String, Vec<ArgValue>, Kwargs), String> {
    let (op, args, kwargs) = parse_action(value, index)?;
    let sim = Simulator::new(win);
    let dummy = handle_action(win, &sim, &op, &args, &kwargs, event_types, true)
        .map_err(|e| format!("Invalid 'action' arguments {:?} at index {}, {}", value, index, e))?;
    assert!(dummy.is_empty(), "validation must not yield events");
    Ok((op, args, kwargs))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Args {
    pub keep_open: bool,
    pub time_actions: bool,
    pub actions: Vec<(String, Vec<ArgValue>, Kwargs)>,
}
pub fn argparse_create(win: &Window, argv: &[String], event_types: &[&str]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--keep-open" => args.keep_open = true,
            "--time-actions" => args.time_actions = true,
            "--actions" => {
                let mut index = 0;
                while i + 1 < argv.len() && !argv[i + 1].starts_with("--") {
                    i += 1;
                    args.actions.push(validate_action(win, &argv[i], index, event_types)?);
                    index += 1;
                }
            }
            other => return Err(format!("unknown argument {}", other)),
        }
        i += 1;
    }
    if args.actions.is_empty() { return Err("--actions is required".into()); }
    Ok(args)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub show_splash: bool,
    pub smooth_view: i64,
    pub use_save_prompt: bool,
    pub show_developer_ui: bool,
    pub use_auto_save_temporary_files: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self { show_splash: true, smooth_view: 1, use_save_prompt: true,
            show_developer_ui: false, use_auto_save_temporary_files: true }
    }
}
pub fn setup_default_preferences(prefs: &mut Preferences) {
    prefs.show_splash = false;
    prefs.smooth_view = 0;
    prefs.use_save_prompt = false;
    prefs.show_developer_ui = true;
    prefs.use_auto_save_temporary_files = false;
}

pub fn main_event_iter(
    win: &Window, action_list: &[(String, Vec<ArgValue>, Kwargs)], event_types: &[&str], time_actions: bool,
) -> Result<Vec<Event>, String> {
    let mut sim = Simulator::new(win);
    let mut events = Vec::new();
    if let Some(area) = find_main_area(win, None) {
        let mut center = Event::new("MOUSEMOVE", "NOTHING");
        center.x = Some(area.x + area.width / 2);
        center.y = Some(area.y + area.height / 2);
        sim.last_x = center.x.unwrap_or(sim.last_x);
        sim.last_y = center.y.unwrap_or(sim.last_y);
        events.push(center);
    }
    for (op, args, kwargs) in action_list {
        let start = std::time::Instant::now();
        events.extend(handle_action(win, &sim, op, args, kwargs, event_types, false)?);
        if time_actions {
            println!("{:.4}: {}", start.elapsed().as_secs_f64(), repr_action(op, args, kwargs));
        }
    }
    Ok(events)
}

pub fn main_with<F: FnMut(&Event)>(win: &Window, argv: &[String], event_types: &[&str], sink: &mut F) -> i32 {
    let tail: Vec<String> = match argv.iter().position(|a| a == "--") {
        Some(index) => argv[index + 1..].to_vec(),
        None => argv.to_vec(),
    };
    let args = match argparse_create(win, &tail, event_types) {
        Ok(a) => a,
        Err(message) => { println!("{}", message); return 1; }
    };
    let mut prefs = Preferences::default();
    setup_default_preferences(&mut prefs);
    match main_event_iter(win, &args.actions, event_types, args.time_actions) {
        Ok(events) => {
            let mut sim = Simulator::new(win);
            sim.run_event_simulate(&events, sink);
            0
        }
        Err(message) => { println!("{}", message); 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_types_text() {
        let events = ActionHandlers::menu(&[ArgValue::Text("ab".into())], false).expect("menu");
        assert_eq!(events.first().map(|e| e.event_type.as_str()), Some("F3"));
        assert_eq!(events.last().map(|e| e.event_type.as_str()), Some("RET"));
        assert!(events.iter().any(|e| e.unicode == Some('a')));
    }
    #[test]
    fn parse_and_validate_action() {
        let win = Window::default();
        let (op, args, kwargs) = validate_action(&win, "operator(\"object.mode_set\", mode=\"EDIT\")", 0, &[])
            .expect("valid action");
        assert_eq!(op, "operator");
        assert_eq!(args[0].as_text(), Some("object.mode_set"));
        assert_eq!(kwargs["mode"].as_text(), Some("EDIT"));
    }
    #[test]
    fn tap_expands_and_fills_coordinates() {
        let win = Window::default();
        let mut sim = Simulator::new(&win);
        let mut seen = Vec::new();
        sim.run_event_simulate(&[Event::new("LEFTMOUSE", "TAP")], &mut |e| seen.push(e.clone()));
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].value, "PRESS");
        assert_eq!(seen[0].x, Some(400));
    }
    #[test]
    fn cursor_motion_circle() {
        let win = Window::default();
        let sim = Simulator::new(&win);
        let mut kwargs = Kwargs::new();
        kwargs.insert("path".into(), ArgValue::Text("CIRCLE".into()));
        kwargs.insert("steps".into(), ArgValue::Int(4));
        kwargs.insert("radius".into(), ArgValue::Int(10));
        let events = ActionHandlers::cursor_motion(&sim, &kwargs, false).expect("motion");
        assert_eq!(events.len(), 6);
    }
}
