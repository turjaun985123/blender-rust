//! Rust equivalent of upstream `driver.cc`.
//! Stand-ins: RNA resolution and driver evaluation are caller closures.

pub const ORIGINAL_PATH: &str = "source/blender/animrig/intern/driver.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: RNA resolution and driver expression evaluation are caller-supplied stand-ins";

#[derive(Clone, Copy, Debug, Default)]
pub struct AnimationEvalContext { pub eval_time: f32 }

#[derive(Clone, Debug)]
pub struct PathResolvedRna { pub path: String, pub array_index: i32 }

#[derive(Clone, Debug)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub has_driver: bool,
}

/// Returns 0.0 when the RNA path cannot be resolved, matching upstream.
pub fn evaluate_driver_from_rna_pointer(
    anim_eval_context: &AnimationEvalContext,
    ptr_path: &str,
    prop_identifier: &str,
    fcurve: &FCurve,
    resolve: &dyn Fn(&str, &str, i32) -> Option<PathResolvedRna>,
    evaluate_driver: &dyn Fn(&PathResolvedRna, &FCurve, &AnimationEvalContext) -> f32,
) -> f32 {
    let Some(resolved) = resolve(ptr_path, prop_identifier, fcurve.array_index) else {
        return 0.0;
    };
    evaluate_driver(&resolved, fcurve, anim_eval_context)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unresolved_path_yields_zero() {
        let fcu = FCurve { rna_path: "location".into(), array_index: 0, has_driver: true };
        let value = evaluate_driver_from_rna_pointer(
            &AnimationEvalContext { eval_time: 3.0 }, "object", "location", &fcu,
            &|_, _, _| None, &|_, _, _| 42.0);
        assert_eq!(value, 0.0);
    }
    #[test]
    fn resolved_path_delegates_to_driver() {
        let fcu = FCurve { rna_path: "location".into(), array_index: 1, has_driver: true };
        let value = evaluate_driver_from_rna_pointer(
            &AnimationEvalContext { eval_time: 3.0 }, "object", "location", &fcu,
            &|ptr, prop, index| Some(PathResolvedRna {
                path: format!("{ptr}.{prop}"), array_index: index }),
            &|resolved, _, ctx| resolved.array_index as f32 + ctx.eval_time);
        assert_eq!(value, 4.0);
    }
}
