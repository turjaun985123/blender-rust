//! Rust equivalent of upstream `source/blender/modifiers/MOD_nodes.hh` over
//! local stand-in types: interface update, usage-inference cache, runtime
//! state, and data-block / bake lifetime helpers.
//! Self-contained; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/MOD_nodes.hh";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

/// Stand-in for an ID (Main / Object / node group) reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdRef {
    pub name: String,
    pub user_count: i32,
}

/// One exposed node-group input socket and its stored property value.
#[derive(Clone, Debug, PartialEq)]
pub struct SocketProperty {
    pub name: String,
    pub socket_type: String,
    pub value: PropertyValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyValue {
    Float(f32),
    Int(i32),
    Bool(bool),
    Vector([f32; 3]),
    Object(Option<String>),
    Material(Option<String>),
    String(String),
}

impl PropertyValue {
    pub fn type_name(&self) -> &'static str {
        match self {
            PropertyValue::Float(_) => "float",
            PropertyValue::Int(_) => "int",
            PropertyValue::Bool(_) => "bool",
            PropertyValue::Vector(_) => "vector",
            PropertyValue::Object(_) => "object",
            PropertyValue::Material(_) => "material",
            PropertyValue::String(_) => "string",
        }
    }
}

/// Stand-in for NodesModifierData: node group plus interface properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodesModifierData {
    pub node_group: Option<String>,
    pub properties: Vec<SocketProperty>,
}

/// Rebuild the property list from the sockets exposed as the modifier's
/// node group inputs. Properties matching an old one by name and type carry
/// over their values; new sockets take their default value.
pub fn mod_nodes_update_interface(
    _bmain: &IdRef,
    _object: &IdRef,
    nmd: &mut NodesModifierData,
    exposed_inputs: &[SocketProperty],
) {
    let old = std::mem::take(&mut nmd.properties);
    nmd.properties = exposed_inputs
        .iter()
        .map(|socket| {
            let carried = old
                .iter()
                .find(|p| p.name == socket.name && p.socket_type == socket.socket_type);
            SocketProperty {
                name: socket.name.clone(),
                socket_type: socket.socket_type.clone(),
                value: carried.map(|p| p.value.clone()).unwrap_or_else(|| socket.value.clone()),
            }
        })
        .collect();
}

/// Stand-in for socket usage inference results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketUsage {
    Used,
    Unused,
    Unknown,
}

/// Cache of inferred socket usage, keyed by a hash of the input values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierUsageInferenceCache {
    input_values_hash: u64,
    pub inputs: Vec<SocketUsage>,
    pub outputs: Vec<SocketUsage>,
}

impl NodesModifierUsageInferenceCache {
    /// Recompute usage only when the input-values hash changed.
    pub fn ensure(
        &mut self,
        _object: &IdRef,
        _nmd: &NodesModifierData,
        input_values_hash: u64,
        compute: impl FnOnce() -> (Vec<SocketUsage>, Vec<SocketUsage>),
    ) {
        if input_values_hash != self.input_values_hash || self.inputs.is_empty() {
            let (inputs, outputs) = compute();
            self.inputs = inputs;
            self.outputs = outputs;
            self.input_values_hash = input_values_hash;
        }
    }
    pub fn reset(&mut self) {
        self.input_values_hash = 0;
        self.inputs.clear();
        self.outputs.clear();
    }
    pub fn input_values_hash(&self) -> u64 {
        self.input_values_hash
    }
}

/// Stand-in for the shared evaluation log (shared_ptr upstream).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesEvalLog {
    pub messages: Vec<String>,
}

/// Stand-in for the shared bake / simulation cache.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModifierCache {
    pub entries: Vec<String>,
}

/// Runtime-only modifier state, shared between original and evaluated copies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierRuntime {
    pub eval_log: Option<std::rc::Rc<NodesEvalLog>>,
    pub cache: Option<std::rc::Rc<ModifierCache>>,
    pub usage_cache: NodesModifierUsageInferenceCache,
}

/// Stand-in for NodesModifierDataBlock (an ID held by the modifier).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierDataBlock {
    pub id: Option<IdRef>,
}

