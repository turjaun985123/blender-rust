//! Rust equivalent of upstream `source/blender/editors/transform/transform_convert_sequencer_image.cc`.
//! Write-only; local stand-ins replace DNA sequencer types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/transform/transform_convert_sequencer_image.cc";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str =
    "written-partial: preview quad/matrix queries and autokey are stand-ins";
pub mod t_flag { pub const T_POINTS: u32 = 1 << 1; pub const T_2D_EDIT: u32 = 1 << 8;
    pub const T_ORIGIN: u32 = 1 << 11; }
pub const TD_SELECTED: u32 = 1 << 0;
pub const SEQ_SELECT: u32 = 1 << 0;
pub const SEQ_FLIPX: u32 = 1 << 1;
pub const SEQ_FLIPY: u32 = 1 << 2;
pub type Vec2 = [f32; 2];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn invert_m3(m: &Mat3) -> Mat3 {
    let (a,b,c,d,e,f,g,h,i) = (m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2]);
    let det = a*(e*i-f*h) - b*(d*i-f*g) + c*(d*h-e*g);
    if det.abs() <= 1e-12 { return IDENTITY3; }
    let s = 1.0/det;
    [[(e*i-f*h)*s,(c*h-b*i)*s,(b*f-c*e)*s],[(f*g-d*i)*s,(a*i-c*g)*s,(c*d-a*f)*s],
     [(d*h-e*g)*s,(b*g-a*h)*s,(a*e-b*d)*s]]
}
pub fn transform_point(m: &Mat3, p: Vec2) -> Vec2 {
    [m[0][0]*p[0]+m[0][1]*p[1]+m[0][2], m[1][0]*p[0]+m[1][1]*p[1]+m[1][2]] }
#[derive(Clone, Debug)]
pub struct StripTransform { pub offset: Vec2, pub scale: Vec2, pub rotation: f32,
    pub origin: Vec2 }
impl Default for StripTransform { fn default() -> Self { Self { offset:[0.0;2],
    scale:[1.0,1.0], rotation:0.0, origin:[0.5,0.5] } } }
#[derive(Clone, Debug)]
pub struct Strip { pub name: String, pub flag: u32, pub transform: StripTransform,
    pub box_size: Vec2, pub origin_pixelspace: Vec2, pub rendered: bool }
impl Strip { pub fn new(name: &str) -> Self { Self { name: name.to_string(), flag:0,
    transform: StripTransform::default(), box_size:[1920.0,1080.0],
    origin_pixelspace:[0.0;2], rendered:true } }
    pub fn selected(&self) -> bool { self.flag & SEQ_SELECT != 0 }
    pub fn mirror_factor(&self) -> Vec2 {
        [if self.flag & SEQ_FLIPX != 0 { -1.0 } else { 1.0 },
         if self.flag & SEQ_FLIPY != 0 { -1.0 } else { 1.0 }] }
    pub fn quad(&self) -> [Vec2;4] {
        let o = self.origin_pixelspace;
        let (w,h) = (self.box_size[0]*self.transform.scale[0],
                     self.box_size[1]*self.transform.scale[1]);
        let (c,s) = (self.transform.rotation.cos(), self.transform.rotation.sin());
        let corner = |x: f32, y: f32| [o[0]+x*c-y*s, o[1]+x*s+y*c];
        [corner(-w*0.5,-h*0.5), corner(w*0.5,-h*0.5),
         corner(w*0.5,h*0.5), corner(-w*0.5,h*0.5)] }
}
#[derive(Clone, Debug)]
pub struct TransDataSeq { pub strip_index: usize, pub quad_orig: [Vec2;4],
    pub orig_matrix: Mat3, pub orig_origin_relative: Vec2,
    pub orig_origin_pixelspace: Vec2, pub orig_scale: Vec2,
    pub orig_rotation: f32, pub active_seq_orig_rotation: f32,
    pub orig_mirror: Vec2, pub orig_offset: Vec2 }
