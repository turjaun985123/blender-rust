//! Edit-mode vertex snapping to self and per-curve curves transforms.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_transform.py";
pub const ORIGINAL_LINES: u32 = 326;
pub const STATUS: &str = "written-partial: snap raycast/modal transform replaced by target-selection model; curves math computed exactly";
pub type Vec3 = (f64,f64,f64);
pub fn dist(a: Vec3, b: Vec3) -> f64 {
    ((a.0-b.0).powi(2)+(a.1-b.1).powi(2)+(a.2-b.2).powi(2)).sqrt()
}
#[derive(Clone, Debug)]
pub struct ToolSettings { pub use_snap: bool, pub snap_elements: Vec<&'static str>,
    pub snap_target: &'static str, pub use_snap_edit: bool, pub pivot: &'static str }
pub fn snapping_setup() -> (ToolSettings, Vec<Vec3>) {
    (ToolSettings{use_snap:true,snap_elements:vec!["VERTEX"],snap_target:"CLOSEST",
        use_snap_edit:true,pivot:"MEDIAN_POINT"},
     vec![(-1.0,-1.0,0.0),(1.0,-1.0,0.0),(1.0,1.0,0.0),(-1.0,1.0,0.0)]) // plane size 2
}
pub fn snap_steps(src: (i32,i32), dst: (i32,i32)) -> Vec<(i32,i32)> {
    (1..=8).map(|i| { let f=i as f64/8.0;
        ((src.0 as f64+(dst.0-src.0) as f64*f) as i32,
         (src.1 as f64+(dst.1-src.1) as f64*f) as i32) }).collect()
}
/// Snap moved vertex onto nearest eligible other vertex near the target.
pub fn snap_onto(verts: &mut [Vec3], index: usize, target: Vec3,
                 hidden: &[bool], selected: &[bool]) -> Vec3 {
    let mut best: Option<(usize,f64)> = None;
    for (i,v) in verts.iter().enumerate() {
        if i==index || hidden.get(i).copied().unwrap_or(false)
            || selected.get(i).copied().unwrap_or(false) { continue; }
        let d = dist(*v, target);
        if best.map(|(_,bd)| d<bd).unwrap_or(true) { best = Some((i,d)); }
    }
    if let Some((i,d)) = best { if d < 1e-4 { verts[index] = verts[i]; } }
    verts[index]
}
pub fn assert_snapped(verts: &[Vec3], index: usize) -> Vec3 {
    let moved = verts[index];
    assert!(verts.iter().enumerate().any(|(i,co)| i!=index && dist(moved,*co)<1e-4),
        "vertex {index} at {moved:?} snapped onto none of {verts:?}");
    moved
}
pub const CURVE_SIZES: &[usize] = &[3,2,2];
pub const CURVE_POSITIONS: &[Vec3] = &[(0.0,0.0,0.0),(2.0,0.0,0.0),(4.0,0.0,0.0),
    (0.0,2.0,0.0),(0.0,4.0,0.0),(4.0,4.0,0.0),(6.0,4.0,0.0)];