/// Destroy a data block, dropping the ID user when requested.
pub fn nodes_modifier_data_block_destruct(data_block: &mut NodesModifierDataBlock, do_id_user: bool) {
    if do_id_user {
        if let Some(id) = &mut data_block.id {
            id.user_count -= 1;
        }
    }
    data_block.id = None;
}

/// Stand-in for a packed bake (serialized bake data).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierPackedBake {
    pub data: Vec<u8>,
}

/// Stand-in for NodesModifierBake.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodesModifierBake {
    pub packed: Option<NodesModifierPackedBake>,
    pub id: Option<IdRef>,
}

/// Deep-copy the packed bake from source to destination.
pub fn nodes_modifier_packed_bake_copy(
    bake_dst: &mut NodesModifierBake,
    bake_src: &NodesModifierBake,
) {
    bake_dst.packed = bake_src.packed.clone();
}

/// Free a packed bake's data.
pub fn nodes_modifier_packed_bake_free(packed_bake: &mut NodesModifierPackedBake) {
    packed_bake.data.clear();
    packed_bake.data.shrink_to_fit();
}

/// Destroy a bake, freeing packed data and dropping the ID user on request.
pub fn nodes_modifier_bake_destruct(bake: &mut NodesModifierBake, do_id_user: bool) {
    if let Some(packed) = &mut bake.packed {
        nodes_modifier_packed_bake_free(packed);
    }
    bake.packed = None;
    if do_id_user {
        if let Some(id) = &mut bake.id {
            id.user_count -= 1;
        }
    }
    bake.id = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prop(name: &str, ty: &str, v: PropertyValue) -> SocketProperty {
        SocketProperty { name: name.into(), socket_type: ty.into(), value: v }
    }
    #[test]
    fn interface_carries_over_matching_values() {
        let main = IdRef { name: "Main".into(), user_count: 0 };
        let ob = IdRef { name: "Cube".into(), user_count: 1 };
        let mut nmd = NodesModifierData {
            node_group: Some("Group".into()),
            properties: vec![
                prop("Scale", "float", PropertyValue::Float(2.5)),
                prop("Old", "int", PropertyValue::Int(3)),
            ],
        };
        let exposed = vec![
            prop("Scale", "float", PropertyValue::Float(1.0)),
            prop("Count", "int", PropertyValue::Int(10)),
            prop("Old", "float", PropertyValue::Float(0.0)),
        ];
        mod_nodes_update_interface(&main, &ob, &mut nmd, &exposed);
        assert_eq!(nmd.properties[0].value, PropertyValue::Float(2.5));
        assert_eq!(nmd.properties[1].value, PropertyValue::Int(10));
        // Type changed, so the default wins.
        assert_eq!(nmd.properties[2].value, PropertyValue::Float(0.0));
    }
    #[test]
    fn usage_cache_hash_gate() {
        let ob = IdRef { name: "Cube".into(), user_count: 1 };
        let nmd = NodesModifierData::default();
        let mut cache = NodesModifierUsageInferenceCache::default();
        cache.ensure(&ob, &nmd, 42, || (vec![SocketUsage::Used], vec![SocketUsage::Unused]));
        cache.ensure(&ob, &nmd, 42, || panic!("must not recompute"));
        assert_eq!(cache.inputs, vec![SocketUsage::Used]);
        cache.reset();
        assert!(cache.inputs.is_empty());
        assert_eq!(cache.input_values_hash(), 0);
    }
    #[test]
    fn bake_lifetime() {
        let src = NodesModifierBake {
            packed: Some(NodesModifierPackedBake { data: vec![1, 2, 3] }),
            id: Some(IdRef { name: "Bake".into(), user_count: 2 }),
        };
        let mut dst = NodesModifierBake::default();
        nodes_modifier_packed_bake_copy(&mut dst, &src);
        assert_eq!(dst.packed.as_ref().unwrap().data, vec![1, 2, 3]);
        nodes_modifier_bake_destruct(&mut dst, true);
        assert!(dst.packed.is_none() && dst.id.is_none());
        let mut block = NodesModifierDataBlock {
            id: Some(IdRef { name: "Data".into(), user_count: 1 }),
        };
        nodes_modifier_data_block_destruct(&mut block, true);
        assert!(block.id.is_none());
    }
}
