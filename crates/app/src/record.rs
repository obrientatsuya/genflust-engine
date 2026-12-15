//! `engine record` (ENG-08-08): captura frames/timing controlados do projeto
//! e exporta GIF (nativo) ou MP4 (ffmpeg opcional). Valida opções antes de
//! alocar/simular, respeita limites e limpa temporários no cancelamento.
use std::path::Path;

use api::EngineError;
use gfx::Palette;

use crate::Project;
use crate::record_gif::encode_gif;
use crate::record_mp4::encode_mp4;

pub const MAX_FRAMES: u64 = 3600;
pub const MAX_PIXELS: u64 = 64_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordFormat {
    Gif,
    Mp4,
}

#[derive(Debug, Clone)]
pub struct RecordOptions {
    pub frames: u64,
    pub fps: u32,
    pub scale: u32,
    pub overlay: bool,
    pub select: Option<u64>,
}

impl RecordOptions {
    pub fn validate(&self, out: &Path) -> Result<RecordFormat, EngineError> {
        self.validate_with(out, 320, 180)
    }

    pub fn validate_with(
        &self,
        out: &Path,
        fb_width: u32,
        fb_height: u32,
    ) -> Result<RecordFormat, EngineError> {
        if self.frames == 0 || self.frames > MAX_FRAMES {
            return Err(record_err(format!(
                "frames={} outside 1..={MAX_FRAMES}",
                self.frames
            )));
        }
        if !(1..=60).contains(&self.fps) {
            return Err(record_err(format!("fps={} outside 1..=60", self.fps)));
        }
        if !(1..=8).contains(&self.scale) {
            return Err(record_err(format!("scale={} outside 1..=8", self.scale)));
        }
        if self.select.is_some() && !self.overlay {
            return Err(record_err("--select requires --overlay"));
        }
        let format = match out.extension().and_then(|e| e.to_str()) {
            Some("gif") => RecordFormat::Gif,
            Some("mp4") => RecordFormat::Mp4,
            _ => {
                return Err(record_err("output extension must be .gif or .mp4"));
            }
        };
        let output_frames = output_frame_count(self.frames, self.fps);
        let w = u64::from(fb_width) * u64::from(self.scale);
        let h = u64::from(fb_height) * u64::from(self.scale);
        let total = w * h * output_frames as u64;
        if total > MAX_PIXELS {
            return Err(record_err(format!(
                "recording exceeds memory limit: {total} pixels > {MAX_PIXELS}; reduce frames/fps/scale"
            )));
        }
        Ok(format)
    }
}

pub fn output_frame_count(frames: u64, fps: u32) -> usize {
    (((u128::from(frames) * u128::from(fps)).div_ceil(60)) as usize).max(1)
}

pub fn gif_delay_cs(fps: u32) -> u16 {
    ((100 + fps / 2) / fps).max(1) as u16
}

pub struct RecordedClip {
    pub width: usize,
    pub height: usize,
    pub fps: u32,
    pub frames: Vec<Vec<u8>>,
    pub palette: Palette,
    pub ticks: Vec<u64>,
}

#[allow(clippy::too_many_arguments)]
pub fn run(
    root: &Path,
    seed: u64,
    frames: u64,
    frames_set: bool,
    fps: u32,
    scale: u32,
    overlay: bool,
    select: Option<u64>,
    out: &Path,
) -> Result<i32, EngineError> {
    let frames = if frames_set { frames } else { 60 };
    let options = RecordOptions {
        frames,
        fps,
        scale,
        overlay,
        select,
    };
    run_options(root, seed, &options, out, &|| false)
}

