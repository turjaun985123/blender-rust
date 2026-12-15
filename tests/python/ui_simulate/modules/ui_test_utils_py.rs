//! Event-simulation helpers over stand-in window/area/event types.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/modules/ui_test_utils.py";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: live bpy window/event injection replaced by recorded event sequences";

pub const ALL: &[&str] = &["call_menu","call_operator","cursor_motion_data_x","cursor_motion_data_y",
    "cursor_motion_data_xy","cursor_motion_data_circle","delete_all","get_area_center",
    "get_area_center_from_spacetype","get_window_area_by_type","get_window_size_in_pixels",
    "idle_until","keep_open","poll_sweep","set_and_maximize_view3d_area","test_window"];

#[derive(Clone, Debug, PartialEq)]
pub enum Event { Key(String), Text(String), TextUnicode(String), Return, Idle(f64) }
#[derive(Clone, Debug, Default)]
pub struct EventGenerate { pub window_index: usize, pub events: Vec<Event> }
impl EventGenerate {
    pub fn new(window_index: usize) -> Self { Self{window_index,events:vec![]} }
    fn key(&mut self, k: &str) -> Event { let e=Event::Key(k.into()); self.events.push(e.clone()); e }
    pub fn f3(&mut self) -> Event { self.key("F3") }
    pub fn a(&mut self) -> Event { self.key("A") }
    pub fn delete(&mut self) -> Event { self.key("DELETE") }
    pub fn ret(&mut self) -> Event { self.events.push(Event::Return); Event::Return }
    pub fn text(&mut self, t: &str) -> Event { let e=Event::Text(t.into()); self.events.push(e.clone()); e }
    pub fn text_unicode(&mut self, t: &str) -> Event { let e=Event::TextUnicode(t.into()); self.events.push(e.clone()); e }
}
#[derive(Clone, Debug)]
pub struct Area { pub space_type: String, pub x: i32, pub y: i32, pub width: i32, pub height: i32,
                  pub regions: Vec<String> }
#[derive(Clone, Debug)]
pub struct Window { pub width: i32, pub height: i32, pub areas: Vec<Area> }

