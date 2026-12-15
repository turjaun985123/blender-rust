//! Rust stand-in conversion of upstream Blender test `tests/python/bl_pyapi_annotations.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_annotations.py";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct AnnotationPoint { pub co: [f64;3], pub pressure: f64, pub strength: f64 }
#[derive(Clone, Debug)]
pub struct AnnotationStroke {
    pub id: u64, pub display_mode: String, pub points: Vec<AnnotationPoint>,
}
impl AnnotationStroke {
    pub fn new(id:u64) -> Self {
        Self { id, display_mode:"3DSPACE".into(),
               points: vec![AnnotationPoint{co:[0.,0.,0.],pressure:1.,strength:1.}] }
    }
    pub fn add_point(&mut self, co:[f64;3]) {
        self.points.push(AnnotationPoint{co,pressure:1.,strength:1.});
    }
    pub fn remove_point(&mut self, index:usize) -> Result<(),String> {
        if self.points.is_empty() {
            return Err("Cannot remove point: stroke has no points".into());
        }
        if self.points.len() == 1 {
            return Err("Cannot remove last point of stroke".into());
        }
        if index >= self.points.len() {
            return Err(format!("Point index {index} out of range"));
        }
        self.points.remove(index); Ok(())
    }
}
#[derive(Default)]
pub struct AnnotationFrame { pub strokes: Vec<AnnotationStroke>, next_id: u64 }
impl AnnotationFrame {
    pub fn stroke_new(&mut self) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.strokes.push(AnnotationStroke::new(id)); id
    }
    pub fn stroke_remove(&mut self, id:u64) -> Result<(),String> {
        let pos = self.strokes.iter().position(|s| s.id==id)
            .ok_or_else(|| "Stroke not found".to_string())?;
        self.strokes.remove(pos); Ok(())
    }
    pub fn stroke(&self, id:u64) -> Option<&AnnotationStroke> {
        self.strokes.iter().find(|s| s.id==id)
    }
    pub fn stroke_mut(&mut self, id:u64) -> Option<&mut AnnotationStroke> {
        self.strokes.iter_mut().find(|s| s.id==id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_stroke_new_creates_stroke() {
        let mut f = AnnotationFrame::default();
        let id = f.stroke_new();
        assert_eq!(f.strokes.len(),1);
        assert_eq!(f.strokes[0].id,id);
    }
    #[test] fn test_stroke_new_default_values() {
        let mut f = AnnotationFrame::default();
        let id = f.stroke_new();
        assert_eq!(f.stroke(id).unwrap().display_mode,"3DSPACE");
    }
    #[test] fn test_stroke_new_multiple_strokes() {
        let mut f = AnnotationFrame::default();
        let (a,b,c) = (f.stroke_new(),f.stroke_new(),f.stroke_new());
        assert_eq!(f.strokes.len(),3);
        assert_eq!((f.strokes[0].id,f.strokes[1].id,f.strokes[2].id),(a,b,c));
    }
    #[test] fn test_stroke_remove_valid_stroke() {
        let mut f = AnnotationFrame::default();
        let id = f.stroke_new(); f.stroke_remove(id).unwrap();
        assert_eq!(f.strokes.len(),0);
    }
    #[test] fn test_stroke_remove_invalid_stroke_reports_error() {
        let mut f = AnnotationFrame::default(); f.stroke_new();
        let err = f.stroke_remove(999).unwrap_err();
        assert!(err.contains("Stroke not found"));
        assert_eq!(f.strokes.len(),1);
    }
    #[test] fn test_stroke_remove_clears_pointer() {
        let mut f = AnnotationFrame::default();
        let id = f.stroke_new(); f.stroke_remove(id).unwrap();
        // Removed stroke reference is invalid (ReferenceError in Python).
        assert!(f.stroke(id).is_none());
    }
    #[test] fn test_stroke_remove_multiple_strokes() {
        let mut f = AnnotationFrame::default();
        let ids: Vec<_> = (0..5).map(|_| f.stroke_new()).collect();
        assert_eq!(f.strokes.len(),5);
        for (i,id) in ids.iter().enumerate() {
            f.stroke_remove(*id).unwrap();
            assert_eq!(f.strokes.len(),4-i);
        }
    }
    fn stroke_with_points(n:usize) -> AnnotationStroke {
        let mut s = AnnotationStroke::new(1);
        s.points = (0..n).map(|i| AnnotationPoint{
            co:[i as f64,0.,0.],pressure:1.,strength:1.}).collect();
        s
    }
    #[test] fn test_point_add_multiple_points() {
        let mut s = stroke_with_points(2);
        let initial = s.points.len();
        for i in 0..5 { s.add_point([i as f64,1.,0.]); }
        assert_eq!(s.points.len(), initial+5);
    }
    #[test] fn test_point_add_preserves_existing_points() {
        let mut s = stroke_with_points(2);
        let (a,b) = (s.points[0].co, s.points[1].co);
        s.add_point([9.,9.,9.]);
        assert_eq!(s.points[0].co,a); assert_eq!(s.points[1].co,b);
    }
    #[test] fn test_point_remove_index_too_large_raises_error() {
        let mut s = stroke_with_points(3);
        let err = s.remove_point(99).unwrap_err();
        assert!(err.to_lowercase().contains("out of range"));
        assert_eq!(s.points.len(),3);
    }
    #[test] fn test_point_remove_valid_index() {
        let mut s = stroke_with_points(3);
        let initial = s.points.len();
        s.remove_point(1).unwrap();
        assert_eq!(s.points.len(), initial-1);
        assert_eq!(s.points[1].co[0],2.0);
    }
    #[test] fn test_point_remove_first_point() {
        let mut s = stroke_with_points(3);
        s.remove_point(0).unwrap();
        assert_eq!(s.points.len(),2);
        assert_eq!(s.points[0].co[0],1.0);
    }
    #[test] fn test_point_remove_last_point() {
        let mut s = stroke_with_points(3);
        let initial = s.points.len();
        s.remove_point(initial-1).unwrap();
        assert_eq!(s.points.len(), initial-1);
    }
    #[test] fn test_point_remove_from_empty_stroke_raises_error() {
        let mut s = stroke_with_points(0);
        assert_eq!(s.points.len(),0);
        let err = s.remove_point(0).unwrap_err();
        assert!(err.to_lowercase().contains("no points"));
    }
    #[test] fn test_point_remove_last_remaining_point_raises_error() {
        let mut s = stroke_with_points(1);
        let err = s.remove_point(0).unwrap_err();
        assert!(err.to_lowercase().contains("cannot remove last point"));
        assert_eq!(s.points.len(),1);
    }
}
