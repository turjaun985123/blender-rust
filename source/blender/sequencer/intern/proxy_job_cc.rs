// Rust port of upstream Blender file `source/blender/sequencer/intern/proxy_job.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/proxy_job.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written-partial: WM job threading modelled as sequential queue processing with progress remapping";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}


#[derive(Clone, Debug, Default)]
pub struct ProxyJobContext {
    pub strip_name: String,
    pub strip_type: u32,
    pub finished: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ProxyJob {
    pub scene_name: String,
    pub queue: Vec<ProxyJobContext>,
    pub stop: bool,
    pub progress: f32,
    pub do_update: bool,
}

pub fn proxy_freejob(job: &mut ProxyJob) {
    job.queue.clear();
}

/// Worker body: process each queued context, remapping per-context
/// progress to total progress. `process` returns false to request stop.
pub fn proxy_startjob(
    job: &mut ProxyJob,
    process: &mut dyn FnMut(&ProxyJobContext, &mut dyn FnMut(f32)) -> bool,
) {
    let total = job.queue.len();
    for i in 0..total {
        let context = job.queue[i].clone();
        let mut progress = job.progress;
        let keep_going = process(&context, &mut |new_progress| {
            progress = (i as f32 + new_progress) / total as f32;
        });
        job.progress = progress;
        job.do_update = true;
        if !keep_going {
            job.stop = true;
            break;
        }
    }
}

/// Main-thread finish: finish every context, clear queue, notify.
pub fn proxy_endjob(job: &mut ProxyJob) -> &'static str {
    for context in &mut job.queue {
        context.finished = true;
    }
    job.queue.clear();
    "NC_SCENE|ND_SEQUENCER"
}

#[derive(Clone, Debug, Default)]
pub struct WmJob {
    pub title: String,
    pub job_type: String,
    pub timer_seconds: f32,
    pub has_progress: bool,
    pub customdata: Option<ProxyJob>,
}

/// Get or create the proxy job attached to a WM job.
pub fn ed_seq_proxy_job_get<'a>(
    wm_job: &'a mut WmJob, scene_name: &str,
) -> &'a mut ProxyJob {
    if wm_job.customdata.is_none() {
        wm_job.customdata = Some(ProxyJob {
            scene_name: scene_name.to_owned(),
            ..Default::default()
        });
        wm_job.timer_seconds = 0.1;
    }
    wm_job.customdata.as_mut().unwrap()
}

pub fn ed_seq_proxy_wm_job_get(scene_name: &str) -> WmJob {
    let _ = scene_name;
    WmJob {
        title: "Building proxies...".into(),
        job_type: "WM_JOB_TYPE_SEQ_BUILD_PROXY".into(),
        timer_seconds: 0.0,
        has_progress: true,
        customdata: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_remapped_across_queue() {
        let mut job = ProxyJob {
            queue: vec![ProxyJobContext::default(), ProxyJobContext::default()],
            ..Default::default()
        };
        proxy_startjob(&mut job, &mut |_, report| {
            report(1.0);
            true
        });
        assert_eq!(job.progress, 1.0);
        assert!(!job.stop);
        assert_eq!(proxy_endjob(&mut job), "NC_SCENE|ND_SEQUENCER");
        assert!(job.queue.is_empty());
    }
    #[test]
    fn stop_breaks_queue() {
        let mut job = ProxyJob {
            queue: vec![ProxyJobContext::default(), ProxyJobContext::default()],
            ..Default::default()
        };
        let mut calls = 0;
        proxy_startjob(&mut job, &mut |_, _| {
            calls += 1;
            false
        });
        assert_eq!(calls, 1);
        assert!(job.stop);
    }
    #[test]
    fn wm_job_creation() {
        let mut wm_job = ed_seq_proxy_wm_job_get("Scene");
        assert_eq!(wm_job.title, "Building proxies...");
        assert!(wm_job.has_progress);
        let job = ed_seq_proxy_job_get(&mut wm_job, "Scene");
        assert_eq!(job.scene_name, "Scene");
        assert_eq!(wm_job.timer_seconds, 0.1);
    }
}
