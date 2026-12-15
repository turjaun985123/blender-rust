//! Rust port of `extern/bullet2/src/BulletDynamics/Dynamics/btActionInterface.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/Dynamics/btActionInterface.h";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

pub trait DebugDraw {
    fn draw_line(&mut self, from: [f32;3], to: [f32;3], color: [f32;3]);
    fn draw_sphere(&mut self, center: [f32;3], radius: f32, color: [f32;3]) {
        let _ = (center, radius, color);
    }
}

/// Collision-world view handed to actions (btCollisionWorld* upstream).
pub trait CollisionWorldView {
    fn num_collision_objects(&self) -> usize;
    fn ray_test_closest(&self, from: [f32;3], to: [f32;3]) -> Option<f32>;
}

/// btActionInterface: per-step callbacks (vehicles, character controllers).
pub trait BtActionInterface {
    fn update_action(&mut self, world: &dyn CollisionWorldView, delta_time_step: f32);
    fn debug_draw(&self, drawer: &mut dyn DebugDraw);
}

/// Owned action list mirroring the dynamics world's: add/remove by token,
/// update in insertion order.
pub struct ActionList {
    actions: Vec<(u64, Box<dyn BtActionInterface>)>,
    next_token: u64,
}
impl Default for ActionList { fn default() -> Self { Self::new() } }
impl ActionList {
    pub fn new() -> Self { Self { actions: Vec::new(), next_token: 1 } }
    pub fn add(&mut self, action: Box<dyn BtActionInterface>) -> u64 {
        let token = self.next_token; self.next_token += 1;
        self.actions.push((token, action)); token
    }
    pub fn remove(&mut self, token: u64) -> bool {
        if let Some(i) = self.actions.iter().position(|(t,_)| *t == token) {
            self.actions.remove(i); true } else { false }
    }
    pub fn len(&self) -> usize { self.actions.len() }
    pub fn is_empty(&self) -> bool { self.actions.is_empty() }
    pub fn update_all(&mut self, world: &dyn CollisionWorldView, dt: f32) {
        for (_, a) in &mut self.actions { a.update_action(world, dt); }
    }
    pub fn debug_draw_all(&self, drawer: &mut dyn DebugDraw) {
        for (_, a) in &self.actions { a.debug_draw(drawer); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Counter { ticks: u32 }
    impl BtActionInterface for Counter {
        fn update_action(&mut self, _w: &dyn CollisionWorldView, _dt: f32) {
            self.ticks += 1; }
        fn debug_draw(&self, d: &mut dyn DebugDraw) {
            d.draw_line([0.0;3], [1.0,0.0,0.0], [1.0,0.0,0.0]); }
    }
    struct EmptyWorld;
    impl CollisionWorldView for EmptyWorld {
        fn num_collision_objects(&self) -> usize { 0 }
        fn ray_test_closest(&self, _f: [f32;3], _t: [f32;3]) -> Option<f32> { None }
    }
    struct Lines(usize);
    impl DebugDraw for Lines {
        fn draw_line(&mut self, _f: [f32;3], _t: [f32;3], _c: [f32;3]) { self.0 += 1; }
    }
    #[test]
    fn add_update_remove() {
        let mut list = ActionList::new();
        let t1 = list.add(Box::new(Counter { ticks: 0 }));
        let _t2 = list.add(Box::new(Counter { ticks: 0 }));
        list.update_all(&EmptyWorld, 1.0/60.0);
        let mut lines = Lines(0);
        list.debug_draw_all(&mut lines);
        assert_eq!(lines.0, 2);
        assert!(list.remove(t1));
        assert_eq!(list.len(), 1);
        assert!(!list.remove(t1));
    }
}
