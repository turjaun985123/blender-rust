//! SDL3/OpenGL window for the standalone GUI. SDL and epoxy calls go
//! through a stand-in trait; event handling matches the original.
//! Text rendering is unsupported upstream: info/help go to the log,
//! deduplicated.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/window.cpp";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written-partial: SDL3 window/context and epoxy GL calls are stand-ins";

pub type WindowInitFunc = Box<dyn FnMut()>;
pub type WindowExitFunc = Box<dyn FnMut()>;
pub type WindowResizeFunc = Box<dyn FnMut(i32, i32)>;
pub type WindowDisplayFunc = Box<dyn FnMut()>;
pub type WindowKeyboardFunc = Box<dyn FnMut(u8)>;
pub type WindowMotionFunc = Box<dyn FnMut(i32, i32, i32)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton { Left, Right, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonState { Down, Up }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowEvent {
    KeyDown(u32),
    MouseMotion { x: f32, y: f32 },
    MouseButton { button: MouseButton, state: ButtonState, x: f32, y: f32 },
    WindowResized { width: i32, height: i32 },
    Quit,
}

/// SDL/GL operations used by the window loop.
pub trait Sdl {
    fn init_video(&mut self) -> bool;
    fn gl_set_core_profile_and_share(&mut self);
    /// Returns window handle, 0 on failure.
    fn create_window(&mut self, title: &str, width: i32, height: i32) -> usize;
    fn last_error(&mut self) -> String;
    fn raise_window(&mut self, window: usize);
    fn gl_create_context(&mut self, window: usize) -> usize;
    fn gl_make_current(&mut self, window: usize, context: usize);
    fn gl_swap_window(&mut self, window: usize);
    fn gl_destroy_context(&mut self, context: usize);
    fn destroy_window(&mut self, window: usize);
    fn quit(&mut self);
    fn poll_event(&mut self) -> Option<WindowEvent>;
    fn wait_event_timeout_ms(&mut self, timeout_ms: i32);
    // Fixed-function GL setup for the display pass.
    fn viewport(&mut self, width: i32, height: i32);
    fn clear(&mut self, r: f32, g: f32, b: f32, a: f32);
    fn ortho(&mut self, width: i32, height: i32);
}

pub struct Window {
    pub initf: Option<WindowInitFunc>,
    pub exitf: Option<WindowExitFunc>,
    pub resize: Option<WindowResizeFunc>,
    pub display: Option<WindowDisplayFunc>,
    pub keyboard: Option<WindowKeyboardFunc>,
    pub motion: Option<WindowMotionFunc>,
    pub first_display: bool,
    pub redraw: bool,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub mouse_but0: bool,
    pub mouse_but2: bool,
    pub width: i32,
    pub height: i32,
    pub window: usize,
    pub gl_context: usize,
    /// Models the GL-context mutex: enable locks, disable unlocks.
    pub gl_context_locked: bool,
    last_text: String,
    pub log: Vec<String>,
    pub version_string: String,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            initf: None, exitf: None, resize: None, display: None,
            keyboard: None, motion: None,
            first_display: true, redraw: false,
            mouse_x: 0, mouse_y: 0, mouse_but0: false, mouse_but2: false,
            width: 0, height: 0, window: 0, gl_context: 0,
            gl_context_locked: false, last_text: String::new(),
            log: Vec::new(), version_string: String::new(),
        }
    }
}

impl Window {
    pub fn display_text(&mut self, _x: i32, _y: i32, text: &str) {
        if text != self.last_text {
            self.log.push(text.to_string());
            self.last_text = text.to_string();
        }
    }

    pub fn display_info(&mut self, info: &str) {
        let height = 20;
        self.display_text(10, 7 + self.height - height, info);
    }