pub fn test_window(windows: &[Window], index: usize) -> (EventGenerate, Window) {
    (EventGenerate::new(index), windows[index].clone())
}
pub fn call_operator(e: &mut EventGenerate, text: &str) -> Vec<Event> {
    vec![e.f3(), e.text(text), e.ret()]
}
pub fn call_menu(e: &mut EventGenerate, text: &str) -> Vec<Event> {
    vec![e.f3(), e.text_unicode(&text.replace(" -> ", " \u{25b8} ")), e.ret()]
}
pub fn delete_all(e: &mut EventGenerate) -> Vec<Event> { vec![e.a(), e.delete(), e.ret()] }
pub fn set_and_maximize_view3d_area(e: &mut EventGenerate) -> Vec<Event> {
    vec![e.key("SHIFT+F5"), e.key("CTRL+ALT+SPACE")]
}
pub fn get_window_area_by_type<'a>(w: &'a Window, space_type: &str) -> Option<&'a Area> {
    w.areas.iter().find(|a| a.space_type == space_type)
}
pub fn get_area_center(a: &Area) -> (i32, i32) { (a.x + a.width/2, a.y + a.height/2) }
pub fn get_area_center_from_spacetype(w: &Window, space_type: &str) -> Result<(i32,i32), String> {
    get_window_area_by_type(w, space_type).map(get_area_center)
        .ok_or_else(|| format!("Space Type {space_type:?} not found"))
}
pub fn get_window_size_in_pixels(w: &Window, platform: &str, pixel_size: i32) -> (i32,i32) {
    if platform == "darwin" { (w.width*pixel_size, w.height*pixel_size) } else { (w.width, w.height) }
}
/// Idle ticks emitted until `until` holds or the timeout budget is spent.
pub fn idle_until<F: FnMut() -> bool>(mut until: F, idle: f64, timeout: f64) -> Vec<Event> {
    let mut elapsed = 0.0; let mut out = Vec::new();
    while elapsed < timeout && !until() { out.push(Event::Idle(idle)); elapsed += idle; }
    out
}
pub fn keep_open(use_event_simulate: &mut bool) { *use_event_simulate = false; }
fn stepped(start: i32, end: i32) -> Vec<i32> { (start..end).step_by(80).collect() }
pub fn cursor_motion_data_x(w: &Window, margin: f64) -> Vec<(i32,i32)> {
    stepped((w.width as f64*margin) as i32, (w.width as f64*(1.0-margin)) as i32)
        .into_iter().map(|x| (x, w.height/2)).collect()
}
pub fn cursor_motion_data_y(w: &Window, margin: f64) -> Vec<(i32,i32)> {
    stepped((w.height as f64*margin) as i32, (w.height as f64*(1.0-margin)) as i32)
        .into_iter().map(|y| (w.width/2, y)).collect()
}
pub fn cursor_motion_data_xy(w: &Window, margin: f64) -> Vec<(i32,i32)> {
    stepped((w.width as f64*margin) as i32, (w.width as f64*(1.0-margin)) as i32)
        .into_iter().map(|p| (p,p)).collect()
}
pub fn cursor_motion_data_circle(center: (i32,i32), radius: i32, platform: &str, pixel_size: i32)
    -> Vec<(i32,i32)> {
    let r = if platform=="darwin" { radius*pixel_size } else { radius } as f64;
    let steps = 20;
    (0..=steps).map(|i| {
        let phi = if i==steps { 0.0 } else { (i as f64/steps as f64)*2.0*std::f64::consts::PI };
        ((center.0 as f64 + -r*phi.sin()) as i32, (center.1 as f64 + r*phi.cos()) as i32)
    }).collect()
}
pub fn largest_area(areas: &[Area]) -> Option<&Area> {
    areas.iter().max_by_key(|a| a.width*a.height)
}
/// Split plan for one area: direction follows the longer side.
pub fn split_direction(a: &Area) -> &'static str {
    if a.width >= a.height { "VERTICAL" } else { "HORIZONTAL" }
}
pub fn split_area(areas: &mut Vec<Area>, idx: usize, direction: &str, factor: f64) {
    let a = areas[idx].clone();
    let (mut first, mut second) = (a.clone(), a);
    if direction == "VERTICAL" {
        first.width = (a.width as f64*factor) as i32;
        second.x += first.width; second.width = a.width - first.width;
    } else {
        first.height = (a.height as f64*factor) as i32;
        second.y += first.height; second.height = a.height - first.height;
    }
    areas[idx] = first; areas.push(second);
}
pub fn build_grid(areas: &mut Vec<Area>, target_count: usize) -> Result<usize, String> {
    let mut splits = 0;
    while areas.len() < target_count {
        let prev = areas.len();
        let idx = areas.iter().enumerate()
            .max_by_key(|(_,a)| a.width*a.height).map(|(i,_)| i).unwrap_or(0);
        let dir = split_direction(&areas[idx]);
        split_area(areas, idx, dir, 0.5); splits += 1;
        if areas.len() == prev {
            return Err(format!("Area split did not increase area count (stuck at {prev}). "));
        }
    }
    Ok(splits)
}
pub const UNSETTABLE_EDITOR_TYPES: &[&str] = &["EMPTY","TOPBAR","STATUSBAR"];
#[derive(Clone, Debug)]
pub struct PollSweepResult { pub area_type: String, pub failures: Vec<String>, pub total: usize }
/// Sweep operator polls across settable editor types; each poll returns
/// Ok(bool), a non-bool marker, or an error string.
pub fn poll_sweep<F: FnMut(&str,&str) -> Result<bool,String>>(
    area_types: &[String], operators: &[String], mut poll: F) -> Vec<PollSweepResult> {
    area_types.iter().filter(|t| !UNSETTABLE_EDITOR_TYPES.contains(&t.as_str()))
        .map(|area_type| {
            let mut failures = Vec::new();
            for idname in operators {
                if let Err(ex) = poll(area_type, idname) {
                    failures.push(format!("{area_type}: {idname} poll raised {ex}"));
                }
            }
            PollSweepResult{area_type:area_type.clone(), failures, total:operators.len()}
        }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn win() -> Window { Window{width:1000,height:800,areas:vec![
        Area{space_type:"VIEW_3D".into(),x:0,y:0,width:600,height:800,regions:vec!["WINDOW".into()]},
        Area{space_type:"PROPERTIES".into(),x:600,y:0,width:400,height:800,regions:vec!["WINDOW".into()]}]} }
    #[test] fn operator_and_menu_sequences() {
        let mut e = EventGenerate::new(0);
        assert_eq!(call_operator(&mut e,"Delete"), vec![Event::Key("F3".into()),Event::Text("Delete".into()),Event::Return]);
        let mut e = EventGenerate::new(0);
        assert_eq!(call_menu(&mut e,"Object -> Delete")[1], Event::TextUnicode("Object \u{25b8} Delete".into()));
        let mut e = EventGenerate::new(0);
        assert_eq!(delete_all(&mut e).len(), 3);
        let mut e = EventGenerate::new(0);
        assert_eq!(set_and_maximize_view3d_area(&mut e),
            vec![Event::Key("SHIFT+F5".into()),Event::Key("CTRL+ALT+SPACE".into())]);
    }
    #[test] fn area_lookup_and_centers() {
        let w = win();
        assert_eq!(get_area_center_from_spacetype(&w,"VIEW_3D").unwrap(), (300,400));
        assert!(get_area_center_from_spacetype(&w,"SEQUENCE_EDITOR").is_err());
        assert_eq!(get_window_size_in_pixels(&w,"darwin",2), (2000,1600));
        assert_eq!(get_window_size_in_pixels(&w,"linux",2), (1000,800));
        assert_eq!(largest_area(&w.areas).unwrap().space_type, "VIEW_3D");
    }
    #[test] fn cursor_motion() {
        let w = win();
        let xs = cursor_motion_data_x(&w, 0.2);
        assert_eq!(xs.first(), Some(&(200,400))); assert!(xs.iter().all(|p| p.1==400));
        let ys = cursor_motion_data_y(&w, 0.2);
        assert_eq!(ys.first(), Some(&(500,160)));
        assert!(cursor_motion_data_xy(&w,0.2).iter().all(|p| p.0==p.1));
        let circle = cursor_motion_data_circle((500,400), 100, "linux", 1);
        assert_eq!(circle.len(), 21); assert_eq!(circle[0], (500,500)); assert_eq!(circle[20], circle[0]);
    }
    #[test] fn idle_and_grid_and_poll() {
        let mut n = 0;
        assert_eq!(idle_until(|| { n+=1; n>=3 }, 1.0/60.0, 1.0).len(), 2);
        assert_eq!(idle_until(|| false, 0.5, 1.0).len(), 2);
        let mut areas = win().areas;
        assert_eq!(build_grid(&mut areas, 6).unwrap(), 4); assert_eq!(areas.len(), 6);
        let res = poll_sweep(&["VIEW_3D".into(),"TOPBAR".into()],
            &["object.delete".into(),"mesh.extrude".into()],
            |_,op| if op=="mesh.extrude" { Err("boom".into()) } else { Ok(true) });
        assert_eq!(res.len(), 1); assert_eq!(res[0].total, 2); assert_eq!(res[0].failures.len(), 1);
        let mut sim = true; keep_open(&mut sim); assert!(!sim);
    }
}
