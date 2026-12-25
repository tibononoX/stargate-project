use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use draw::bound::made;
use draw::given::Given;
use draw::programs::Texts;
use draw::scene::Scene;
use make::programs::Programs;

use crate::card::Card;
use crate::files::{Folder, newest};

/// How often the folders are looked at, on a job's thread: some 2.5 ms of files' dates, which made every third frame of a development build that much longer
/// than the two before it (2026-12-25).
const LOOK: Duration = Duration::from_millis(50);
/// The newest file of each: the shaders and the tables, the view's numbers, what the Ascended Editor saved.
type Newest = [Option<SystemTime>; 3];

/// The shaders, their tables and the view's numbers, taken in again as their files change; what the Ascended Editor saved, read again.
pub struct Watch {
    shaders: [PathBuf; 2],
    view: PathBuf,
    /// `rust/`, under which `saved/` is looked at.
    root: PathBuf,
    looked: Instant,
    looks: Option<Asked<Newest>>,
    seen: Newest,
    saved: Option<Asked<(world::saved::Saved, Vec<String>)>>,
    reading: Option<Asked<Result<Programs, String>>>,
    given: Option<Asked<Result<Given, String>>>,
    /// As last read: which module and line is wrong is looked for in it.
    last: Option<Programs>,
    tables: Vec<u8>,
    /// When what was asked for was saved: told once it is drawn with.
    since: Option<SystemTime>,
}

impl Watch {
    pub fn new(root: &std::path::Path, view: PathBuf) -> Watch {
        let shaders = [root.join("draw/shaders"), root.join("world/rules")];
        let (root, seen) = (root.to_path_buf(), [None; 3]);
        let mut w = Watch { shaders, view, root, looked: Instant::now(), looks: None, seen, saved: None, reading: None, given: None, last: None, tables: made::TABLES.to_vec(), since: None };
        w.seen = w.newest()();
        w
    }
    /// What looks for them, wherever it is run.
    fn newest(&self) -> impl FnOnce() -> Newest + Send + 'static {
        let (shaders, view, saved) = (self.shaders.clone(), self.view.clone(), self.root.join("saved"));
        move || [shaders.iter().filter_map(|d| newest(d)).max(), newest(&view), newest(&saved)]
    }
    /// What they are now, once a look at them is done; the next one asked for in its turn.
    fn looked(&mut self, pool: &Pool) -> Option<Newest> {
        if let Some(looks) = &mut self.looks {
            let now = match looks.take() {
                State::Waiting => return None,
                State::Done(now) => Some(now),
                State::Failed => None,
            };
            (self.looks, self.looked) = (None, Instant::now());
            return now;
        }
        if self.looked.elapsed() > LOOK {
            let look = self.newest();
            self.looks = Some(pool.ask(Need::Idle, move |_| look()));
        }
        None
    }

    /// Looked at, what changed taken in; what the Ascended Editor saved, once read again (`Flown::saved_anew`).
    pub fn look(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Option<Arc<world::saved::Saved>> {
        if let Some([shaders, view, saved]) = self.looked(pool) {
            if saved != self.seen[2] {
                let root = self.root.clone();
                self.saved = Some(pool.ask(Need::Ahead, move |_| crate::saved::on_disk(&root)));
            }
            if shaders != self.seen[0] {
                let [a, b] = self.shaders.clone();
                self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| Programs::read(&a, &b)));
            }
            if view != self.seen[1] {
                let view = Folder(self.view.clone());
                self.given = Some(pool.ask(Need::Ahead, move |_| Given::read(&view)));
            }
            self.seen = [shaders, view, saved];
        }
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.reading = None,
            Some(State::Done(read)) => {
                self.reading = None;
                let taken = read.and_then(|p| {
                    let taken = self.take(card, pool, scene, &p);
                    self.last = Some(p);
                    taken
                });
                told(taken);
            }
        }
        match self.given.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.given = None,
            Some(State::Done(g)) => {
                self.given = None;
                told(g.and_then(|g| scene.give(&card.device, &card.queue, g)));
                println!("the view's numbers taken in again");
            }
        }
        let (done, wrong) = scene.programs.take();
        for (name, e) in wrong {
            let where_ = self.last.as_ref().and_then(|p| p.get(name)?.checked().err());
            told(Err(where_.unwrap_or(e)));
        }
        if let Some(since) = self.since {
            for name in done {
                println!("{name} made again, {:.2} s after it was saved", since.elapsed().unwrap_or_default().as_secs_f64());
            }
            self.since = scene.programs.waiting().then_some(since);
        }
        self.saved_read()
    }
    /// What the Ascended Editor saved, read again: what could not be laid said, as a build says it.
    fn saved_read(&mut self) -> Option<Arc<world::saved::Saved>> {
        match self.saved.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => None,
            Some(State::Failed) => {
                self.saved = None;
                None
            }
            Some(State::Done((saved, refused))) => {
                self.saved = None;
                for r in refused {
                    eprintln!("saved, left out: {r}");
                }
                println!("what the Ascended Editor saved, read again");
                Some(Arc::new(saved))
            }
        }
    }

    fn take(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, p: &Programs) -> Result<(), String> {
        if make::bound::sum(&make::bound::shared(p)?) != made::SUM || p.library.tables.bytes.len() != self.tables.len() {
            return Err("what the shaders bind has changed, or a table's length: the program is to be built again".into());
        }
        if p.library.tables.bytes != self.tables {
            self.tables.clone_from(&p.library.tables.bytes);
            scene.tables(&card.queue, &self.tables);
            println!("the tables taken in again, {:.2} s after they were saved", self.seen[0].and_then(|t| t.elapsed().ok()).unwrap_or_default().as_secs_f64());
        }
        if scene.programs.ask(&card.device, pool, &scene.trust, Some(&|name: &str| texts(p, name))) > 0 {
            self.since = self.seen[0];
        }
        Ok(())
    }
}

/// A program's texts, as the folders read have them.
pub fn texts(p: &Programs, name: &str) -> Option<Texts> {
    let of = p.get(name)?;
    let text = |j: &Option<make::join::Joined>| j.as_ref().map(|j| Arc::from(j.text.as_str()));
    Some(Texts { corners: text(&of.corners), pixels: text(&of.pixels), run: text(&of.run) })
}

fn told(what: Result<(), String>) {
    if let Err(e) = what {
        eprintln!("{e}\n(drawn as before)");
    }
}
