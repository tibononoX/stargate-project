//! The tickets: written by the owner's window and read again, as by the sessions' command (scripts/issue.mjs); what each is told; the games' logs.
use std::path::PathBuf;

use overview::handed::{Held, held, picture};
use overview::live::{Watch, a_while, busy, run, shares, takers};
use overview::pages::issues::{Picked, pick, sent, whom};
use overview::pages::{Page, Shown, Writing};
use overview::read::docs::{Bug, Mend};
use overview::read::heat::{Heat, heat};
use overview::read::issues::{Draft, Issue, Kind, OWNER, Reading, State, convert, issue, more, open};
use overview::read::logs;
use overview::renew::rests;

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("overview-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("made");
        Folder(dir)
    }
    fn file(&self, name: &str, words: &str) -> PathBuf {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("made");
        std::fs::write(&file, words).expect("written");
        file
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}
fn draft(title: &str, text: &str, files: Vec<PathBuf>) -> Draft {
    Draft { title: title.into(), text: text.into(), files, bug: String::new() }
}

#[test]
fn a_ticket_is_opened_with_its_files_answered_and_closed() {
    let f = Folder::new("tickets");
    let (dir, shot) = (f.0.join("issues"), f.file("a/shot.png", "one"));
    let two = vec![shot.clone(), f.file("b/shot.png", "two")];
    assert_eq!(open(&dir, &draft(" Holes in the shore ", "By the lake\n\"there\"", two), State::Open, 10).expect("opened"), 1);
    more(&dir, 1, &draft("", "One is left", vec![f.file("fault-1.txt", "log")]), Some(State::Open), 20).expect("said");
    more(&dir, 1, &Draft::default(), None, 25).expect("nothing to say");
    let mut reading = Reading::default();
    let all = reading.read(&dir);
    let t = &all[0];
    assert_eq!((t.n, t.title.as_str(), t.text.as_str(), t.by.as_str(), t.at, t.last), (1, "Holes in the shore", "By the lake\n\"there\"", OWNER, 10, 20));
    let names: Vec<_> = t.files.iter().map(|f| f.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["shot.png", "shot-2.png", "fault-1.txt"], "two of one name are both kept");
    assert_eq!(std::fs::read_to_string(&t.files[1]).expect("copied"), "two");
    assert!(shot.exists(), "what was handed stays where it was");
    more(&dir, 1, &draft("", "", vec![]), Some(State::Fixed), 30).expect("closed");
    let t = &reading.read(&dir)[0];
    assert_eq!((t.state, t.moved.as_str(), t.said.len()), (State::Fixed, OWNER, 2), "read again as its lines grow");
}

#[test]
fn numbers_go_up_and_what_cannot_be_copied_is_told() {
    let f = Folder::new("numbers");
    open(&f.0, &draft("a", "", vec![]), State::Open, 1).expect("opened");
    std::fs::create_dir(f.0.join("2")).expect("another's, being written");
    assert_eq!(open(&f.0, &draft("b", "", vec![]), State::Fixed, 2).expect("opened"), 3);
    assert_eq!(Reading::default().read(&f.0).iter().map(|t| (t.n, t.state)).collect::<Vec<_>>(), [(3, State::Fixed), (1, State::Open)], "the last one touched first");
    assert!(more(&f.0, 1, &draft("", "see", vec![f.0.join("nowhere.png")]), None, 3).is_err());
    assert_eq!(Reading::default().read(&f.0)[1].said.len(), 0, "nothing said of it then");
}

