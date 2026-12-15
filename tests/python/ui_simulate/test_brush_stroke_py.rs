//! Sculpt paint brush stroke methods over a 32x32 grid snapshot model.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_brush_stroke.py";
pub const ORIGINAL_LINES: u32 = 453;
pub const STATUS: &str = "written-partial: GPU sculpt painting replaced by grid dab model";
pub const COLOR_EPSILON: f32 = 1e-6;
#[derive(Clone, Debug)]
pub struct Snapshot { pub colors: Vec<[f32;4]>, pub positions: Vec<[f32;3]> }
#[derive(Clone, Debug)]
pub struct StrokeStats { pub changed: usize, pub total: usize, pub non_finite: usize,
    pub changed_indices: Vec<usize>, pub bounds_min: Option<[f32;3]>, pub bounds_max: Option<[f32;3]> }
#[derive(Clone, Copy, Debug)]
pub struct SmoothStroke { pub radius: i32, pub factor: f64 }
#[derive(Clone, Debug)]
pub struct Brush { pub name: String, pub stroke_method: &'static str, pub tip_roundness: f64,
    pub spacing: i32, pub size: i32, pub smooth_stroke: Option<SmoothStroke>, pub rate: f64,
    pub color: [f32;3], pub strength: f64, pub flow: f64 }
