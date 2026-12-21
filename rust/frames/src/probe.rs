//! What a video is, as ffprobe tells it: its picture's size as shown (a DVD's pixels are not square), its rate, its length, its codec.
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::spacing::Rate;

/// Where ffmpeg and ffprobe are: a folder, or none for the PATH's.
#[derive(Clone, Debug, Default)]
pub struct Tools {
    pub folder: Option<PathBuf>,
}

impl Tools {
    pub fn command(&self, name: &str) -> Command {
        let exe = self.folder.as_ref().map_or_else(|| PathBuf::from(name), |f| f.join(name));
        let mut c = Command::new(exe);
        hidden(&mut c);
        c
    }
}

/// (No console window flashing up for each ffmpeg the program starts.)
#[cfg(windows)]
fn hidden(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}
#[cfg(not(windows))]
fn hidden(_: &mut Command) {}

#[derive(Clone, Debug, PartialEq)]
pub struct Video {
    pub path: PathBuf,
    /// Its picture as shown, pixels.
    pub size: [u32; 2],
    pub rate: Rate,
    /// Seconds.
    pub duration: f64,
    pub codec: String,
    /// Its picture's first frame after the file's start (a stream that begins after its sound), s: ffmpeg's seeks count from the file's start.
    pub offset: f64,
}

impl Video {
    pub fn name(&self) -> String {
        self.path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    }
    pub fn frames(&self) -> u64 {
        self.rate.frames_in(self.duration)
    }
}

pub fn probe(tools: &Tools, path: &Path) -> Result<Video, String> {
    let out = tools
        .command("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries"])
        .arg("stream=codec_name,width,height,sample_aspect_ratio,r_frame_rate,avg_frame_rate,start_time,duration:format=duration,start_time")
        .args(["-of", "json"])
        .arg(path)
        .output()
        .map_err(|e| format!("ffprobe didn't start ({e}): is ffmpeg installed, or given with --ffmpeg=<its folder>?"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    read(path, &String::from_utf8_lossy(&out.stdout))
}

/// ffprobe's answer read.
pub fn read(path: &Path, json: &str) -> Result<Video, String> {
    let j: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let s = j["streams"].get(0).ok_or("no picture in this file")?;
    let number = |v: &serde_json::Value| v.as_str().and_then(|t| t.parse::<f64>().ok());
    let w = s["width"].as_u64().ok_or("no width")? as u32;
    let h = s["height"].as_u64().ok_or("no height")? as u32;
    let rate = fraction(s["r_frame_rate"].as_str()).filter(|r| r.num > 0).or_else(|| fraction(s["avg_frame_rate"].as_str())).ok_or("no frame rate")?;
    let aspect = fraction(s["sample_aspect_ratio"].as_str()).filter(|r| r.num > 0).map_or(1.0, |r| r.per_second());
    let shown = ((f64::from(w) * aspect / 2.0).round() * 2.0) as u32;
    let duration = number(&j["format"]["duration"]).or_else(|| number(&s["duration"])).ok_or("no length")?;
    let offset = (number(&s["start_time"]).unwrap_or(0.0) - number(&j["format"]["start_time"]).unwrap_or(0.0)).max(0.0);
    let codec = s["codec_name"].as_str().unwrap_or("?").to_string();
    Ok(Video { path: path.to_path_buf(), size: [shown.max(2), h.max(2)], rate, duration, codec, offset })
}

/// "24000/1001", or a plain number.
pub fn fraction(text: Option<&str>) -> Option<Rate> {
    let t = text?;
    match t.split_once(['/', ':']) {
        Some((a, b)) => Some(Rate { num: a.trim().parse().ok()?, den: b.trim().parse().ok()? }),
        None => Some(Rate { num: t.trim().parse::<f64>().ok().map(|r| (r * 1000.0).round() as u32)?, den: 1000 }),
    }
}