#[test]
fn the_bugs_of_the_docs_become_tickets_once_each_as_it_stands() {
    let f = Folder::new("converted");
    let bug = |short: &str, mend| Bug { mend, under: "Light and looks".into(), short: short.into(), text: format!("{short}, and more"), seen: "2026-12-21".into() };
    let mut bugs = vec![bug("Dark land", Mend::Open), bug("Stars in the moon", Mend::ToConfirm), bug("Old", Mend::Done)];
    assert_eq!(convert(&f.0, &bugs, "overview-app", 5).expect("made"), 2, "what is done stays where it is");
    bugs.push(bug("Grey trees", Mend::Open));
    more(&f.0, 1, &draft("", "", vec![]), Some(State::Fixed), 6).expect("closed");
    assert_eq!(convert(&f.0, &bugs, "overview-app", 7).expect("made"), 1, "again, only the new one, and none closed comes back");
    let all = Reading::default().read(&f.0);
    let of = |n| all.iter().find(|t| t.n == n).expect("made");
    assert_eq!((of(1).state, of(2).state, of(3).title.as_str()), (State::Fixed, State::Review, "Grey trees"));
    assert_eq!((of(2).about.as_str(), of(2).text.as_str(), of(2).bug.as_str()), ("Light and looks", "Stars in the moon, and more\n\nSeen: 2026-12-21", "Stars in the moon"));
}

#[test]
fn what_the_owner_does_is_told_to_whom_it_concerns() {
    let of = |by: &str, hand: &str, bug: &str, to| whom(&Issue { by: by.into(), hand: hand.into(), bug: bug.into(), ..Issue::default() }, to);
    let (again, closed) = (Some(State::Open), Some(State::Fixed));
    assert_eq!([of("land", "sea", "", closed), of("land", "", "", closed)], ["sea", "land"]);
    // (Nobody's, from the docs or the owner's own: the session that looks after the tickets, and nobody once it is closed.)
    assert_eq!([of("overview-app", "", "Dark", again), of(OWNER, "", "", None), of("overview-app", "", "Dark", closed)], ["tickets", "tickets", ""]);
}

/// The lines as the sessions' command writes them.
#[test]
fn a_session_s_lines_are_read_as_ours() {
    let lines: Vec<_> = [
        r#"{"at":1,"who":"land","do":"open","title":"Holes","text":""}"#,
        r#"{"at":1,"who":"land","do":"file","name":"run.mp4","kind":"video"}"#,
        r#"{"at":2,"who":"sea","do":"state","to":"hand","text":""}"#,
        r#"{"at":3,"who":"sea","do":"state","to":"review","text":"Filled: walk there"}"#,
    ]
    .iter()
    .map(|l| serde_json::from_str(l).expect("a line"))
    .collect();
    let t = issue(4, std::path::Path::new("Q:/issues/4"), &lines);
    assert_eq!((t.state, t.by.as_str(), t.hand.as_str(), t.moved.as_str()), (State::Review, "land", "sea", "sea"));
    assert_eq!((t.files[0].as_path(), t.said.last().map(|s| s.text.as_str())), (std::path::Path::new("Q:/issues/4/run.mp4"), Some("Filled: walk there")));
    assert_eq!(["a.PNG", "a.mp4", "a.txt", "a"].map(Kind::of), [Kind::Picture, Kind::Video, Kind::Log, Kind::File]);
}

#[test]
fn a_session_is_told_what_the_owner_did() {
    let of = |n, to, text: &str| Writing { n, title: "Holes".into(), draft: draft("", text, vec![]), to, tell: "sea".into() }.note(4);
    assert!(of(None, None, "By the lake").starts_with("Ticket 4, \"Holes\", opened by the owner. All of it: node"), "its words are in the ticket");
    assert!(of(Some(4), Some(State::Open), "One is left").contains("not fixed, says the owner: One is left."));
    assert!(of(Some(4), Some(State::Fixed), "").contains("has closed it. "));
    assert!(of(None, Some(State::Fixed), "x").contains("tick it in docs/BUGS.md"));
}