#[derive(Clone, Debug)]
pub struct TransData2D { pub loc: [f32;3], pub iloc: [f32;3], pub center: [f32;3],
    pub flag: u32, pub custom_index: usize }
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer { pub data: Vec<TransData2D>,
    pub custom: Vec<TransDataSeq> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransMode { Translation, Resize, Rotation, Mirror, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState { Running, Cancel }
#[derive(Clone, Debug)]
pub struct TransInfo { pub flag: u32, pub mode: TransMode, pub state: TransState,
    pub values_final: Vec<f32>, pub viewport_pixel_aspect: Vec2,
    pub autokey_on: bool, pub anim_timer: bool, pub pivot_around_cursor: bool }
impl Default for TransInfo { fn default() -> Self { Self { flag:0,
    mode:TransMode::Translation, state:TransState::Running, values_final: vec![0.0],
    viewport_pixel_aspect:[1.0,1.0], autokey_on:false, anim_timer:false,
    pivot_around_cursor:false } } }
pub fn store_transform_properties(strip_index: usize, strip: &Strip,
                                  active_rotation: f32) -> TransDataSeq {
    TransDataSeq { strip_index, quad_orig: strip.quad(),
        orig_matrix: invert_m3(&IDENTITY3),
        orig_origin_relative: strip.transform.origin,
        orig_origin_pixelspace: strip.origin_pixelspace,
        orig_scale: strip.transform.scale,
        orig_rotation: strip.transform.rotation,
        active_seq_orig_rotation: active_rotation,
        orig_mirror: strip.mirror_factor(), orig_offset: strip.transform.offset }
}
/// Three entries per strip: origin plus X/Y control points encoding
/// rotation, so scale/rotation can be read back after transform.
pub fn seq_to_trans_data(strip: &Strip, custom_index: usize) -> Vec<TransData2D> {
    let origin = strip.origin_pixelspace;
    let rot = strip.transform.rotation;
    let points = [origin,
        [origin[0]+rot.cos(), origin[1]+rot.sin()],
        [origin[0]-rot.sin(), origin[1]+rot.cos()]];
    points.iter().map(|p| { let loc = [p[0],p[1],0.0];
        TransData2D { loc, iloc: loc, center: [origin[0],origin[1],0.0],
                      flag: TD_SELECTED, custom_index } }).collect()
}
pub fn create_trans_seq_image_data(strips: &[Strip], active_index: Option<usize>)
    -> TransDataContainer {
    let active_rotation = active_index.and_then(|i| strips.get(i))
        .map(|s| s.transform.rotation).unwrap_or(0.0);
    let mut tc = TransDataContainer::default();
    for (i, strip) in strips.iter().enumerate() {
        if !strip.selected() || !strip.rendered { continue; }
        let ci = tc.custom.len();
        tc.custom.push(store_transform_properties(i, strip, active_rotation));
        tc.data.extend(seq_to_trans_data(strip, ci));
    }
    tc
}
#[derive(Clone, Copy, Debug)]
pub struct TransformResult { pub offset: Vec2, pub scale: Vec2, pub rotation: f32 }
pub fn transform_result_get(t: &TransInfo, tc: &TransDataContainer,
                            custom_index: usize, strip: &Strip) -> TransformResult {
    let base = custom_index * 3;
    let origin = [tc.data[base].loc[0], tc.data[base].loc[1]];
    let handle_x = [tc.data[base+1].loc[0]-origin[0],
                    tc.data[base+1].loc[1]-origin[1]];
    let handle_y = [tc.data[base+2].loc[0]-origin[0],
                    tc.data[base+2].loc[1]-origin[1]];
    let mirror = strip.mirror_factor();
    let tdseq = &tc.custom[custom_index];
    TransformResult {
        offset: [(tdseq.orig_origin_pixelspace[0]-origin[0])*mirror[0]
                     *t.viewport_pixel_aspect[0],
                 (tdseq.orig_origin_pixelspace[1]-origin[1])*mirror[1]
                     *t.viewport_pixel_aspect[1]],
        scale: [(handle_x[0]*handle_x[0]+handle_x[1]*handle_x[1]).sqrt(),
                (handle_y[0]*handle_y[0]+handle_y[1]*handle_y[1]).sqrt()],
        rotation: t.values_final.first().copied().unwrap_or(0.0)
            * mirror[0] * mirror[1] }
}
/// Apply result to strip transform; mirror mode flips rotation handling.
pub fn image_transform_set(t: &TransInfo, tc: &TransDataContainer,
                           strips: &mut [Strip]) -> Vec<usize> {
    let mut invalidated = Vec::new();
    for ci in 0..tc.custom.len() {
        let tdseq = tc.custom[ci].clone();
        let Some(strip) = strips.get_mut(tdseq.strip_index) else { continue };
        if t.state == TransState::Cancel {
            strip.transform.rotation = tdseq.orig_rotation;
            strip.transform.scale = tdseq.orig_scale;
            strip.transform.origin = tdseq.orig_origin_relative;
            strip.transform.offset = tdseq.orig_offset;
            continue;
        }
        let result = transform_result_get(t, tc, ci, strip);
        strip.transform.offset = [tdseq.orig_offset[0]-result.offset[0],
                                  tdseq.orig_offset[1]-result.offset[1]];
        strip.transform.scale = [tdseq.orig_scale[0]*result.scale[0],
                                 tdseq.orig_scale[1]*result.scale[1]];
        strip.transform.rotation = match t.mode {
            TransMode::Mirror => tdseq.orig_rotation
                + 2.0*tdseq.active_seq_orig_rotation,
            _ => tdseq.orig_rotation + result.rotation };
        invalidated.push(tdseq.strip_index);
    }
    invalidated
}
pub fn calculate_translation_offset(t: &TransInfo, tdseq: &TransDataSeq,
                                    strip: &Strip) -> Vec2 {
    let mirror = strip.mirror_factor();
    let quad_new = strip.quad();
    [(quad_new[0][0]-tdseq.quad_orig[0][0])*mirror[0]/t.viewport_pixel_aspect[0],
     (quad_new[0][1]-tdseq.quad_orig[0][1])*mirror[1]/t.viewport_pixel_aspect[1]]
}
pub fn calculate_new_origin_position(t: &TransInfo, tdseq: &TransDataSeq,
                                     strip: &Strip, translation: Vec2) -> Vec2 {
    let mirror = strip.mirror_factor();
    let origin = tdseq.orig_origin_pixelspace;
    let translated = [origin[0]-translation[0]*t.viewport_pixel_aspect[0]*mirror[0],
                      origin[1]-translation[1]*t.viewport_pixel_aspect[1]*mirror[1]];
    let raw = transform_point(&tdseq.orig_matrix, translated);
    [(raw[0]+strip.box_size[0]*0.5)/strip.box_size[0],
     (raw[1]+strip.box_size[1]*0.5)/strip.box_size[1]]
}
/// Origin mode: move origin, compensating offset so image stays put.
pub fn image_origin_set(t: &TransInfo, tc: &TransDataContainer,
                        strips: &mut [Strip], translation: Vec2) {
    for ci in 0..tc.custom.len() {
        let tdseq = tc.custom[ci].clone();
        let Some(strip) = strips.get_mut(tdseq.strip_index) else { continue };
        if t.state == TransState::Cancel {
            strip.transform.origin = tdseq.orig_origin_relative;
            strip.transform.offset = tdseq.orig_offset;
            continue;
        }
        strip.transform.origin =
            calculate_new_origin_position(t, &tdseq, strip, translation);
        let delta = calculate_translation_offset(t, &tdseq, strip);
        strip.transform.offset = [tdseq.orig_offset[0]+delta[0],
                                  tdseq.orig_offset[1]+delta[1]];
    }
}
pub fn recalc_data_sequencer_image(t: &TransInfo, tc: &TransDataContainer,
                                   strips: &mut [Strip]) -> Vec<usize> {
    if t.flag & t_flag::T_ORIGIN != 0 {
        image_origin_set(t, tc, strips, [0.0,0.0]);
        tc.custom.iter().map(|c| c.strip_index).collect()
    } else { image_transform_set(t, tc, strips) }
}
/// Autokey property paths for sequencer image transform.
pub fn autokeyframe_sequencer_image_paths(pivot_around_cursor: bool) -> Vec<&'static str> {
    let mut paths = vec!["transform.offset_x", "transform.offset_y",
                         "transform.scale_x", "transform.scale_y",
                         "transform.rotation"];
    if pivot_around_cursor { paths.push("transform.origin"); }
    paths
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AfterTransEffects { pub autokey: bool, pub notifier: bool }
pub fn special_aftertrans_update_sequencer_image(canceled: bool, autokey_on: bool)
    -> AfterTransEffects {
    AfterTransEffects { autokey: autokey_on && !canceled, notifier: true } }
#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo { pub flags: u32, pub create_trans_data: &'static str,
    pub recalc_data: &'static str, pub special_aftertrans_update: Option<&'static str> }
pub const TRANS_CONVERT_TYPE_SEQUENCER_IMAGE: TransConvertTypeInfo = TransConvertTypeInfo {
    flags: t_flag::T_POINTS | t_flag::T_2D_EDIT,
    create_trans_data: "createTransSeqImageData",
    recalc_data: "recalcData_sequencer_image",
    special_aftertrans_update: Some("special_aftertrans_update__sequencer_image") };
#[cfg(test)]
mod tests { use super::*;
    fn strips() -> Vec<Strip> { let mut a = Strip::new("a");
        a.flag = SEQ_SELECT; a.origin_pixelspace = [100.0,50.0];
        let b = Strip::new("b"); vec![a,b] }
    #[test] fn three_entries_per_selected_strip() {
        let tc = create_trans_seq_image_data(&strips(), Some(0));
        assert_eq!(tc.data.len(), 3);
        assert_eq!(tc.data[0].loc, [100.0,50.0,0.0]);
        assert_eq!(tc.data[1].loc, [101.0,50.0,0.0]); }
    #[test] fn scale_and_rotation_readback() {
        let mut st = strips();
        let mut tc = create_trans_seq_image_data(&st, Some(0));
        tc.data[1].loc = [102.0,50.0,0.0];
        tc.data[2].loc = [100.0,53.0,0.0];
        let t = TransInfo { values_final: vec![0.5], ..Default::default() };
        image_transform_set(&t, &tc, &mut st);
        assert_eq!(st[0].transform.scale, [2.0,3.0]);
        assert_eq!(st[0].transform.rotation, 0.5); }
    #[test] fn cancel_restores() {
        let mut st = strips(); st[0].transform.scale = [9.0,9.0];
        let tc = create_trans_seq_image_data(&st, Some(0));
        st[0].transform.scale = [1.0,1.0];
        let t = TransInfo { state: TransState::Cancel, ..Default::default() };
        image_transform_set(&t, &tc, &mut st);
        assert_eq!(st[0].transform.scale, [9.0,9.0]); }
    #[test] fn mirror_factor_and_autokey_paths() {
        let mut s = Strip::new("x"); s.flag = SEQ_FLIPX;
        assert_eq!(s.mirror_factor(), [-1.0,1.0]);
        assert_eq!(autokeyframe_sequencer_image_paths(false).len(), 5);
        assert_eq!(autokeyframe_sequencer_image_paths(true).len(), 6); }
    #[test] fn origin_position_calculation() {
        let st = strips();
        let tc = create_trans_seq_image_data(&st, Some(0));
        let rel = calculate_new_origin_position(&TransInfo::default(),
            &tc.custom[0], &st[0], [0.0,0.0]);
        assert!((rel[0] - (100.0+960.0)/1920.0).abs() < 1e-6); }
}
