//! The owner's ear at a session's copy (2026-12-25: "add a toggle for window sounds too (only the one I focus manually tho, and muted if not focused)"). A copy
//! given orders plays nothing; while the owner's overview asks for it (`STARGATE_SOUND`, scripts/turn.mjs; a timing is told none) and the copy's window has the
//! focus, which it never takes itself, its world is heard as the game's is. Apart from what the copy hears for its orders (`Heard::taped`): that stays as it was.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::JoinHandle;
use web_time::Instant;

use sound::clips::Clips;
use ui::settings::Sound;

use crate::flown::Flown;
use crate::heard::Heard;

/// What the owner's overview asks of the sessions' copies by a file that is there or not, looked at once a second.
pub struct Asked {
    file: Option<PathBuf>,
    looked: Option<Instant>,
    on: bool,
}
impl Asked {
    const EACH: std::time::Duration = std::time::Duration::from_secs(1);
    /// By the file this variable names; none: never.
    pub fn told(name: &str) -> Asked {
        Asked::of(std::env::var_os(name).map(Into::into))
    }
    fn of(file: Option<PathBuf>) -> Asked {
        Asked { file, looked: None, on: false }
    }
    pub fn on(&mut self, now: Instant) -> bool {
        let Some(file) = &self.file else { return false };
        if self.looked.is_none_or(|t| now - t >= Asked::EACH) {
            (self.on, self.looked) = (file.exists(), Some(now));
        }
        self.on
    }
    /// Not asked for again in this run.
    pub fn never(&mut self) {
        (self.file, self.on) = (None, false);
    }
}

/// Whether the window has the focus by its owner's hand: come to it, or clicked in. One that Windows gave it as it opened, for want of another, is not.
#[derive(Default)]
struct Front {
    was: Option<bool>,
    by_hand: bool,
}
impl Front {
    fn beat(&mut self, focused: bool) -> bool {
        self.by_hand = focused && (self.by_hand || self.was == Some(false));
        self.was = Some(focused);
        self.by_hand
    }
}

pub struct Ear {
    asked: Asked,
    front: Front,
    /// The recordings, once read: beside the frames, the first time it listens.
    clips: Option<Arc<Clips>>,
    coming: Option<JoinHandle<Clips>>,
    /// What plays, and the volumes it has. None while it does not listen: its device is let go of, and nothing of what went by is heard late.
    heard: Option<(Heard, Sound)>,
}
impl Default for Ear {
    fn default() -> Ear {
        Ear { asked: Asked::told("STARGATE_SOUND"), front: Front::default(), clips: None, coming: None, heard: None }
    }
}
impl Ear {
    /// Its owner's own click in its window.
    pub fn clicked(&mut self) {
        self.front.by_hand = true;
    }
    /// A frame of the copy, `s` seconds by a clock that only goes on.
    pub fn beat(&mut self, f: &Flown, focused: bool, s: f64, (set, rust): (&Sound, &Path)) {
        if !(self.front.beat(focused) && self.asked.on(Instant::now())) {
            if self.heard.take().is_some() {
                println!("its owner's ear: gone");
            }
            return;
        }
        if self.clips.is_none() {
            let coming = self.coming.get_or_insert_with(|| {
                let rust = rust.to_path_buf();
                std::thread::spawn(move || crate::aloud::recordings(&rust))
            });
            if !coming.is_finished() {
                return;
            }
            let Some(Ok(clips)) = self.coming.take().map(JoinHandle::join) else { return self.asked.never() };
            self.clips = Some(Arc::new(clips));
        }
        let Some(clips) = &self.clips else { return };
        let (heard, by) = self.heard.get_or_insert_with(|| {
            println!("its owner's ear: at its window");
            (Heard::of(clips.clone()), Sound::default())
        });
        // (The volumes alone are its settings': what it is heard through is found by the device.)
        if by != set {
            heard.set(set);
            by.clone_from(set);
        }
        heard.beat(f, s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_focus_nobody_gave_is_not_the_owner_s() {
        let mut f = Front::default();
        assert!(!f.beat(true) && !f.beat(true), "had as it opened");
        f.by_hand = true;
        assert!(f.beat(true), "clicked in");
        assert!(!f.beat(false) && !f.beat(false), "gone");
        assert!(f.beat(true) && f.beat(true), "come back to");
    }

    #[test]
    fn a_copy_does_as_the_owner_s_file_says_and_never_told_of_none() {
        let (file, now) = (std::env::temp_dir().join(format!("asked-{}", std::process::id())), Instant::now());
        assert!(!Asked::of(None).on(now));
        let mut a = Asked::of(Some(file.clone()));
        assert!(!a.on(now));
        std::fs::write(&file, "").expect("a file");
        assert!(!a.on(now + Asked::EACH / 2), "looked at once a second");
        assert!(a.on(now + Asked::EACH));
        std::fs::remove_file(&file).expect("gone");
        assert!(!a.on(now + Asked::EACH * 2), "put off while it runs");
        std::fs::write(&file, "").expect("a file");
        a.never();
        assert!(!a.on(now + Asked::EACH * 4));
        std::fs::remove_file(&file).ok();
    }
}