#[test]
fn what_is_dropped_goes_to_the_ticket_written_or_opened_else_begins_one() {
    let one = || [PathBuf::from("a.png")];
    let mut s = Shown::default();
    s.add(one());
    assert!(s.page == Page::Issues && s.draft.as_ref().is_some_and(|d| d.files.len() == 1));
    s.add(one());
    assert_eq!(s.draft.as_ref().map(|d| d.files.len()), Some(2));
    let mut s = Shown { page: Page::Issues, issue: Some(Picked::Ticket(4)), ..Shown::default() };
    s.add(one());
    assert!(s.draft.is_none() && s.reply.files.len() == 1);
    // (A bug of the docs has no files: they begin a ticket.)
    let mut s = Shown { page: Page::Issues, issue: Some(Picked::Bug("x".into())), ..Shown::default() };
    s.add(one());
    assert!(s.draft.is_some());
}

#[test]
fn the_games_logs_are_listed_the_newest_first_each_by_its_checkout() {
    let f = Folder::new("logs");
    f.file(".claude/worktrees/sea/rust/logs/fault-1.txt", "Stargate Galaxy, a fault\nfault: the run did not end\nafter: 5 s\n");
    f.file(".claude/worktrees/sea/rust/logs/fault-1.json", "{}");
    f.file(".claude/worktrees/land/rust/logs/ascended/running.txt", "now: 0\n");
    f.file(".claude/worktrees/land/rust/logs/runs/1.jsonl", "{}\n");
    let all = logs::Reading::default().read(&f.0);
    let mut seen: Vec<_> = all.iter().map(|l| (l.tree.as_str(), l.words.as_str())).collect();
    seen.sort_unstable();
    assert_eq!(seen, [("land", "a run, what its frames took"), ("land", "the last run"), ("sea", "the run did not end")]);
}

#[test]
fn what_takes_the_most_is_told_by_program_the_busiest_first() {
    const GB: u64 = 1 << 30;
    let all = [("rustc.exe", 800.0, GB), ("cargo.exe", 0.0, GB), ("claude.exe", 40.0, 3 * GB), ("Discord.exe", 0.0, GB / 2), ("desk-0.exe", 160.0, 2 * GB)];
    let t = takers(all.into_iter(), 16);
    assert_eq!(t.iter().map(|t| (t.name.as_str(), t.many)).collect::<Vec<_>>(), [("The Rust compiler", 2), ("The game", 1), ("Claude", 1), ("Discord", 1)]);
    assert!((t[0].processor - 0.5).abs() < 1e-6 && (t[0].memory - 2.0).abs() < 1e-6, "{:?}", t[0]);
    // By what each did since the last look; one begun since counts whole, whatever program had its number.
    let mut spent = [(1, 9000), (2, 500), (3, 70)].into();
    assert_eq!(shares(&mut spent, &[(1, 9500), (3, 20), (4, 1000)], 1000), [50.0, 2.0, 100.0]);
    assert_eq!(shares(&mut spent, &[(1, 9500), (2, 100)], 1000), [0.0, 10.0]);
}

/// A page opened asks for a look at once: over a few thousandths of a second the processor is at nothing or at its full, and was drawn so.
#[test]
fn two_looks_too_near_say_nothing_of_the_processor() {
    let second = 16 * 10_000_000;
    assert_eq!([busy([0, 0], [second / 4, second], 16), busy([0, 0], [0, second / 60], 16), busy([5, 5], [5, 5], 16)], [Some(0.75), None, None]);
    assert_eq!(busy([9, 0], [second + 9 + 156_250, second], 16), Some(0.0), "the idle time counted a step ahead");
    let (ask, asked) = std::sync::mpsc::channel();
    for watch in [Watch::Dials, Watch::Shown, Watch::Dials, Watch::Shown] {
        ask.send(watch).expect("heard");
    }
    let mut ask = Some(ask);
    let mut points: Vec<overview::live::Point> = Vec::new();
    run(&asked, &std::env::temp_dir(), false, |live| {
        points = live.points;
        if points.len() == 2 {
            ask = None;
        }
    });
    assert!(points.len() == 2 && points[1].at - points[0].at >= 400, "{points:?}");
    // (Each thread told, and together what the processor is told to do: read a moment later, so not to the hundredth.)
    let many = std::thread::available_parallelism().map_or(1, usize::from);
    for p in &points {
        let mean = p.threads.iter().sum::<f32>() / many as f32;
        assert!(p.threads.len() == many && (mean - p.processor).abs() < 0.25, "{many} threads, {mean}: {p:?}");
    }
}

