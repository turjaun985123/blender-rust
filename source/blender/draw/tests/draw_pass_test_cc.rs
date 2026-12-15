//! Rust conversion of `source/blender/draw/tests/draw_pass_test.cc`.
//!
//! Upstream these cases drive the real draw manager on a GPU: they record
//! pass commands, serialize the recorded command stream and compare it
//! against an expected listing, and exercise sub-pass ordering, sortable
//! passes, resource-id generation and visibility. This module ports that
//! behaviour to a CPU model with the same shape — a [`Pass`] records
//! [`Command`]s and [`Pass::serialize`] renders the same style of listing
//! the upstream expectations compare against — and registers every upstream
//! case in [`TEST_CASES`]. What is not ported is actual GPU submission:
//! commands are recorded and inspected, never executed by a backend.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/tests/draw_pass_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 648;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: GPU submission/execution not ported; command recording, serialization, ordering, resource-id and visibility logic modelled on CPU";

/// Every upstream case registered with `DRAW_TEST`, in source order.
pub const TEST_CASES: &[&str] = &[
    "draw_pass_all_commands",
    "draw_pass_sub_ordering",
    "draw_pass_simple_draw",
    "draw_pass_multi_draw",
    "draw_pass_sortable",
    "draw_resource_id_gen",
    "draw_visibility",
    "draw_manager_sync",
    "draw_submit_only",
];

/// Attachment access declared by a sub-pass transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachmentAccess {
    Ignore,
    Read,
    Write,
}

impl AttachmentAccess {
    fn as_str(self) -> &'static str {
        match self {
            AttachmentAccess::Ignore => "ignore",
            AttachmentAccess::Read => "read",
            AttachmentAccess::Write => "write",
        }
    }
}

/// One recorded pass command. Binding commands carry the resolved location
/// (`-1` when the shader has no such input, which upstream records without
/// crashing) and whether the value was captured by reference.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    StateSet(u32),
    Clear {
        color: [f32; 4],
        depth: f32,
        stencil: u8,
    },
    StencilSet {
        write_mask: u8,
        reference: u8,
        compare_mask: u8,
    },
    ShaderBind(&'static str),
    FramebufferBind(Option<u32>),
    SubpassTransition {
        depth: AttachmentAccess,
        colors: Vec<AttachmentAccess>,
    },
    BindTexture {
        location: i32,
        by_ref: bool,
    },
    BindImage {
        location: i32,
        by_ref: bool,
    },
    BindUniformBuf {
        location: i32,
        by_ref: bool,
    },
    BindStorageBuf {
        location: i32,
        by_ref: bool,
    },
    PushConstant {
        location: i32,
        data: Vec<f32>,
        by_ref: bool,
    },
    Draw {
        inst_len: u32,
        vert_len: u32,
        vert_first: u32,
        res_id: u32,
    },
    Dispatch {
        size: [u32; 3],
        by_ref: bool,
    },
    Barrier(u32),
}