    pub fn help_lines(&self) -> Vec<(i32, i32, String)> {
        let w = (self.width as f32 / 1.15) as i32;
        let h = (self.height as f32 / 1.15) as i32;
        let x1 = (self.width - w) / 2;
        let y2 = (self.height - h) / 2 + h;
        [
            (20, format!("Cycles Renderer {}", self.version_string)),
            (40, "(C) 2011-2016 Blender Foundation".into()),
            (80, "Controls:".into()),
            (100, "h:  Info/Help".into()),
            (120, "r:  Reset".into()),
            (140, "p:  Pause".into()),
            (160, "esc:  Cancel".into()),
            (180, "q:  Quit program".into()),
            (210, "i:  Interactive mode".into()),
            (230, "Left mouse:  Move camera".into()),
            (250, "Right mouse:  Rotate camera".into()),
            (270, "W/A/S/D:  Move camera".into()),
            (290, "0/1/2/3:  Set max bounces".into()),
        ].into_iter()
            .map(|(dy, text)| (x1 + 20, y2 - dy, text)).collect()
    }

    pub fn display_help(&mut self) {
        for (x, y, text) in self.help_lines() {
            self.display_text(x, y, &text);
        }
    }

    pub fn display(&mut self, sdl: &mut dyn Sdl) {
        if self.first_display {
            if let Some(initf) = self.initf.as_mut() { initf(); }
            // exitf is registered with atexit upstream.
            self.first_display = false;
        }
        self.opengl_context_enable(sdl);
        sdl.viewport(self.width, self.height);
        sdl.clear(0.05, 0.05, 0.05, 0.0);
        sdl.ortho(self.width, self.height);
        if let Some(display) = self.display.as_mut() { display(); }
        sdl.gl_swap_window(self.window);
        self.opengl_context_disable(sdl);
    }

    pub fn reshape(&mut self, width: i32, height: i32) {
        if self.width != width || self.height != height {
            if let Some(resize) = self.resize.as_mut() {
                resize(width, height);
            }
        }
        self.width = width;
        self.height = height;
    }

    /// Returns true when the program should quit ('q').
    pub fn keyboard(&mut self, key: u8) -> bool {
        if let Some(keyboard) = self.keyboard.as_mut() { keyboard(key); }
        if key == b'q' {
            if let Some(exitf) = self.exitf.as_mut() { exitf(); }
            return true;
        }
        false
    }

    pub fn mouse(&mut self, button: MouseButton, state: ButtonState,
                 x: i32, y: i32) {
        match button {
            MouseButton::Left => match state {
                ButtonState::Down => {
                    self.mouse_x = x; self.mouse_y = y;
                    self.mouse_but0 = true;
                }
                ButtonState::Up => self.mouse_but0 = false,
            },
            MouseButton::Right => match state {
                ButtonState::Down => {
                    self.mouse_x = x; self.mouse_y = y;
                    self.mouse_but2 = true;
                }
                ButtonState::Up => self.mouse_but2 = false,
            },
            MouseButton::Other => {}
        }
    }

    pub fn motion(&mut self, x: i32, y: i32) {
        let button = if self.mouse_but0 { 0 } else { 2 };
        let dist_x = x - self.mouse_x;
        let dist_y = y - self.mouse_y;
        if let Some(motion) = self.motion.as_mut() {
            motion(dist_x, dist_y, button);
        }
        self.mouse_x = x;
        self.mouse_y = y;
    }

    pub fn opengl_context_enable(&mut self, sdl: &mut dyn Sdl) -> bool {
        self.gl_context_locked = true;
        sdl.gl_make_current(self.window, self.gl_context);
        true
    }

    pub fn opengl_context_disable(&mut self, sdl: &mut dyn Sdl) {
        sdl.gl_make_current(self.window, 0);
        self.gl_context_locked = false;
    }

    pub fn redraw(&mut self) { self.redraw = true; }

    /// One event-loop iteration; returns true to quit. Split out of
    /// `main_loop` so tests can drive it with scripted events.
    pub fn poll_events(&mut self, sdl: &mut dyn Sdl) -> bool {
        let mut quit = false;
        while !quit {
            let Some(event) = sdl.poll_event() else { break };
            match event {
                WindowEvent::KeyDown(key) if key < 128 => {
                    quit = self.keyboard(key as u8);
                }
                WindowEvent::KeyDown(_) => {}
                WindowEvent::MouseMotion { x, y } => {
                    self.motion(x as i32, y as i32);
                }
                WindowEvent::MouseButton { button, state, x, y } => {
                    self.mouse(button, state, x as i32, y as i32);
                }
                WindowEvent::WindowResized { width, height } => {
                    self.reshape(width, height);
                }
                WindowEvent::Quit => {
                    if let Some(exitf) = self.exitf.as_mut() { exitf(); }
                    quit = true;
                }
            }
        }
        quit
    }

