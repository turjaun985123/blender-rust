//! Rust counterpart of upstream `usd_reader_instance.cc`: collection
//! instance creation for USD instanced prims.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_instance.cc";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written";

pub const OB_EMPTY: i32 = 0;
pub const OB_DUPLICOLLECTION: u32 = 1 << 8;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct CollectionRecord {
    pub name: String,
    pub users: i32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct InstanceObject {
    pub name: String,
    pub object_type: i32,
    pub has_data: bool,
    pub instance_collection: Option<String>,
    pub transflag: u32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsdInstanceReader {
    pub prim_path: String,
    pub prim_valid: bool,
    pub prim_is_instance: bool,
    pub prototype_path: Option<String>,
    pub name: String,
    pub object: Option<InstanceObject>,
    pub collections: Vec<CollectionRecord>,
}

impl UsdInstanceReader {
    pub fn valid(&self) -> bool {
        self.prim_valid && self.prim_is_instance
    }

    /// Create the empty object that will instance a collection.
    pub fn create_object(&mut self) {
        self.object = Some(InstanceObject {
            name: self.name.clone(),
            object_type: OB_EMPTY,
            has_data: false,
            instance_collection: None,
            transflag: OB_DUPLICOLLECTION,
        });
    }

    fn collection_mut(&mut self, name: &str) -> &mut CollectionRecord {
        if let Some(index) = self.collections.iter().position(|c| c.name == name) {
            return &mut self.collections[index];
        }
        self.collections.push(CollectionRecord { name: name.into(), users: 0 });
        self.collections.last_mut().expect("just pushed")
    }

    /// Assign a collection, adjusting user counts of the old and new
    /// collections. No-op when the same collection is already assigned
    /// or no object exists yet.
    pub fn set_instance_collection(&mut self, collection: &str) {
        let Some(object) = self.object.as_mut() else { return };
        if object.instance_collection.as_deref() == Some(collection) {
            return;
        }
        if let Some(old) = object.instance_collection.take() {
            self.collection_mut(&old).users -= 1;
        }
        self.collection_mut(collection).users += 1;
        if let Some(object) = self.object.as_mut() {
            object.instance_collection = Some(collection.to_string());
        }
    }

    /// Path of the USD prototype prim, empty when there is none.
    pub fn proto_path(&self) -> String {
        self.prototype_path.clone().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_assignment_counts_users() {
        let mut reader = UsdInstanceReader {
            prim_valid: true,
            prim_is_instance: true,
            name: "Inst".into(),
            ..Default::default()
        };
        assert!(reader.valid());
        reader.set_instance_collection("Proto"); // no object yet: no-op
        reader.create_object();
        let object = reader.object.as_ref().unwrap();
        assert_eq!(object.object_type, OB_EMPTY);
        assert_eq!(object.transflag & OB_DUPLICOLLECTION, OB_DUPLICOLLECTION);
        assert!(!object.has_data);

        reader.set_instance_collection("Proto");
        reader.set_instance_collection("Proto"); // same: no double count
        assert_eq!(reader.collections[0].users, 1);
        reader.set_instance_collection("Other");
        assert_eq!(reader.collections.iter().find(|c| c.name == "Proto").unwrap().users, 0);
        assert_eq!(reader.collections.iter().find(|c| c.name == "Other").unwrap().users, 1);
    }
}
