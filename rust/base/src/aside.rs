//! What a frame says, printed by a thread of its own: a console may take 100 ms for the thirty lines of a frame told late, and the next was late for them,
//! and told so in its turn (the owner's hour of 2026-12-25: 99 ms of each frame after a late one). In a page, said at once: it has no console to wait for.
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

/// Its lines on their way, and the thread that prints them (none where a thread cannot be); let go of, all that was said is printed first.
#[derive(Default)]
pub struct Aside {
    lines: Option<Sender<String>>,
    prints: Option<JoinHandle<()>>,
}
impl Aside {
    pub fn new() -> Aside {
        if cfg!(target_arch = "wasm32") {
            return Aside::default();
        }
        let (lines, said) = channel::<String>();
        match std::thread::Builder::new().name("said aside".into()).spawn(move || said.iter().for_each(|l| println!("{l}"))) {
            Ok(prints) => Aside { lines: Some(lines), prints: Some(prints) },
            Err(_) => Aside::default(),
        }
    }
    /// A line, printed by and by, after those said before it.
    pub fn said(&self, line: String) {
        match &self.lines {
            Some(to) => drop(to.send(line)),
            None => println!("{line}"),
        }
    }
}
impl Aside {
    /// All that was said is printed.
    pub fn ends(&mut self) {
        self.lines = None;
        if let Some(prints) = self.prints.take() {
            let _ = prints.join();
        }
    }
}
impl Drop for Aside {
    fn drop(&mut self) {
        self.ends();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever says something never waits for the console, and all of it is printed by the end.
    #[test]
    fn a_frame_never_waits_for_the_console() {
        let aside = Aside::new();
        let from = std::time::Instant::now();
        (0..20).for_each(|k| aside.said(format!("a line said aside, {k}")));
        assert!(from.elapsed() < std::time::Duration::from_millis(50), "twenty lines held it up for {:?}", from.elapsed());
    }
}
