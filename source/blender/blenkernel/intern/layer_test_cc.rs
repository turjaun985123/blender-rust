// View-layer AOV tests: unique naming and render-pass name conflicts.
//
// Self-contained: the AOV add/remove/verify logic under test is duplicated
// in miniature (unique `_001` suffixing, conflict flag when an enabled
// render pass shares the AOV name, `Combined` also reserving `Alpha`).
// The render engine is replaced by the set of enabled pass names.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/layer_test.cc";
pub const ORIGINAL_LINES: usize = 151;
pub const STATUS: &str = "written-partial: Main/Scene/render-engine/RNA setup replaced by an in-memory view layer and enabled-pass name set; the AOV naming/conflict assertions are the upstream ones";

pub const AOV_CONFLICT: i32 = 1 << 0; // DNA_layer_types.h
pub const AOV_TYPE_VALUE: i32 = 0;
pub const AOV_TYPE_COLOR: i32 = 1;

#[derive(Clone, Debug)]
pub struct ViewLayerAov {
    pub name: String,
    pub flag: i32,
    pub aov_type: i32,
}

#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub aovs: Vec<ViewLayerAov>,
    pub active_aov: Option<usize>,
}

fn make_name_unique(view_layer: &mut ViewLayer) {
    // Upstream `viewlayer_aov_make_name_unique` only renames the active
    // AOV (and replaces dots, for OpenEXR channel naming); renaming every
    // AOV would suffix the first duplicate instead of the newly added one.
    let Some(i) = view_layer.active_aov else { return };
    view_layer.aovs[i].name = view_layer.aovs[i].name.replace('.', "_");
    loop {
        let name = view_layer.aovs[i].name.clone();
        let clash = view_layer.aovs.iter().enumerate().any(|(j, a)| j != i && a.name == name);
        if !clash {
            break;
        }
        // Split a trailing _NNN suffix and bump it, like uniquename.
        let (root, num) = match name.rsplit_once('_') {
            Some((root, digits)) if digits.len() == 3 && digits.chars().all(|c| c.is_ascii_digit()) => {
                (root.to_string(), digits.parse::<u32>().unwrap() + 1)
            }
            _ => (name.clone(), 1),
        };
        view_layer.aovs[i].name = format!("{root}_{num:03}");
    }
}

pub fn bke_view_layer_add_aov(view_layer: &mut ViewLayer) -> usize {
    view_layer.aovs.push(ViewLayerAov {
        name: "AOV".to_string(),
        flag: 0,
        aov_type: AOV_TYPE_COLOR,
    });
    let index = view_layer.aovs.len() - 1;
    view_layer.active_aov = Some(index);
    make_name_unique(view_layer);
    index
}

pub fn bke_view_layer_remove_aov(view_layer: &mut ViewLayer, index: usize) {
    view_layer.aovs.remove(index);
    view_layer.active_aov = match view_layer.active_aov {
        Some(active) if active == index => {
            if index < view_layer.aovs.len() {
                Some(index) // next
            } else if index > 0 {
                Some(index - 1) // prev
            } else {
                None
            }
        }
        Some(active) if active > index => Some(active - 1),
        other => other,
    };
}

/// Verify AOVs against enabled render passes: uniquify names, then flag
/// any AOV whose name is also produced by a render pass.
pub fn bke_view_layer_verify_aov(view_layer: &mut ViewLayer, enabled_passes: &[&str]) {
    make_name_unique(view_layer);
    let mut name_count: HashMap<String, i32> = HashMap::new();
    for aov in &mut view_layer.aovs {
        aov.flag &= !AOV_CONFLICT;
        *name_count.entry(aov.name.clone()).or_default() += 1;
    }
    for pass in enabled_passes {
        *name_count.entry(pass.to_string()).or_default() += 1;
        if *pass == "Combined" {
            *name_count.entry("Alpha".to_string()).or_default() += 1;
        }
    }
    for aov in &mut view_layer.aovs {
        if name_count.get(&aov.name).copied().unwrap_or(0) > 1 {
            aov.flag |= AOV_CONFLICT;
        }
    }
}

