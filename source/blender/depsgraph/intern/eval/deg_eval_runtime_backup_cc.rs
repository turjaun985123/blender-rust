//! Rust port of upstream Blender `source/blender/depsgraph/intern/eval/deg_eval_runtime_backup.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/eval/deg_eval_runtime_backup.cc";
pub const ORIGINAL_LINES: usize = 96;
pub const STATUS: &str = "written-partial: per-type sub-backups modelled as handle fields; animation backup disabled upstream";

pub type RuntimeHandle = u64;

/// ID plus the runtime fields of whichever type it is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdBlock {
    pub code: &'static str,
    pub name: String,
    pub py_instance: Option<RuntimeHandle>,
    // Object
    pub base_flag: i32,
    pub modifier_runtimes: Vec<Option<RuntimeHandle>>,
    // Scene
    pub audio_listener: Option<RuntimeHandle>,
    pub rigidbody_last_time: Option<f32>,
    // Sound
    pub sound_cache: Option<RuntimeHandle>,
    pub sound_playback: Option<RuntimeHandle>,
    pub sound_waveform: Option<Vec<f32>>,
    // Movie clip
    pub clip_anim: Option<RuntimeHandle>,
    pub clip_cache: Option<RuntimeHandle>,
    // Volume
    pub volume_grids: Option<RuntimeHandle>,
    pub volume_filepath: String,
}
impl IdBlock {
    pub fn is_expanded(&self) -> bool { !self.name.is_empty() }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuntimeBackup {
    pub have_backup: bool,
    pub py_instance: Option<RuntimeHandle>,
    pub animation_need_value_backup: bool,
    pub object_base_flag: i32,
    pub object_modifier_runtimes: Vec<Option<RuntimeHandle>>,
    pub scene_audio_listener: Option<RuntimeHandle>,
    pub scene_rigidbody_last_time: f32,
    pub sound_cache: Option<RuntimeHandle>,
    pub sound_playback: Option<RuntimeHandle>,
    pub sound_waveform: Option<Vec<f32>>,
    pub clip_anim: Option<RuntimeHandle>,
    pub clip_cache: Option<RuntimeHandle>,
    pub volume_grids: Option<RuntimeHandle>,
    pub volume_filepath: String,
}
impl RuntimeBackup {
    pub fn new(graph_is_active: bool) -> Self {
        Self {
            have_backup: false,
            animation_need_value_backup: !graph_is_active,
            scene_rigidbody_last_time: -1.0,
            ..Self::default()
        }
    }

    /// Back up runtime data, clearing the ID's fields so freeing the
    /// evaluated copy does not touch them. No-op for unexpanded IDs.
    pub fn init_from_id(&mut self, id: &mut IdBlock) {
        if !id.is_expanded() {
            return;
        }
        self.have_backup = true;
        self.py_instance = id.py_instance.take();
        // Animation backup is disabled upstream (early return).
        match id.code {
            "ID_OB" => {
                self.object_base_flag = id.base_flag;
                self.object_modifier_runtimes =
                    id.modifier_runtimes.iter_mut().map(|r| r.take()).collect();
            }
            "ID_SCE" => {
                if let Some(last_time) = id.rigidbody_last_time {
                    self.scene_rigidbody_last_time = last_time;
                }
                self.scene_audio_listener = id.audio_listener.take();
            }
            "ID_SO" => {
                self.sound_cache = id.sound_cache.take();
                self.sound_playback = id.sound_playback.take();
                self.sound_waveform = id.sound_waveform.take();
            }
            "ID_MC" => {
                self.clip_anim = id.clip_anim.take();
                self.clip_cache = id.clip_cache.take();
            }
            "ID_VO" => {
                self.volume_filepath = id.volume_filepath.clone();
                self.volume_grids = id.volume_grids.take();
            }
            _ => {}
        }
    }

    pub fn restore_to_id(&mut self, id: &mut IdBlock) {
        if !self.have_backup {
            return;
        }
        id.py_instance = self.py_instance;
        match id.code {
            "ID_OB" => {
                id.base_flag = self.object_base_flag;
                for (slot, runtime) in id.modifier_runtimes.iter_mut()
                    .zip(self.object_modifier_runtimes.iter())
                {
                    *slot = *runtime;
                }
            }
            "ID_SCE" => {
                id.audio_listener = self.scene_audio_listener;
                if id.rigidbody_last_time.is_some() {
                    id.rigidbody_last_time = Some(self.scene_rigidbody_last_time);
                }
            }
            "ID_SO" => {
                id.sound_cache = self.sound_cache;
                id.sound_playback = self.sound_playback;
                id.sound_waveform = self.sound_waveform.take();
            }
            "ID_MC" => {
                id.clip_anim = self.clip_anim;
                id.clip_cache = self.clip_cache;
            }
            "ID_VO" => {
                if self.volume_grids.is_some() {
                    id.volume_grids = self.volume_grids.take();
                    id.volume_filepath = self.volume_filepath.clone();
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unexpanded_id_has_no_backup() {
        let mut id = IdBlock { code: "ID_OB", name: String::new(), ..IdBlock::default() };
        let mut backup = RuntimeBackup::new(true);
        backup.init_from_id(&mut id);
        assert!(!backup.have_backup);
        backup.restore_to_id(&mut id);
    }
    #[test]
    fn object_round_trip() {
        let mut id = IdBlock {
            code: "ID_OB",
            name: "Cube".into(),
            py_instance: Some(1),
            base_flag: 3,
            modifier_runtimes: vec![Some(10), None],
            ..IdBlock::default()
        };
        let mut backup = RuntimeBackup::new(true);
        backup.init_from_id(&mut id);
        assert!(backup.have_backup);
        assert_eq!(id.py_instance, None);
        assert_eq!(id.modifier_runtimes, vec![None, None]);
        backup.restore_to_id(&mut id);
        assert_eq!(id.py_instance, Some(1));
        assert_eq!(id.base_flag, 3);
        assert_eq!(id.modifier_runtimes, vec![Some(10), None]);
    }
    #[test]
    fn scene_and_volume_dispatch() {
        let mut scene = IdBlock {
            code: "ID_SCE",
            name: "Scene".into(),
            audio_listener: Some(5),
            rigidbody_last_time: Some(2.0),
            ..IdBlock::default()
        };
        let mut backup = RuntimeBackup::new(true);
        backup.init_from_id(&mut scene);
        assert_eq!(scene.audio_listener, None);
        backup.restore_to_id(&mut scene);
        assert_eq!(scene.audio_listener, Some(5));
        assert_eq!(scene.rigidbody_last_time, Some(2.0));
    }
}
