// Rust port of `source/blender/nodes/intern/node_declaration.cc`: node declaration builder, panels, relations, implicit inputs.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_declaration.cc";
pub const ORIGINAL_LINES: u32 = 1224;
pub const STATUS: &str = "written-partial: DNA socket/panel/UI drawing represented by declaration records; builder, matching, relations and implicit-input tables implemented";
/// Socket datatypes / in-out / flags verified against DNA_node_types.h.
pub mod sock {
    pub const CUSTOM: i32 = -1; pub const FLOAT: i32 = 0; pub const VECTOR: i32 = 1;
    pub const RGBA: i32 = 2; pub const SHADER: i32 = 3; pub const BOOLEAN: i32 = 4;
    pub const INT: i32 = 6; pub const STRING: i32 = 7; pub const OBJECT: i32 = 8;
    pub const IMAGE: i32 = 9; pub const GEOMETRY: i32 = 10; pub const COLLECTION: i32 = 11;
    pub const TEXTURE: i32 = 12; pub const MATERIAL: i32 = 13; pub const ROTATION: i32 = 14;
    pub const MENU: i32 = 15; pub const MATRIX: i32 = 16; pub const BUNDLE: i32 = 17;
    pub const CLOSURE: i32 = 18; pub const FONT: i32 = 19; pub const SCENE: i32 = 20;
    pub const TEXT_ID: i32 = 21; pub const MASK: i32 = 22; pub const SOUND: i32 = 23;
    pub const INT_VECTOR: i32 = 24; pub const DYNAMIC: i32 = 25;
    pub const IN: i32 = 1 << 0; pub const OUT: i32 = 1 << 1;
    pub const FLAG_HIDDEN: u32 = 1 << 1; pub const FLAG_UNAVAIL: u32 = 1 << 3;
    pub const FLAG_HIDE_VALUE: u32 = 1 << 7; pub const FLAG_MULTI_INPUT: u32 = 1 << 11;
}
/// NodeDefaultInputType values verified against DNA_node_tree_interface_types.h.
pub mod default_input {
    pub const VALUE: i32 = 0; pub const INDEX_FIELD: i32 = 1;
    pub const ID_INDEX_FIELD: i32 = 2; pub const NORMAL_FIELD: i32 = 3;
    pub const POSITION_FIELD: i32 = 4; pub const INSTANCE_TRANSFORM_FIELD: i32 = 5;
    pub const HANDLE_LEFT_FIELD: i32 = 6; pub const HANDLE_RIGHT_FIELD: i32 = 7;
    pub const SCENE_FRAME: i32 = 8; pub const UNIFORM_IMAGE_COORDINATES: i32 = 9;
    pub const SELF_OBJECT: i32 = 10;
}
pub mod tree_type { pub const GEOMETRY: i32 = 0; pub const COMPOSIT: i32 = 1; pub const SHADER: i32 = 2; }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType { Single, Field, Dynamic, Grid }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind { Float, Vector, Color, Shader, Bool, Rotation, Matrix, Int,
    String, Geometry, Object, Image, Collection, Material, Font, Scene, Text,
    Mask, Sound, Menu, Bundle, Closure, IntVector, Dynamic }