pub fn bke_view_layer_has_valid_aov(view_layer: &ViewLayer) -> bool {
    view_layer.aovs.iter().any(|aov| aov.flag & AOV_CONFLICT == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aov_unique_names() {
        let mut view_layer = ViewLayer::default();
        assert!(!bke_view_layer_has_valid_aov(&view_layer));
        assert_eq!(view_layer.active_aov, None);

        let aov1 = bke_view_layer_add_aov(&mut view_layer);
        bke_view_layer_verify_aov(&mut view_layer, &["Combined"]);
        assert_eq!(view_layer.active_aov, Some(aov1));
        assert!(bke_view_layer_has_valid_aov(&view_layer));
        assert_eq!(view_layer.aovs[aov1].flag & AOV_CONFLICT, 0);

        let aov2 = bke_view_layer_add_aov(&mut view_layer);
        bke_view_layer_verify_aov(&mut view_layer, &["Combined"]);
        assert_eq!(view_layer.active_aov, Some(aov2));
        assert!(bke_view_layer_has_valid_aov(&view_layer));
        assert_eq!(view_layer.aovs[aov1].name, "AOV");
        assert_eq!(view_layer.aovs[aov2].name, "AOV_001");

        // Forcing the duplicate name back is repaired by verification.
        view_layer.aovs[aov2].name = "AOV".to_string();
        bke_view_layer_verify_aov(&mut view_layer, &["Combined"]);
        assert!(bke_view_layer_has_valid_aov(&view_layer));
        assert_eq!(view_layer.aovs[aov1].name, "AOV");
        assert_eq!(view_layer.aovs[aov2].name, "AOV_001");

        bke_view_layer_remove_aov(&mut view_layer, aov2);
        bke_view_layer_verify_aov(&mut view_layer, &["Combined"]);
        assert!(bke_view_layer_has_valid_aov(&view_layer));
        assert_eq!(view_layer.aovs[0].flag & AOV_CONFLICT, 0);
    }

    fn test_render_pass_conflict(view_layer: &mut ViewLayer, aov: usize, pass_name: &str) {
        // Pass disabled: name is free.
        view_layer.aovs[aov].name = pass_name.to_string();
        bke_view_layer_verify_aov(view_layer, &["Combined"]);
        assert!(bke_view_layer_has_valid_aov(view_layer), "{pass_name} disabled");
        assert_eq!(view_layer.aovs[aov].flag & AOV_CONFLICT, 0);
        assert_eq!(view_layer.aovs[aov].name, pass_name);
        // Pass enabled: conflict.
        bke_view_layer_verify_aov(view_layer, &["Combined", pass_name]);
        assert!(!bke_view_layer_has_valid_aov(view_layer), "{pass_name} enabled");
        assert_ne!(view_layer.aovs[aov].flag & AOV_CONFLICT, 0);
        assert_eq!(view_layer.aovs[aov].name, pass_name);
        // Pass disabled again: conflict clears.
        bke_view_layer_verify_aov(view_layer, &["Combined"]);
        assert!(bke_view_layer_has_valid_aov(view_layer));
        assert_eq!(view_layer.aovs[aov].flag & AOV_CONFLICT, 0);
    }

    #[test]
    fn aov_conflict() {
        let mut view_layer = ViewLayer::default();
        assert!(!bke_view_layer_has_valid_aov(&view_layer));
        let aov = bke_view_layer_add_aov(&mut view_layer);
        bke_view_layer_verify_aov(&mut view_layer, &["Combined"]);
        assert_eq!(view_layer.active_aov, Some(aov));
        assert!(bke_view_layer_has_valid_aov(&view_layer));

        for pass in [
            "Depth", "Normal", "Mist", "Shadow", "Ambient Occlusion", "Emission",
            "Environment", "Diffuse Direct", "Diffuse Color", "Glossy Direct",
            "Glossy Color",
        ] {
            test_render_pass_conflict(&mut view_layer, aov, pass);
        }
    }
}
