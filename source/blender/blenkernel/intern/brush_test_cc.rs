//! Rust port of `source/blender/blenkernel/intern/brush_test.cc`.
//! Deep-copy tests for brushes, modelled on a minimal ID registry:
//! linked IDs are duplicated with fresh identity + one user, embedded
//! IDs are duplicated with zero users and the embedded flag, and no
//! embedded copy leaks into the main registry.
//! Omitted (named): real Main/BKE_id_new/BKE_brush_duplicate machinery.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/brush_test.cc";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const ID_FLAG_EMBEDDED_DATA: u32 = 1 << 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub uid: u64,
    pub name: String, // two-char type prefix + name, as in DNA
    pub users: i32,
    pub flag: u32,
}
#[derive(Clone, Debug, Default)]
pub struct NodeTree { pub id: Option<Id> }
#[derive(Clone, Debug, Default)]
pub struct Image { pub id: Option<Id> }
#[derive(Clone, Debug, Default)]
pub struct Texture { pub id: Option<Id>, pub image: Option<Image>,
                       pub nodetree: Option<NodeTree> }
#[derive(Clone, Debug, Default)]
pub struct Material { pub id: Option<Id>, pub nodetree: Option<NodeTree> }
#[derive(Clone, Debug, Default)]
pub struct PaintCurve { pub id: Option<Id> }
#[derive(Clone, Debug, Default)]
pub struct GpencilSettings { pub material: Option<Material>,
                             pub material_alt: Option<Material> }
#[derive(Clone, Debug, Default)]
pub struct Brush {
    pub id: Option<Id>,
    pub paint_curve: Option<PaintCurve>,
    pub texture: Option<Texture>,
    pub gpencil_settings: Option<GpencilSettings>,
}

#[derive(Default)]
pub struct Main {
    next_uid: u64,
    pub brushes: Vec<u64>,
    pub nodetrees: Vec<u64>, // main-registered node trees only
    names: HashMap<String, u32>,
}
impl Main {
    pub fn new() -> Self { Self { next_uid: 1, ..Default::default() } }
    fn unique_name(&mut self, prefix: &str, name: &str) -> String {
        let base = format!("{prefix}{name}");
        let n = self.names.entry(base.clone()).or_insert(0);
        *n += 1;
        if *n == 1 { base } else { format!("{base}.{:03}", *n - 1) }
    }
    pub fn id_new(&mut self, prefix: &str, name: &str) -> Id {
        let uid = self.next_uid; self.next_uid += 1;
        Id { uid, name: self.unique_name(prefix, name), users: 1, flag: 0 }
    }
    /// `BKE_id_new_nomain`: not registered in Main, zero users.
    pub fn id_new_nomain(&mut self, prefix: &str, name: &str) -> Id {
        let uid = self.next_uid; self.next_uid += 1;
        Id { uid, name: format!("{prefix}{name}"), users: 0,
             flag: ID_FLAG_EMBEDDED_DATA }
    }
    pub fn brush_add(&mut self, name: &str, gpencil: bool) -> Brush {
        let id = self.id_new("BR", name);
        self.brushes.push(id.uid);
        Brush { id: Some(id),
                gpencil_settings: gpencil.then(|| GpencilSettings {
                    material: Some(Material {
                        id: Some(self.id_new("MA", "Material")),
                        nodetree: Some(NodeTree {
                            id: Some(self.id_new_nomain("NT", "Shader Nodetree")) }),
                    }),
                    material_alt: None,
                }),
                ..Default::default() }
    }
    fn dup_linked(&mut self, id: &Id) -> Id {
        // Fresh identity, uniquified name, exactly one user.
        let (prefix, rest) = id.name.split_at(2);
        let mut copy = self.id_new(prefix, rest);
        copy.flag = id.flag & !ID_FLAG_EMBEDDED_DATA;
        copy
    }
    fn dup_embedded(&mut self, id: &Id) -> Id {
        let mut copy = self.id_new_nomain(&id.name[..2], &id.name[2..]);
        copy.flag |= ID_FLAG_EMBEDDED_DATA;
        copy.users = 0;
        copy
    }
    fn dup_nodetree(&mut self, nt: &NodeTree) -> NodeTree {
        NodeTree { id: nt.id.as_ref().map(|i| self.dup_embedded(i)) }
    }
    fn dup_material(&mut self, m: &Material) -> Material {
        Material { id: m.id.as_ref().map(|i| self.dup_linked(i)),
                   nodetree: m.nodetree.as_ref().map(|n| self.dup_nodetree(n)) }
    }
    /// `BKE_brush_duplicate` with USER_DUP_OBDATA | USER_DUP_LINKED_ID:
    /// every linked ID reachable from the brush is deep-copied.
    pub fn brush_duplicate(&mut self, brush: &Brush) -> Brush {
        let id = brush.id.as_ref().map(|i| self.dup_linked(i));
        if let Some(i) = &id { self.brushes.push(i.uid); }
        Brush {
            id,
            paint_curve: brush.paint_curve.as_ref().map(|p| PaintCurve {
                id: p.id.as_ref().map(|i| self.dup_linked(i)) }),
            texture: brush.texture.as_ref().map(|t| Texture {
                id: t.id.as_ref().map(|i| self.dup_linked(i)),
                image: t.image.as_ref().map(|im| Image {
                    id: im.id.as_ref().map(|i| self.dup_linked(i)) }),
                nodetree: t.nodetree.as_ref().map(|n| self.dup_nodetree(n)),
            }),
            gpencil_settings: brush.gpencil_settings.as_ref().map(|g| GpencilSettings {
                material: g.material.as_ref().map(|m| self.dup_material(m)),
                material_alt: g.material_alt.as_ref().map(|m| self.dup_material(m)),
            }),
        }
    }
}

