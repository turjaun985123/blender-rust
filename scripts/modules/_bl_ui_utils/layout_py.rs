//! Temporarily override a layout's operator context (context manager).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_ui_utils/layout.py";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";
/// Stand-in for a UILayout: only the operator context is modelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout { pub operator_context: String }
impl Layout {
    pub fn new(ctx: &str) -> Self { Self { operator_context: ctx.to_string() } }
    /// Run `f` with `op_context` installed; the original context is
    /// restored afterwards even if `f` panics (the `finally:` clause).
    pub fn operator_context<R, F: FnOnce(&mut Layout) -> R>(&mut self, op_context: &str, f: F) -> R {
        let orig = std::mem::replace(&mut self.operator_context, op_context.to_string());
        struct Restore<'a> { layout: &'a mut Layout, orig: String }
        impl Drop for Restore<'_> {
            fn drop(&mut self) { self.layout.operator_context = std::mem::take(&mut self.orig); }
        }
        // SAFETY of approach: run f on a reborrow, restore via guard on drop.
        let result = {
            let guard = Restore { layout: self, orig };
            let r = f(&mut *guard.layout);
            r
        };
        result
    }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn restores() {
        let mut l = Layout::new("EXEC_DEFAULT");
        let seen = l.operator_context("INVOKE_REGION_CHANNELS", |l| l.operator_context.clone());
        assert_eq!(seen, "INVOKE_REGION_CHANNELS");
        assert_eq!(l.operator_context, "EXEC_DEFAULT");
    } }