pub fn run_options(
    root: &Path,
    seed: u64,
    options: &RecordOptions,
    out: &Path,
    cancel: &dyn Fn() -> bool,
) -> Result<i32, EngineError> {
    let (fb_w, fb_h) = cli::EngineConfig::load(root)
        .map(|c| c.resolution())
        .unwrap_or((320, 180));
    let format = options.validate_with(out, fb_w, fb_h)?;
    let clip = capture(root, seed, options, cancel)?;
    match format {
        RecordFormat::Gif => {
            let delay = gif_delay_cs(options.fps);
            let bytes = encode_gif(clip.width, clip.height, &clip.frames, &clip.palette, delay)?;
            write_atomic(out, &bytes)?;
        }
        RecordFormat::Mp4 => {
            encode_mp4(
                out,
                clip.width,
                clip.height,
                clip.fps,
                &clip.frames,
                &clip.palette,
            )?;
        }
    }
    Ok(0)
}

pub fn capture(
    root: &Path,
    seed: u64,
    options: &RecordOptions,
    cancel: &dyn Fn() -> bool,
) -> Result<RecordedClip, EngineError> {
    if cancel() {
        return Err(cancelled());
    }
    let mut project = Project::build(root, seed)?;
    if options.overlay {
        project.set_overlay(options.select);
    }
    let palette = project.palette().clone();
    let output_frames = output_frame_count(options.frames, options.fps);
    let sample_ticks: Vec<u64> = (0..output_frames)
        .map(|i| ((i as u64 * 60) / u64::from(options.fps)).min(options.frames - 1))
        .collect();
    let mut frames = Vec::with_capacity(output_frames);
    let mut ticks = Vec::with_capacity(output_frames);
    let mut next_sample = 0usize;
    for tick in 0..options.frames {
        if cancel() {
            return Err(cancelled());
        }
        project.run_frames(1)?;
        while next_sample < sample_ticks.len() && sample_ticks[next_sample] == tick {
            let fb = project.framebuffer();
            frames.push(scale_framebuffer(fb, options.scale));
            ticks.push(tick);
            next_sample += 1;
        }
    }
    while next_sample < sample_ticks.len() {
        let fb = project.framebuffer();
        frames.push(scale_framebuffer(fb, options.scale));
        ticks.push(options.frames - 1);
        next_sample += 1;
    }
    if cancel() {
        return Err(cancelled());
    }
    let (clip_w, clip_h) = {
        let fb = project.framebuffer();
        (
            fb.width * options.scale.max(1) as usize,
            fb.height * options.scale.max(1) as usize,
        )
    };
    Ok(RecordedClip {
        width: clip_w,
        height: clip_h,
        fps: options.fps,
        frames,
        palette,
        ticks,
    })
}

fn scale_framebuffer(fb: &gfx::Framebuffer, scale: u32) -> Vec<u8> {
    let scale = scale.max(1) as usize;
    let w = fb.width;
    let h = fb.height;
    let ow = w * scale;
    let mut out = vec![0u8; ow * h * scale];
    for y in 0..h {
        for x in 0..w {
            let color = fb.pixels()[y * w + x];
            for dy in 0..scale {
                let row = (y * scale + dy) * ow;
                for dx in 0..scale {
                    out[row + x * scale + dx] = color;
                }
            }
        }
    }
    out
}

pub(crate) fn write_atomic(out: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| record_err(format!("could not create {}: {e}", parent.display())))?;
    }
    let name = out.file_name().and_then(|n| n.to_str()).unwrap_or("record");
    let temp = out.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&temp, bytes)
        .map_err(|e| record_err(format!("could not write {}: {e}", temp.display())))?;
    if let Err(e) = std::fs::rename(&temp, out) {
        let _ = std::fs::remove_file(&temp);
        return Err(record_err(format!(
            "could not publish {}: {e}",
            out.display()
        )));
    }
    Ok(())
}

pub fn record_err(msg: impl Into<String>) -> EngineError {
    EngineError::new(
        "E162",
        format!("invalid recording: {}", msg.into()),
        "use engine record --frames 1..3600 --fps 1..60 --scale 1..8 --out out/clip.gif|.mp4",
    )
}

fn cancelled() -> EngineError {
    EngineError::new(
        "E164",
        "recording cancelled by user",
        "run engine record again; no partial artifact was published",
    )
}
