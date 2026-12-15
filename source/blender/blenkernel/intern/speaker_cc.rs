//! Speaker data-block: defaults, ID type registration data, ID walking,
//! blend-write record, and creation in a Main-like list.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/speaker.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: Main/libblock allocation and blend file writing are local stand-ins (name uniquification and a field record)";

/// `eSpeaker_Flag` (DNA_speaker_types.h).
pub const SPK_DS_EXPAND: i16 = 1 << 0;
pub const SPK_MUTED: i16 = 1 << 1;

/// ID codes: MAKE_ID2(c,d) = (d<<8)|c (DNA_ID_enums.h).
pub const ID_SPK: i32 = (b'K' as i32) << 8 | (b'S' as i32);
pub const ID_SO: i32 = (b'O' as i32) << 8 | (b'S' as i32);
pub const FILTER_ID_SPK: u64 = 1 << 21;
pub const FILTER_ID_SO: u64 = 1 << 22;
pub const IDTYPE_FLAGS_APPEND_IS_REUSABLE: i32 = 1 << 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Speaker {
    pub name: String,
    /// Referenced sound data-block name/id, if any.
    pub sound: Option<String>,
    pub volume_max: f32,
    pub volume_min: f32,
    pub distance_max: f32,
    pub distance_reference: f32,
    pub attenuation: f32,
    pub cone_angle_outer: f32,
    pub cone_angle_inner: f32,
    pub cone_volume_outer: f32,
    pub volume: f32,
    pub pitch: f32,
    pub flag: i16,
}

impl Default for Speaker {
    fn default() -> Self {
        // DNA defaults for everything after the ID header.
        Self {
            name: String::new(), sound: None,
            volume_max: 1.0, volume_min: 0.0, distance_max: f32::MAX,
            distance_reference: 1.0, attenuation: 1.0,
            cone_angle_outer: 360.0, cone_angle_inner: 360.0,
            cone_volume_outer: 1.0, volume: 1.0, pitch: 1.0, flag: 0,
        }
    }
}

impl Speaker {
    pub fn is_muted(&self) -> bool { self.flag & SPK_MUTED != 0 }
}

/// `speaker_init_data`: reset everything after the ID to DNA defaults,
/// keeping the name.
pub fn speaker_init_data(speaker: &mut Speaker) {
    let name = std::mem::take(&mut speaker.name);
    *speaker = Speaker { name, ..Speaker::default() };
}

/// `speaker_foreach_id`: visit the referenced sound as a user of it.
pub fn speaker_foreach_id<F: FnMut(&str)>(speaker: &Speaker, mut visit: F) {
    if let Some(sound) = &speaker.sound {
        visit(sound);
    }
}

/// Record produced by `speaker_blend_write` (struct + ID header).
#[derive(Clone, Debug, PartialEq)]
pub struct SpeakerBlendRecord {
    pub name: String,
    pub sound: Option<String>,
    pub values: [f32; 10],
    pub flag: i16,
}

pub fn speaker_blend_write(speaker: &Speaker) -> SpeakerBlendRecord {
    SpeakerBlendRecord {
        name: speaker.name.clone(),
        sound: speaker.sound.clone(),
        values: [speaker.volume_max, speaker.volume_min, speaker.distance_max,
                 speaker.distance_reference, speaker.attenuation,
                 speaker.cone_angle_outer, speaker.cone_angle_inner,
                 speaker.cone_volume_outer, speaker.volume, speaker.pitch],
        flag: speaker.flag,
    }
}

pub struct IdTypeInfo {
    pub id_code: i32,
    pub id_filter: u64,
    pub dependencies_id_types: u64,
    pub name: &'static str,
    pub name_plural: &'static str,
    pub flags: i32,
    pub has_init_data: bool,
    pub has_foreach_id: bool,
    pub has_blend_write: bool,
}

pub const ID_TYPE_ID_SPK: IdTypeInfo = IdTypeInfo {
    id_code: ID_SPK,
    id_filter: FILTER_ID_SPK,
    dependencies_id_types: FILTER_ID_SO,
    name: "Speaker",
    name_plural: "speakers",
    flags: IDTYPE_FLAGS_APPEND_IS_REUSABLE,
    has_init_data: true,
    has_foreach_id: true,
    has_blend_write: true,
};

/// Minimal Main stand-in holding speakers.
#[derive(Default)]
pub struct Main {
    pub speakers: Vec<Speaker>,
}

/// `BKE_speaker_add`: allocate a speaker with a uniquified name
/// (`Name`, `Name.001`, ...) and DNA defaults; returns its index.
pub fn speaker_add(main: &mut Main, name: &str) -> usize {
    let mut candidate = name.to_string();
    let mut suffix = 1;
    while main.speakers.iter().any(|s| s.name == candidate) {
        candidate = format!("{name}.{suffix:03}");
        suffix += 1;
    }
    main.speakers.push(Speaker { name: candidate, ..Speaker::default() });
    main.speakers.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_init_data() {
        let mut spk = Speaker { name: "Spk".into(), volume: 0.5, flag: SPK_MUTED,
                                sound: Some("snd".into()), ..Speaker::default() };
        assert!(spk.is_muted());
        speaker_init_data(&mut spk);
        assert_eq!(spk.name, "Spk");
        assert_eq!(spk.volume, 1.0);
        assert_eq!(spk.cone_angle_outer, 360.0);
        assert_eq!(spk.distance_max, f32::MAX);
        assert!(spk.sound.is_none());
    }
    #[test]
    fn foreach_and_blend_record_and_add() {
        let mut main = Main::default();
        let a = speaker_add(&mut main, "Speaker");
        let b = speaker_add(&mut main, "Speaker");
        assert_eq!(main.speakers[a].name, "Speaker");
        assert_eq!(main.speakers[b].name, "Speaker.001");
        main.speakers[a].sound = Some("tone".into());
        let mut seen = Vec::new();
        speaker_foreach_id(&main.speakers[a], |s| seen.push(s.to_string()));
        assert_eq!(seen, ["tone"]);
        let rec = speaker_blend_write(&main.speakers[a]);
        assert_eq!(rec.values[8], 1.0); // volume
        assert_eq!(ID_TYPE_ID_SPK.dependencies_id_types, FILTER_ID_SO);
    }
}
