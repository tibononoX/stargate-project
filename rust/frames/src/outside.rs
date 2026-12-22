//! What the program asks of the computer around it: the chosen frames saved as PNG at the video's full size (by ffmpeg, from the video
//! itself), a video or a folder picked (Windows' own dialogs, by PowerShell), times copied (its clipboard). Each in a thread of its own; its
//! answer comes back as a message.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::names::frame_name;
use crate::page::VIDEOS;
use crate::probe::{Tools, Video};
use crate::{Msg, Sent};

/// Saves frames into a folder (made if it isn't there), one after the other, named short (`names::frame_name`, with the tags picked).
pub fn save(tools: &Tools, video: &Video, frames: Vec<u64>, folder: PathBuf, tags: Vec<String>, sent: &Sent) {
    let (tools, video, sent) = (tools.clone(), video.clone(), sent.clone());
    std::thread::spawn(move || {
        if let Err(e) = std::fs::create_dir_all(&folder) {
            return sent(Msg::Saved(Err(format!("Not saved: {e}"))));
        }
        let mut done = 0;
        for f in &frames {
            let out = folder.join(frame_name(&video.name(), &video.path.to_string_lossy(), video.rate.time_of(*f), &tags));
            let made = tools.command("ffmpeg").args(png_arguments(&video, *f, &out)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
            if made.is_ok_and(|s| s.success()) {
                done += 1;
            }
        }
        sent(Msg::Saved(if done == frames.len() { Ok(format!("Saved {done} in {}", folder.display())) } else { Err(format!("Saved {done} of {}", frames.len())) }));
    });
}

/// ffmpeg's arguments for one frame as a PNG, at the size it is shown.
pub fn png_arguments(video: &Video, frame: u64, out: &Path) -> Vec<String> {
    let [w, h] = video.size;
    let mut a: Vec<String> = ["-v", "error", "-nostdin", "-y", "-ss"].map(String::from).to_vec();
    a.push(format!("{:.6}", video.offset + video.rate.seek_to(frame)));
    a.extend(["-i".to_string(), video.path.to_string_lossy().into_owned()]);
    a.extend(["-map", "0:v:0", "-frames:v", "1", "-vf"].map(String::from));
    a.push(format!("scale={w}:{h}"));
    a.push(out.to_string_lossy().into_owned());
    a
}

/// The folder frames go to at first: beside the video, named after it.
pub fn first_folder(video: &Video) -> PathBuf {
    let stem = video.path.file_stem().map_or_else(|| "video".into(), |s| s.to_string_lossy().into_owned());
    video.path.with_file_name(format!("{stem} frames"))
}

/// Windows' dialog to open a video, then `Msg::Opened`.
pub fn pick_video(sent: &Sent) {
    let kinds = VIDEOS.map(|v| format!("*.{v}")).join(";");
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Filter = 'Videos|{kinds}|All files|*.*'; if ($d.ShowDialog() -eq 'OK') {{ $d.FileName }}"
    );
    asked(script, sent, Msg::Opened);
}

/// Windows' dialog to pick the folder frames are saved in, then `Msg::Folder`.
pub fn pick_folder(sent: &Sent) {
    let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
                  $d.Description = 'Where the chosen frames are saved'; if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }";
    asked(script.into(), sent, Msg::Folder);
}

/// Windows' dialog to pick the folder the show's resources are kept in, then `Msg::Resources`.
pub fn pick_resources(sent: &Sent) {
    let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
                  $d.Description = 'Where the show resources are kept (the pictures, their tags)'; if ($d.ShowDialog() -eq 'OK') { $d.SelectedPath }";
    asked(script.into(), sent, Msg::Resources);
}

fn asked(script: String, sent: &Sent, then: fn(Option<PathBuf>) -> Msg) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let out = powershell().args(["-STA", "-Command", &format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {script}")]).stdin(Stdio::null()).output();
        let path = out.ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|p| !p.is_empty()).map(PathBuf::from);
        sent(then(path));
    });
}

/// Text put on the clipboard.
pub fn copy(text: String, sent: &Sent) {
    let sent = sent.clone();
    std::thread::spawn(move || {
        let done = powershell()
            .args(["-Command", "[Console]::InputEncoding = [Text.Encoding]::UTF8; Set-Clipboard -Value ([Console]::In.ReadToEnd())"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .and_then(|mut c| {
                if let Some(mut i) = c.stdin.take() {
                    i.write_all(text.as_bytes())?;
                }
                c.wait()
            });
        sent(Msg::Copied(done.is_ok_and(|s| s.success())));
    });
}

pub(crate) fn powershell() -> Command {
    let mut c = Tools::default().command("powershell");
    c.arg("-NoProfile");
    c
}
