//! Background-set depsgraph membership over stand-in scenes.
pub const ORIGINAL_PATH: &str = "tests/python/view_layer/test_background_set.py";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct SceneObject { pub name: String, pub parent: Option<String>, pub is_from_set: bool }
#[derive(Clone, Debug)]
pub struct Scene { pub name: String, pub objects: Vec<SceneObject>, pub background_set: Option<Box<Scene>> }
impl Scene {
    pub fn depsgraph_objects(&self) -> Vec<SceneObject> {
        match &self.background_set {
            None => self.objects.clone(),
            Some(bg) => bg.objects.iter().cloned().map(|mut o| { o.is_from_set = true; o }).collect(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_background_set() {
        let mut background = Scene { name: "Scene".into(), background_set: None, objects: vec![
            SceneObject{name:"Cube".into(),parent:None,is_from_set:false},
            SceneObject{name:"Light".into(),parent:None,is_from_set:false},
            SceneObject{name:"Camera".into(),parent:None,is_from_set:false}] };
        let mut main = Scene { name: "main".into(), objects: vec![], background_set: None };
        assert_eq!(main.depsgraph_objects().len(), 0);
        background.objects[0].parent = Some(background.objects[1].name.clone());
        main.background_set = Some(Box::new(background));
        let objs = main.depsgraph_objects();
        assert_eq!(objs.len(), 3);
        assert!(objs.iter().all(|o| o.is_from_set));
        main.background_set = None;
        assert_eq!(main.depsgraph_objects().len(), 0);
    }
}