/// `socket_type_to_static_decl_type` table; texture/custom have no decl type.
pub fn decl_kind_for_socket_type(socket_type: i32) -> Option<DeclKind> {
    use sock::*;
    Some(match socket_type {
        FLOAT => DeclKind::Float, VECTOR => DeclKind::Vector, RGBA => DeclKind::Color,
        SHADER => DeclKind::Shader, BOOLEAN => DeclKind::Bool, ROTATION => DeclKind::Rotation,
        MATRIX => DeclKind::Matrix, INT => DeclKind::Int, STRING => DeclKind::String,
        GEOMETRY => DeclKind::Geometry, OBJECT => DeclKind::Object, IMAGE => DeclKind::Image,
        COLLECTION => DeclKind::Collection, MATERIAL => DeclKind::Material,
        FONT => DeclKind::Font, SCENE => DeclKind::Scene, TEXT_ID => DeclKind::Text,
        MASK => DeclKind::Mask, SOUND => DeclKind::Sound, MENU => DeclKind::Menu,
        BUNDLE => DeclKind::Bundle, CLOSURE => DeclKind::Closure,
        INT_VECTOR => DeclKind::IntVector, DYNAMIC => DeclKind::Dynamic,
        _ => return None,
    })
}
pub fn socket_type_for_decl_kind(kind: DeclKind) -> i32 {
    use sock::*;
    match kind { DeclKind::Float => FLOAT, DeclKind::Vector => VECTOR,
        DeclKind::Color => RGBA, DeclKind::Shader => SHADER, DeclKind::Bool => BOOLEAN,
        DeclKind::Rotation => ROTATION, DeclKind::Matrix => MATRIX, DeclKind::Int => INT,
        DeclKind::String => STRING, DeclKind::Geometry => GEOMETRY,
        DeclKind::Object => OBJECT, DeclKind::Image => IMAGE,
        DeclKind::Collection => COLLECTION, DeclKind::Material => MATERIAL,
        DeclKind::Font => FONT, DeclKind::Scene => SCENE, DeclKind::Text => TEXT_ID,
        DeclKind::Mask => MASK, DeclKind::Sound => SOUND, DeclKind::Menu => MENU,
        DeclKind::Bundle => BUNDLE, DeclKind::Closure => CLOSURE,
        DeclKind::IntVector => INT_VECTOR, DeclKind::Dynamic => DYNAMIC }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SocketDeclaration {
    pub name: String, pub identifier: String, pub in_out: i32,
    pub socket_type: i32, pub kind: DeclKind, pub index: usize,
    pub structure_type: StructureType,
    pub hide_value: bool, pub is_multi_input: bool, pub is_available: bool,
    pub optional_label: bool, pub compact: bool, pub align_with_previous: bool,
    pub is_panel_toggle: bool, pub is_attribute_name: bool,
    pub is_default_link_socket: bool, pub no_muted_links: bool,
    pub is_layer_name: bool, pub is_volume_grid_name: bool,
    pub short_label: String, pub description: String,
    pub translation_context: String, pub default_input_type: i32,
    pub compositor_domain_priority: i32,
    pub usage_inference: Option<String>,
}
impl SocketDeclaration {
    pub fn new(socket_type: i32, in_out: i32, name: &str, identifier: &str) -> Self {
        Self { name: name.into(), identifier: identifier.into(), in_out, socket_type,
            kind: decl_kind_for_socket_type(socket_type).unwrap_or(DeclKind::Float),
            index: 0, structure_type: StructureType::Single,
            hide_value: false, is_multi_input: false, is_available: true,
            optional_label: false, compact: false, align_with_previous: false,
            is_panel_toggle: false, is_attribute_name: false,
            is_default_link_socket: false, no_muted_links: false,
            is_layer_name: false, is_volume_grid_name: false,
            short_label: String::new(), description: String::new(),
            translation_context: String::new(),
            default_input_type: default_input::VALUE,
            compositor_domain_priority: 0, usage_inference: None }
    }
    pub fn set_common_flags(&self, flag: &mut u32) {
        set_flag(flag, self.hide_value, sock::FLAG_HIDE_VALUE);
        set_flag(flag, self.is_multi_input, sock::FLAG_MULTI_INPUT);
        set_flag(flag, !self.is_available, sock::FLAG_UNAVAIL);
    }
    pub fn matches_common_data(&self, name: &str, identifier: &str, flag: u32) -> bool {
        name == self.name && identifier == self.identifier &&
        ((flag & sock::FLAG_HIDE_VALUE) != 0) == self.hide_value &&
        ((flag & sock::FLAG_MULTI_INPUT) != 0) == self.is_multi_input &&
        ((flag & sock::FLAG_UNAVAIL) != 0) == !self.is_available
    }
    /// `make_available`: clear unavailable/hidden on the built socket.
    pub fn make_available(&self, flag: &mut u32) {
        *flag &= !(sock::FLAG_UNAVAIL | sock::FLAG_HIDDEN);
    }
}
fn set_flag(flag: &mut u32, test: bool, bit: u32) {
    if test { *flag |= bit; } else { *flag &= !bit; }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ItemDeclaration {
    Socket(SocketDeclaration),
    Panel(PanelDeclaration),
    Separator,
    Layout { name: String },
}
#[derive(Clone, Debug, PartialEq)]
pub struct PanelDeclaration {
    pub name: String, pub identifier: i32, pub description: String,
    pub translation_context: String, pub default_closed: bool,
    pub items: Vec<ItemDeclaration>, pub parent_depth: usize,
}
impl PanelDeclaration {
    pub fn depth(&self) -> usize {
        1 + self.items.iter().map(|i| match i {
            ItemDeclaration::Panel(p) => p.depth(), _ => 0 }).max().unwrap_or(0)
            .saturating_sub(usize::from(self.parent_depth == 0 && false))
    }
    pub fn matches(&self, panel_identifier: i32) -> bool { panel_identifier == self.identifier }
    /// First panel-toggle socket in this panel, if any.
    pub fn panel_input_decl(&self) -> Option<&SocketDeclaration> {
        self.items.iter().find_map(|i| match i {
            ItemDeclaration::Socket(s) if s.is_panel_toggle => Some(s), _ => None })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelationsInNode {
    pub data_propagations: Vec<(usize, usize)>,
    pub reference_propagations: Vec<(usize, usize)>,
    pub use_relations: Vec<(usize, usize)>,
    pub available_relations: Vec<(usize, usize)>,
    pub available_on_none: Vec<usize>,
}
impl std::fmt::Display for RelationsInNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Propagate Relations: {}", self.data_propagations.len())?;
        for (a, b) in &self.data_propagations { writeln!(f, "  {} -> {}", a, b)?; }
        writeln!(f, "Reference Relations: {}", self.reference_propagations.len())?;
        for (a, b) in &self.reference_propagations { writeln!(f, "  {} -> {}", a, b)?; }
        writeln!(f, "Eval Relations: {}", self.use_relations.len())?;
        for (a, b) in &self.use_relations { writeln!(f, "  eval {} on {}", a, b)?; }
        writeln!(f, "Available Relations: {}", self.available_relations.len())?;
        for (a, b) in &self.available_relations { writeln!(f, "  {} available on {}", a, b)?; }
        writeln!(f, "Available on None: {}", self.available_on_none.len())?;
        for i in &self.available_on_none { writeln!(f, "  output {} available on none", i)?; }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeDeclaration {
    pub inputs: Vec<SocketDeclaration>,
    pub outputs: Vec<SocketDeclaration>,
    pub root_items: Vec<ItemDeclaration>,
    pub use_custom_socket_order: bool,
    pub allow_any_socket_order: bool,
    pub is_context_dependent: bool,
    pub relations: RelationsInNode,
}
impl NodeDeclaration {
    pub fn sockets(&self, in_out: i32) -> &[SocketDeclaration] {
        if in_out == sock::IN { &self.inputs } else { &self.outputs }
    }
    /// Validate custom order: outputs, then inputs, then panels (panel
    /// toggles exempt), and flat lists match declaration order.
    pub fn assert_valid(&self) -> bool {
        if !self.use_custom_socket_order { return true; }
        let mut flat_in: Vec<&str> = Vec::new();
        let mut flat_out: Vec<&str> = Vec::new();
        fn walk<'a>(items: &'a [ItemDeclaration], allow_any: bool,
            found_input: &mut bool, found_panel: &mut bool,
            flat_in: &mut Vec<&'a str>, flat_out: &mut Vec<&'a str>) -> bool {
            for item in items {
                match item {
                    ItemDeclaration::Socket(s) if s.in_out == sock::IN => {
                        if !allow_any && *found_panel { return false; }
                        if !s.is_panel_toggle { *found_input = true; }
                        flat_in.push(&s.identifier);
                    }
                    ItemDeclaration::Socket(s) => {
                        if !allow_any && (*found_input || *found_panel) { return false; }
                        flat_out.push(&s.identifier);
                    }
                    ItemDeclaration::Panel(p) => {
                        *found_panel = true;
                        if !walk(&p.items, allow_any, found_input, found_panel,
                                 flat_in, flat_out) { return false; }
                    }
                    _ => {}
                }
            }
            true
        }
        let (mut fi, mut fp) = (false, false);
        if !walk(&self.root_items, self.allow_any_socket_order, &mut fi, &mut fp,
                 &mut flat_in, &mut flat_out) { return false; }
        flat_in == self.inputs.iter().map(|s| s.identifier.as_str()).collect::<Vec<_>>() &&
        flat_out == self.outputs.iter().map(|s| s.identifier.as_str()).collect::<Vec<_>>()
    }
    /// Declaration matches a node when every socket/panel matches in order
    /// and nothing is left over.
    pub fn matches(&self, node_inputs: &[(&str, &str, u32)],
        node_outputs: &[(&str, &str, u32)], panel_ids: &[i32]) -> bool {
        let (mut ii, mut oi, mut pi) = (0usize, 0usize, 0usize);
        fn check(items: &[ItemDeclaration], inputs: &[(&str,&str,u32)],
            outputs: &[(&str,&str,u32)], panels: &[i32],
            ii: &mut usize, oi: &mut usize, pi: &mut usize) -> bool {
            for item in items {
                match item {
                    ItemDeclaration::Socket(s) if s.in_out == sock::IN => {
                        match inputs.get(*ii) {
                            Some(&(n, id, flag)) if s.matches_common_data(n, id, flag) => *ii += 1,
                            _ => return false,
                        }
                    }
                    ItemDeclaration::Socket(s) => {
                        match outputs.get(*oi) {
                            Some(&(n, id, flag)) if s.matches_common_data(n, id, flag) => *oi += 1,
                            _ => return false,
                        }
                    }
                    ItemDeclaration::Panel(p) => {
                        match panels.get(*pi) {
                            Some(&id) if p.matches(id) => *pi += 1,
                            _ => return false,
                        }
                        if !check(&p.items, inputs, outputs, panels, ii, oi, pi) {
                            return false; }
                    }
                    _ => {}
                }
            }
            true
        }
        check(&self.root_items, node_inputs, node_outputs, panel_ids,
              &mut ii, &mut oi, &mut pi) &&
        ii == node_inputs.len() && oi == node_outputs.len() && pi == panel_ids.len()
    }
}

/// Builder mirroring `NodeDeclarationBuilder` + `DeclarationListBuilder`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeDeclarationBuilder {
    pub declaration: NodeDeclaration,
    pub input_reference_used_on_all_data: Vec<bool>,
    pub output_reference_available_on_all_data: Vec<bool>,
    pub propagate_all_input_references: Vec<bool>,
    pub propagate_all_input_data: Vec<bool>,
    pub propagate_all_input_data_from_geometry: Vec<bool>,
}
impl NodeDeclarationBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn use_custom_socket_order(&mut self, enable: bool) {
        self.declaration.use_custom_socket_order = enable;
    }
    pub fn allow_any_socket_order(&mut self, enable: bool) {
        debug_assert!(self.declaration.use_custom_socket_order);
        self.declaration.allow_any_socket_order = enable;
    }
    pub fn add_input(&mut self, socket_type: i32, name: &str, identifier: &str)
        -> &mut SocketDeclaration {
        let mut decl = SocketDeclaration::new(socket_type, sock::IN, name, identifier);
        decl.index = self.declaration.inputs.len();
        self.declaration.root_items.push(ItemDeclaration::Socket(decl.clone()));
        self.declaration.inputs.push(decl);
        self.input_reference_used_on_all_data.push(false);
        self.declaration.inputs.last_mut().unwrap()
    }
    pub fn add_output(&mut self, socket_type: i32, name: &str, identifier: &str)
        -> &mut SocketDeclaration {
        let mut decl = SocketDeclaration::new(socket_type, sock::OUT, name, identifier);
        decl.index = self.declaration.outputs.len();
        self.declaration.root_items.push(ItemDeclaration::Socket(decl.clone()));
        self.declaration.outputs.push(decl);
        self.output_reference_available_on_all_data.push(false);
        self.propagate_all_input_references.push(false);
        self.propagate_all_input_data.push(false);
        self.propagate_all_input_data_from_geometry.push(false);
        self.declaration.outputs.last_mut().unwrap()
    }
    pub fn add_separator(&mut self) {
        self.declaration.root_items.push(ItemDeclaration::Separator);
    }
    pub fn add_layout(&mut self, name: &str) {
        self.declaration.root_items.push(ItemDeclaration::Layout { name: name.into() });
    }
    pub fn add_default_layout(&mut self) { self.add_layout(""); }
    pub fn add_panel(&mut self, name: &str, identifier: i32) -> &mut PanelDeclaration {
        self.declaration.root_items.push(ItemDeclaration::Panel(PanelDeclaration {
            name: name.into(), identifier, description: String::new(),
            translation_context: String::new(), default_closed: false,
            items: Vec::new(), parent_depth: 0 }));
        match self.declaration.root_items.last_mut().unwrap() {
            ItemDeclaration::Panel(p) => p, _ => unreachable!(),
        }
    }
    /// Anonymous-attribute / reference-lifetime relations for propagate-all
    /// style builders. Data sockets are those that can contain referenced
    /// data (geometry/bundle/closure/field-like inputs approximate upstream).
    pub fn build_remaining_anonymous_attribute_relations(&mut self) {
        let can_contain = |t: i32| matches!(t, sock::GEOMETRY | sock::BUNDLE | sock::CLOSURE);
        let data_inputs: Vec<usize> = self.declaration.inputs.iter()
            .filter(|s| can_contain(s.socket_type)).map(|s| s.index).collect();
        let data_outputs: Vec<usize> = self.declaration.outputs.iter()
            .filter(|s| can_contain(s.socket_type)).map(|s| s.index).collect();
        let rel = &mut self.declaration.relations;
        for (i, &used) in self.input_reference_used_on_all_data.iter().enumerate() {
            if used { for &d in &data_inputs { rel.use_relations.push((i, d)); } }
        }
        for i in 0..self.declaration.outputs.len() {
            if self.output_reference_available_on_all_data.get(i).copied().unwrap_or(false) {
                for &d in &data_outputs { rel.available_relations.push((i, d)); }
            }
            if self.propagate_all_input_references.get(i).copied().unwrap_or(false) {
                for input in &self.declaration.inputs {
                    if matches!(input.structure_type, StructureType::Field | StructureType::Dynamic)
                        || can_contain(input.socket_type) {
                        rel.reference_propagations.push((input.index, i));
                    }
                }
            }
            if self.propagate_all_input_data.get(i).copied().unwrap_or(false) {
                for &d in &data_inputs {
                    rel.data_propagations.push((d, i));
                    rel.reference_propagations.push((d, i));
                }
            }
            if self.propagate_all_input_data_from_geometry.get(i).copied().unwrap_or(false) {
                for input in &self.declaration.inputs {
                    if input.socket_type == sock::GEOMETRY {
                        rel.data_propagations.push((input.index, i));
                        rel.reference_propagations.push((input.index, i));
                    }
                }
            }
        }
    }
    pub fn finalize(mut self) -> NodeDeclaration {
        // Upstream root_items/inputs/outputs alias the same
        // SocketDeclaration objects, so builder mutations (e.g.
        // `hide_value = true` on the returned declaration) are visible
        // through every view. This port clones into root_items, so copy
        // the authoritative flat declarations back before validating.
        fn sync(items: &mut [ItemDeclaration],
                inputs: &[SocketDeclaration], outputs: &[SocketDeclaration]) {
            for item in items {
                match item {
                    ItemDeclaration::Socket(s) => {
                        let flat = if s.in_out == sock::IN { inputs } else { outputs };
                        if let Some(current) = flat.get(s.index) {
                            *s = current.clone();
                        }
                    }
                    ItemDeclaration::Panel(p) => sync(&mut p.items, inputs, outputs),
                    _ => {}
                }
            }
        }
        let inputs = self.declaration.inputs.clone();
        let outputs = self.declaration.outputs.clone();
        sync(&mut self.declaration.root_items, &inputs, &outputs);
        self.build_remaining_anonymous_attribute_relations();
        debug_assert!(self.declaration.assert_valid());
        self.declaration
    }
}
/// Reset then rebuild a declaration via a declare callback.
pub fn build_node_declaration<F: FnOnce(&mut NodeDeclarationBuilder)>(declare: F) -> NodeDeclaration {
    let mut builder = NodeDeclarationBuilder::new();
    declare(&mut builder);
    builder.finalize()
}

/// Implicit field input name for a default-input type, when it has one.
pub fn implicit_input_field_name(input_type: i32) -> Option<&'static str> {
    use default_input::*;
    match input_type {
        INDEX_FIELD => Some("index"), ID_INDEX_FIELD => Some("id_or_index"),
        NORMAL_FIELD => Some("normal"), POSITION_FIELD => Some("position"),
        INSTANCE_TRANSFORM_FIELD => Some("instance_transform"),
        HANDLE_LEFT_FIELD => Some("handle_left"),
        HANDLE_RIGHT_FIELD => Some("handle_right"),
        _ => None,
    }
}
pub fn socket_type_supports_default_input_type(socket_type: i32, input_type: i32) -> bool {
    use default_input::*;
    match input_type {
        VALUE => true,
        SCENE_FRAME => matches!(socket_type, sock::FLOAT | sock::INT),
        ID_INDEX_FIELD | INDEX_FIELD => socket_type == sock::INT,
        NORMAL_FIELD | POSITION_FIELD | HANDLE_LEFT_FIELD | HANDLE_RIGHT_FIELD
            | UNIFORM_IMAGE_COORDINATES => socket_type == sock::VECTOR,
        INSTANCE_TRANSFORM_FIELD => socket_type == sock::MATRIX,
        SELF_OBJECT => socket_type == sock::OBJECT,
        _ => false,
    }
}
pub fn node_tree_type_supports_default_input_type(tree: i32, input_type: i32) -> bool {
    use default_input::*;
    match input_type {
        VALUE => true,
        ID_INDEX_FIELD | INDEX_FIELD | NORMAL_FIELD | POSITION_FIELD |
        HANDLE_LEFT_FIELD | HANDLE_RIGHT_FIELD | INSTANCE_TRANSFORM_FIELD |
        SELF_OBJECT => tree == tree_type::GEOMETRY,
        SCENE_FRAME => matches!(tree, tree_type::COMPOSIT | tree_type::GEOMETRY),
        UNIFORM_IMAGE_COORDINATES => tree == tree_type::COMPOSIT,
        _ => false,
    }
}
pub fn default_input_type_is_field(input_type: i32) -> bool {
    use default_input::*;
    matches!(input_type, INDEX_FIELD | ID_INDEX_FIELD | NORMAL_FIELD |
             POSITION_FIELD | INSTANCE_TRANSFORM_FIELD | HANDLE_LEFT_FIELD |
             HANDLE_RIGHT_FIELD)
}
/// Usage-inference helpers: menu/bool/panel-toggle driven availability.
pub fn usage_by_bool(might_be_value: Option<bool>) -> bool { might_be_value.unwrap_or(true) }
pub fn usage_by_menu(menu_might_be_used: Option<bool>, menu_might_be_any: bool) -> bool {
    menu_might_be_used.unwrap_or(true) && menu_might_be_any
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn builder_and_matching() {
        let decl = build_node_declaration(|b| {
            b.use_custom_socket_order(true);
            b.add_output(sock::FLOAT, "Value", "Value");
            let input = b.add_input(sock::FLOAT, "Factor", "Factor");
            input.hide_value = true;
            b.add_separator();
            b.add_panel("Advanced", 1);
        });
        assert!(decl.assert_valid());
        assert_eq!(decl.sockets(sock::IN).len(), 1);
        assert!(decl.matches(&[("Factor", "Factor", sock::FLAG_HIDE_VALUE)],
                             &[("Value", "Value", 0)], &[1]));
        assert!(!decl.matches(&[], &[("Value", "Value", 0)], &[1]));
        assert_eq!(decl_kind_for_socket_type(sock::TEXTURE), None);
        assert_eq!(decl_kind_for_socket_type(sock::INT_VECTOR), Some(DeclKind::IntVector));
    }
    #[test] fn relations_and_implicit() {
        let mut b = NodeDeclarationBuilder::new();
        b.add_input(sock::GEOMETRY, "Geometry", "Geometry");
        b.add_output(sock::GEOMETRY, "Geometry", "Geometry");
        b.propagate_all_input_data[0] = true;
        let decl = b.finalize();
        assert_eq!(decl.relations.data_propagations, vec![(0, 0)]);
        assert!(format!("{}", decl.relations).contains("Propagate Relations: 1"));
        assert_eq!(implicit_input_field_name(default_input::POSITION_FIELD), Some("position"));
        assert_eq!(implicit_input_field_name(default_input::SCENE_FRAME), None);
        assert!(socket_type_supports_default_input_type(sock::INT, default_input::INDEX_FIELD));
        assert!(!socket_type_supports_default_input_type(sock::FLOAT, default_input::INDEX_FIELD));
        assert!(node_tree_type_supports_default_input_type(tree_type::COMPOSIT,
                default_input::UNIFORM_IMAGE_COORDINATES));
        assert!(default_input_type_is_field(default_input::NORMAL_FIELD));
        assert!(!default_input_type_is_field(default_input::SELF_OBJECT));
    }
}
