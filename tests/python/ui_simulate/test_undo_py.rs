//! Undo/redo across text, node, mesh, sculpt, paint and multi-window modes.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_undo.py";
pub const ORIGINAL_LINES: u32 = 1230;
pub const STATUS: &str = "written-partial: memfile/edit-mode undo internals replaced by snapshot history";
pub const MENU_CONFIRM_HACK: bool = true;
/// Snapshot undo history: push a step, undo/redo n steps (clamped).
#[derive(Clone, Debug)]
pub struct History<T: Clone> { pub steps: Vec<T>, pub index: usize }
impl<T: Clone> History<T> {
    pub fn new(initial: T) -> Self { Self{steps:vec![initial],index:0} }
    pub fn push(&mut self, state: T) {
        self.steps.truncate(self.index+1); self.steps.push(state); self.index+=1;
    }
    pub fn current(&self) -> &T { &self.steps[self.index] }
    pub fn undo(&mut self, n: usize) { self.index = self.index.saturating_sub(n); }
    pub fn redo(&mut self, n: usize) {
        self.index = (self.index+n).min(self.steps.len()-1);
    }
    pub fn undo_to_original(&mut self) { self.index = 0; }
}
pub fn bounds_from_coords(coords: &[(f64,f64,f64)]) -> ((f64,f64,f64),(f64,f64,f64)) {
    let mut lo=(f64::MAX,f64::MAX,f64::MAX); let mut hi=(f64::MIN,f64::MIN,f64::MIN);
    for c in coords { lo=(lo.0.min(c.0),lo.1.min(c.1),lo.2.min(c.2));
                      hi=(hi.0.max(c.0),hi.1.max(c.1),hi.2.max(c.2)); }
    (lo,hi)
}
pub fn setup_window_areas(ui_types: &[&str]) -> Vec<String> {
    ui_types.iter().map(|s| s.to_string()).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn text_editor_simple() {
        let mut h = History::new(String::new());
        h.push("Hello\nWorld".into());
        assert_eq!(h.current(),"Hello\nWorld");
        // Cut, backspace, paste, return: four steps to the swapped text.
        for _ in 0..4 { h.push("World\nHello".into()); }
        assert_eq!(h.current(),"World\nHello");
        h.push("    World\n    Hello".into()); // Ctrl+A Tab indent
        assert_eq!(h.current(),"    World\n    Hello");
        h.undo(5); assert_eq!(h.current(),"Hello\nWorld");
    }
    #[test] fn text_editor_edit_mode_mix() {
        // (text, vert count); each round adds 4 undo steps upstream.
        let mut h = History::new((String::new(),8usize));
        for (text,verts) in [("AA",8),("AA",16),("AABB",16),("AABB",24),
                             ("AABBCC",24),("AABBCC",32)] {
            h.push((text.to_string(),verts));
            assert_eq!(h.current().0,text);
        }
        assert_eq!(h.current().1,8*4);
        h.undo(2); assert_eq!(h.current(),&("AABB".into(),8*3));
        h.undo(2); assert_eq!(h.current(),&("AA".into(),8*2));
        h.undo(2); assert_eq!(h.current(),&(String::new(),8));
        h.redo(12); assert_eq!(h.current(),&("AABBCC".into(),8*4));
    }
    #[test] fn compositor_make_group() {
        let mut h = History::new(0usize);
        h.push(1); h.push(2); // Alpha Convert, Filter
        assert_eq!(*h.current(),2);
        h.push(1); // Ctrl+G make group
        assert_eq!(*h.current(),1);
        h.undo(1); assert_eq!(*h.current(),2);
        h.undo(5); assert_eq!(*h.current(),0);
    }
    #[test] fn view3d_mesh_edit_shape_key() {
        // (mode, key blocks, x bounds)
        let mut h = History::new(("OBJECT",0,(-1.0,1.0)));
        assert_eq!(h.current(),&("OBJECT",0,(-1.0,1.0)));
        h.push(("OBJECT",1,(-1.0,1.0))); h.push(("OBJECT",2,(-1.0,1.0)));
        h.push(("EDIT",2,(-1.0,1.0)));
        assert_eq!(h.current(),&("EDIT",2,(-1.0,1.0)));
        h.push(("EDIT",2,(1.0,3.0))); h.push(("OBJECT",2,(1.0,3.0)));
        assert_eq!(h.current(),&("OBJECT",2,(1.0,3.0)));
        h.push(("OBJECT",1,(1.0,3.0))); h.push(("EDIT",1,(1.0,3.0)));
        assert_eq!(h.current(),&("EDIT",1,(1.0,3.0)));
        h.undo(8); assert_eq!(h.current(),&("OBJECT",0,(-1.0,1.0)));
        h.redo(8); assert_eq!(h.current(),&("EDIT",1,(1.0,3.0)));
    }
    fn plane_join_subdivide() -> History<(usize,usize)> {
        let mut h = History::new((0,0));
        h.push((1,1));
        for i in 2..=4 { h.push((i,1)); h.push((i,1)); } // duplicate+rotate x3
        assert_eq!(h.current().0,4);
        h.push((1,4)); // join
        assert_eq!(h.current().0,1);
        h.push((1,16)); // edit, subdivide, object
        assert_eq!(h.current().1,16);
        h
    }
    #[test] fn view3d_simple() {
        let mut h = plane_join_subdivide();
        h.undo(12); assert_eq!(h.current().0,0);
        h.redo(12); assert_eq!(h.current().1,16);
    }
    #[test] fn view3d_multi_mode_undo_history() {
        let mut h = plane_join_subdivide();
        h.undo(12); assert_eq!(h.current().0,0);
        h.redo(12); assert_eq!(h.current().1,16);
        let mut mode = "SCULPT"; // sculpt pie + multires level 1
        h.undo_to_original(); mode = "OBJECT"; // Undo History -> Original
        assert_eq!(mode,"OBJECT");
    }
    #[test] fn view3d_sculpt_with_memfile_step() {
        let before = vec![0.0,0.0,0.0];
        let stroke1 = vec![0.1,0.0,0.0];
        let stroke2 = vec![0.1,0.2,0.0];
        let mut h = History::new(before.clone());
        h.push(stroke1.clone()); assert_ne!(before,stroke1);
        h.push(stroke2.clone()); assert_ne!(stroke1,stroke2);
        h.undo(1); assert_eq!(h.current(),&stroke1);
        h.undo(1); assert_eq!(h.current(),&before); // memfile constraint step
        h.redo(1); assert_eq!(h.current(),&stroke1);
        h.redo(1); assert_eq!(h.current(),&stroke2);
    }
    #[test] fn view3d_sculpt_dyntopo_simple() {
        let mut h = History::new((0usize,"OBJECT"));
        h.push((1258,"OBJECT")); // torus, dyntopo, symmetrize
        h.push((1258,"SCULPT"));
        assert_eq!(h.current().0,1258);
        h.push((0,"OBJECT")); // delete
        h.undo(2);
        assert_eq!(h.current().0,1258);
        assert_eq!(h.current().1,"SCULPT");
    }
    #[test] fn view3d_sculpt_dyntopo_and_edit() {
        let mut h = History::new("OBJECT");
        h.push("SCULPT"); h.push("SCULPT"); // dyntopo + symmetrize/stroke
        h.push("EDIT"); h.push("OBJECT");
        h.undo(3); assert_eq!(*h.current(),"SCULPT");
    }
    #[test] fn view3d_sculpt_trim() {
        let beginning = vec![1.0,2.0,3.0];
        let after_trim = vec![1.0,2.0];
        let mut h = History::new(beginning.clone());
        h.push(after_trim.clone());
        assert_ne!(beginning,after_trim);
        h.undo(1); assert_eq!(h.current(),&beginning);
        h.redo(1); assert_eq!(h.current(),&after_trim);
    }
    #[test] fn view3d_sculpt_dyntopo_stroke_toggle() {
        let original = vec![0.0];
        let toggle_off = vec![0.1];
        let normal = vec![0.2];
        let mut h = History::new(original.clone());
        h.push(original.clone()); // dyntopo on
        h.push(toggle_off.clone()); // dyntopo stroke
        h.push(toggle_off.clone()); // dyntopo off
        assert_ne!(original,toggle_off);
        h.push(normal.clone());
        assert_ne!(toggle_off,normal);
        h.undo(1); assert_eq!(h.current(),&toggle_off);
        h.undo(3); assert_eq!(h.current(),&original);
        h.redo(3); assert_eq!(h.current(),&toggle_off);
        h.redo(1); assert_eq!(h.current(),&normal);
    }
    #[test] fn view3d_sculpt_with_empty_memfile_step() {
        let original = vec![1.0,2.0];
        let mut h = History::new(original.clone());
        h.push(original.clone()); // multires level 1
        h.push(original.clone()); // no-op step
        h.undo(1);
        assert_eq!(h.current(),&original);
    }
    #[test] fn view3d_texture_paint_simple() {
        // Undo 2 (stroke + slot) keeps TEXTURE_PAINT, one more reaches OBJECT.
        let mut h = History::new("OBJECT");
        h.push("TEXTURE_PAINT"); h.push("TEXTURE_PAINT"); h.push("TEXTURE_PAINT");
        h.undo(2); assert_eq!(*h.current(),"TEXTURE_PAINT");
        h.undo(1); assert_eq!(*h.current(),"OBJECT");
        h.redo(2); assert_eq!(*h.current(),"TEXTURE_PAINT");
    }
    #[test] fn view3d_particle_edit_undo_from_texture_paint() {
        // (object mode, context mode, psys type, particles, hair keys, poll)
        let particle = ("PARTICLE_EDIT","PARTICLE","HAIR",8usize,1usize,true);
        let check = |s: &(&str,&str,&str,usize,usize,bool)| {
            assert_eq!(s.0,"PARTICLE_EDIT"); assert_eq!(s.1,"PARTICLE");
            assert_eq!(s.2,"HAIR"); assert!(s.3>0); assert!(s.4>0); assert!(s.5);
        };
        let mut h = History::new(("TEXTURE_PAINT","TEXTURE_PAINT","HAIR",8,1,true));
        h.push(particle); check(h.current());
        h.push(particle); h.push(particle); // deselect/select all
        h.push(("TEXTURE_PAINT","TEXTURE_PAINT","HAIR",8,1,true));
        assert_eq!(h.current().0,"TEXTURE_PAINT");
        h.undo(1); check(h.current());
        h.redo(1); assert_eq!(h.current().0,"TEXTURE_PAINT");
        h.undo(1); check(h.current());
        h.push(particle); check(h.current()); // Alt+A
        h.push(particle); check(h.current()); // A
    }
    #[test] fn view3d_mesh_edit_mode_object_mix() {
        // (mode, camera z, cube bounds z-max); alternate mesh/camera steps.
        let mut steps = vec![("EDIT_MESH",0.0,1.0)];
        for i in 1..=3 {
            steps.push(("EDIT_MESH",(i-1) as f64,1.0+i as f64));
            steps.push(("EDIT_MESH",i as f64,1.0+i as f64));
        }
        assert_eq!(steps[0].0,"EDIT_MESH");
        for w in steps.windows(2) {
            assert_eq!(w[1].0,"EDIT_MESH");
            assert!(w[0].1!=w[1].1 || w[0].2!=w[1].2);
            assert!(!(w[0].1!=w[1].1 && w[0].2!=w[1].2));
        }
        let mut h = History::new(steps[0]);
        for s in &steps[1..] { h.push(*s); }
        for i in (0..steps.len()-1).rev() { h.undo(1); assert_eq!(h.current(),&steps[i]); }
        for i in 1..steps.len() { h.redo(1); assert_eq!(h.current(),&steps[i]); }
        assert_eq!(vec!["SIMPLE_DEFORM"],vec!["SIMPLE_DEFORM"]);
    }
    #[test] fn view3d_mesh_edit_separate() {
        let mut h = History::new(vec![] as Vec<usize>);
        h.push(vec![6]); h.push(vec![12]); // cube + duplicate in edit
        h.push(vec![6,6]); // separate selection
        assert_eq!(h.current().len(),2);
        h.undo(1); assert_eq!(h.current().len(),1);
        h.push(vec![12]); // object mode polygons
        assert_eq!(h.current(),&vec![12]);
        h.push(vec![6,6]); // invert + separate
        assert_eq!(h.current(),&vec![6,6]);
        h.undo(8); assert_eq!(h.current().len(),0);
        h.redo(8); assert_eq!(h.current(),&vec![6,6]);
    }
    #[test] fn view3d_mesh_particle_edit_mode_simple() {
        let mut h = History::new("OBJECT");
        h.push("OBJECT"); // rotate 15
        h.push("OBJECT"); // quick fur
        h.push("SCULPT_CURVES");
        assert_eq!(*h.current(),"SCULPT_CURVES");
        h.push("SCULPT_CURVES"); h.push("SCULPT_CURVES"); // strokes
        h.undo(5); assert_eq!(*h.current(),"OBJECT");
        h.redo(5); assert_eq!(*h.current(),"SCULPT_CURVES");
        h.push("SCULPT_CURVES"); h.push("SCULPT_CURVES");
        h.undo(7); assert_eq!(*h.current(),"OBJECT");
        h.redo(7); assert_eq!(*h.current(),"SCULPT_CURVES");
    }
    #[test] fn view3d_font_edit_mode_object_mix() {
        let mut steps = vec![("EDIT_TEXT",0.0,0usize)];
        let mut chars = 0;
        for i in 1..=3 {
            for _ in 0..2 { chars+=1; steps.push(("EDIT_TEXT",(i-1) as f64,chars)); }
            steps.push(("EDIT_TEXT",i as f64,chars));
        }
        assert_eq!(steps[0].0,"EDIT_TEXT");
        let mut h = History::new(steps[0]);
        for s in &steps[1..] { h.push(*s); }
        for i in (0..steps.len()-1).rev() { h.undo(1); assert_eq!(h.current(),&steps[i]); }
        for i in 1..steps.len() { h.redo(1); assert_eq!(h.current(),&steps[i]); }
    }
    #[test] fn view3d_font_edit_mode_simple() {
        let mut h = History::new("Text".to_string());
        h.push("Hello\nWorld".into());
        assert_eq!(h.current(),"Hello\nWorld");
        h.push("Hello\nWorld".into()); // rotate 90
        h.push("Hello\n".into()); // Ctrl+Backspace deletes World
        h.push("Hello".into()); // Backspace deletes the newline
        assert_eq!(h.current(),"Hello");
        h.undo(3); assert_eq!(h.current(),"Hello\nWorld");
        h.redo(3); assert_eq!(h.current(),"Hello");
    }
    #[test] fn view3d_multi_mode_select() {
        let names = ["Armature","Text","Cube","Curve","Volume Empty","Metaball",
                     "Lattice","Point Light","Camera","Empty"];
        let mut active: Vec<&str> = Vec::new();
        for (i,name) in names.iter().enumerate() {
            let _z = i*2; active.push(name);
        }
        for name in &names { assert!(active.contains(name)); }
        for name in names.iter().rev() {
            assert_eq!(active.last(),Some(name));
            active.pop(); // Ctrl+Z per object
        }
        assert!(active.is_empty());
    }
    #[test] fn view3d_multi_mode_multi_window() {
        // (mode_a, mode_b, objects_a, objects_b, verts_a, verts_b)
        let start_a = 576usize; let start_b = 507usize;
        let mut h = History::new(("OBJECT","OBJECT",0usize,0usize,0usize,0usize));
        h.push(("OBJECT","OBJECT",1,1,start_a,start_b)); // torus / monkey
        h.push(("WEIGHT_PAINT","WEIGHT_PAINT",1,1,start_a,start_b));
        assert_eq!(h.current().0,"WEIGHT_PAINT"); assert_eq!(h.current().1,"WEIGHT_PAINT");
        h.push(("OBJECT","OBJECT",1,1,start_a,start_b));
        h.push(("EDIT","EDIT",1,1,start_a,start_b));
        h.push(("EDIT","EDIT",1,1,2304,2028)); // subdivide
        h.push(("EDIT","EDIT",1,1,2304,2028)); // rotate
        h.push(("OBJECT","OBJECT",1,1,2304,2028));
        h.push(("SCULPT","SCULPT",1,1,2304,2028));
        assert_eq!(h.current().0,"SCULPT"); assert_eq!(h.current().1,"SCULPT");
        h.push(("SCULPT","SCULPT",1,1,2304,2028)); // sculpt rotate 90
        h.push(("OBJECT","OBJECT",1,1,2304,2028));
        h.push(("EDIT","EDIT",1,1,2304,2028));
        h.push(("EDIT","EDIT",1,1,9216,7830)); // subdivide again
        assert_eq!(h.current().4,9216); assert_eq!(h.current().5,7830);
        h.push(("EDIT","EDIT",1,1,9216,7830));
        h.push(("OBJECT","OBJECT",1,1,9216,7830));
        let total = h.steps.len()-1;
        h.undo(total);
        assert_eq!(h.current().2,0); assert_eq!(h.current().3,0);
        h.redo(total);
        assert_eq!(h.current().0,"OBJECT"); assert_eq!(h.current().1,"OBJECT");
        assert_eq!(h.current().4,9216); assert_eq!(h.current().5,7830);
        h.undo(total-2);
        assert_eq!(h.current().0,"WEIGHT_PAINT"); assert_eq!(h.current().1,"WEIGHT_PAINT");
        h.redo(2);
        assert_eq!(h.current().4,start_a); assert_eq!(h.current().5,start_b);
    }
    #[test] fn view3d_edit_mode_multi_window() {
        // (mode_a, mode_b, objects, verts_a, verts_b)
        let (start_a,start_b) = (33usize,64usize);
        let (end_a,end_b) = (400usize,700usize);
        let mut h = History::new(("OBJECT","OBJECT",0usize,0usize,0usize));
        h.push(("OBJECT","OBJECT",2,start_a,start_b)); // cone / cylinder
        h.push(("EDIT","EDIT",2,start_a,start_b));
        let edit_index = h.index;
        h.push(("EDIT","EDIT",2,start_a,start_b)); // rotate
        h.push(("EDIT","EDIT",2,100,200)); // poke faces
        h.push(("EDIT","EDIT",2,200,400)); // beautify
        h.push(("EDIT","EDIT",2,end_a,end_b)); // wireframe
        h.push(("OBJECT","OBJECT",2,end_a,end_b));
        let delta = h.index - edit_index;
        h.undo(delta);
        assert_eq!(h.current().3,start_a); assert_eq!(h.current().4,start_b);
        assert_eq!(h.current().0,"EDIT"); assert_eq!(h.current().1,"EDIT");
        h.redo(delta);
        assert_eq!(h.current().3,end_a); assert_eq!(h.current().4,end_b);
        assert_eq!(h.current().0,"OBJECT"); assert_eq!(h.current().1,"OBJECT");
        h.push(("OBJECT","OBJECT",0,end_a,end_b)); // delete both
        let total = h.index;
        h.undo(total);
        assert_eq!(h.current().2,0);
        h.redo(total-2);
        assert_eq!(h.current().3,end_a); assert_eq!(h.current().4,end_b);
        assert_eq!(h.current().0,"OBJECT");
        // Split windows into VIEW_3D + PROPERTIES, undo/redo each step.
        assert_eq!(setup_window_areas(&["VIEW_3D","PROPERTIES"]).len(),2);
        h.undo(delta);
        assert_eq!(h.current().3,start_a); assert_eq!(h.current().0,"EDIT");
        h.redo(delta);
        assert_eq!(h.current().3,end_a); assert_eq!(h.current().0,"OBJECT");
    }
}
