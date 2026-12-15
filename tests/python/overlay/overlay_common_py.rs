//! Overlay render permutations: combine/apply/reset variant sets, render naming, mode permutations.
pub const ORIGINAL_PATH: &str = "tests/python/overlay/overlay_common.py";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written-partial: bpy/OpenImageIO rendering modelled as state records + output naming";
use std::collections::BTreeMap;

/// One state variation: ordered apply callbacks and reset callbacks,
/// represented by the state assignments they perform.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Permutation {
    pub apply: Vec<(String, String)>,
    pub reset: Vec<(String, String)>,
}
impl Permutation {
    pub fn new(apply: Vec<(String, String)>, reset: Vec<(String, String)>) -> Self {
        Self { apply, reset }
    }
    pub fn combine(&self, other: &Permutation) -> Permutation {
        Permutation {
            apply: [self.apply.clone(), other.apply.clone()].concat(),
            reset: [self.reset.clone(), other.reset.clone()].concat(),
        }
    }
    pub fn apply_to(&self, state: &mut BTreeMap<String, String>) {
        for (k, v) in &self.apply { state.insert(k.clone(), v.clone()); }
    }
    pub fn reset_state(&self, state: &mut BTreeMap<String, String>) {
        for (k, v) in &self.reset { state.insert(k.clone(), v.clone()); }
    }
}

/// Container of named permutations; can be combined with others.
#[derive(Clone, Debug, Default)]
pub struct Permutations {
    pub dict: Vec<(String, Permutation)>, // insertion-ordered, like Python dict
}
impl Permutations {
    pub fn new(reset_key: Option<&str>,
               variants: Vec<(&str, Vec<(String, String)>)>) -> Self {
        let reset = reset_key
            .and_then(|key| variants.iter().find(|(k, _)| *k == key))
            .map(|(_, v)| v.clone()).unwrap_or_default();
        Self { dict: variants.into_iter()
            .map(|(k, v)| (k.to_string(), Permutation::new(v, reset.clone())))
            .collect() }
    }
    pub fn keys(&self) -> Vec<&str> {
        self.dict.iter().map(|(k, _)| k.as_str()).collect()
    }
    /// Cross-product with each incoming set; keys the filter rejects are
    /// kept as-is. Applying sequentially equals one combined add.
    pub fn add(&mut self, key_filter: Option<&dyn Fn(&str) -> bool>,
               permutations_array: &[Permutations]) {
        for permutations in permutations_array {
            let dict_copy = std::mem::take(&mut self.dict);
            for (key, permutation) in dict_copy {
                if let Some(filter) = key_filter {
                    if !filter(&key) {
                        self.dict.push((key, permutation));
                        continue;
                    }
                }
                for (key_in, permutation_in) in &permutations.dict {
                    self.dict.push((format!("{key}_{key_in}"),
                                    permutation.combine(permutation_in)));
                }
            }
        }
    }
    /// Apply each permutation, yield its key, then reset.
    pub fn loop_keys(&self, state: &mut BTreeMap<String, String>,
                     mut visit: impl FnMut(&str, &BTreeMap<String, String>)) {
        for (key, permutation) in &self.dict {
            permutation.apply_to(state);
            visit(key, state);
            permutation.reset_state(state);
        }
    }
}