/// The processor's heat and watts out of Core Temp's memory: the hottest core's; no watts where it tells none; nothing at all from an empty one.
#[test]
fn the_processors_heat_is_read_from_core_temp() {
    let shared = |fahrenheit: u8, down: u8, watts: u8, cores: [f32; 2]| {
        let mut m = vec![0u8; 4096];
        let mut put = |at: usize, b: &[u8]| m[at..at + b.len()].copy_from_slice(b);
        put(1024, &90u32.to_le_bytes());
        put(1536, &2u32.to_le_bytes());
        put(1540, &1u32.to_le_bytes());
        put(1544, &cores[0].to_le_bytes());
        put(1548, &cores[1].to_le_bytes());
        put(2684, &[fahrenheit, down, 1, watts]);
        put(2688, &2u32.to_le_bytes());
        put(3204, &76.86f32.to_le_bytes());
        m
    };
    assert_eq!(heat(&shared(0, 0, 1, [66.2, 74.5])), Some(Heat { heat: 74.5, watts: Some(76.86) }));
    assert_eq!(heat(&shared(0, 0, 0, [66.2, 74.5])), Some(Heat { heat: 74.5, watts: None }));
    assert_eq!(heat(&shared(1, 0, 0, [122.0, 140.0])), Some(Heat { heat: 60.0, watts: None }));
    assert_eq!(heat(&shared(0, 1, 0, [30.0, 20.0])), Some(Heat { heat: 70.0, watts: None }));
    assert_eq!((heat(&[0; 4096]), heat(&[]), heat(&shared(0, 0, 1, [0.0, 0.0]))), (None, None, None));
}

/// For a trial by hand, beside Windows' own counters: the live figures, two seconds at a time.
#[test]
#[ignore = "tells of the computer it runs on"]
fn the_live_figures_are_told() {
    for _ in 0..8 {
        let live = a_while(2);
        let took: Vec<_> = live.takers.iter().take(4).map(|t| format!("{} {:.0} % {:.1} GB", t.name, 100.0 * t.processor, t.memory)).collect();
        for p in &live.points {
            let each: Vec<_> = p.threads.iter().map(|t| format!("{:.0}", 100.0 * t)).collect();
            println!("{} processor {:.1}, its threads {:.1}: {}", p.at / 1000, 100.0 * p.processor, 100.0 * p.threads.iter().sum::<f32>() / each.len().max(1) as f32, each.join(" "));
        }
        println!("{} read {:.1} written {:.1}; {}", live.points.last().map_or(0, |p| p.at / 1000), live.disks[0], live.disks[1], took.join(", "));
    }
}

/// For a trial by hand, on a clipboard of its own: says what the clipboard holds, a picture once written and read again.
#[test]
#[ignore = "reads the clipboard of whoever runs it"]
fn what_the_clipboard_holds_is_taken() {
    match held() {
        Held::Picture(bytes) => {
            let file = picture(&bytes, &std::env::temp_dir().join("overview-held"), 1).expect("written");
            let read = image::open(&file).expect("read again").to_rgb8();
            println!("held: a picture {:?}, its first point {:?}", read.dimensions(), read.get_pixel(0, 0).0);
            std::fs::remove_file(file).ok();
        }
        other => println!("held: {other:?}"),
    }
}

