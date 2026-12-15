//! Rust mirror of `source/blender/ikplugin/intern/ikplugin_api.cc` (7d892b4e).
//!
//! Plugin table + `BIK_*` dispatch. The table is built from the
//! compile-time backend set (legacy first, then iTaSC, then a null
//! sentinel); `get_plugin` rejects a missing pose and any index outside
//! `[0, table_len - 1)`, so the sentinel is never dispatched to. Every
//! dispatcher silently skips a null hook — that is how legacy IK, which
//! has no cache/param/test hooks, coexists with iTaSC.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/ikplugin_api.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct Scene { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct bPose {
    pub iksolver: i32,
    pub has_ikdata: bool,
    /// Call log stand-in so dispatch is observable in tests/headless use.
    pub calls: Vec<&'static str>,
}
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String, pub pose: Option<bPose> }
#[derive(Clone, Debug, Default)] pub struct bPoseChannel { pub name: String }
#[derive(Clone, Debug, Default)] pub struct bConstraint { pub name: String, pub flag: u32 }

pub type InitializeTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, f32);
pub type ExecuteTreeFn = fn(&mut Depsgraph, &mut Scene, &mut Object, Option<&mut bPoseChannel>, f32);
pub type ReleaseTreeFn = fn(&mut Scene, &mut Object, f32);
pub type PoseFn = fn(&mut bPose);
pub type TestConstraintFn = fn(&Object, &mut bConstraint);

#[derive(Clone, Copy, Default)]
pub struct IKPlugin {
    pub initialize_tree_func: Option<InitializeTreeFn>,
    pub execute_tree_func: Option<ExecuteTreeFn>,
    pub release_tree_func: Option<ReleaseTreeFn>,
    pub remove_armature_func: Option<PoseFn>,
    pub clear_cache: Option<PoseFn>,
    pub update_param: Option<PoseFn>,
    pub test_constraint: Option<TestConstraintFn>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { Legacy, Itasc }

// Recording stand-ins for the real backend entry points (implemented in
// iksolver_plugin_cc.rs / itasc_plugin_cc.rs); they mark the pose so the
// dispatch path itself is exercisable without a depsgraph.
fn legacy_init(_d: &mut Depsgraph, _s: &mut Scene, ob: &mut Object, _t: f32) { log(ob, "legacy:init"); }
fn legacy_exec(_d: &mut Depsgraph, _s: &mut Scene, ob: &mut Object, _p: Option<&mut bPoseChannel>, _t: f32) { log(ob, "legacy:exec"); }
fn legacy_release(_s: &mut Scene, ob: &mut Object, _t: f32) { log(ob, "legacy:release"); }
fn legacy_clear(p: &mut bPose) { p.calls.push("legacy:clear_data"); p.has_ikdata = false; }
fn itasc_init(_d: &mut Depsgraph, _s: &mut Scene, ob: &mut Object, _t: f32) { log(ob, "itasc:init"); }
fn itasc_exec(_d: &mut Depsgraph, _s: &mut Scene, ob: &mut Object, _p: Option<&mut bPoseChannel>, _t: f32) { log(ob, "itasc:exec"); }
fn itasc_release(_s: &mut Scene, ob: &mut Object, _t: f32) { log(ob, "itasc:release"); }
fn itasc_clear(p: &mut bPose) { p.calls.push("itasc:clear_data"); p.has_ikdata = false; }
fn itasc_clear_cache(p: &mut bPose) { p.calls.push("itasc:clear_cache"); }
fn itasc_update_param(p: &mut bPose) { p.calls.push("itasc:update_param"); }
fn itasc_test(_ob: &Object, cons: &mut bConstraint) { cons.flag |= TESTED_FLAG; }
pub const TESTED_FLAG: u32 = 1 << 16;

fn log(ob: &mut Object, what: &'static str) {
    if let Some(pose) = &mut ob.pose { pose.calls.push(what); }
}

pub fn legacy_plugin() -> IKPlugin {
    IKPlugin {
        initialize_tree_func: Some(legacy_init),
        execute_tree_func: Some(legacy_exec),
        release_tree_func: Some(legacy_release),
        remove_armature_func: Some(legacy_clear),
        clear_cache: None,
        update_param: None,
        test_constraint: None,
    }
}
pub fn itasc_plugin() -> IKPlugin {
    IKPlugin {
        initialize_tree_func: Some(itasc_init),
        execute_tree_func: Some(itasc_exec),
        release_tree_func: Some(itasc_release),
        remove_armature_func: Some(itasc_clear),
        clear_cache: Some(itasc_clear_cache),
        update_param: Some(itasc_update_param),
        test_constraint: Some(itasc_test),
    }
}

/// Build `ikplugin_tab`: compiled-in backends in order + null sentinel.
pub fn build_plugin_table(backends: &[Backend]) -> Vec<IKPlugin> {
    let mut table: Vec<IKPlugin> = backends.iter().map(|b| match b {
        Backend::Legacy => legacy_plugin(),
        Backend::Itasc => itasc_plugin(),
    }).collect();
    table.push(IKPlugin::default());
    table
}
pub fn default_plugin_table() -> Vec<IKPlugin> {
    build_plugin_table(&[Backend::Legacy, Backend::Itasc])
}

/// `get_plugin`: null pose, negative index, or index at/past the
/// sentinel all yield no plugin.
pub fn get_plugin<'a>(table: &'a [IKPlugin], pose: Option<&bPose>) -> Option<&'a IKPlugin> {
    let pose = pose?;
    if pose.iksolver < 0 || (pose.iksolver as usize) + 1 >= table.len() {
        return None;
    }
    table.get(pose.iksolver as usize)
}
fn plugin_for_object<'a>(table: &'a [IKPlugin], ob: &Object) -> Option<&'a IKPlugin> {
    get_plugin(table, ob.pose.as_ref())
}

