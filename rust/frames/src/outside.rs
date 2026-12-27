//! What the program asks of the computer around it: the chosen frames saved as PNG at the video's full size (by ffmpeg, from the video
//! itself), a video or a folder picked (Windows' own dialogs, by PowerShell), times copied (its clipboard). Each in a thread of its own; its
//! answer comes back as a message.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::decode::WORKERS;
use crate::names::frame_name;
use crate::page::{VIDEOS, is_video};
use crate::probe::{Tools, Video};
use crate::{Msg, Sent};

/// The frames as PNG files in `folder`, named short (`names::frame_name`), the job `job` told of each made (`Msg::Step`). Then
/// `Msg::Saved`.
pub fn save(tools: &Tools, video: &Video, frames: Vec<u64>, folder: PathBuf, tags: Vec<String>, job: u32, sent: &Sent) {
    let (tools, video, sent) = (tools.clone(), video.clone(), sent.clone());
    std::thread::spawn(move || {
        let n = frames.len();
        let done = std::fs::create_dir_all(&folder).map_err(|e| format!("Not saved: {e}")).map(|()| {
            let files: Vec<(u64, PathBuf)> =
                frames.iter().map(|f| (*f, folder.join(frame_name(&video.name(), &video.path.to_string_lossy(), video.rate.time_of(*f), &tags)))).collect();
            pngs(&tools, &video, &files, &|i| sent(Msg::Step(job, i, n))).iter().filter(|m| **m).count()
        });
        sent(Msg::Step(job, n, n));
        sent(Msg::Saved(match done {
            Ok(d) if d == n => Ok(format!("Saved {d} in {}", folder.display())),
            Ok(d) => Err(format!("Saved {d} of {n}")),
            Err(e) => Err(e),
        }));
    });
}

/// Frames made by ffmpeg as PNG files, each `(frame, file)`, `WORKERS` at once (the background held meanwhile, they go fast): whether
/// each was made, in their order; `step` told how many are done as each one is.
pub fn pngs(tools: &Tools, video: &Video, files: &[(u64, PathBuf)], step: &(dyn Fn(usize) + Sync)) -> Vec<bool> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let made: Vec<AtomicBool> = files.iter().map(|_| AtomicBool::new(false)).collect();
    std::thread::scope(|s| {
        for _ in 0..WORKERS.min(files.len()) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((f, out)) = files.get(i) else { break };
                    let ok = tools.command("ffmpeg").args(png_arguments(video, *f, out)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
                    made[i].store(ok.is_ok_and(|s| s.success()), Ordering::Relaxed);
                    step(done.fetch_add(1, Ordering::Relaxed) + 1);
                }
            });
        }
    });
    made.iter().map(|m| m.load(Ordering::Relaxed)).collect()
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

/// The videos in a video's folder, by name, itself among them, in a thread; then `Msg::Beside`.
pub fn beside(video: &Path, sent: &Sent) {
    let (video, sent) = (video.to_path_buf(), sent.clone());
    std::thread::spawn(move || {
        let Some(folder) = video.parent() else { return };
        let mut all: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| is_video(p)).collect();
        all.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        sent(Msg::Beside(all));
    });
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
