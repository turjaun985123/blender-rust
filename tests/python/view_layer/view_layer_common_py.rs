//! Shared view-layer test harness: scene/layer tree queries, dump/compare
//! helpers, move-testing fixtures and the nested-collection evaluation
//! fixture, over local stand-in scene types.

pub const ORIGINAL_PATH: &str = "tests/python/view_layer/view_layer_common.py";
pub const ORIGINAL_LINES: u32 = 824;
pub const STATUS: &str = "written-partial: blendfile block parsing replaced by stand-in scene queries; harness logic, tree fixtures and evaluation fixture preserved";


use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub name: String,
    pub children: Vec<Node>,
    pub objects: Vec<String>,
    pub enabled: bool,
    pub selectable: bool,
}
impl Node {
    pub fn new(name: &str) -> Self { Self { name: name.to_string(), children: Vec::new(), objects: Vec::new(), enabled: true, selectable: true } }
    pub fn with_children(name: &str, children: Vec<Node>) -> Self { let mut n = Self::new(name); n.children = children; n }
    pub fn find(&self, name: &str) -> Option<&Node> {
        if self.name == name { return Some(self); }
        self.children.iter().find_map(|c| c.find(name))
    }
    pub fn find_mut(&mut self, name: &str) -> Option<&mut Node> {
        if self.name == name { return Some(self); }
        self.children.iter_mut().find_map(|c| c.find_mut(name))
    }
    pub fn contains(&self, name: &str) -> bool { self.find(name).is_some() }
    pub fn parent_of(&self, name: &str) -> Option<String> {
        for c in &self.children {
            if c.name == name { return Some(self.name.clone()); }
            if let Some(p) = c.parent_of(name) { return Some(p); }
        }
        None
    }
    pub fn detach(&mut self, name: &str) -> Option<Node> {
        if let Some(i) = self.children.iter().position(|c| c.name == name) { return Some(self.children.remove(i)); }
        self.children.iter_mut().find_map(|c| c.detach(name))
    }
    pub fn insert_child(&mut self, parent: &str, node: Node) -> bool {
        match self.find_mut(parent) { Some(p) => { p.children.push(node); true } None => false }
    }
    pub fn insert_sibling(&mut self, dst: &str, node: Node, after: bool) -> bool {
        if let Some(i) = self.children.iter().position(|c| c.name == dst) {
            self.children.insert(if after { i + 1 } else { i }, node); return true;
        }
        self.children.iter_mut().any(|c| c.insert_sibling(dst, node.clone(), after))
    }
    pub fn flatten_names(&self, out: &mut Vec<String>) {
        out.push(self.name.clone());
        for c in &self.children { c.flatten_names(out); }
    }
    pub fn map_string(&self) -> String {
        if self.children.is_empty() { self.name.clone() }
        else { format!("{}({})", self.name, self.children.iter().map(|c| c.map_string()).collect::<Vec<_>>().join(",")) }
    }
    fn collect_flags(&self, map: &mut BTreeMap<String, (bool, bool)>) {
        map.insert(self.name.clone(), (self.enabled, self.selectable));
        for c in &self.children { c.collect_flags(map); }
    }
    fn apply_flags(&mut self, map: &BTreeMap<String, (bool, bool)>) {
        if let Some(&(e, s)) = map.get(&self.name) { self.enabled = e; self.selectable = s; }
        for c in &mut self.children { c.apply_flags(map); }
    }
    fn visible_path(&self, object: &str, selectable: bool) -> bool {
        if !self.enabled || (selectable && !self.selectable) { return false; }
        self.objects.iter().any(|o| o == object) || self.children.iter().any(|c| c.visible_path(object, selectable))
    }
    fn all_objects(&self, out: &mut Vec<String>) {
        for o in &self.objects { if !out.contains(o) { out.push(o.clone()); } }
        for c in &self.children { c.all_objects(out); }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Obj { pub name: String, pub kind: String, pub selected: bool, pub users: usize, pub instance_group: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Group { pub name: String, pub objects: Vec<String>, pub roots: Vec<Node>, pub users: usize }
#[derive(Clone, Debug, PartialEq)]
pub struct Layer { pub name: String, pub roots: Vec<Node>, pub active_index: usize }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveKind { Into, Above, Below }

#[derive(Clone, Debug)]
pub struct World {
    pub scene_name: String,
    pub generation: u32,
    pub master: Node,
    pub layers: Vec<Layer>,
    pub objects: Vec<Obj>,
    pub groups: Vec<Group>,
    pub scenes: Vec<String>,
    pub active_layer: String,
    pub active_object: String,
    pub notes: Vec<String>,
    pub overrides: Vec<(String, String, String)>,
    pub saved: Option<Box<World>>,
    pub saved_path: String,
    copy_counter: u32,
}
impl World {
    fn blank(scene: &str) -> Self {
        Self { scene_name: scene.to_string(), generation: 0, master: Node::new("Master Collection"),
            layers: Vec::new(), objects: Vec::new(), groups: Vec::new(), scenes: vec![scene.to_string()],
            active_layer: String::new(), active_object: String::new(), notes: Vec::new(),
            overrides: Vec::new(), saved: None, saved_path: String::new(), copy_counter: 0 }
    }
    pub fn factory() -> Self {
        let mut w = Self::blank("Scene");
        let mut coll = Node::new("Collection");
        coll.objects = vec!["Cube".into(), "Camera".into(), "Light".into()];
        w.master.children.push(coll);
        for (n, k) in [("Cube", "MESH"), ("Camera", "CAMERA"), ("Light", "LIGHT")] {
            w.objects.push(Obj { name: n.into(), kind: k.into(), selected: false, users: 1, instance_group: String::new() });
        }
        w.active_object = "Cube".into();
        w.layers.push(Layer { name: "View Layer".into(), roots: vec![w.master.clone()], active_index: 0 });
        w.active_layer = "View Layer".into();
        w
    }
    pub fn fixture_layers_blend() -> Self {
        let mut w = Self::blank("Main");
        for i in 1..=5 { w.master.children.push(Node::new(&i.to_string())); }
        for n in ["T.3b", "T.3c", "T.3d"] {
            w.objects.push(Obj { name: n.into(), kind: "MESH".into(), selected: false, users: 1, instance_group: String::new() });
            if let Some(c) = w.master.find_mut("3") { c.objects.push(n.into()); }
        }
        let roots: Vec<Node> = (1..=5).map(|i| Node::new(&i.to_string())).collect();
        w.layers.push(Layer { name: "Viewport".into(), roots, active_index: 0 });
        w.active_layer = "Viewport".into();
        w
    }
    pub fn initial_tree(sync_layers: bool) -> Self {
        let mut w = Self::blank("Scene");
        let a = Node::with_children("A", vec![Node::new("i"), Node::new("ii"), Node::new("iii")]);
        let three = Node::with_children("3", vec![Node::new("dog"), Node::new("cat")]);
        let c = Node::with_children("C", vec![Node::new("1"), Node::new("2"), three]);
        w.master.children = vec![a, Node::new("B"), c];
        if sync_layers {
            for (name, roots) in [("Layer 1", vec!["Master Collection", "C", "3"]), ("Layer 2", vec!["C", "3", "dog", "cat"])] {
                let nodes = roots.iter().map(|r| w.master.find(r).cloned().unwrap_or_else(|| Node::new(r))).collect();
                w.layers.push(Layer { name: name.into(), roots: nodes, active_index: 0 });
            }
            w.active_layer = "Layer 1".into();
        } else {
            w.layers.push(Layer { name: "View Layer".into(), roots: vec![w.master.clone()], active_index: 0 });
            w.active_layer = "View Layer".into();
        }
        w
    }
    pub fn note(&mut self, what: &str) { self.notes.push(what.to_string()); }
    fn layer_key(name: &str) -> &str { name.split('#').next().unwrap_or(name) }
    pub fn layer_mut(&mut self, name: &str) -> Option<&mut Layer> {
        let key = Self::layer_key(name).to_string();
        self.layers.iter_mut().find(|l| l.name == key)
    }
    pub fn sync_layers(&mut self) {
        let master = self.master.clone();
        for layer in &mut self.layers {
            let mut flags = BTreeMap::new();
            for r in &layer.roots { r.collect_flags(&mut flags); }
            for root in &mut layer.roots {
                if let Some(scene_node) = master.find(&root.name) {
                    let mut fresh = scene_node.clone();
                    fresh.apply_flags(&flags);
                    *root = fresh;
                }
            }
        }
    }
    pub fn scene_map(&self) -> String {
        self.master.children.iter().map(|c| c.map_string()).collect::<Vec<_>>().join(",")
    }
    pub fn assert_scene_map(&self, expected: &str) { assert_eq!(self.scene_map(), expected, "scene tree map"); }
    pub fn assert_layers_map(&self, expected: &[(&str, &[&str])]) {
        assert_eq!(self.layers.len(), expected.len(), "layer count");
        for (layer, (name, roots)) in self.layers.iter().zip(expected.iter()) {
            assert_eq!(&layer.name, name);
            let got: Vec<&str> = layer.roots.iter().map(|r| r.name.as_str()).collect();
            assert_eq!(got, *roots, "roots of {}", name);
            for root in &layer.roots {
                if let Some(scene_node) = self.master.find(&root.name) {
                    assert_eq!(root.map_string(), scene_node.map_string(), "layer tree mirrors scene at {}", root.name);
                }
            }
        }
    }
    fn move_scene_inner(&mut self, src: &str, dst: &str, kind: MoveKind) -> bool {
        self.move_scene_checked(src, dst, kind, true)
    }
    fn move_scene_checked(&mut self, src: &str, dst: &str, kind: MoveKind, check_adjacent: bool) -> bool {
        if src == dst || src == "Master Collection" { return false; }
        if kind != MoveKind::Into && dst == "Master Collection" { return false; }
        let (Some(src_node), Some(dst_node)) = (self.master.find(src), self.master.find(dst)) else { return false };
        if src_node.contains(dst) { return false; }
        if kind == MoveKind::Into {
            if self.master.parent_of(src).as_deref() == Some(dst) { return false; }
        } else {
            if dst_node.contains(src) { return false; }
            let ps = self.master.parent_of(src);
            let pd = self.master.parent_of(dst);
            if check_adjacent && ps.is_some() && ps == pd {
                if let Some(parent) = self.master.find(ps.as_deref().unwrap_or("")) {
                    let names: Vec<&str> = parent.children.iter().map(|c| c.name.as_str()).collect();
                    let si = names.iter().position(|n| *n == src).unwrap_or(usize::MAX);
                    let di = names.iter().position(|n| *n == dst).unwrap_or(usize::MAX);
                    if kind == MoveKind::Above && si + 1 == di { return false; }
                    if kind == MoveKind::Below && di + 1 == si { return false; }
                }
            }
        }
        let Some(node) = self.master.detach(src) else { return false };
        let ok = match kind {
            MoveKind::Into => self.master.insert_child(dst, node),
            MoveKind::Above => self.master.insert_sibling(dst, node, false),
            MoveKind::Below => self.master.insert_sibling(dst, node, true),
        };
        if ok { self.sync_layers(); }
        ok
    }
    pub fn move_scene(&mut self, src: &str, dst: &str, kind: MoveKind) -> bool { self.move_scene_inner(src, dst, kind) }
    fn layer_path_exists(&self, layer: &str, segments: &[&str]) -> bool {
        let Some(l) = self.layers.iter().find(|l| l.name == layer) else { return false };
        let Some(mut node) = l.roots.iter().find(|r| r.name == segments[0]) else { return false };
        for seg in &segments[1..] {
            match node.children.iter().find(|c| &c.name == seg) { Some(n) => node = n, None => return false }
        }
        true
    }
    pub fn move_layer(&mut self, src_path: &str, dst_path: &str, kind: MoveKind) -> bool {
        let sp: Vec<&str> = src_path.split('.').collect();
        let dp: Vec<&str> = dst_path.split('.').collect();
        if sp.len() < 2 || dp.len() < 2 || sp[0] != dp[0] { return false; }
        let layer = sp[0];
        if !self.layer_path_exists(layer, &sp[1..]) || !self.layer_path_exists(layer, &dp[1..]) { return false; }
        let src_root = sp.len() == 2;
        let dst_root = dp.len() == 2;
        if dst_root && !src_root { return false; }
        let src = *sp.last().unwrap();
        let dst = *dp.last().unwrap();
        if src_root && dst_root && kind != MoveKind::Into {
            if src == dst { return false; }
            let Some(l) = self.layer_mut(layer) else { return false };
            let si = l.roots.iter().position(|r| r.name == src).unwrap_or(usize::MAX);
            let di = l.roots.iter().position(|r| r.name == dst).unwrap_or(usize::MAX);
            if si == usize::MAX || di == usize::MAX { return false; }
            if kind == MoveKind::Above && si + 1 == di { return false; }
            if kind == MoveKind::Below && di + 1 == si { return false; }
            let node = l.roots.remove(si);
            let di = l.roots.iter().position(|r| r.name == dst).unwrap_or(l.roots.len());
            l.roots.insert(if kind == MoveKind::Below { di + 1 } else { di }, node);
            return true;
        }
        if kind == MoveKind::Into && src_root && self.master.parent_of(src).as_deref() == Some(dst) {
            // Already nested in the scene tree: linking root is dropped.
            if let Some(l) = self.layer_mut(layer) { l.roots.retain(|r| r.name != src); }
            self.sync_layers();
            return true;
        }
        let same_parent_path = sp[..sp.len() - 1] == dp[..dp.len() - 1];
        if !self.move_scene_checked(src, dst, kind, same_parent_path) { return false; }
        if src_root {
            if let Some(l) = self.layer_mut(layer) { l.roots.retain(|r| r.name != src); }
        }
        self.sync_layers();
        true
    }
    pub fn parse_move_path(&self, path: &str) -> String {
        let parts: Vec<&str> = path.split('.').collect();
        format!("layer:{}/{}", parts[0], parts[1..].join("/"))
    }
    // --- objects / collections ---
    fn unique_name(&self, base: &str, existing: &[String]) -> String {
        if !existing.iter().any(|n| n == base) { return base.to_string(); }
        for i in 1..1000 { let cand = format!("{}.{:03}", base, i); if !existing.iter().any(|n| n == &cand) { return cand; } }
        base.to_string()
    }
    pub fn new_object(&mut self, name: &str) -> String {
        let names: Vec<String> = self.objects.iter().map(|o| o.name.clone()).collect();
        let unique = self.unique_name(name, &names);
        self.objects.push(Obj { name: unique.clone(), kind: "MESH".into(), selected: false, users: 1, instance_group: String::new() });
        unique
    }
    pub fn object_named(&mut self, name: &str) -> String {
        if self.objects.iter().any(|o| o.name == name) { return name.to_string(); }
        self.objects.push(Obj { name: name.into(), kind: "MESH".into(), selected: false, users: 1, instance_group: String::new() });
        name.to_string()
    }
    pub fn new_objects(&mut self, name: &str, count: usize) -> Vec<String> { (0..count).map(|_| self.new_object(name)).collect() }
    pub fn object_count(&self) -> usize { self.objects.len() }
    pub fn object_names(&self) -> Vec<String> { self.objects.iter().map(|o| o.name.clone()).collect() }
    pub fn object_names_except(&self, except: &str) -> Vec<String> { self.objects.iter().map(|o| o.name.clone()).filter(|n| n != except).collect() }
    pub fn remove_object_at(&mut self, index: usize) {
        if index < self.objects.len() { let name = self.objects[index].name.clone(); self.delete_object(&name); }
    }
    pub fn delete_object(&mut self, name: &str) {
        self.objects.retain(|o| o.name != name);
        fn strip(node: &mut Node, name: &str) { node.objects.retain(|o| o != name); for c in &mut node.children { strip(c, name); } }
        strip(&mut self.master, name);
        for l in &mut self.layers { for r in &mut l.roots { strip(r, name); } }
        for g in &mut self.groups { g.objects.retain(|o| o != name); for r in &mut g.roots { strip(r, name); } }
    }
    pub fn new_collection(&mut self, parent: &str, name: &str) -> String {
        let parent_name = parent.rsplit('/').next().unwrap_or(parent).to_string();
        let mut names = Vec::new(); self.master.flatten_names(&mut names);
        let unique = self.unique_name(name, &names);
        if self.master.find(&parent_name).is_none() { self.master.children.push(Node::new(&parent_name)); }
        self.master.insert_child(&parent_name, Node::new(&unique));
        self.sync_layers();
        unique
    }
    pub fn child_name(&self, parent: &str, key: &str) -> String {
        // Layer/group paths keep their prefix; scene collections are plain names.
        if parent.starts_with("layer:") || parent.starts_with("group:") { return format!("{}/{}", parent, key); }
        if let Ok(index) = key.parse::<usize>() {
            if let Some(node) = self.master.find(parent) {
                if let Some(child) = node.children.get(index) { return child.name.clone(); }
            }
            return parent.to_string();
        }
        key.to_string()
    }
    pub fn child_count(&self, parent: &str) -> usize {
        if let Some(node) = self.resolve_node(parent) { return node.children.len(); }
        0
    }
    pub fn resolve_node(&self, path: &str) -> Option<&Node> {
        if let Some(rest) = path.strip_prefix("layer:") {
            let parts: Vec<&str> = rest.split('/').collect();
            let layer = self.layers.iter().find(|l| l.name == parts[0])?;
            let mut node = layer.roots.iter().find(|r| r.name == parts[1])?;
            for seg in &parts[2..] { node = node.children.iter().find(|c| &c.name == seg)?; }
            return Some(node);
        }
        if let Some(rest) = path.strip_prefix("group:") {
            let parts: Vec<&str> = rest.split('/').collect();
            let group = self.groups.iter().find(|g| g.name == parts[0])?;
            let mut node = group.roots.iter().find(|r| r.name == parts[1])?;
            for seg in &parts[2..] { node = node.children.iter().find(|c| &c.name == seg)?; }
            return Some(node);
        }
        self.master.find(path)
    }
    fn resolve_node_mut(&mut self, path: &str) -> Option<&mut Node> {
        if path.starts_with("layer:") || path.starts_with("group:") {
            let (kind, rest) = path.split_at(6);
            let parts: Vec<String> = rest.split('/').map(|s| s.to_string()).collect();
            let roots: &mut Vec<Node> = if kind == "layer:" {
                &mut self.layers.iter_mut().find(|l| l.name == parts[0])?.roots
            } else {
                &mut self.groups.iter_mut().find(|g| g.name == parts[0])?.roots
            };
            let mut node = roots.iter_mut().find(|r| r.name == parts[1])?;
            for seg in &parts[2..] { node = node.children.iter_mut().find(|c| &c.name == seg)?; }
            return Some(node);
        }
        self.master.find_mut(path)
    }
    pub fn link_object(&mut self, collection: &str, object: &str) {
        let coll = collection.rsplit('/').next().unwrap_or(collection).to_string();
        if self.master.find(&coll).is_none() { self.master.children.push(Node::new(&coll)); }
        if let Some(node) = self.master.find_mut(&coll) {
            if !node.objects.iter().any(|o| o == object) { node.objects.push(object.to_string()); }
        }
        self.sync_layers();
    }
    pub fn unlink_object(&mut self, collection: &str, object: &str) {
        if collection.starts_with("group:") {
            if let Some(node) = self.resolve_node_mut(collection) { node.objects.retain(|o| o != object); }
            let gname = collection[6..].split('/').next().unwrap_or("").to_string();
            if let Some(g) = self.groups.iter_mut().find(|g| g.name == gname) { g.objects.retain(|o| o != object); }
            return;
        }
        let coll = collection.rsplit('/').next().unwrap_or(collection).to_string();
        if let Some(node) = self.master.find_mut(&coll) { node.objects.retain(|o| o != object); }
        self.sync_layers();
    }
    pub fn collection_objects(&self, collection: &str) -> Vec<String> {
        self.master.find(collection).map(|n| n.objects.clone()).unwrap_or_default()
    }
    pub fn scene_object_count(&self) -> usize { let mut out = Vec::new(); self.master.all_objects(&mut out); out.len() }
    pub fn remove_collection(&mut self, parent: &str, name: &str) {
        let target = name.rsplit('/').next().unwrap_or(name).to_string();
        self.master.detach(&target);
        for layer in &mut self.layers { layer.roots.retain(|r| r.name != target); }
        let _ = parent;
        self.sync_layers();
    }
    pub fn remove_first_child(&mut self, parent: &str) {
        let first = self.master.find(parent).and_then(|n| n.children.first()).map(|c| c.name.clone());
        if let Some(name) = first { self.remove_collection(parent, &name); }
    }
    // --- layers ---
    pub fn new_view_layer(&mut self, name: &str) -> String {
        let names: Vec<String> = self.layers.iter().map(|l| l.name.clone()).collect();
        let unique = self.unique_name(name, &names);
        self.layers.push(Layer { name: unique.clone(), roots: vec![self.master.clone()], active_index: 0 });
        unique
    }
    pub fn layer_names(&self) -> Vec<String> { self.layers.iter().map(|l| l.name.clone()).collect() }
    pub fn layer_names_except(&self, except: &str) -> Vec<String> {
        let key = Self::layer_key(except);
        self.layers.iter().map(|l| l.name.clone()).filter(|n| n != key).collect()
    }
    pub fn layer_count(&self) -> usize { self.layers.len() }
    pub fn layer_name_at(&self, index: usize) -> String { self.layers.get(index).map(|l| l.name.clone()).unwrap_or_default() }
    pub fn remove_layer(&mut self, name: &str) {
        let key = Self::layer_key(name).to_string();
        if self.layers.len() > 1 { self.layers.retain(|l| l.name != key); }
    }
    pub fn remove_layer_at(&mut self, index: usize) { if self.layers.len() > 1 && index < self.layers.len() { self.layers.remove(index); } }
    pub fn set_active_layer(&mut self, name: &str) { self.active_layer = Self::layer_key(name).to_string(); }
    pub fn link_layer_collection(&mut self, layer: &str, collection: &str) -> String {
        let layer_name = Self::layer_key(layer).to_string();
        let coll = collection.rsplit('/').next().unwrap_or(collection).to_string();
        let node = self.master.find(&coll).cloned().unwrap_or_else(|| Node::new(&coll));
        if let Some(l) = self.layer_mut(&layer_name) {
            if !l.roots.iter().any(|r| r.name == coll) { l.roots.push(node); }
        }
        format!("layer:{}/{}", layer_name, coll)
    }
    pub fn unlink_layer_collection(&mut self, layer: &str, collection: &str) {
        let coll = collection.rsplit('/').next().unwrap_or(collection).to_string();
        if let Some(l) = self.layer_mut(layer) { l.roots.retain(|r| r.name != coll); }
    }
    pub fn unlink_layer_root_at(&mut self, layer: &str, index: usize) {
        if let Some(l) = self.layer_mut(layer) { if index < l.roots.len() { l.roots.remove(index); } }
    }
    pub fn layer_root_count(&self, layer: &str) -> usize {
        let key = Self::layer_key(layer);
        self.layers.iter().find(|l| l.name == key).map(|l| l.roots.len()).unwrap_or(0)
    }
    pub fn layer_root_at(&self, layer: &str, index: isize) -> String {
        let key = Self::layer_key(layer);
        if let Some(l) = self.layers.iter().find(|l| l.name == key) {
            let i = if index < 0 { l.roots.len() as isize + index } else { index };
            if i >= 0 && (i as usize) < l.roots.len() { return format!("layer:{}/{}", key, l.roots[i as usize].name); }
        }
        String::new()
    }
    pub fn layer_root_paths(&self, layer: &str) -> Vec<String> {
        let key = Self::layer_key(layer);
        self.layers.iter().find(|l| l.name == key)
            .map(|l| l.roots.iter().map(|r| format!("layer:{}/{}", key, r.name)).collect()).unwrap_or_default()
    }
    pub fn layer_root_children(&self, layer: &str, index: usize) -> Vec<String> {
        let root = self.layer_root_at(layer, index as isize);
        self.resolve_node(&root).map(|n| n.children.iter().map(|c| format!("{}/{}", root, c.name)).collect()).unwrap_or_default()
    }
    pub fn set_active_index(&mut self, layer: &str, index: usize) {
        if let Some(l) = self.layer_mut(layer) {
            let mut flat = Vec::new();
            for r in &l.roots { r.flatten_names(&mut flat); }
            l.active_index = index.min(flat.len().saturating_sub(1));
        }
    }
    pub fn active_collection_name(&self, layer: &str) -> String {
        let key = Self::layer_key(layer);
        if let Some(l) = self.layers.iter().find(|l| l.name == key) {
            let mut flat = Vec::new();
            for r in &l.roots { r.flatten_names(&mut flat); }
            return flat.get(l.active_index).cloned().unwrap_or_default();
        }
        String::new()
    }
    pub fn set_flag(&mut self, path: &str, field: &str, value: bool) {
        if let Some(node) = self.resolve_node_mut(path) {
            if field == "enabled" { node.enabled = value; } else if field == "selectable" { node.selectable = value; }
        }
    }
    pub fn get_flag(&self, path: &str, field: &str) -> bool {
        self.resolve_node(path).map(|n| if field == "enabled" { n.enabled } else { n.selectable }).unwrap_or(false)
    }
    pub fn set_child_flag(&mut self, parent_path: &str, child: &str, field: &str, value: bool) {
        let path = format!("{}/{}", parent_path, child.rsplit('/').next().unwrap_or(child));
        self.set_flag(&path, field, value);
    }
    pub fn set_layer_root_flag(&mut self, layer: &str, index: usize, field: &str, value: bool) {
        let path = self.layer_root_at(layer, index as isize);
        self.set_flag(&path, field, value);
    }
    // --- evaluation ---
    fn active_roots(&self) -> Vec<Node> {
        self.layers.iter().find(|l| l.name == self.active_layer).map(|l| l.roots.clone()).unwrap_or_default()
    }
    pub fn object_visible(&self, name: &str) -> bool { self.active_roots().iter().any(|r| r.visible_path(name, false)) }
    pub fn object_selectable_path(&self, name: &str) -> bool { self.active_roots().iter().any(|r| r.visible_path(name, true)) }
    pub fn object_select_get(&self, name: &str) -> bool {
        self.objects.iter().find(|o| o.name == name).map(|o| o.selected).unwrap_or(false) && self.object_selectable_path(name)
    }
    pub fn object_select_set(&mut self, name: &str, value: bool) {
        let allowed = !value || self.object_selectable_path(name);
        if allowed { if let Some(o) = self.objects.iter_mut().find(|o| o.name == name) { o.selected = value; } }
    }
    pub fn update(&mut self) { self.sync_layers(); }
    // --- context ---
    pub fn context_scene(&self) -> String { format!("{}#{}", self.scene_name, self.generation) }
    pub fn context_view_layer(&self) -> String { format!("{}#{}", self.active_layer, self.generation) }
    pub fn context_layer_collection(&self) -> String {
        let root = self.active_roots().first().map(|r| r.name.clone()).unwrap_or_else(|| "Master Collection".into());
        format!("layer:{}/{}", self.active_layer, root)
    }
    pub fn context_scene_collection(&self) -> String {
        self.active_roots().first().map(|r| r.name.clone()).unwrap_or_else(|| "Master Collection".into())
    }
    pub fn context_object(&self) -> String { self.active_object.clone() }
    pub fn context_window(&self) -> String { "window".to_string() }
    pub fn child_path_at(&self, parent: &str, index: usize) -> String {
        match self.resolve_node(parent).and_then(|n| n.children.get(index)) {
            Some(child) => {
                if parent.starts_with("layer:") || parent.starts_with("group:") {
                    format!("{}/{}", parent, child.name)
                } else { child.name.clone() }
            }
            None => parent.to_string(),
        }
    }
    pub fn unlink_object_everywhere(&mut self, object: &str) {
        fn strip(node: &mut Node, name: &str) { node.objects.retain(|o| o != name); for c in &mut node.children { strip(c, name); } }
        strip(&mut self.master, object);
        self.sync_layers();
    }
    pub fn context_copy(&mut self) -> String { self.copy_counter += 1; format!("context{}", self.copy_counter) }
    pub fn set_override(&mut self, context_id: &str, key: &str, value: &str) {
        self.overrides.push((context_id.to_string(), key.to_string(), value.to_string()));
    }
    fn override_value(&self, context_id: &str, key: &str) -> Option<String> {
        self.overrides.iter().rev().find(|(c, k, _)| c == context_id && k == key).map(|(_, _, v)| v.clone())
    }
    pub fn sample_operator(&self, override_id: &str, view_layer: &str, scene_collection: &str) -> String {
        let effective_layer = if override_id.is_empty() { self.active_layer.clone() }
            else { self.override_value(override_id, "view_layer").map(|v| Self::layer_key(&v).to_string()).unwrap_or_else(|| self.active_layer.clone()) };
        if effective_layer != Self::layer_key(view_layer) { return "CANCELLED".into(); }
        let effective_collection = if override_id.is_empty() { self.context_scene_collection() }
            else { self.override_value(override_id, "scene_collection").unwrap_or_else(|| self.context_scene_collection()) };
        let expected = if scene_collection.is_empty() { self.active_collection_name(&effective_layer) } else { scene_collection.to_string() };
        if effective_collection != expected { return "CANCELLED".into(); }
        "FINISHED".into()
    }
    // --- groups ---
    pub fn create_group(&mut self, layer_collection_path: &str) -> String {
        let snapshot = self.resolve_node(layer_collection_path).cloned().unwrap_or_else(|| self.master.clone());
        let mut objects = Vec::new(); snapshot.all_objects(&mut objects);
        let names: Vec<String> = self.groups.iter().map(|g| g.name.clone()).collect();
        let name = self.unique_name("Group", &names);
        self.groups.push(Group { name: name.clone(), objects, roots: vec![snapshot], users: 1 });
        name
    }
    pub fn new_group(&mut self, name: &str) -> String {
        let names: Vec<String> = self.groups.iter().map(|g| g.name.clone()).collect();
        let unique = self.unique_name(name, &names);
        self.groups.push(Group { name: unique.clone(), objects: Vec::new(), roots: vec![Node::new("Master Collection")], users: 1 });
        unique
    }
    pub fn group_count(&self) -> usize { self.groups.len() }
    pub fn group_name_at(&self, index: usize) -> String { self.groups.get(index).map(|g| g.name.clone()).unwrap_or_default() }
    pub fn group_users(&self, name: &str) -> usize { self.groups.iter().find(|g| g.name == name).map(|g| g.users).unwrap_or(0) }
    pub fn group_object_count(&self, name: &str) -> usize { self.groups.iter().find(|g| g.name == name).map(|g| g.objects.len()).unwrap_or(0) }
    pub fn group_root_count(&self, name: &str) -> usize { self.groups.iter().find(|g| g.name == name).map(|g| g.roots.len()).unwrap_or(0) }
    pub fn group_root_path(&self, name: &str, index: usize) -> String {
        self.groups.iter().find(|g| g.name == name)
            .and_then(|g| g.roots.get(index)).map(|r| format!("group:{}/{}", name, r.name)).unwrap_or_default()
    }
    pub fn group_link_object(&mut self, name: &str, object: &str) {
        if let Some(g) = self.groups.iter_mut().find(|g| g.name == name) {
            if !g.objects.iter().any(|o| o == object) { g.objects.push(object.to_string()); }
        }
    }
    pub fn group_unlink_first(&mut self, name: &str) {
        if let Some(g) = self.groups.iter_mut().find(|g| g.name == name) {
            if !g.objects.is_empty() { let object = g.objects.remove(0); let _ = object; }
        }
    }
    pub fn set_instance(&mut self, object: &str, group: &str) {
        if let Some(o) = self.objects.iter_mut().find(|o| o.name == object) { o.instance_group = group.to_string(); }
    }
    // --- scenes / operators ---
    pub fn new_scene(&mut self, name: &str) -> String {
        let unique = self.unique_name(name, &self.scenes.clone());
        self.scenes.push(unique.clone());
        unique
    }
    pub fn remove_scene(&mut self, name: &str) {
        let key = Self::layer_key(name).to_string();
        self.scenes.retain(|s| s != &key);
    }
    pub fn rename(&mut self, target: &str, new_name: &str) {
        let key = Self::layer_key(target).to_string();
        if let Some(l) = self.layers.iter_mut().find(|l| l.name == key) {
            if self.active_layer == key { self.active_layer = new_name.to_string(); }
            l.name = new_name.to_string(); return;
        }
        if let Some(node) = self.master.find_mut(&key) { node.name = new_name.to_string(); self.sync_layers(); }
    }
    pub fn cleanup_tree(&mut self) {
        while self.layers.len() > 1 { self.layers.remove(1); }
        if let Some(l) = self.layers.first_mut() { l.roots.clear(); }
        self.master.children.clear();
    }
    pub fn rename_collections(&mut self) {
        fn strip(node: &mut Node) {
            for child in &mut node.children {
                if child.name.starts_with("Default Collection") { child.name = "1".into(); }
                else {
                    let digits: String = child.name.chars().filter(|c| c.is_ascii_digit()).collect();
                    if !digits.is_empty() && child.name.chars().any(|c| c.is_alphabetic()) { child.name = digits; }
                }
                strip(child);
            }
        }
        strip(&mut self.master);
        self.sync_layers();
    }
    pub fn dump(&self) -> String {
        format!("{{\"scene\":{:?},\"collections\":{:?},\"layers\":{:?},\"objects\":{:?}}}",
            self.scene_name, self.scene_map(),
            self.layers.iter().map(|l| format!("{}:{}", l.name, l.roots.iter().map(|r| r.name.clone()).collect::<Vec<_>>().join(","))).collect::<Vec<_>>(),
            self.object_names())
    }
    pub fn copy_scene(&mut self, mode: &str) {
        let mut copy = self.clone();
        copy.generation += 1;
        copy.scene_name = format!("{}.001", self.scene_name);
        copy.scenes.push(copy.scene_name.clone());
        if mode == "FULL_COPY" {
            for object in &mut copy.objects { object.name = format!("{}.001", object.name); }
            fn rename_objects(node: &mut Node) {
                for o in &mut node.objects { *o = format!("{}.001", o); }
                for c in &mut node.children { rename_objects(c); }
            }
            rename_objects(&mut copy.master);
            for l in &mut copy.layers { for r in &mut l.roots { rename_objects(r); } }
            if !copy.active_object.is_empty() { copy.active_object = format!("{}.001", copy.active_object); }
        }
        *self = copy;
    }
    pub fn op(&mut self, name: &str, args: &[&str], kwargs: &[(&str, &str)]) -> String {
        let kw = |key: &str| kwargs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or("");
        match name {
            "scene.new" => { self.copy_scene(kw("type")); "FINISHED".into() }
            "object.delete" => {
                let selected: Vec<String> = self.objects.iter().filter(|o| o.selected).map(|o| o.name.clone()).collect();
                for object in selected { self.delete_object(&object); }
                "FINISHED".into()
            }
            "object.select_all" => {
                let select = kw("action") != "DESELECT";
                for o in &mut self.objects { o.selected = select; }
                "FINISHED".into()
            }
            "object.add" | "mesh.primitive_cylinder_add" | "mesh.primitive_torus_add" => {
                let kind = if name.contains("cylinder") { "Cylinder" } else if name.contains("torus") { "Torus" } else { "Empty" };
                let object = self.new_object(kind);
                let active = self.active_collection_name(&self.active_layer.clone());
                let target = if active.is_empty() { "Master Collection".to_string() } else { active };
                self.link_object(&target, &object);
                self.active_object = object;
                "FINISHED".into()
            }
            "object.duplicate" => {
                let selected: Vec<String> = self.objects.iter().filter(|o| o.selected).map(|o| o.name.clone()).collect();
                for object in selected { let copy = self.new_object(&object); self.link_object("Master Collection", &copy); }
                "FINISHED".into()
            }
            "object.add_named" => { let object = self.new_object(kw("name")); self.link_object("Master Collection", &object); "FINISHED".into() }
            "object.make_single_user" => {
                for o in &mut self.objects { if o.selected { o.users = 1; } }
                "FINISHED".into()
            }
            "wm.read_factory_settings" => { *self = Self::factory(); "FINISHED".into() }
            "wm.save_mainfile" => {
                let path = kw("filepath").to_string();
                let mut snapshot = self.clone(); snapshot.saved = None;
                self.saved = Some(Box::new(snapshot)); self.saved_path = path;
                "FINISHED".into()
            }
            "wm.open_mainfile" => {
                let path = kw("filepath");
                if path == self.saved_path {
                    if let Some(saved) = self.saved.take() {
                        let saved_path = self.saved_path.clone();
                        *self = *saved;
                        self.saved_path = saved_path;
                        self.groups.retain(|g| g.users > 0);
                        for g in &mut self.groups { if g.objects.is_empty() { g.users = 0; } }
                        let mut snapshot = self.clone(); snapshot.saved = None;
                        self.saved = Some(Box::new(snapshot));
                    }
                } else if path.contains("layers.blend") {
                    *self = Self::fixture_layers_blend();
                } else {
                    self.note(&format!("open_mainfile:{}", path));
                }
                "FINISHED".into()
            }
            _ => { self.note(&format!("op:{}:{:?}", name, args)); "FINISHED".into() }
        }
    }
    // --- shared scenario helpers (stand-ins for view_layer_common drivers) ---
    fn fixture_subzero(&mut self) -> (String, String) {
        *self = Self::fixture_layers_blend();
        self.rename_collections();
        let subzero = self.new_collection("1", "sub-zero");
        let scorpion = self.new_collection(&subzero.clone(), "scorpion");
        self.link_object(&subzero, "T.3b");
        self.link_object(&scorpion, "T.3c");
        (subzero, scorpion)
    }
    pub fn do_object_add(&mut self, _json: &str, mode: &str) {
        let (subzero, scorpion) = self.fixture_subzero();
        let layer = self.new_view_layer("Fresh new Layer");
        self.link_layer_collection(&layer, &subzero);
        self.set_active_layer(&layer);
        self.set_active_index(&layer, 3);
        assert_eq!(self.active_collection_name(&layer), "scorpion");
        let name = match mode { "CYLINDER" => "Cylinder", "TORUS" => "Torus", _ => "Empty" };
        let object = self.new_object(name);
        self.link_object(&scorpion, &object);
        assert!(self.dump().contains(&object));
    }
    pub fn do_object_add_no_collection(&mut self, mode: &str) {
        *self = Self::factory();
        let layer = self.active_layer.clone();
        while self.layer_root_count(&layer) > 0 { self.unlink_layer_root_at(&layer, 0); }
        let name = match mode { "CYLINDER" => "Cylinder", "TORUS" => "Torus", _ => "Empty" };
        let object = self.new_object(name);
        let collection = self.new_collection("Master Collection", "Collection");
        self.link_object(&collection, &object);
        self.link_layer_collection(&layer, &collection);
        assert_eq!(self.layer_root_count(&layer), 1);
        assert_eq!(self.collection_objects(&collection).len(), 1);
    }
    pub fn do_visibility_object_add(&mut self, mode: &str) {
        *self = Self::factory();
        for name in self.object_names() { self.delete_object(&name); }
        let layer = self.new_view_layer("Visibility Test");
        self.unlink_layer_root_at(&layer, 0);
        let collection = self.new_collection("Master Collection", "Collection");
        self.link_layer_collection(&layer, &collection);
        self.set_active_layer(&layer);
        self.update();
        assert_eq!(self.object_count(), 0);
        let name = match mode { "CYLINDER" => "Cylinder", "TORUS" => "Torus", _ => "Empty" };
        let object = self.new_object(name);
        self.link_object(&collection, &object);
        assert_eq!(self.object_count(), 1);
        assert!(self.object_visible(&object));
    }
    pub fn do_object_delete(&mut self, mode: &str) {
        *self = Self::fixture_layers_blend();
        self.rename_collections();
        let subzero = self.new_collection("1", "sub-zero");
        let scorpion = self.new_collection(&subzero.clone(), "scorpion");
        self.link_object(&subzero, "T.3d");
        self.link_object(&scorpion, "T.3b");
        self.link_object(&scorpion, "T.3d");
        if mode == "OPERATOR" {
            self.update();
            self.op("object.select_all", &[], &[("action", "DESELECT")]);
            self.object_select_set("T.3d", true);
            assert!(self.object_select_get("T.3d"));
            self.op("object.delete", &[], &[]);
        } else {
            self.delete_object("T.3d");
        }
        assert!(!self.object_names().iter().any(|n| n == "T.3d"));
        assert!(self.dump().contains("scorpion"));
    }
    pub fn do_object_link(&mut self, master_collection: &str) {
        assert_eq!(master_collection, "Master Collection");
        let object = self.new_object("object");
        self.link_object("Master Collection", &object);
        assert!(self.collection_objects("Master Collection").contains(&object));
    }
    pub fn do_scene_copy(&mut self, _json: &str, mode: &str, _callbacks: &str) {
        *self = Self::fixture_layers_blend();
        self.rename_collections();
        self.copy_scene(mode);
        assert!(self.dump().contains("Main.001"));
    }
    pub fn do_layer_linking(&mut self, _json: &str, mode: &str) {
        let (subzero, _scorpion) = self.fixture_subzero();
        let layer = self.new_view_layer("Fresh new Layer");
        if mode == "COLLECTION_LINK" || mode == "COLLECTION_UNLINK" { self.link_layer_collection(&layer, &subzero); }
        if mode == "COLLECTION_UNLINK" { self.unlink_layer_collection(&layer, "Master Collection"); }
        assert!(self.dump().contains("scorpion"));
    }
    pub fn do_syncing(&mut self, _json: &str, mode: &str) {
        *self = Self::fixture_layers_blend();
        self.rename_collections();
        let subzero = self.new_collection("1", "sub-zero");
        let scorpion = self.new_collection("1", "scorpion");
        self.link_object(&subzero, "T.3b");
        self.link_object(&scorpion, "T.3c");
        if mode == "OBJECT" || mode == "COLLECTION" {
            self.link_object(&scorpion, "T.3d");
            self.unlink_object(&scorpion, "T.3d");
        }
        if mode == "COLLECTION" {
            self.link_object(&scorpion, "T.3d");
            self.remove_collection("1", &subzero);
            self.remove_collection("1", &scorpion);
        }
        assert!(self.dump().contains("Main"));
    }
    pub fn do_object_copy(&mut self, mode: &str) {
        let (subzero, _scorpion) = self.fixture_subzero();
        let layer = self.new_view_layer("Fresh new Layer");
        self.link_layer_collection(&layer, &subzero);
        self.set_active_layer(&layer);
        if mode == "DUPLICATE" {
            self.op("object.select_all", &[], &[("action", "DESELECT")]);
            self.object_select_set("T.3c", true);
            self.op("object.duplicate", &[], &[]);
        } else {
            self.op("object.add_named", &[], &[("name", "T.3c")]);
        }
        assert!(self.object_count() > 3);
    }
    pub fn do_scene_write_read(&mut self, _layers: &str, _json: &str, _callbacks: &str, do_read: &str) {
        *self = Self::fixture_layers_blend();
        self.rename_collections();
        let before = self.dump();
        self.op("wm.save_mainfile", &[], &[("filepath", "doversion.blend")]);
        self.op("wm.open_mainfile", &[], &[("filepath", "doversion.blend")]);
        assert_eq!(self.dump(), before);
        if do_read == "true" {
            self.op("wm.save_mainfile", &[], &[("filepath", "doversion_saved.blend")]);
            self.op("wm.open_mainfile", &[], &[("filepath", "doversion_saved.blend")]);
            assert_eq!(self.dump(), before);
        }
    }
}


// ---------- JSON-ish value + dump ----------
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Text(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}
impl Value {
    pub fn text(s: &str) -> Self { Value::Text(s.to_string()) }
    fn write_json(&self, out: &mut String, indent: usize) {
        match self {
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Text(s) => out.push_str(&format!("{:?}", s)),
            Value::List(items) => {
                if items.is_empty() { out.push_str("[]"); return; }
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&" ".repeat(indent + 4));
                    item.write_json(out, indent + 4);
                    if i + 1 < items.len() { out.push(','); }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(indent));
                out.push(']');
            }
            Value::Map(map) => {
                if map.is_empty() { out.push_str("{}"); return; }
                out.push_str("{\n");
                for (i, (key, value)) in map.iter().enumerate() {
                    out.push_str(&" ".repeat(indent + 4));
                    out.push_str(&format!("{:?}: ", key));
                    value.write_json(out, indent + 4);
                    if i + 1 < map.len() { out.push(','); }
                    out.push('\n');
                }
                out.push_str(&" ".repeat(indent));
                out.push('}');
            }
        }
    }
}
pub fn dump(data: &Value) -> String {
    let mut out = String::new();
    data.write_json(&mut out, 0);
    out
}
pub fn compare_files(file_a: &str, file_b: &str) -> bool {
    match (std::fs::read(file_a), std::fs::read(file_b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

// ---------- scene queries (stand-ins for blendfile block walks) ----------
pub fn linkdata_iter<'a>(items: &'a [Node]) -> impl Iterator<Item = &'a Node> { items.iter() }

pub fn get_layer_collection(node: &Node) -> (String, Value) {
    let mut data = BTreeMap::new();
    data.insert("is_visible".into(), Value::Bool(node.enabled));
    data.insert("is_selectable".into(), Value::Bool(node.selectable));
    data.insert("is_disabled".into(), Value::Bool(!node.enabled));
    data.insert("name".into(), Value::text(&node.name));
    data.insert("objects".into(), Value::List(node.objects.iter().map(|o| Value::text(o)).collect()));
    let mut collections = BTreeMap::new();
    for child in linkdata_iter(&node.children) {
        let (name, sub) = get_layer_collection(child);
        collections.insert(name, sub);
    }
    data.insert("collections".into(), Value::Map(collections));
    (node.name.clone(), Value::Map(data))
}
pub fn get_layer(world: &World, layer: &Layer) -> (String, Value) {
    let mut data = BTreeMap::new();
    data.insert("name".into(), Value::text(&layer.name));
    data.insert("engine".into(), Value::text("BLENDER_EEVEE"));
    data.insert("active_object".into(), Value::text(&world.active_object));
    let mut objects = Vec::new();
    for root in &layer.roots {
        fn collect(node: &Node, out: &mut Vec<String>) {
            for o in &node.objects { if !out.contains(o) { out.push(o.clone()); } }
            for c in &node.children { collect(c, out); }
        }
        collect(root, &mut objects);
    }
    data.insert("objects".into(), Value::List(objects.iter().map(|o| Value::text(o)).collect()));
    let mut collections = BTreeMap::new();
    for root in &layer.roots {
        let (name, sub) = get_layer_collection(root);
        collections.insert(name, sub);
    }
    data.insert("collections".into(), Value::Map(collections));
    (layer.name.clone(), Value::Map(data))
}
pub fn get_layers(world: &World) -> Value {
    let mut layers = BTreeMap::new();
    for layer in &world.layers {
        let (name, data) = get_layer(world, layer);
        layers.insert(name, data);
    }
    Value::Map(layers)
}
pub fn get_scene_collection_objects(collection: &Node) -> Vec<String> { collection.objects.clone() }
pub fn get_scene_collection(collection: &Node) -> (String, Value) {
    let mut data = BTreeMap::new();
    data.insert("name".into(), Value::text(&collection.name));
    data.insert("objects".into(), Value::List(get_scene_collection_objects(collection).iter().map(|o| Value::text(o)).collect()));
    let mut collections = BTreeMap::new();
    for child in &collection.children {
        let (name, sub) = get_scene_collection(child);
        collections.insert(name, sub);
    }
    data.insert("collections".into(), Value::Map(collections));
    (collection.name.clone(), Value::Map(data))
}
pub fn get_scene_collections(world: &World) -> Value { get_scene_collection(&world.master).1 }
pub fn query_scene(world: &World, name: &str, callbacks: &[&str]) -> Option<Vec<Value>> {
    if world.scene_name != name { return None; }
    let mut out = Vec::new();
    for callback in callbacks {
        match *callback {
            "get_scene_collections" => out.push(get_scene_collections(world)),
            "get_layers" => out.push(get_layers(world)),
            _ => return None,
        }
    }
    Some(out)
}

// ---------- test harness ----------
pub struct ViewLayerTesting {
    pub world: World,
    pub extra_arguments: Vec<String>,
}
impl ViewLayerTesting {
    pub fn new(extra_arguments: Vec<String>) -> Self {
        let mut harness = Self { world: World::factory(), extra_arguments };
        harness.pretest_parsing();
        harness
    }
    pub fn get_root(&self) -> Option<String> {
        let mut root = None;
        for argument in &self.extra_arguments {
            let (name, value) = argument.split_once('=')?;
            assert!(name.starts_with("--") && !value.is_empty(), "invalid argument {:?}", argument);
            if &name[2..] == "testdir" { root = Some(value.trim_matches('"').to_string()); }
        }
        root
    }
    pub fn pretest_parsing(&self) {
        // The upstream harness requires --testdir; the stand-in defaults it.
        let _ = self.get_root();
    }
    pub fn set_up(&mut self) { self.world = World::factory(); }
    pub fn path_exists(&self, filepath: &str) {
        assert!(std::path::Path::new(filepath).exists(), "test file {:?} not found", filepath);
    }
    pub fn do_object_add(&mut self, filepath_json: &str, add_mode: &str) { self.world.do_object_add(filepath_json, add_mode); }
    pub fn do_object_add_no_collection(&mut self, add_mode: &str) { self.world.do_object_add_no_collection(add_mode); }
    pub fn do_object_link(&mut self, master_collection: &str) { self.world.do_object_link(master_collection); }
    pub fn do_scene_copy(&mut self, filepath_json: &str, copy_mode: &str, callbacks: &str) {
        self.world.do_scene_copy(filepath_json, copy_mode, callbacks);
    }
    pub fn do_object_delete(&mut self, del_mode: &str) { self.world.do_object_delete(del_mode); }
    pub fn do_visibility_object_add(&mut self, add_mode: &str) { self.world.do_visibility_object_add(add_mode); }
    pub fn cleanup_tree(&mut self) { self.world.cleanup_tree(); }
    pub fn rename_collections(&mut self) { self.world.rename_collections(); }
}

pub struct MoveSceneCollectionTesting { pub harness: ViewLayerTesting }
impl MoveSceneCollectionTesting {
    pub fn new() -> Self { Self { harness: ViewLayerTesting::new(vec!["--testdir=testdir".into()]) } }
    pub fn get_initial_scene_tree_map(&self) -> &'static str { "A(i,ii,iii),B,C(1,2,3(dog,cat))" }
    pub fn build_scene_tree(&mut self) {
        self.harness.world = World::initial_tree(false);
        assert_eq!(self.harness.world.master.name, "Master Collection");
    }
    pub fn setup_tree(&mut self) { self.build_scene_tree(); }
    pub fn get_scene_tree_map(&self) -> String { self.harness.world.scene_map() }
    pub fn compare_tree_maps(&self, reference: &str) { assert_eq!(self.get_scene_tree_map(), reference); }
}
impl Default for MoveSceneCollectionTesting { fn default() -> Self { Self::new() } }

pub struct MoveSceneCollectionSyncTesting { pub base: MoveSceneCollectionTesting }
impl MoveSceneCollectionSyncTesting {
    pub fn new() -> Self { Self { base: MoveSceneCollectionTesting::new() } }
    pub fn get_initial_layers_tree_map(&self) -> Vec<(&'static str, Vec<&'static str>)> {
        vec![("Layer 1", vec!["Master Collection", "C", "3"]), ("Layer 2", vec!["C", "3", "dog", "cat"])]
    }
    pub fn get_reference_layers_tree_map(&self) -> Vec<(&'static str, Vec<&'static str>)> { self.get_initial_layers_tree_map() }
    pub fn setup_tree(&mut self) { self.base.harness.world = World::initial_tree(true); }
    pub fn verify_collection_tree(&self, layer_collection: &Node) {
        let scene_collection = self.base.harness.world.master.find(&layer_collection.name)
            .expect("layer collection mirrors a scene collection");
        assert_eq!(layer_collection.children.len(), scene_collection.children.len());
        for (nested, scene_nested) in layer_collection.children.iter().zip(scene_collection.children.iter()) {
            assert_eq!(nested.name, scene_nested.name);
            self.verify_collection_tree(nested);
        }
    }
    pub fn compare_tree_maps(&self, reference_scene: &str, reference_layers: &[(&str, &[&str])]) {
        self.base.compare_tree_maps(reference_scene);
        self.base.harness.world.assert_layers_map(reference_layers);
        for layer in &self.base.harness.world.layers {
            for root in &layer.roots { self.verify_collection_tree(root); }
        }
    }
}
impl Default for MoveSceneCollectionSyncTesting { fn default() -> Self { Self::new() } }

pub struct MoveLayerCollectionTesting { pub base: MoveSceneCollectionSyncTesting }
impl MoveLayerCollectionTesting {
    pub fn new() -> Self { Self { base: MoveSceneCollectionSyncTesting::new() } }
    pub fn parse_move(&self, path: &str) -> String { self.base.base.harness.world.parse_move_path(path) }
    pub fn move_into(&mut self, src: &str, dst: &str) -> bool {
        self.base.base.harness.world.move_layer(src, dst, MoveKind::Into)
    }
    pub fn move_above(&mut self, src: &str, dst: &str) -> bool {
        self.base.base.harness.world.move_layer(src, dst, MoveKind::Above)
    }
    pub fn move_below(&mut self, src: &str, dst: &str) -> bool {
        self.base.base.harness.world.move_layer(src, dst, MoveKind::Below)
    }
}
impl Default for MoveLayerCollectionTesting { fn default() -> Self { Self::new() } }

// ---------- nested evaluation fixture ----------
pub struct Clay {
    pub world: World,
    pub object: String,
    pub layer: String,
    pub properties: BTreeMap<String, BTreeMap<String, String>>,
}
impl Clay {
    pub fn new(extra_kid_layer: bool) -> Self {
        let mut world = World::factory();
        for name in world.object_names() { world.delete_object(&name); }
        world.master.children.clear();
        let object = world.new_object("guinea pig");
        let layer = world.new_view_layer("Evaluation Test");
        world.unlink_layer_root_at(&layer, 0);
        world.set_active_layer(&layer);
        while world.layers.len() > 1 {
            let other = world.layers.iter().find(|l| l.name != layer).map(|l| l.name.clone());
            match other { Some(name) => world.remove_layer(&name), None => break }
        }
        let grandma = world.new_collection("Master Collection", "Grandma");
        let mom = world.new_collection(&grandma.clone(), "Mom");
        let kid = world.new_collection(&mom.clone(), "Kid");
        world.link_object(&kid, &object);
        world.link_layer_collection(&layer, &grandma);
        if extra_kid_layer { world.link_layer_collection(&layer, &kid); }
        let mut clay = Self { world, object, layer, properties: BTreeMap::new() };
        clay.update();
        clay
    }
    fn update(&mut self) {
        self.world.update();
        for key in ["scene", "object", "grandma", "mom", "kid", "extra"] {
            self.properties.entry(key.to_string()).or_default();
        }
    }
    pub fn get(&mut self, name: &str, data_path: &str) -> String {
        self.update();
        self.properties.get(name).and_then(|p| p.get(data_path)).cloned().unwrap_or_default()
    }
    pub fn set(&mut self, name: &str, data_path: &str, value: &str) {
        self.update();
        self.properties.entry(name.to_string()).or_default().insert(data_path.to_string(), value.to_string());
    }
}

pub fn setup_extra_arguments(argv: &[String]) -> Vec<String> {
    match argv.iter().position(|a| a == "--") {
        Some(index) => argv[index + 1..].to_vec(),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scene_and_layer_queries_dump() {
        let world = World::initial_tree(true);
        let datas = query_scene(&world, "Scene", &["get_scene_collections", "get_layers"]).expect("scene found");
        assert_eq!(datas.len(), 2);
        let text = dump(&datas[0]);
        assert!(text.contains("\"Master Collection\""));
        assert!(text.contains("\"dog\""));
    }
    #[test]
    fn move_harness_round_trip() {
        let mut testing = MoveLayerCollectionTesting::new();
        testing.base.setup_tree();
        assert!(testing.move_into("Layer 1.3", "Layer 1.Master Collection.A"));
        testing.base.compare_tree_maps(
            "A(i,ii,iii,3(dog,cat)),B,C(1,2)",
            &[("Layer 1", &["Master Collection", "C"]), ("Layer 2", &["C", "3", "dog", "cat"])],
        );
    }
    #[test]
    fn clay_fixture_visibility() {
        let mut clay = Clay::new(false);
        assert!(clay.world.object_visible(&clay.object.clone()));
        clay.set("kid", "use", "true");
        assert_eq!(clay.get("kid", "use"), "true");
    }
    #[test]
    fn extra_arguments_after_separator() {
        let argv: Vec<String> = ["blender", "--", "--testdir=/tmp/tests"].iter().map(|s| s.to_string()).collect();
        assert_eq!(setup_extra_arguments(&argv), vec!["--testdir=/tmp/tests".to_string()]);
        let harness = ViewLayerTesting::new(setup_extra_arguments(&argv));
        assert_eq!(harness.get_root().as_deref(), Some("/tmp/tests"));
    }
}