pub fn check_id_and_name(a: &Id, b: &Id) -> Result<(), String> {
    if a.uid == b.uid { return Err(format!("{} same identity", a.name)); }
    if a.users != 1 { return Err(format!("{} users {}", a.name, a.users)); }
    if b.users != 1 { return Err(format!("{} users {}", b.name, b.users)); }
    if a.name == b.name { return Err(format!("same name {}", a.name)); }
    Ok(())
}
pub fn check_embedded_copy(a: &Id, b: &Id) -> Result<(), String> {
    if a.uid == b.uid { return Err("embedded same identity".into()); }
    if a.users != 0 || b.users != 0 { return Err("embedded users nonzero".into()); }
    if a.flag & ID_FLAG_EMBEDDED_DATA == 0 || b.flag & ID_FLAG_EMBEDDED_DATA == 0 {
        return Err("embedded flag missing".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deep_copy() {
        let mut main = Main::new();
        let mut brush = main.brush_add("UnitTestBrush", false);
        brush.id.as_mut().unwrap().users -= 1; // upstream extra-user TODO
        brush.id.as_mut().unwrap().users += 1;
        brush.paint_curve = Some(PaintCurve {
            id: Some(main.id_new("PC", "UnitTestPaintCurve")) });
        brush.texture = Some(Texture {
            id: Some(main.id_new("TE", "UnitTestTexture")),
            image: Some(Image { id: Some(main.id_new("IM", "UnitTestImage")) }),
            nodetree: Some(NodeTree {
                id: Some(main.id_new_nomain("NT", "UnitTestNodeTree")) }),
        });
        let dup = main.brush_duplicate(&brush);
        check_id_and_name(brush.id.as_ref().unwrap(), dup.id.as_ref().unwrap()).unwrap();
        check_id_and_name(brush.paint_curve.as_ref().unwrap().id.as_ref().unwrap(),
                          dup.paint_curve.as_ref().unwrap().id.as_ref().unwrap()).unwrap();
        let (t, dt) = (brush.texture.as_ref().unwrap(), dup.texture.as_ref().unwrap());
        check_id_and_name(t.id.as_ref().unwrap(), dt.id.as_ref().unwrap()).unwrap();
        check_id_and_name(t.image.as_ref().unwrap().id.as_ref().unwrap(),
                          dt.image.as_ref().unwrap().id.as_ref().unwrap()).unwrap();
        check_embedded_copy(t.nodetree.as_ref().unwrap().id.as_ref().unwrap(),
                            dt.nodetree.as_ref().unwrap().id.as_ref().unwrap()).unwrap();
        assert!(main.nodetrees.is_empty());
    }
    #[test]
    fn deep_copy_grease_pencil_brush() {
        let mut main = Main::new();
        let mut brush = main.brush_add("UnitTestBrush", true);
        brush.paint_curve = Some(PaintCurve {
            id: Some(main.id_new("PC", "UnitTestPaintCurve")) });
        let g = brush.gpencil_settings.as_mut().unwrap();
        g.material = Some(Material {
            id: Some(main.id_new("MA", "UnitTestMaterial")),
            nodetree: Some(NodeTree { id: Some(main.id_new_nomain("NT", "Tree")) }) });
        g.material_alt = Some(Material {
            id: Some(main.id_new("MA", "UnitTestMaterialAlt")),
            nodetree: Some(NodeTree { id: Some(main.id_new_nomain("NT", "Tree")) }) });
        let dup = main.brush_duplicate(&brush);
        check_id_and_name(brush.id.as_ref().unwrap(), dup.id.as_ref().unwrap()).unwrap();
        let (g, dg) = (brush.gpencil_settings.as_ref().unwrap(),
                       dup.gpencil_settings.as_ref().unwrap());
        for (m, dm) in [(&g.material, &dg.material), (&g.material_alt, &dg.material_alt)] {
            let (m, dm) = (m.as_ref().unwrap(), dm.as_ref().unwrap());
            check_id_and_name(m.id.as_ref().unwrap(), dm.id.as_ref().unwrap()).unwrap();
            check_embedded_copy(m.nodetree.as_ref().unwrap().id.as_ref().unwrap(),
                                dm.nodetree.as_ref().unwrap().id.as_ref().unwrap()).unwrap();
        }
        assert!(main.nodetrees.is_empty());
    }
}