/// What was begun while a ticket was being written stays: another ticket's words, a new ticket's, or more of the same.
#[test]
fn what_is_begun_while_a_ticket_is_written_is_not_lost() {
    let words = |text: &str| Draft { text: text.into(), ..Draft::default() };
    let answer = Writing { n: Some(5), title: "Sea".into(), draft: words("Seen"), to: Some(State::Fixed), tell: String::new() };
    let on = |n: u32, text: &str| Shown { issue: Some(Picked::Ticket(n)), next: Some(Picked::Ticket(9)), reply: words(text), ..Shown::default() };
    let after = |mut s: Shown, w: &Writing| {
        sent(&mut s, w, 5);
        (s.issue, s.reply.text, s.draft.map(|d| d.title))
    };
    assert_eq!(after(on(5, "Seen"), &answer), (Some(Picked::Ticket(9)), String::new(), None), "closed, the next one");
    assert_eq!(after(on(6, "Not this"), &answer), (Some(Picked::Ticket(6)), "Not this".into(), None));
    assert_eq!(after(on(5, "Seen, but"), &answer), (Some(Picked::Ticket(5)), ", but".into(), None));
    let titled = |t: &str| Some(Draft { title: t.into(), ..Draft::default() });
    assert_eq!(after(Shown { draft: titled("Reef"), ..on(5, "Seen") }, &answer), (Some(Picked::Ticket(5)), String::new(), Some("Reef".into())));
    let new = Writing { n: None, title: "Reef".into(), draft: titled("Reef").expect("one"), to: None, tell: String::new() };
    assert_eq!(after(Shown { draft: titled("Reef"), ..on(6, "") }, &new), (Some(Picked::Ticket(5)), String::new(), None), "the ticket just opened");
    assert_eq!(after(Shown { draft: titled("Tide"), ..on(6, "") }, &new), (Some(Picked::Ticket(6)), String::new(), Some("Tide".into())));
}

/// Words left unsent stay with their ticket, whichever is opened meanwhile; those sent are not found there again, and no new version takes the window's place.
#[test]
fn words_not_sent_stay_with_their_ticket() {
    let words = |text: &str| Draft { text: text.into(), ..Draft::default() };
    let one = |n: u32| Some(Picked::Ticket(n));
    let mut s = Shown { issue: one(5), reply: words("Seen, but"), ..Shown::default() };
    pick(&mut s, one(6));
    assert_eq!((s.reply.text.as_str(), rests(&s)), ("", false), "kept, and not another's");
    s.reply = words("  ");
    pick(&mut s, one(5));
    assert_eq!((s.reply.text.as_str(), s.replies.len()), ("Seen, but", 0), "back with it; nothing kept of the other, where nothing was said");
    // Sent, and left for another before it was on the disk.
    let sending = Writing { n: Some(5), title: "Sea".into(), draft: words("Seen, but"), to: None, tell: String::new() };
    pick(&mut s, one(6));
    sent(&mut s, &sending, 5);
    assert_eq!((s.replies.len(), &s.issue, rests(&s)), (0, &one(6), true));
    // Closed, the next one is opened with what was begun there.
    s.reply = words("Half a thought");
    pick(&mut s, one(5));
    (s.next, s.reply) = (one(6), words("Mended"));
    sent(&mut s, &Writing { draft: words("Mended"), to: Some(State::Fixed), ..sending }, 5);
    assert_eq!((&s.issue, s.reply.text.as_str(), s.replies.len()), (&one(6), "Half a thought", 0));
}

/// One of its files gone, nothing is begun: no number taken, no copy left.
#[test]
fn a_ticket_whose_file_is_gone_leaves_nothing() {
    let f = Folder::new("gone");
    let d = draft("Sea", "", vec![f.file("x.txt", "a"), f.0.join("gone.png")]);
    let dir = f.0.join("issues");
    assert!(open(&dir, &d, State::Open, 1).is_err());
    assert_eq!(std::fs::read_dir(&dir).map_or(0, Iterator::count), 0);
}