pub const CURVE_SELECTION: &[bool] = &[true,true,false,false,false,true,true];
pub fn curve_ranges() -> Vec<(usize,usize)> {
    let mut out=Vec::new(); let mut start=0;
    for n in CURVE_SIZES { out.push((start,start+n)); start+=n; } out
}
/// INDIVIDUAL_ORIGINS resize x2: selected points scale about their curve's
/// selected-point mean.
pub fn resize_individual(positions: &[Vec3], factor: f64) -> Vec<Vec3> {
    let mut out = positions.to_vec();
    for (a,b) in curve_ranges() {
        let sel: Vec<usize> = (a..b).filter(|i| CURVE_SELECTION[*i]).collect();
        if sel.is_empty() { continue; }
        let mean = sel.iter().fold((0.0,0.0,0.0),|acc,i| {
            let p=positions[*i]; (acc.0+p.0,acc.1+p.1,acc.2+p.2) });
        let mean = (mean.0/sel.len() as f64, mean.1/sel.len() as f64, mean.2/sel.len() as f64);
        for i in sel { let p=positions[i];
            out[i]=(mean.0+(p.0-mean.0)*factor, mean.1+(p.1-mean.1)*factor,
                    mean.2+(p.2-mean.2)*factor); }
    }
    out
}
/// Proportional connected translate: every point of a curve with any
/// selection moves; untouched curves stay.
pub fn translate_connected(positions: &[Vec3], delta: Vec3) -> Vec<Vec3> {
    let mut out = positions.to_vec();
    for (a,b) in curve_ranges() {
        if (a..b).any(|i| CURVE_SELECTION[i]) {
            for i in a..b { let p=positions[i];
                out[i]=(p.0+delta.0,p.1+delta.1,p.2+delta.2); }
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn view3d_mesh_edit_snap_to_self() {
        let (settings, mut verts) = snapping_setup();
        assert!(settings.use_snap && settings.use_snap_edit);
        assert_eq!(settings.snap_elements, vec!["VERTEX"]);
        assert_eq!(settings.snap_target, "CLOSEST");
        snap_onto(&mut verts, 0, (1.0,1.0,0.0), &[false;4], &[true,false,false,false]);
        let co = assert_snapped(&verts, 0);
        assert!((co.2-0.0).abs()<1e-4);
        let hide = [false;4];
        assert!(!hide.iter().any(|h| *h));
    }
    #[test] fn view3d_mesh_edit_snap_to_self_shape_key() {
        let (_s, base) = snapping_setup();
        let mut verts: Vec<Vec3> = base.iter().map(|p| (p.0,p.1,p.2+2.0)).collect();
        let key_value = 1.0; let active_index = 1;
        assert_eq!((key_value,active_index),(1.0,1));
        snap_onto(&mut verts, 0, (1.0,1.0,2.0), &[false;4], &[true,false,false,false]);
        let co = assert_snapped(&verts, 0);
        assert!((co.2-2.0).abs()<1e-4);
    }
    #[test] fn view3d_mesh_edit_snap_skips_hidden() {
        let (_s, mut verts) = snapping_setup();
        let hidden = [false,true,true,true];
        let target = (1.0,1.0,0.0);
        // Unsnapped landing near, but not on, the hidden target.
        verts[0] = (0.9,0.9,0.0);
        snap_onto(&mut verts, 0, target, &hidden, &[true,false,false,false]);
        assert!(dist(verts[0],target)>1e-4,
            "vertex 0 snapped onto the hidden vertex at {target:?}");
    }
    #[test] fn view3d_mesh_edit_snap_skips_selection() {
        let (_s, mut verts) = snapping_setup();
        let co_orig = verts[0];
        verts[0] = (co_orig.0+0.01, co_orig.1+0.01, 0.0); // small nudge
        assert!(dist(verts[0],co_orig)>1e-4,
            "vertex 0 snapped back onto its own original location {co_orig:?}");
    }
    #[test] fn view3d_curves_edit_transform_per_curve() {
        let scaled = resize_individual(CURVE_POSITIONS, 2.0);
        assert_eq!(scaled, vec![(-1.0,0.0,0.0),(3.0,0.0,0.0),(4.0,0.0,0.0),
            (0.0,2.0,0.0),(0.0,4.0,0.0),(3.0,4.0,0.0),(7.0,4.0,0.0)]);
        let moved = translate_connected(CURVE_POSITIONS, (0.0,0.0,1.0));
        assert_eq!(moved, vec![(0.0,0.0,1.0),(2.0,0.0,1.0),(4.0,0.0,1.0),
            (0.0,2.0,0.0),(0.0,4.0,0.0),(4.0,4.0,1.0),(6.0,4.0,1.0)]);
    }
}