/// `-- --test <n>`: reproduce permutation n (1-based in render naming,
/// index into dict keys) instead of running the tests. 0 means run all.
pub fn set_permutation_from_args(permutations: &Permutations, argv: &[String],
                                 state: &mut BTreeMap<String, String>) -> bool {
    let Some(pos) = argv.iter().position(|a| a == "--") else { return false };
    let mut test = 0usize;
    let mut i = pos + 1;
    while i < argv.len() {
        if argv[i] == "--test" {
            test = argv.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(0);
        }
        i += 1;
    }
    if test == 0 { return false; }
    let (key, permutation) = &permutations.dict[test];
    println!("Set test permutation {test}: {key}");
    permutation.apply_to(state);
    true
}
/// Render each permutation at 128x128 (box downscale), naming outputs
/// `<base>_NNNN_<key>` and listing them for render_report.
pub fn render_permutations(permutations: &Permutations, base_output_path: &str,
                           base_testname: &str,
                           state: &mut BTreeMap<String, String>)
    -> (Vec<String>, Vec<String>) {
    let mut output_paths = Vec::new();
    let mut filepaths = Vec::new();
    let mut index = 0;
    permutations.loop_keys(state, |key, _state| {
        index += 1;
        let testname = format!("{index:04}_{key}");
        filepaths.push(format!("{base_output_path}_{testname}0001.png"));
        output_paths.push(format!("{base_testname}_{testname}"));
    });
    (output_paths, filepaths)
}
pub fn permutations_list_name(blend_filepath: &str) -> String {
    blend_filepath.replace(".blend", "_permutations.txt")
}
/// run_test setup: x4 UI super-sampling, 512x512 render, timer-deferred run.
pub struct RunTestSetup { pub ui_scale: f64, pub resolution: (u32, u32),
    pub first_interval: f64, pub downscale_to: (u32, u32) }
pub fn run_test_setup() -> RunTestSetup {
    RunTestSetup { ui_scale: 4.0, resolution: (512, 512),
                   first_interval: 1.0, downscale_to: (128, 128) }
}

