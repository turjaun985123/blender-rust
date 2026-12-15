//! Rust equivalent of upstream `source/blender/editors/uvedit/uvedit_buttons.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/uvedit/uvedit_buttons.cc";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written-partial: UI block/panel registration replaced by panel model; BMesh loops by stand-ins";

pub const B_UVEDIT_VERTEX: i32 = 3;
#[derive(Clone, Copy, Debug)]
pub struct UvLoop { pub uv: [f32; 2], pub selected: bool, pub face_visible: bool }
pub fn uvedit_center(objects: &[Vec<UvLoop>]) -> (usize, [f32; 2]) {
    let mut center = [0.0f32; 2]; let mut tot = 0usize;
    for loops in objects {
        for l in loops {
            if l.face_visible && l.selected {
                center[0] += l.uv[0]; center[1] += l.uv[1]; tot += 1;
            }
        }
    }
    if tot > 0 { center[0] /= tot as f32; center[1] /= tot as f32; }
    (tot, center)
}
pub fn uvedit_translate(objects: &mut [Vec<UvLoop>], delta: [f32; 2]) {
    for loops in objects.iter_mut() {
        for l in loops.iter_mut() {
            if l.face_visible && l.selected {
                l.uv[0] += delta[0]; l.uv[1] += delta[1];
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct VertexButtons {
    pub value: [f32; 2], pub range: [[f32; 2]; 2],
    pub step: i32, pub digits: i32, pub labels: [&'static str; 2],
}
/// Build the X/Y number buttons for the selected-UV center, in float or
/// pixel coordinates depending on the space's coordinate mode.
pub fn uvedit_vertex_buttons(objects: &[Vec<UvLoop>], image_size: [i32; 2],
                             coord_floats: bool) -> Option<VertexButtons> {
    let (tot, center) = uvedit_center(objects);
    if tot == 0 { return None; }
    let mut range = [[-10.0f32, 10.0], [-10.0, 10.0]];
    for a in 0..2 {
        range[a][0] = range[a][0].min(center[a]);
        range[a][1] = range[a][1].max(center[a]);
    }
    let mut value = center;
    if !coord_floats {
        for a in 0..2 {
            value[a] *= image_size[a] as f32;
            range[a][0] *= image_size[a] as f32;
            range[a][1] *= image_size[a] as f32;
        }
    }
    let (step, digits) = if coord_floats { (1, 3) } else { (100, 2) };
    Some(VertexButtons { value, range, step, digits, labels: ["X:", "Y:"] })
}
/// Apply an edited center value: translate selection by the delta.
pub fn do_uvedit_vertex(objects: &mut [Vec<UvLoop>], edited: [f32; 2],
                        image_size: [i32; 2], coord_floats: bool) {
    let (_, center) = uvedit_center(objects);
    let delta = if coord_floats {
        [edited[0] - center[0], edited[1] - center[1]]
    } else {
        [edited[0] / image_size[0] as f32 - center[0],
         edited[1] / image_size[1] as f32 - center[1]]
    };
    uvedit_translate(objects, delta);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceImageMode { Uv, View, Paint, Mask }
pub fn image_panel_uv_poll(mode: SpaceImageMode, edit_object_has_uvs: bool) -> bool {
    mode == SpaceImageMode::Uv && edit_object_has_uvs
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelDef { pub idname: &'static str, pub label: &'static str,
                      pub category: &'static str }
pub fn ed_uvedit_buttons_register() -> PanelDef {
    PanelDef { idname: "IMAGE_PT_uv", label: "UV Vertex", category: "Image" }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn loops() -> Vec<Vec<UvLoop>> {
        vec![vec![UvLoop { uv: [0.0, 0.0], selected: true, face_visible: true },
                  UvLoop { uv: [1.0, 1.0], selected: true, face_visible: true },
                  UvLoop { uv: [9.0, 9.0], selected: false, face_visible: true }]]
    }
    #[test] fn center_and_buttons() {
        assert_eq!(uvedit_center(&loops()), (2, [0.5, 0.5]));
        let b = uvedit_vertex_buttons(&loops(), [1024, 512], false).unwrap();
        assert_eq!(b.value, [512.0, 256.0]);
        assert_eq!((b.step, b.digits), (100, 2));
        let f = uvedit_vertex_buttons(&loops(), [1024, 512], true).unwrap();
        assert_eq!(f.value, [0.5, 0.5]);
    }
    #[test] fn edit_center_moves_selection() {
        let mut o = loops();
        do_uvedit_vertex(&mut o, [1.0, 0.5], [100, 100], true);
        assert_eq!(uvedit_center(&o).1, [1.0, 0.5]);
        assert_eq!(o[0][2].uv, [9.0, 9.0]);
        assert!(image_panel_uv_poll(SpaceImageMode::Uv, true));
        assert!(!image_panel_uv_poll(SpaceImageMode::View, true));
        assert_eq!(ed_uvedit_buttons_register().idname, "IMAGE_PT_uv");
    }
}