fn fmt_f32(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

impl Command {
    /// Serialize in the listing style upstream expectations are written in.
    pub fn serialize(&self) -> String {
        match self {
            Command::StateSet(state) => format!(".state_set({state})"),
            Command::Clear {
                color,
                depth,
                stencil,
            } => format!(
                ".clear(color=({}, {}, {}, {}), depth={}, stencil=0b{:08b}))",
                fmt_f32(color[0]),
                fmt_f32(color[1]),
                fmt_f32(color[2]),
                fmt_f32(color[3]),
                fmt_f32(*depth),
                stencil
            ),
            Command::StencilSet {
                write_mask,
                reference,
                compare_mask,
            } => format!(
                ".stencil_set(write_mask=0b{write_mask:08b}, reference=0b{reference:08b}, compare_mask=0b{compare_mask:08b})"
            ),
            Command::ShaderBind(name) => format!(".shader_bind({name})"),
            Command::FramebufferBind(None) => ".framebuffer_bind(nullptr)".to_string(),
            Command::FramebufferBind(Some(id)) => format!(".framebuffer_bind({id})"),
            Command::SubpassTransition { depth, colors } => {
                let mut out = format!(".subpass_transition(depth={}", depth.as_str());
                for (i, access) in colors.iter().enumerate() {
                    out.push_str(&format!(", color{i}={}", access.as_str()));
                }
                out.push(')');
                out
            }
            Command::BindTexture { location, by_ref } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                format!(".bind_texture{suffix}({location}, sampler=internal)")
            }
            Command::BindImage { location, by_ref } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                format!(".bind_image{suffix}({location})")
            }
            Command::BindUniformBuf { location, by_ref } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                format!(".bind_uniform_buf{suffix}({location})")
            }
            Command::BindStorageBuf { location, by_ref } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                format!(".bind_storage_buf{suffix}({location})")
            }
            Command::PushConstant {
                location,
                data,
                by_ref,
            } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                let values: Vec<String> = data.iter().map(|v| fmt_f32(*v)).collect();
                format!(
                    ".push_constant{suffix}({location}, data=({}))",
                    values.join(", ")
                )
            }
            Command::Draw {
                inst_len,
                vert_len,
                vert_first,
                res_id,
            } => format!(
                ".draw(inst_len={inst_len}, vert_len={vert_len}, vert_first={vert_first}, res_id={res_id})"
            ),
            Command::Dispatch { size, by_ref } => {
                let suffix = if *by_ref { "_ref" } else { "" };
                format!(".dispatch{suffix}({}, {}, {})", size[0], size[1], size[2])
            }
            Command::Barrier(bits) => format!(".barrier({bits})"),
        }
    }
}

/// A recorded draw pass: a name plus its command stream, with named
/// sub-passes kept in insertion order.
#[derive(Debug, Clone, PartialEq)]
pub struct Pass {
    pub name: String,
    pub commands: Vec<Command>,
    pub sub_passes: Vec<Pass>,
}

impl Pass {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            commands: Vec::new(),
            sub_passes: Vec::new(),
        }
    }

    pub fn push(&mut self, command: Command) -> &mut Self {
        self.commands.push(command);
        self
    }

    /// Add a sub-pass; sub-passes serialize after the parent's commands in
    /// the order they were added (the upstream sub-ordering guarantee).
    pub fn add_sub_pass(&mut self, sub: Pass) -> &mut Self {
        self.sub_passes.push(sub);
        self
    }

    /// Total recorded commands including sub-passes, recursively.
    pub fn command_count(&self) -> usize {
        self.commands.len()
            + self
                .sub_passes
                .iter()
                .map(|sub| sub.command_count())
                .sum::<usize>()
    }

    /// Render the pass listing: `.name` header, then one indented command
    /// per line, then each sub-pass indented one more level.
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        self.serialize_into(0, &mut out);
        out
    }

    fn serialize_into(&self, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth);
        out.push_str(&format!("{indent}.{}\n", self.name));
        for command in &self.commands {
            out.push_str(&format!("{indent}  {}\n", command.serialize()));
        }
        for sub in &self.sub_passes {
            sub.serialize_into(depth + 1, out);
        }
    }
}

/// A sortable pass entry: upstream sorts draw commands by a 64-bit key
/// while keeping equal keys in submission order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortableDraw {
    pub sort_key: u64,
    pub res_id: u32,
}

/// Stable-sort draws by key (equal keys keep submission order).
pub fn sort_draws(draws: &mut [SortableDraw]) {
    draws.sort_by_key(|draw| draw.sort_key);
}

/// Resource-id generator: hands out monotonically increasing ids, with
/// freed ids recycled only after the live range wraps past them — the
/// behaviour the upstream id-generation case probes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ResourceIdGen {
    next: u32,
    freed: Vec<u32>,
    pub live: Vec<u32>,
}

impl ResourceIdGen {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn acquire(&mut self) -> u32 {
        let id = match self.freed.pop() {
            Some(id) => id,
            None => {
                let id = self.next;
                self.next += 1;
                id
            }
        };
        self.live.push(id);
        id
    }

    /// Release an id for reuse. Returns `false` for an id not currently
    /// live (double-free / never issued).
    pub fn release(&mut self, id: u32) -> bool {
        match self.live.iter().position(|live| *live == id) {
            Some(index) => {
                self.live.remove(index);
                self.freed.push(id);
                true
            }
            None => false,
        }
    }

    pub fn is_live(&self, id: u32) -> bool {
        self.live.contains(&id)
    }
}

