//! One world for all of a program's tests: opened once (some 20 s, its trees grown), each test then begun on it as a run of its own (`Flown::begun_as`), one after
//! another, whatever thread it runs on. Opened anew after a test that fails, whose world may be left halfway.
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{LazyLock, Mutex};

use base::jobs::Pool;
use desk::card::Card;
use desk::flown::Flown;
use desk::start::From;
use desk::told::By;
use draw::scene::Scene;
use draw::smooth::Edges;
use world::worlds::Which;

/// The world as a test has it.
pub struct Shared {
    pub card: Card,
    pub pool: Pool,
    pub flown: Flown,
    pub scene: Scene,
}
type Test = Box<dyn FnOnce(&mut Option<Shared>) + Send>;

/// The thread the world is on.
static ON: LazyLock<Mutex<Sender<Test>>> = LazyLock::new(|| {
    let (to, asked) = channel::<Test>();
    std::thread::spawn(move || {
        let mut world = None;
        asked.into_iter().for_each(|test| test(&mut world));
    });
    Mutex::new(to)
});

fn opened(from: &From, size: [u32; 2]) -> Option<Shared> {
    let (card, pool) = (super::card(false)?, Pool::for_this_computer());
    let trust = desk::open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (flown, scene) = Flown::new(&card, &pool, Which::gate(3000), from, (size, super::PLAIN), trust).expect("a world");
    Some(Shared { card, pool, flown, scene })
}

/// A test on world 3000, begun as `from` tells, its picture so large; none where there is no such card.
pub fn on_3000(from: From, size: [u32; 2], test: impl FnOnce(&Card, &Pool, &mut Flown, &mut Scene) + Send + 'static) {
    let (done, said) = channel::<Result<(), Box<dyn Any + Send>>>();
    let run = move |world: &mut Option<Shared>| {
        // (Nor on a world a test before went to and stayed on.)
        if world.as_ref().is_some_and(|w| w.flown.which() != Which::gate(3000)) {
            *world = None;
        }
        let ran = catch_unwind(AssertUnwindSafe(|| {
            match world {
                Some(w) => {
                    w.scene.resize(&w.card.device, &w.card.queue, size).expect("a picture so large");
                    // (Its edges smoothed as a run begins, whatever the test before drew them by.)
                    w.scene.smoothing().edges = Edges::default();
                    w.flown.drawn_at(None);
                    w.flown.begun_as(&from, &w.card, &mut w.scene);
                }
                None => *world = opened(&from, size),
            }
            if let Some(w) = world {
                test(&w.card, &w.pool, &mut w.flown, &mut w.scene);
            }
        }));
        if ran.is_err() {
            *world = None;
        }
        let _ = done.send(ran);
    };
    ON.lock().expect("the thread the world is on").send(Box::new(run)).expect("the thread the world is on");
    if let Err(why) = said.recv().expect("a test's end") {
        // (Told here too: what the world's own thread says goes with the first test's words, and those of a later one were lost.)
        let told = why.downcast_ref::<String>().map(String::as_str).or(why.downcast_ref::<&str>().copied());
        println!("on the shared world: {}", told.unwrap_or("it failed, without a word"));
        resume_unwind(why);
    }
}
