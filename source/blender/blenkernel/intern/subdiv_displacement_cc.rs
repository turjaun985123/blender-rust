//! Detaching a displacement evaluator from a subdivision surface.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_displacement.cc";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

/// Displacement evaluator functor (BKE_subdiv.hh): optional lazy
/// initialisation, evaluation, and data cleanup. In Rust the cleanup is
/// the `free` hook plus dropping the boxed evaluator.
pub struct Displacement {
    pub initialize: Option<Box<dyn FnMut(&mut Displacement)>>,
    pub eval_displacement: Option<Box<dyn FnMut(&mut Displacement, i32, f32, f32, [f32; 3], [f32; 3]) -> [f32; 3]>>,
    pub free: Option<Box<dyn FnMut(&mut Displacement)>>,
    pub user_data: Option<Box<dyn std::any::Any>>,
}

impl Displacement {
    pub fn new() -> Self {
        Self { initialize: None, eval_displacement: None, free: None, user_data: None }
    }
    pub fn eval(&mut self, ptex_face: i32, u: f32, v: f32, dp_du: [f32; 3], dp_dv: [f32; 3]) -> [f32; 3] {
        // Take the hook out so it can receive &mut self without aliasing.
        match self.eval_displacement.take() {
            Some(mut f) => {
                let result = f(self, ptex_face, u, v, dp_du, dp_dv);
                self.eval_displacement = Some(f);
                result
            }
            None => [0.0; 3],
        }
    }
}

/// Minimal subdivision descriptor carrying the displacement evaluator.
#[derive(Default)]
pub struct Subdiv {
    pub displacement_evaluator: Option<Box<Displacement>>,
}

/// Free the evaluator's data (via its `free` hook when present), drop the
/// evaluator, and clear the pointer. No-op when none is attached.
pub fn displacement_detach(subdiv: &mut Subdiv) {
    if let Some(mut evaluator) = subdiv.displacement_evaluator.take() {
        if let Some(mut free) = evaluator.free.take() {
            free(&mut evaluator);
        }
        // Dropping `evaluator` here is the MEM_delete equivalent.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    #[test]
    fn detach_runs_free_hook_once_and_clears() {
        let freed = Arc::new(Mutex::new(0));
        let flag = Arc::clone(&freed);
        let mut disp = Displacement::new();
        disp.free = Some(Box::new(move |_d: &mut Displacement| { *flag.lock().unwrap() += 1; }));
        disp.eval_displacement = Some(Box::new(|_d, _f, u, v, _a, _b| [u, v, 0.0]));
        let mut subdiv = Subdiv { displacement_evaluator: Some(Box::new(disp)) };
        assert_eq!(subdiv.displacement_evaluator.as_mut().unwrap()
            .eval(0, 0.25, 0.5, [0.0; 3], [0.0; 3]), [0.25, 0.5, 0.0]);
        displacement_detach(&mut subdiv);
        assert!(subdiv.displacement_evaluator.is_none());
        assert_eq!(*freed.lock().unwrap(), 1);
        displacement_detach(&mut subdiv); // no-op
        assert_eq!(*freed.lock().unwrap(), 1);
    }
}