pub fn bik_init_tree(table: &[IKPlugin], dg: &mut Depsgraph, scene: &mut Scene, ob: &mut Object, ctime: f32) {
    if let Some(f) = plugin_for_object(table, ob).and_then(|p| p.initialize_tree_func) {
        f(dg, scene, ob, ctime);
    }
}
pub fn bik_execute_tree(table: &[IKPlugin], dg: &mut Depsgraph, scene: &mut Scene, ob: &mut Object,
                        pchan: Option<&mut bPoseChannel>, ctime: f32) {
    if let Some(f) = plugin_for_object(table, ob).and_then(|p| p.execute_tree_func) {
        f(dg, scene, ob, pchan, ctime);
    }
}
pub fn bik_release_tree(table: &[IKPlugin], scene: &mut Scene, ob: &mut Object, ctime: f32) {
    if let Some(f) = plugin_for_object(table, ob).and_then(|p| p.release_tree_func) {
        f(scene, ob, ctime);
    }
}
pub fn bik_clear_data(table: &[IKPlugin], pose: &mut bPose) {
    // Copy the fn pointer out first: hook borrows pose mutably.
    let f = get_plugin(table, Some(pose)).and_then(|p| p.remove_armature_func);
    if let Some(f) = f { f(pose); }
}
pub fn bik_clear_cache(table: &[IKPlugin], pose: &mut bPose) {
    let f = get_plugin(table, Some(pose)).and_then(|p| p.clear_cache);
    if let Some(f) = f { f(pose); }
}
pub fn bik_update_param(table: &[IKPlugin], pose: &mut bPose) {
    let f = get_plugin(table, Some(pose)).and_then(|p| p.update_param);
    if let Some(f) = f { f(pose); }
}
pub fn bik_test_constraint(table: &[IKPlugin], ob: &Object, cons: &mut bConstraint) {
    if let Some(f) = plugin_for_object(table, ob).and_then(|p| p.test_constraint) {
        f(ob, cons);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ob_with(iksolver: i32) -> Object {
        Object { pose: Some(bPose { iksolver, has_ikdata: true, calls: vec![] }), ..Default::default() }
    }
    #[test]
    fn bounds_and_sentinel() {
        let t = default_plugin_table();
        assert_eq!(t.len(), 3);
        assert!(get_plugin(&t, None).is_none());
        assert!(get_plugin(&t, Some(&bPose { iksolver: -1, ..Default::default() })).is_none());
        assert!(get_plugin(&t, Some(&bPose { iksolver: 2, ..Default::default() })).is_none());
        assert!(get_plugin(&t, Some(&bPose { iksolver: 1, ..Default::default() })).is_some());
    }
    #[test]
    fn legacy_skips_itasc_hooks() {
        let t = default_plugin_table();
        let mut pose = bPose { iksolver: 0, has_ikdata: true, calls: vec![] };
        bik_clear_cache(&t, &mut pose);
        bik_update_param(&t, &mut pose);
        assert!(pose.calls.is_empty());
        bik_clear_data(&t, &mut pose);
        assert_eq!(pose.calls, vec!["legacy:clear_data"]);
        assert!(!pose.has_ikdata);
    }
    #[test]
    fn itasc_full_dispatch() {
        let t = default_plugin_table();
        let (mut dg, mut sc) = (Depsgraph::default(), Scene::default());
        let mut ob = ob_with(1);
        bik_init_tree(&t, &mut dg, &mut sc, &mut ob, 1.0);
        bik_execute_tree(&t, &mut dg, &mut sc, &mut ob, None, 1.0);
        bik_release_tree(&t, &mut sc, &mut ob, 1.0);
        let mut cons = bConstraint::default();
        bik_test_constraint(&t, &ob, &mut cons);
        assert_eq!(ob.pose.unwrap().calls, vec!["itasc:init", "itasc:exec", "itasc:release"]);
        assert_ne!(cons.flag & TESTED_FLAG, 0);
    }
    #[test]
    fn no_backends_no_dispatch() {
        let t = build_plugin_table(&[]);
        let mut pose = bPose { iksolver: 0, ..Default::default() };
        bik_clear_data(&t, &mut pose);
        assert!(pose.calls.is_empty());
    }
}