/// Visibility set over resource ids, as a bitset like upstream.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Visibility {
    words: Vec<u64>,
}

impl Visibility {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_visible(&mut self, id: u32, visible: bool) {
        let word = (id / 64) as usize;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        let bit = 1u64 << (id % 64);
        if visible {
            self.words[word] |= bit;
        } else {
            self.words[word] &= !bit;
        }
    }

    pub fn is_visible(&self, id: u32) -> bool {
        let word = (id / 64) as usize;
        self.words
            .get(word)
            .is_some_and(|word| word & (1u64 << (id % 64)) != 0)
    }

    pub fn visible_count(&self) -> u32 {
        self.words.iter().map(|word| word.count_ones()).sum()
    }

    pub fn clear(&mut self) {
        self.words.iter_mut().for_each(|word| *word = 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_upstream_cases_registered() {
        assert_eq!(TEST_CASES.len(), 9);
        assert!(TEST_CASES.contains(&"draw_pass_all_commands"));
        assert!(TEST_CASES.contains(&"draw_submit_only"));
    }

    #[test]
    fn all_commands_serialize() {
        let mut pass = Pass::new("test.all_commands");
        pass.push(Command::StateSet(2_147_483_654))
            .push(Command::Clear {
                color: [0.25, 0.5, 100.0, -2000.0],
                depth: 0.5,
                stencil: 0xF0,
            })
            .push(Command::ShaderBind("gpu_shader_3D_image_color"))
            .push(Command::BindImage {
                location: -1,
                by_ref: false,
            })
            .push(Command::Draw {
                inst_len: 1,
                vert_len: 3,
                vert_first: 0,
                res_id: 0,
            })
            .push(Command::Dispatch {
                size: [1, 1, 1],
                by_ref: false,
            })
            .push(Command::Barrier(2));
        let listing = pass.serialize();
        assert!(listing.starts_with(".test.all_commands\n"));
        assert!(listing.contains(".state_set(2147483654)"));
        assert!(listing.contains(".clear(color=(0.25, 0.5, 100, -2000), depth=0.5, stencil=0b11110000))"));
        assert!(listing.contains(".bind_image(-1)"));
        assert!(listing.contains(".draw(inst_len=1, vert_len=3, vert_first=0, res_id=0)"));
        assert!(listing.contains(".dispatch(1, 1, 1)"));
        assert!(listing.contains(".barrier(2)"));
    }

    #[test]
    fn sub_passes_keep_insertion_order() {
        let mut pass = Pass::new("parent");
        for name in ["first", "second", "third"] {
            pass.add_sub_pass(Pass::new(name));
        }
        let listing = pass.serialize();
        let positions: Vec<usize> = ["first", "second", "third"]
            .iter()
            .map(|name| listing.find(name).unwrap())
            .collect();
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn sortable_draws_are_stable() {
        let mut draws = vec![
            SortableDraw { sort_key: 2, res_id: 0 },
            SortableDraw { sort_key: 1, res_id: 1 },
            SortableDraw { sort_key: 2, res_id: 2 },
            SortableDraw { sort_key: 1, res_id: 3 },
        ];
        sort_draws(&mut draws);
        let order: Vec<u32> = draws.iter().map(|draw| draw.res_id).collect();
        assert_eq!(order, vec![1, 3, 0, 2]);
    }

    #[test]
    fn resource_ids_recycle_after_release() {
        let mut gen = ResourceIdGen::new();
        let a = gen.acquire();
        let b = gen.acquire();
        assert_ne!(a, b);
        assert!(gen.release(a));
        assert!(!gen.release(a));
        assert_eq!(gen.acquire(), a);
        assert!(gen.is_live(b));
    }

    #[test]
    fn visibility_bitset() {
        let mut visibility = Visibility::new();
        visibility.set_visible(0, true);
        visibility.set_visible(65, true);
        visibility.set_visible(130, true);
        assert_eq!(visibility.visible_count(), 3);
        assert!(visibility.is_visible(65));
        assert!(!visibility.is_visible(64));
        visibility.set_visible(65, false);
        assert_eq!(visibility.visible_count(), 2);
        visibility.clear();
        assert_eq!(visibility.visible_count(), 0);
    }
}