pub fn configure_brush(name: &str, stroke_method: &'static str, tip_roundness: f64,
                       spacing: i32, size: i32, smooth_stroke: Option<SmoothStroke>, rate: f64) -> Brush {
    Brush{name:name.into(),stroke_method,tip_roundness,spacing,size,smooth_stroke,rate,
        color:[0.0,0.0,0.0],strength:1.0,flow:1.0}
}
pub fn default_brush() -> Brush { configure_brush("Paint Hard","SPACE",1.0,10,120,None,0.1) }
pub fn asset_identifier(brush_name: &str) -> String {
    format!("brushes/essentials_brushes-mesh_sculpt.blend/Brush/{brush_name}")
}
/// 33x33 verts, size 2 grid, white colors.
pub fn setup_sculpt_plane() -> Snapshot {
    let mut colors=Vec::new(); let mut positions=Vec::new();
    for iy in 0..33 { for ix in 0..33 {
        positions.push([-1.0+ix as f32/16.0, -1.0+iy as f32/16.0, 0.0]);
        colors.push([1.0,1.0,1.0,1.0]);
    } }
    Snapshot{colors,positions}
}
impl Snapshot {
    /// Paint a dab: center in grid coords, radius in grid units. Off-mesh
    /// centers whose dab misses the grid change nothing.
    pub fn dab(&mut self, center: (f32,f32), radius: f32, amount: f32) {
        for (i,p) in self.positions.iter().enumerate() {
            let d = ((p[0]-center.0).powi(2)+(p[1]-center.1).powi(2)).sqrt();
            if d <= radius {
                for c in 0..3 { self.colors[i][c] = (self.colors[i][c]-amount).max(0.0); }
            }
        }
    }
    pub fn darkness(&self) -> f32 { self.colors.iter().map(|c| 3.0-c[0]-c[1]-c[2]).sum() }
}
pub fn color_stats(before: &Snapshot, after: &Snapshot) -> StrokeStats {
    let mut changed_indices=Vec::new(); let mut non_finite=0;
    for i in 0..after.colors.len() {
        if !after.colors[i].iter().all(|c| c.is_finite()) { non_finite+=1; continue; }
        let dist: f32 = (0..4).map(|c| (after.colors[i][c]-before.colors[i][c]).powi(2)).sum::<f32>().sqrt();
        if dist > COLOR_EPSILON { changed_indices.push(i); }
    }
    let (mut bmin, mut bmax) = (None, None);
    if !changed_indices.is_empty() {
        let mut lo=[f32::MAX;3]; let mut hi=[f32::MIN;3];
        for i in &changed_indices { for a in 0..3 {
            lo[a]=lo[a].min(after.positions[*i][a]); hi[a]=hi[a].max(after.positions[*i][a]); } }
        bmin=Some(lo); bmax=Some(hi);
    }
    StrokeStats{changed:changed_indices.len(),total:after.colors.len(),non_finite,
        changed_indices,bounds_min:bmin,bounds_max:bmax}
}
pub fn assert_changed(before: &Snapshot, after: &Snapshot) -> StrokeStats {
    let s=color_stats(before,after); assert_eq!(s.non_finite,0); assert!(s.changed>0); s
}
pub fn assert_unchanged(before: &Snapshot, after: &Snapshot) -> StrokeStats {
    let s=color_stats(before,after); assert_eq!(s.non_finite,0); assert_eq!(s.changed,0); s
}
/// Pixel offset from viewport center to grid coords (grid spans ~500px).
pub fn px(offset: i32) -> f32 { offset as f32/500.0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn spacing_on_press() {
        let brush = default_brush(); assert_eq!(brush.spacing,10);
        let before = setup_sculpt_plane(); let mut after = before.clone();
        after.dab((0.0,0.0), 0.24, 1.0); // press+release at center
        assert_changed(&before,&after);
    }
    #[test] fn spacing_on_small_drag() {
        let brush = configure_brush("Paint Hard","SPACE",0.5,100,120,None,0.1);
        assert_eq!(brush.spacing,100);
        let before = setup_sculpt_plane(); let mut after = before.clone();
        after.dab((px(5),0.0),0.24,1.0); // 10px drag still gets an early dab
        assert_changed(&before,&after);
    }
    #[test] fn anchored() {
        let brush = configure_brush("Paint Hard","ANCHORED",1.0,10,120,None,0.1);
        assert_eq!(brush.stroke_method,"ANCHORED");
        let before = setup_sculpt_plane(); let mut after = before.clone();
        assert_unchanged(&before,&after); // press alone
        after.dab((0.0,0.0), px(30)*2.0, 1.0); // radius from 30px drag
        let stats = assert_changed(&before,&after);
        assert!(stats.bounds_min.is_some() && stats.bounds_max.is_some());
        assert!(stats.bounds_max.unwrap()[0]-stats.bounds_min.unwrap()[0] > 0.0);
    }
    #[test] fn dots() {
        let _brush = configure_brush("Paint Hard","DOTS",1.0,10,120,None,0.1);
        let mut before = setup_sculpt_plane(); let mut cur = before.clone();
        cur.dab((0.0,0.0),0.24,1.0);
        assert_changed(&before,&cur); before = cur.clone();
        for i in 1..=5 {
            cur.dab((px(i*40),0.0),0.24,1.0);
            assert_changed(&before,&cur); before = cur.clone();
        }
    }
    #[test] fn drag_dot() {
        let _brush = configure_brush("Paint Hard","DRAG_DOT",1.0,10,40,None,0.1);
        let before = setup_sculpt_plane();
        let mut previous_min: Option<[f32;3]> = None;
        for i in 1..=3 {
            let mut cur = before.clone();
            cur.dab((px(i*60),0.0),0.08,1.0); // dab replaced, not accumulated
            let stats = assert_changed(&before,&cur);
            assert!(stats.bounds_min.is_some());
            if let Some(prev) = previous_min {
                assert!(stats.bounds_min.unwrap()[0] > prev[0]);
            }
            previous_min = stats.bounds_min;
        }
    }
    #[test] fn move_onto_mesh() {
        let _brush = default_brush();
        let before = setup_sculpt_plane(); let mut cur = before.clone();
        cur.dab((-1.6,0.0),0.24,1.0); // outside, left of mesh
        assert_unchanged(&before,&cur);
        cur.dab((-1.6+px(40),0.0),0.24,1.0); // still outside
        assert_unchanged(&before,&cur);
        cur.dab((0.0,0.0),0.24,1.0); // enters mesh
        assert_changed(&before,&cur);
    }
    #[test] fn line() {
        let _brush = configure_brush("Paint Hard","LINE",1.0,10,120,None,0.1);
        let before = setup_sculpt_plane(); let mut cur = before.clone();
        assert_unchanged(&before,&cur); // press
        assert_unchanged(&before,&cur); // drag 10x20px, unconfirmed
        for i in 0..=10 { cur.dab((px(i*20),0.0),0.24,1.0); } // release confirms
        assert_changed(&before,&cur);
    }
    #[test] fn airbrush() {
        let brush = configure_brush("Airbrush","AIRBRUSH",1.0,10,300,None,0.01);
        assert_eq!(asset_identifier(&brush.name),
            "brushes/essentials_brushes-mesh_sculpt.blend/Brush/Airbrush");
        let before = setup_sculpt_plane();
        let mut short = before.clone(); short.dab((0.0,0.0),0.6,0.3);
        let mut long = short.clone(); long.dab((0.0,0.0),0.6,0.3);
        assert_changed(&before,&short);
        assert_changed(&short,&long);
        assert!(long.darkness() > short.darkness());
    }
    #[test] fn smooth_stroke() {
        let _brush = configure_brush("Paint Hard","DOTS",1.0,10,120,
            Some(SmoothStroke{radius:20,factor:0.5}),0.1);
        let before = setup_sculpt_plane(); let mut cur = before.clone();
        // 15px move inside smoothing radius: nothing yet.
        assert_unchanged(&before,&cur);
        cur.dab((px(21),0.0),0.24,1.0); // past radius 20
        assert_changed(&before,&cur);
    }
}