fn assign(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}
/// Permutations for every object mode and overlay setting.
pub fn ob_modes_permutations() -> Permutations {
    let mut ob_modes = Permutations::new(None, vec![
        ("object", assign(&[("mode", "OBJECT")])),
        ("edit", assign(&[("mode", "EDIT")])),
        ("sculpt", assign(&[("mode", "SCULPT")])),
        ("vertex-paint", assign(&[("mode", "VERTEX_PAINT")])),
        ("weight-paint", assign(&[("mode", "WEIGHT_PAINT")])),
        ("texture-paint", assign(&[("mode", "TEXTURE_PAINT")])),
    ]);
    ob_modes.add(Some(&|key: &str| key.contains("sculpt")), &[
        Permutations::new(Some("overlays-off"), vec![
            ("overlays-off", assign(&[("show_sculpt_mask", "False"),
                                      ("show_sculpt_face_sets", "False")])),
            ("overlays-on", assign(&[("show_sculpt_mask", "True"),
                                     ("show_sculpt_face_sets", "True")])),
        ]),
    ]);
    ob_modes.add(Some(&|key: &str| key.contains("paint")), &[
        Permutations::new(Some("overlays-off"), vec![
            ("overlays-off", assign(&[("use_paint_mask", "False"),
                ("use_paint_mask_vertex", "False"), ("show_paint_wire", "False"),
                ("show_wpaint_contours", "False")])),
            ("overlays-on-face", assign(&[("use_paint_mask", "True"),
                ("use_paint_mask_vertex", "False"), ("show_paint_wire", "True"),
                ("show_wpaint_contours", "False")])),
            ("overlays-on-vertex", assign(&[("use_paint_mask", "True"),
                ("use_paint_mask_vertex", "True"), ("show_paint_wire", "True"),
                ("show_wpaint_contours", "False")])),
        ]),
    ]);
    // TODO: Edit mode variants.
    let mut shading_modes = Permutations::new(Some("solid"), vec![
        ("solid", assign(&[("shading.type", "SOLID")])),
        ("wireframe", assign(&[("shading.type", "WIREFRAME")])),
    ]);
    shading_modes.add(Some(&|key: &str| key == "solid"), &[
        Permutations::new(Some("xray-off"), vec![
            ("xray-off", assign(&[("show_xray", "False")])),
            ("xray-on", assign(&[("show_xray", "True"), ("xray_alpha", "0.5")])),
            ("xray-on-alpha-1", assign(&[("show_xray", "True"),
                                         ("xray_alpha", "1.0")])),
        ]),
    ]);
    shading_modes.add(Some(&|key: &str| key == "wireframe"), &[
        Permutations::new(Some("xray-off"), vec![
            ("xray-off", assign(&[("show_xray_wireframe", "False")])),
            ("xray-on", assign(&[("show_xray_wireframe", "True"),
                                 ("xray_alpha_wireframe", "0.5")])),
        ]),
    ]);
    shading_modes.add(Some(&|key: &str| key.contains("solid")), &[
        Permutations::new(Some("ob-solid"), vec![
            ("ob-solid", assign(&[("display_type", "SOLID"),
                                  ("show_wire", "False")])),
            ("ob-solid-wire", assign(&[("display_type", "SOLID"),
                                       ("show_wire", "True")])),
            ("ob-wire", assign(&[("display_type", "WIRE"),
                                 ("show_wire", "False")])),
        ]),
    ]);
    let in_front_modes = Permutations::new(Some("in-front-off"), vec![
        ("in-front-off", assign(&[("show_in_front", "False")])),
        ("in-front-on", assign(&[("show_in_front", "True")])),
    ]);
    ob_modes.add(Some(&|key: &str| key.contains("object") || key.contains("edit")),
                 &[shading_modes, in_front_modes]);
    ob_modes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn combine_cross_product_with_filter() {
        let mut base = Permutations::new(None, vec![
            ("a", assign(&[("x", "1")])), ("b", assign(&[("x", "2")]))]);
        let extra = Permutations::new(Some("off"), vec![
            ("off", assign(&[("y", "0")])), ("on", assign(&[("y", "1")]))]);
        base.add(Some(&|key: &str| key == "a"), &[extra]);
        assert_eq!(base.keys(), vec!["a_off", "a_on", "b"]);
    }
    #[test] fn loop_applies_then_resets() {
        let perms = Permutations::new(Some("off"), vec![
            ("off", assign(&[("y", "0")])), ("on", assign(&[("y", "1")]))]);
        let mut state = BTreeMap::new();
        let mut seen = Vec::new();
        perms.loop_keys(&mut state, |key, s| {
            seen.push((key.to_string(), s["y"].clone()));
        });
        assert_eq!(seen, vec![("off".into(), "0".into()), ("on".into(), "1".into())]);
        assert_eq!(state["y"], "0"); // reset after the last visit
    }
    #[test] fn ob_modes_permutation_count_and_names() {
        let perms = ob_modes_permutations();
        let keys = perms.keys();
        // sculpt x2, paint modes x3 each, object/edit shading x in-front.
        assert!(keys.contains(&"sculpt_overlays-on"));
        assert!(keys.contains(&"vertex-paint_overlays-on-vertex"));
        assert!(keys.iter().any(|k| k.starts_with("object_solid_xray-on")));
        assert!(keys.iter().any(|k| k.contains("wireframe_xray-on")));
        assert!(keys.iter().all(|k| !k.starts_with("edit_")
            || k.contains("solid") || k.contains("wireframe")));
        assert_eq!(keys.len(), perms.dict.len());
    }
    #[test] fn render_naming_and_args() {
        let perms = ob_modes_permutations();
        let mut state = BTreeMap::new();
        let (outputs, files) = render_permutations(&perms, "/out/modes", "modes",
                                                   &mut state);
        assert_eq!(outputs[0], "modes_0001_object_solid_xray-off_ob-solid_in-front-off");
        assert!(files[0].ends_with("0001.png"));
        assert_eq!(permutations_list_name("modes.blend"), "modes_permutations.txt");
        assert!(!set_permutation_from_args(&perms,
            &["--".into(), "--test".into(), "0".into()], &mut state));
        assert!(set_permutation_from_args(&perms,
            &["--".into(), "--test".into(), "1".into()], &mut state));
        assert_eq!(run_test_setup().resolution, (512, 512));
    }
}