    pub fn main_loop(&mut self, sdl: &mut dyn Sdl, title: &str,
                     width: i32, height: i32) {
        self.width = width;
        self.height = height;
        self.first_display = true;
        self.redraw = false;
        sdl.init_video();
        sdl.gl_set_core_profile_and_share();
        self.window = sdl.create_window(title, width, height);
        if self.window == 0 {
            let error = sdl.last_error();
            self.log.push(format!("Failed to create window: {error}"));
            return;
        }
        sdl.raise_window(self.window);
        self.gl_context = sdl.gl_create_context(self.window);
        sdl.gl_make_current(self.window, 0);
        self.reshape(width, height);
        self.display(sdl);
        loop {
            if self.poll_events(sdl) { break; }
            if self.redraw {
                self.redraw = false;
                self.display(sdl);
            }
            sdl.wait_event_timeout_ms(100);
        }
        sdl.gl_destroy_context(self.gl_context);
        sdl.destroy_window(self.window);
        sdl.quit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[derive(Default)]
    struct FakeSdl { events: Vec<WindowEvent>, calls: Vec<String> }
    impl Sdl for FakeSdl {
        fn init_video(&mut self) -> bool { true }
        fn gl_set_core_profile_and_share(&mut self) {}
        fn create_window(&mut self, _t: &str, _w: i32, _h: i32) -> usize { 1 }
        fn last_error(&mut self) -> String { String::new() }
        fn raise_window(&mut self, _w: usize) {}
        fn gl_create_context(&mut self, _w: usize) -> usize { 2 }
        fn gl_make_current(&mut self, _w: usize, _c: usize) {}
        fn gl_swap_window(&mut self, _w: usize) {
            self.calls.push("swap".into());
        }
        fn gl_destroy_context(&mut self, _c: usize) {}
        fn destroy_window(&mut self, _w: usize) {}
        fn quit(&mut self) { self.calls.push("quit".into()); }
        fn poll_event(&mut self) -> Option<WindowEvent> {
            if self.events.is_empty() { None }
            else { Some(self.events.remove(0)) }
        }
        fn wait_event_timeout_ms(&mut self, _t: i32) {}
        fn viewport(&mut self, _w: i32, _h: i32) {}
        fn clear(&mut self, _r: f32, _g: f32, _b: f32, _a: f32) {}
        fn ortho(&mut self, _w: i32, _h: i32) {}
    }
    #[test]
    fn main_loop_quit_on_q() {
        let keys = Rc::new(RefCell::new(Vec::new()));
        let sink = keys.clone();
        let mut window = Window {
            keyboard: Some(Box::new(move |k| sink.borrow_mut().push(k))),
            version_string: "4.x".into(),
            ..Default::default()
        };
        let mut sdl = FakeSdl {
            events: vec![WindowEvent::KeyDown(b'h' as u32),
                         WindowEvent::KeyDown(b'q' as u32)],
            ..Default::default()
        };
        window.main_loop(&mut sdl, "Cycles: scene.xml", 800, 600);
        assert_eq!(*keys.borrow(), vec![b'h', b'q']);
        assert!(sdl.calls.contains(&"quit".to_string()));
    }
    #[test]
    fn mouse_motion_deltas_and_help() {
        let motions = Rc::new(RefCell::new(Vec::new()));
        let sink = motions.clone();
        let mut window = Window {
            motion: Some(Box::new(move |x, y, b|
                sink.borrow_mut().push((x, y, b)))),
            width: 800, height: 600, ..Default::default()
        };
        window.mouse(MouseButton::Left, ButtonState::Down, 100, 100);
        window.motion(110, 90);
        assert_eq!(*motions.borrow(), vec![(10, -10, 0)]);
        window.display_info("info");
        window.display_info("info"); // deduplicated
        assert_eq!(window.log.len(), 1);
        assert_eq!(window.help_lines().len(), 13);
    }
}
