//! The Texture Viewer by orders: a kind shown as its tab's words say (`ground`), and the pictures of a kind by each light, at each distance and shape, on
//! one sheet (`grounds`): how its owner is sent propositions to look at. The Audio Tuner by orders: a place heard as its tab's words say (`sound`).
use std::path::{Path, PathBuf};
use std::task::Poll;

use desk::card::Card;
use base::jobs::Pool;
use desk::driven::Shooting;

use crate::sounds::file::{Writing, long};
use crate::textures::Textures;
use crate::textures::asked::SHEET;
use crate::textures::kinds::KINDS;
use crate::textures::look::Look;
use crate::views::Views;
use crate::wormhole::sheet::Sheet;

/// How wide a sheet is, px, how many pictures across.
const LAID: [u32; 2] = [2400, 3];
/// How many frames a picture is waited for: its shader is read and made the first time, some twenty seconds.
const MOST: u32 = 60 * 90;

/// A sheet being made: which of its pictures is next, those taken.
#[derive(Default)]
pub struct Grounds {
    next: usize,
    frames: u32,
    taken: Shooting,
    /// How it was shown before.
    was: Option<(Look, bool, Vec<String>)>,
    /// A place's sound being written.
    writing: Option<Writing>,
    /// A trip's moments, being taken.
    moments: Option<Sheet>,
}

/// Whether it is drawn as it was asked: then what is shown; or what is wrong with it.
fn there(t: &Textures, frames: &mut u32) -> Poll<Result<String, String>> {
    *frames += 1;
    if !t.settled() && t.faults().next().is_none() && *frames < MOST {
        return Poll::Pending;
    }
    let wrong: Vec<String> = t.faults().map(|(who, what)| format!("{who}: {what}")).collect();
    Poll::Ready(match (wrong.is_empty(), t.settled()) {
        (false, _) => Err(wrong.join("\n")),
        (true, false) => Err("it was never drawn: is its view before the others, is its world in?".into()),
        (true, true) => Ok(format!("{}: {}", KINDS[t.look.kind].name, t.parts().join(", "))),
    })
}

impl Grounds {
    pub fn shown(&mut self, views: &mut Views, root: &Path, words: &[String], first: bool) -> Poll<Result<String, String>> {
        let t = views.want_textures();
        if first {
            self.frames = 0;
            if let Err(e) = t.ask(root, words) {
                return Poll::Ready(Err(e));
            }
        }
        there(t, &mut self.frames)
    }
    /// The Audio Tuner's place, heard a while: then what is, in words, each sound where it is. With no words, as it is now.
    pub fn heard(&mut self, views: &mut Views, words: &[String], first: bool) -> Poll<Result<String, String>> {
        let s = views.want_sounds();
        if first {
            self.frames = 0;
            if words.is_empty() {
                s.again();
            } else if let Err(e) = s.ask(words) {
                return Poll::Ready(Err(e));
            }
        }
        self.frames += 1;
        match s.settled() {
            true => Poll::Ready(Ok(s.said())),
            false if self.frames < MOST => Poll::Pending,
            false => Poll::Ready(Err("it was never heard: is its view before the others, is its world in?".into())),
        }
    }
    /// The Wormhole Viewer's trip as it is asked, drawn: then what it shows, in words. With no words, as it is now.
    pub fn ridden(&mut self, views: &mut Views, words: &[String], first: bool) -> Poll<Result<String, String>> {
        let w = views.want_wormhole();
        if first {
            self.frames = 0;
            if !words.is_empty()
                && let Err(e) = w.ask(words)
            {
                return Poll::Ready(Err(e));
            }
        }
        // (Two frames of it at the least: the picture shown is the one before's.)
        self.frames += 1;
        match w.settled() && self.frames > 2 {
            true => Poll::Ready(Ok(w.said())),
            false if self.frames < MOST => Poll::Pending,
            false => Poll::Ready(Err("it was never drawn: is its view before the others, is its world in?".into())),
        }
    }
    /// The Wormhole Viewer's moments, each by its lights, on one sheet (`to`).
    pub fn moments(&mut self, views: &mut Views, card: &Card, (words, to): (&[String], &Path), first: bool) -> Poll<Result<String, String>> {
        views.want_wormhole();
        let Views { wormhole: Some(w), world, .. } = views else { return Poll::Pending };
        if first {
            self.moments = match Sheet::of(w, words, world.here().hour) {
                Ok(s) => Some(s),
                Err(e) => return Poll::Ready(Err(e)),
            };
        }
        let went = self.moments.as_mut().map_or(Poll::Ready(Err("it was let go of".into())), |s| s.goes(w, world, card, to));
        self.moments = self.moments.take().filter(|_| went.is_pending());
        went
    }
    /// A place heard as it is asked, then some of it written beside the window: its sound, its picture, its figures.
    pub fn written(&mut self, views: &mut Views, (words, to): (&[String], PathBuf), pool: &Pool, first: bool) -> Poll<Result<String, String>> {
        let (seconds, words) = match long(words) {
            Ok(all) => all,
            Err(e) => return Poll::Ready(Err(e)),
        };
        if first {
            self.writing = None;
        }
        if let Some(w) = &mut self.writing {
            return w.done().map_or(Poll::Pending, Poll::Ready);
        }
        match self.heard(views, &words, first) {
            Poll::Ready(Ok(_)) => {}
            other => return other,
        }
        let asked = views.sounds.as_ref().ok_or("nothing is heard there".to_string());
        let asked = match asked.and_then(|s| s.kept(views.world.sounded())) {
            Ok(a) => a,
            Err(e) => return Poll::Ready(Err(e)),
        };
        self.writing = Some(Writing::of(asked, to, seconds, pool));
        Poll::Pending
    }
    /// `to`: the sheet's file; its pictures by themselves in a folder of its name beside it.
    pub fn sheet(&mut self, views: &mut Views, (card, root): (&Card, &Path), (words, to): (&[String], PathBuf), first: bool) -> Poll<Result<String, String>> {
        let t = views.want_textures();
        if first {
            *self = Grounds { was: Some((t.look, t.today, t.out.clone())), ..Grounds::default() };
        }
        let (name, asked) = SHEET[self.next];
        let words = || [&words[..1], &asked.iter().map(|w| w.to_string()).collect::<Vec<_>>(), &words[1..]].concat();
        if self.frames == 0
            && let Err(e) = t.ask(root, &words())
        {
            return Poll::Ready(Err(e));
        }
        match there(t, &mut self.frames) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(Err(e)) => return Poll::Ready(Err(format!("{name}: {e}"))),
            Poll::Ready(Ok(_)) => {}
        }
        let Some(picture) = t.picture() else { return Poll::Ready(Err("it has no picture".into())) };
        let alone = to.with_extension("").join(format!("{:02} {name}.png", self.next + 1));
        if let Err(e) = self.taken.of(card, picture, name, &alone) {
            return Poll::Ready(Err(e));
        }
        (self.next, self.frames) = (self.next + 1, 0);
        if self.next < SHEET.len() {
            return Poll::Pending;
        }
        let parts = t.parts().join(", ");
        // (Then as it was before.)
        if let Some(was) = self.was.take() {
            (t.look, t.today, t.out) = was;
            t.arrived();
        }
        Poll::Ready(self.taken.sheet(&to, LAID).map(|w| format!("{w}\neach by itself in {}\nfrom the left: {parts}", to.with_extension("").display())))
    }
}
