//! What the overview reads, from made-up files as the turns, the sessions, git and the docs leave them.
use std::io::Write;
use std::path::PathBuf;

use overview::read::docs::{Mend, budgets, bugs, later, short};
use overview::read::git::{branches, brought, commits, held, trees};
use overview::read::plans::{INDEX, hands, phases, plans, stated};
use overview::read::record::{At, Followed, Said, ended, said, stepped};
use overview::read::sessions::{bare, slug};
use overview::read::told::{self, told};
use overview::read::turns::{self, AT_ONCE, Done, MERGES, Mode, PASSED_MS, Ticket, plain, queue, starts};
use overview::read::written::names;
use serde_json::{Value, json};

/// A folder of the test's own, gone with it.
struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("overview-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("a folder to write in");
        Folder(dir)
    }
    fn write(&self, name: &str, text: &str) -> PathBuf {
        let file = self.0.join(name);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("made");
        std::fs::write(&file, text).expect("written");
        file
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn ticket(id: &str, who: &str, asked: i64) -> Ticket {
    Ticket { id: id.into(), who: who.into(), asked, ..Ticket::default() }
}
fn told_plain(what: &str, purpose: &str) -> String {
    plain(&Ticket { what: what.into(), purpose: purpose.into(), ..Ticket::default() })
}

#[test]
fn a_command_is_told_in_plain_words_the_sessions_own_first() {
    assert_eq!(told_plain("bash x.sh", "The bushes up close"), "The bushes up close");
    assert_eq!(told_plain("cargo test -j 4 --profile live -p world --test saved", ""), "Tests of the land");
    assert_eq!(told_plain("bash -c time cargo build --profile live -p desk -p tools 2>&1", ""), "Building the game, the docs tool");
    assert_eq!(told_plain("target/live/desk.exe --world=3000 --shot=out/a.rgba", ""), "Pictures");
    assert_eq!(told_plain("npm run check", ""), "The full check");
    assert_eq!(told_plain("bash C:/Users/x/q/a.sh n3i", ""), "A script of its own, a.sh");
}

#[test]
fn the_line_is_in_the_order_it_is_to_start() {
    let running = Ticket { started: Some(1), ..ticket("a", "main", 1) };
    let timing = Ticket { timing: true, ..ticket("c", "load", 3) };
    let all = [running, ticket("b", "main", 2), timing, ticket("d", "plants", 4)];
    let ids = |now| queue(&all, now, Mode::Slow).into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(10), ["c", "d", "b"]);
    // Beside a timing nothing starts: the next one follows it, whoever asked before.
    let timed = [Ticket { timing: true, started: Some(1), ..ticket("a", "main", 1) }, ticket("b", "other", 2), Ticket { timing: true, ..ticket("c", "load", 3) }];
    assert_eq!(queue(&timed, 10, Mode::Slow).into_iter().map(|t| t.id).collect::<Vec<_>>(), ["c", "b"]);
}

/// Two runs of pictures are kept apart for a while, and a merge of the overview goes before all, as in scripts/turn.test.mjs.
#[test]
fn pictures_are_spread_and_the_overview_s_merge_goes_first() {
    let of = |kind: &str, t: Ticket| Ticket { kind: kind.into(), ..t };
    let running = Ticket { started: Some(1), ..of("pictures", ticket("a", "main", 1)) };
    let mut all = vec![running, of("pictures", ticket("b", "plants", 2)), of("tests", ticket("c", "editor", 3))];
    let ids = |all: &[Ticket], now| queue(all, now, Mode::Slow).into_iter().map(|t| t.id).collect::<Vec<_>>();
    assert_eq!(ids(&all, 10), ["c", "b"]);
    assert_eq!(ids(&all, 2 + PASSED_MS), ["b", "c"]);
    all.push(Ticket { timing: true, ..ticket("d", "load", 4) });
    all.push(Ticket { first: true, ..ticket("z", MERGES, 9) });
    assert_eq!(ids(&all, 10), ["z", "d", "c", "b"]);
}

/// A timing that waits for open copies holds back only the opening of one more, as in scripts/turn.test.mjs.
#[test]
fn a_timing_waits_for_the_open_copies_and_the_others_go_on() {
    let f = Folder::new("copies");
    let now = overview::clock::now();
    let write = |id: &str, more: Value| {
        let mut t = json!({"id": id, "who": id, "asked": now});
        t.as_object_mut().expect("a ticket").extend(more.as_object().expect("more").clone());
        f.write(&format!("{id}.ticket"), &t.to_string());
    };
    let ids = || turns::Reading::default().read(&f.0, now).next.into_iter().map(|t| t.id).collect::<Vec<_>>();
    write("load", json!({"timing": true, "copies": ["editor"], "loose": true, "asked": now - 9}));
    write("open", json!({"kind": "open", "asked": now - 5}));
    write("tests", json!({"kind": "tests"}));
    assert_eq!(ids(), ["tests", "load", "open"]);
    // (One that holds a turn is waited for as any job is.)
    write("load", json!({"timing": true, "copies": ["editor"], "asked": now - 9}));
    assert_eq!(ids(), ["load", "tests", "open"]);
    // The owner's own game goes before them all.
    write("play", json!({"timing": true, "play": true, "first": true, "asked": now}));
    assert_eq!(ids(), ["play", "load", "tests", "open"]);
}

/// Its numbers are those of the script that gives the turns.
#[test]
fn the_rules_of_the_turns_are_the_scripts_own() {
    let script = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/turn.mjs")).expect("scripts/turn.mjs");
    assert!(script.contains(&format!("export const AT_ONCE = {AT_ONCE};")));
    assert!(script.contains(&format!("export const PASSED_MS = {} * 60_000;", PASSED_MS / 60_000)));
    assert!(script.contains(&format!("export const SOON_MS = {} * 60_000;", turns::SOON_MS / 60_000)));
    assert!(script.contains(&format!("const FIRST = ['{MERGES}'")));
    assert!(script.contains(&format!("const OWNER = '{}';", turns::OWNER)));
    assert!(script.contains(&format!("path.join(dir, '{}')", turns::PAUSED)));
    assert!(script.contains(&format!("path.join(dir, '{}')", turns::MODE)));
    assert!(script.contains(&format!("export const WITH_ROOM = {};", turns::WITH_ROOM)));
    let load = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/turnLoad.mjs")).expect("scripts/turnLoad.mjs");
    for m in Mode::ALL {
        let line = load.lines().find(|l| l.trim_start().starts_with(&format!("{}: {{ cap: {},", m.word(), m.cap()))).unwrap_or_else(|| panic!("{}", m.name()));
        assert!(line.contains(&format!("games: {}, timings: {} }}", m.games(), m.timings())) && line.contains(&format!("third: {},", if m.third() == turns::FREE { "Infinity".into() } else { m.third().to_string() })), "{line}");
        assert!(m.cap() == 0 || overview::pages::help(overview::pages::Page::Turns).contains(&format!("{} %", m.cap())));
    }
    for said in ["LATELY_MS = 30_000;".into(), format!("FREE_GB = {};", turns::FREE_GB), format!("REST = {};", turns::REST), format!("UNKNOWN = {};", turns::UNKNOWN)] {
        assert!(load.contains(&said), "{said}");
    }
    assert_eq!(turns::LATELY_MS, 30_000);
    let hook = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../scripts/workflowHook.mjs")).expect("scripts/workflowHook.mjs");
    assert!(hook.contains(&format!("const MERGER = '{MERGES}';")));
}

/// A piece told to a session that merged before is handed over all the same; what the one that merges says itself is not.
#[test]
fn a_piece_is_handed_over_to_the_session_that_merges_or_did_before() {
    let f = Folder::new("handed");
    let note = |from: &str, to: &str| json!({"at": 1, "from": from, "to": to, "text": "done"}).to_string();
    let all = [("land", "merging"), ("sea", "stargate-game"), ("sky", "optimization"), ("moss", "plants"), ("dust", "all"), ("merging", "stargate-game")];
    f.write("notes.jsonl", &all.map(|(from, to)| note(from, to)).join("\n"));
    let told = turns::Reading::default().read(&f.0, 2).notes;
    assert_eq!(told.iter().map(|n| n.from.as_str()).collect::<Vec<_>>(), ["land", "sea", "sky"]);
}

/// When those in line should start: as the turns before them end, a timing once all have, and none said past what is not known.
#[test]
fn those_in_line_should_start_as_those_before_them_end() {
    let of = |who: &str, started: Option<i64>| Ticket { what: who.into(), started, ..ticket(who, who, 0) };
    let done: Vec<Done> = [("a", 100), ("b", 40), ("c", 30), ("t", 20)]
        .map(|(who, long)| Done { ticket: Ticket { timing: who == "t", ..of(who, Some(0)) }, ended: long, good: true, load: None })
        .into();
    let timing = || Ticket { timing: true, ..of("t", None) };
    // a ends at 100, b at 40: c from 40 to 70, the timing alone at 100, till 120.
    let running = [of("a", Some(0)), of("b", Some(0))];
    assert_eq!(starts(&running, &[of("c", None), timing(), of("a", None)], &done, 10, Mode::Slow), [Some(40), Some(100), Some(120)]);
    assert_eq!(starts(&running, &[of("c", None)], &done, 60, Mode::Slow), [Some(87)], "past its time: nearly half as long again as it ran to go");
    assert_eq!(starts(&[of("a", Some(0)), of("new", Some(0))], &[of("c", None), timing()], &done, 10, Mode::Slow), [Some(100), None], "one of which nothing is known");
    assert_eq!(starts(&running, &[Ticket { copies: vec!["d".into()], ..timing() }, of("c", None)], &done, 10, Mode::Slow), [None, Some(40)]);
    let three = [of("a", None), of("b", None), of("c", None)];
    assert_eq!(starts(&[], &three, &done, 10, Mode::Slow), [Some(10), Some(10), Some(50)]);
    assert_eq!(starts(&[], &three, &done, 10, Mode::Normal), [Some(10); 3], "the third place is always open");
    assert_eq!(starts(&[Ticket { started: Some(0), ..timing() }], &three, &done, 10, Mode::Normal), [Some(20); 3], "not beside a timing");
}

/// What the computer did meanwhile is told of the turns that kept it; those before say nothing.
#[test]
fn a_finished_turn_tells_what_the_computer_did_meanwhile() {
    let f = Folder::new("loads");
    let one = json!({"who": "sea", "what": "cargo test", "asked": 1, "started": 2, "ended": 9, "code": 0});
    let mut two = one.clone();
    two["load"] = json!({"cpu": 70, "high": 90, "alone": 45, "beside": 1, "free": 12, "room": 65});
    f.write("done.jsonl", &format!("{one}\n{two}\n"));
    let done = turns::Reading::default().read(&f.0, 10).done;
    assert_eq!(done.iter().map(|d| d.load.clone()).collect::<Vec<_>>(), [None, Some(turns::Load { cpu: 70, high: 90, free: 12, card: None, room: 65, alone: Some(45) })]);
}

/// The figures of a month of turns are kept, only what is added being read: a line being written waits for its end, another file is read anew.
#[test]
fn the_turns_of_a_month_are_kept_as_they_are_added() {
    use overview::clock::DAY;
    let f = Folder::new("past");
    let now = 100 * DAY;
    let line = |days: i64, what: &str| json!({"who": "sea", "what": what, "asked": now - days * DAY - 9, "started": now - days * DAY - 5, "ended": now - days * DAY, "code": 0}).to_string();
    let mut reading = turns::Reading::default();
    let mut all = format!("{}\n{}\n", line(40, "cargo test"), line(20, "cargo test"));
    f.write("done.jsonl", &all);
    let kinds = |t: turns::Turns| t.past.iter().map(|p| p.kind.clone()).collect::<Vec<_>>();
    assert_eq!(kinds(reading.read(&f.0, now)), ["tests"], "one is too old; its kind is told by its words");
    let last = line(1, "desk --shot=a.png");
    let (cut, end) = last.split_at(20);
    all.push_str(cut);
    f.write("done.jsonl", &all);
    assert_eq!(kinds(reading.read(&f.0, now)), ["tests"]);
    all.push_str(&format!("{end}\n"));
    f.write("done.jsonl", &all);
    let read = reading.read(&f.0, now);
    assert_eq!((read.done.len(), kinds(read)), (3, vec!["tests".to_string(), "pictures".into()]));
    f.write("done.jsonl", &format!("{}\n", line(2, "bash x.sh")));
    assert_eq!(kinds(reading.read(&f.0, now)), [""]);
    // More than one kind of work in one turn, whatever kind it was given; a copy driven and its pictures are one.
    let of = |purpose: &str, kind: &str| Done { ticket: Ticket { purpose: purpose.into(), kind: kind.into(), what: "bash pictures.sh".into(), ..Ticket::default() }, ..Done::default() }.past().kind;
    assert_eq!(["The bushes' tests, then six pictures", "Built, then one copy opened to be driven", "The game built and tested"].map(|p| of(p, "pictures")), ["several"; 3]);
    assert_eq!([of("The bushes from six views", "pictures"), of("The bushes' tests", ""), of("One copy opened, two pictures", "open"), of("Why one load did not end", "")], ["pictures", "tests", "open", "pictures"]);
}

#[test]
fn a_task_list_follows_the_calls_that_change_it() {
    let items = json!({"items": [{"content": "one", "status": "in_progress"}, {"content": "two", "status": "pending"}, {"content": "three", "status": "pending"}]});
    let after = |call: Option<Value>| {
        let mut list = Vec::new();
        stepped(&mut list, &items);
        match call {
            Some(c) => stepped(&mut list, &c),
            None => ended(&mut list),
        }
        list.iter().map(|s| s.at).collect::<Vec<_>>()
    };
    assert_eq!(after(Some(json!({}))), [At::Now, At::Ahead, At::Ahead]);
    assert_eq!(after(Some(json!({"advance": true}))), [At::Done, At::Now, At::Ahead]);
    assert_eq!(after(Some(json!({"done": [1], "start": 3}))), [At::Done, At::Ahead, At::Now]);
    assert_eq!(after(Some(json!({"done": [9], "start": 0}))), [At::Ahead, At::Ahead, At::Ahead]);
    assert_eq!(after(None), [At::Done, At::Ahead, At::Ahead]);
}

fn call(name: &str, input: &Value) -> String {
    json!({"type": "assistant", "timestamp": "2026-12-23T05:00:00Z", "message": {"content": [{"type": "tool_use", "name": name, "input": input}]}}).to_string()
}
const OWNER: &str = r#"{"type":"user","timestamp":"2026-12-23T05:01:00Z","origin":{"kind":"human"},"message":{"content":"yes"}}"#;
fn closes(text: &str) -> String {
    json!({"type": "assistant", "timestamp": "2026-12-23T05:02:00Z", "message": {"stop_reason": "end_turn", "content": [{"type": "text", "text": text}]}}).to_string()
}
const PEER: &str = r#"{"type":"user","timestamp":"2026-12-23T05:01:00Z","origin":{"kind":"peer"},"message":{"content":"yes"}}"#;
const END: &str = r#"{"type":"system","subtype":"stop_hook_summary"}"#;

#[test]
fn only_a_sessions_own_calls_count_not_the_same_words_elsewhere() {
    assert!(matches!(said(&call("mcp__ccd_turn__update_plan", &json!({"advance": true}))), Some((_, Said::List(_)))));
    assert!(matches!(said(OWNER), Some((_, Said::Owner(t))) if t == "yes"));
    // (The app's own words before the owner's; one sent while it worked, another's sent so.)
    let noted = json!({"type": "user", "timestamp": "2026-12-23T05:01:00Z", "origin": {"kind": "human"}, "message": {"content": [{"type": "text", "text": "<system-reminder>\nnow</system-reminder>\n\nGo on"}, {"type": "image"}]}});
    assert!(matches!(said(&noted.to_string()), Some((_, Said::Owner(t))) if t == "Go on"));
    let sent = |kind: &str| json!({"type": "attachment", "timestamp": "2026-12-23T05:01:00Z", "attachment": {"type": "queued_command", "prompt": "And that", "origin": {"kind": kind}}}).to_string();
    assert!(matches!(said(&sent("human")), Some((_, Said::Owner(t))) if t == "And that"));
    assert_eq!(said(&sent("task-notification")), None);
    assert!(matches!(said(&closes("It is **done**.")), Some((_, Said::Closes(t))) if t == "It is **done**."));
    assert_eq!((said(&closes("No response requested.")), said(&closes(""))), (None, None));
    assert_eq!(said(PEER), None);
    assert_eq!(said(&call("Bash", &json!({"command": "echo __update_plan"}))), None);
    assert_eq!(said(r#"{"type":"user","text":"__update_plan\""}"#), None);
    let mut side: Value = serde_json::from_str(&call("mcp__ccd_turn__update_plan", &json!({"advance": true}))).expect("json");
    side["isSidechain"] = true.into();
    assert_eq!(said(&side.to_string()), None);
}

#[test]
fn a_record_is_followed_as_it_grows_and_a_question_stands_till_the_owner_speaks() {
    let dir = Folder::new("record");
    let list = call("mcp__ccd_turn__update_plan", &json!({"items": [{"content": "one", "status": "in_progress"}, {"content": "two", "status": "pending"}]}));
    let file = dir.write("a.jsonl", &format!("{OWNER}\n{list}\n"));
    let mut f = Followed::default();
    assert!(f.follow(&file));
    assert_eq!((f.list.len(), f.list[0].at, f.stopped), (2, At::Now, false));
    assert!(!f.follow(&file), "nothing new is read for nothing");
    let add = |lines: &str| std::fs::OpenOptions::new().append(true).open(&file).and_then(|mut f| f.write_all(lines.as_bytes())).expect("added");
    let wrap = call("mcp__ccd_turn__wrap_up", &json!({"recap": "One is done.", "ask": "Merge it?", "actions": [{"label": "Merge"}, {"action": "commit"}]}));
    // (A line still being written is the next look's.)
    let (first, rest) = wrap.split_at(40);
    add(first);
    f.follow(&file);
    assert_eq!(f.ask, None);
    add(&format!("{rest}\n{END}\n"));
    f.follow(&file);
    let ask = f.ask.clone().expect("a question");
    assert_eq!((ask.text.as_str(), ask.answers.as_slice(), ask.blocked), ("Merge it?", &["Merge".to_string()][..], false));
    assert_eq!((f.list[0].at, f.list[1].at, f.stopped, f.recap.as_str()), (At::Done, At::Ahead, true, "One is done."));
    add(&format!("{PEER}\n"));
    f.follow(&file);
    assert!(f.ask.is_some() && !f.stopped, "another session's words set it to work, and answer nothing");
    add(&format!("{OWNER}\n{}\n", closes("All of it.")));
    f.follow(&file);
    assert_eq!(f.ask, None);
    assert_eq!((f.owner.as_ref().map(|w| w.1.as_str()), f.closing.as_ref().map(|w| w.1.as_str())), (Some("yes"), Some("All of it.")));
    // The same, read whole for the first time.
    let mut whole = Followed::default();
    whole.follow(&file);
    assert_eq!(whole, f);
}

#[test]
fn a_long_record_is_read_from_its_end_to_its_last_list() {
    let dir = Folder::new("long");
    let list = |n: usize| call("mcp__ccd_turn__update_plan", &json!({"items": (0..n).map(|k| json!({"content": k.to_string(), "status": "pending"})).collect::<Vec<_>>()}));
    let filler = format!("{}\n", json!({"type": "assistant", "text": "x".repeat(1000)})).repeat(6000);
    let file = dir.write("a.jsonl", &format!("{}\n{filler}{}\n{filler}{}\n", list(2), list(5), call("mcp__ccd_turn__update_plan", &json!({"advance": true}))));
    let mut f = Followed::default();
    f.follow(&file);
    assert_eq!((f.list.len(), f.list[0].at), (5, At::Now));
}

#[test]
fn the_bugs_are_the_rust_games_own_with_where_each_stands() {
    let page = "# The site\n## Open\n- [ ] A bug of the site.\n# Stargate Galaxy, the Rust game\n## Open\n**Light and looks**\n- [ ] The Rust game: the moon is far too bright over the sea at dawn (seen from the gate) · *2026-12-20, the owner*\n## To confirm\n- [x] The door opens twice when one goes back through it.\n## Done\n- [x] The sea stood still.\n";
    let all = bugs(page);
    assert_eq!(all.iter().map(|b| b.mend).collect::<Vec<_>>(), [Mend::Open, Mend::ToConfirm, Mend::Done]);
    assert_eq!(
        (all[0].under.as_str(), all[0].short.as_str(), all[0].seen.as_str()),
        ("Light and looks", "The moon is far too bright over the sea at dawn", "2026-12-20, the owner")
    );
}

#[test]
fn a_long_text_is_cut_where_its_details_begin_never_inside_a_bracket() {
    assert_eq!(
        short("Memory tests (the game's: two of them, in all) fail when the card is asked for more; run alone they pass"),
        "Memory tests (the game's: two of them, in all) fail when the card is asked for more"
    );
    assert_eq!(short("A short one: said whole."), "A short one: said whole");
    let long = short(&"word ".repeat(60));
    assert!(long.ends_with("word\u{2026}") && long.chars().count() < 132, "{long}");
}

#[test]
fn what_was_put_off_and_what_is_aimed_at_are_read_from_their_pages() {
    let page = "# Backlog\n\n### A map (Rust game)\n**Later**: a map of the\n`Rust game`.\n- One line,\n  and its end.\n- Another.\n\n### A page of the site\nOf the web alone.\n";
    let all = later(&[page.to_string()]);
    assert_eq!((all.len(), all[0].name.as_str(), all[0].text.as_str()), (1, "A map", "Later: a map of the Rust game.\n- One line, and its end.\n- Another."));
    let table = "# Fast\n\n## Budgets\n\n| What | Today, measured | Aim |\n| --- | --- | --- |\n| A frame | 14 ms ([how](a.md)) | **8 ms** |\n\n## Next\n| a | b | c |\n";
    let b = budgets(table);
    let frame = b.iter().find(|b| b.name == "A frame").expect("the row");
    assert_eq!((frame.measured.as_str(), frame.aim.as_str()), ("14 ms (how)", "8 ms"));
    assert!(!b.iter().any(|b| b.name == "a" || b.name.contains("--")), "{b:?}");
}

#[test]
fn a_plan_is_read_from_the_pages_its_row_links_each_phase_as_they_say_it_stands() {
    let index = "# Plans\n\n| Plan | In plain words | Its phases | How it stands |\n|---|---|---|---|\n\
        | The sea | Waves | [steps](a/sea.md#the-steps-if-agreed), [how](a/sea/built.md) | Step 3 done. Left: the foam |\n\
        | The editor | A program | [phases](ed.md) | |\n| A line of another table | x |\n";
    let sea = "# The sea\n| 1 | not of it |\n\n## The steps, if agreed\n\n| | Step | Ends when | Time |\n|---|---|---|---|\n| 1 | **The waves**: by `wind` | they break ([why](b.md)) | 2 to 4 h. **Built** 2026-12-01 |\n\
        | 2 | The tide; twice a day | done when it turns | 3 h |\n| 3 | The glint | seen | under 1 h |\n| 4 | The depth | seen | in 2 |\n\n### Of it\nmore\n\n## After\n| 5 | No |\n";
    let built = "**Step 2, at work since Monday**: the tide. Step 4, done when it is seen; step 4 is not built.\n";
    let editor = "# 04. The editor\n\n## A1. The program\n\nIts window.\n\n1. **Not a phase**: a step.\n\n**Done when** it opens.\n\n## A2 to A4. The families\n\n**A2 and A3 built** the same day.\n\n\
        | Phase | Family |\n|---|---|\n| A2 | Grass |\n| A3 | Cacti |\n| A4 | Stones |\n\n## AT. The tiles\n\n**Done** on Tuesday.\n";
    let all = plans(index, |files| {
        assert_eq!(files, ["docs/a/sea.md", "docs/a/sea/built.md", "docs/ed.md"]);
        vec![sea.into(), built.into(), editor.into()]
    });
    let said = |k: usize| all[k].phases.iter().map(|p| (p.label.as_str(), p.name.as_str(), p.at())).collect::<Vec<_>>();
    assert_eq!((all.len(), all[0].name.as_str(), all[0].line.as_str(), all[0].said.as_str()), (2, "The sea", "Waves", "Step 3 done. Left: the foam"));
    assert_eq!(said(0), [("1", "The waves", At::Done), ("2", "The tide", At::Now), ("3", "The glint", At::Done), ("4", "The depth", At::Ahead)]);
    let waves = &all[0].phases[0];
    assert_eq!((waves.plain.as_str(), waves.ends.as_str(), waves.hours), ("by wind", "They break (why)", Some((2, 4))));
    assert_eq!(all[0].phases.iter().skip(1).map(|p| p.hours).collect::<Vec<_>>(), [Some((3, 3)), Some((0, 1)), None]);
    assert_eq!(said(1), [("A1", "The program", At::Ahead), ("A2", "Grass", At::Done), ("A3", "Cacti", At::Done), ("A4", "Stones", At::Ahead), ("AT", "The tiles", At::Done)]);
    let list = phases("One at a time.\n\n1. **The maker.** Its grower,\n   in leaf. **Built** in May.\n2. **A world's own.** By its star.\n\nThen:\n3. No.\n");
    assert_eq!(
        list.iter().map(|p| (p.name.as_str(), p.plain.as_str(), p.at())).collect::<Vec<_>>(),
        [("The maker", "Its grower, in leaf. Built in May.", At::Done), ("A world's own", "By its star.", At::Ahead)]
    );
    assert_eq!((all[1].phases[0].plain.as_str(), all[1].phases[0].ends.as_str()), ("Its window.\n1. Not a phase", "It opens."));
    let letters = phases("| Step | What | Hours |\n|---|---|---|\n| MPG | **The gate on the compass.** **Done** | 1 to 2 |\n| MP1 | One store of places | 3 |\n| MAPS | no step | 1 |\n");
    assert_eq!(letters.iter().map(|p| p.label.as_str()).collect::<Vec<_>>(), ["MPG", "MP1"]);
    let table = phases("| | What | When | Ends when |\n|---|---|---|---|\n| 1 | The reef | spring | it is seen |\n");
    assert_eq!((table[0].plain.as_str(), table[0].ends.as_str()), ("When: spring", "It is seen"));
    let ids = |t: &str| stated(t).into_iter().map(|(id, _)| id).collect::<Vec<_>>().join(" ");
    assert_eq!((ids("Steps 0 to 3 are done").as_str(), ids("in 3 h, 2 done"), ids("Items 1, 4 and 6 done")), ("3 0 1 2", String::new(), "6 4 1".into()));
    assert_eq!((ids("once weather 3 is done, the wind"), ids("Once A1 is done")), (String::new(), String::new()), "what is only waited for");
}

/// What a session wrote of a plan on its own branch is there at the next look, before it is merged; what its branch only has as it was says nothing.
#[test]
fn a_plan_is_told_as_a_branch_has_it_before_it_is_merged() {
    let f = Folder::new("early");
    let repo = f.0.join("repo");
    std::fs::create_dir_all(&repo).expect("a folder");
    let git = |args: &[&str]| {
        let own = ["-c", "user.name=a", "-c", "user.email=a@b.c", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"];
        let out = std::process::Command::new("git").arg("-C").arg(&repo).args(own).args(args).output().expect("git");
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    let index = |more: &str| format!("| Plan | Plain | Its phases | How it stands |\n|---|---|---|---|\n| The sea | Waves | [steps](sea.md) | |\n{more}");
    let sea = |one: &str, two: &str, more: &str| format!("| | Step | Ends when |\n|---|---|---|\n| 1 | The waves | {one} |\n| 2 | The tide | {two} |\n{more}");
    let write = |index: &str, sea: &str| {
        f.write("repo/docs/RUST_PLANS.md", index);
        f.write("repo/docs/sea.md", sea);
    };
    let commit = |words: &str| {
        git(&["add", "."]);
        git(&["commit", "-q", "-m", words]);
    };
    git(&["init", "-q", "-b", "rust-conversion"]);
    f.write("repo/rust/desk/Cargo.toml", "");
    write(&index(""), &sea("seen", "seen", ""));
    commit("The plan");
    let mut reading = overview::read::git::Reading::default();
    let mut said = || reading.read(&repo).plans.iter().flat_map(|p| p.phases.iter().map(|f| (p.name.clone(), f.label.clone(), f.at(), f.early)).collect::<Vec<_>>()).collect::<Vec<_>>();
    let one = |plan: &str, label: &str, at, early| (plan.to_string(), label.to_string(), at, early);
    assert_eq!(said(), [one("The sea", "1", At::Ahead, false), one("The sea", "2", At::Ahead, false)]);
    // A step done, one more and a new plan, on a branch.
    git(&["checkout", "-q", "-b", "claude/sea"]);
    f.write("repo/docs/reef.md", "1. **The coral.** Its arms.\n2. **The fish.** In it.\n");
    write(&index("| The reef | Coral | [steps](reef.md) | |\n"), &sea("**Done**", "seen", "| 3 | The foam | seen |\n"));
    commit("The waves");
    let early = [one("The sea", "1", At::Done, true), one("The sea", "2", At::Ahead, false), one("The sea", "3", At::Ahead, true)];
    let reef = |early| [one("The reef", "1", At::Ahead, early), one("The reef", "2", At::Ahead, early)];
    let told = said();
    assert_eq!(told[..3], early);
    assert_eq!(told[3..].iter().map(|t| (t.0.as_str(), t.1.as_str())).collect::<Vec<_>>(), [("The reef", "1"), ("The reef", "2")]);
    assert!(overview::read::git::Reading::default().read(&repo).plans[1].early, "a new one, told as such");
    // The trunk goes on meanwhile: the branch's old word for that step takes nothing back.
    git(&["checkout", "-q", "rust-conversion"]);
    write(&index(""), &sea("seen", "**Done**", ""));
    commit("The tide");
    let told = said();
    assert_eq!(told[..3], [early[0].clone(), one("The sea", "2", At::Done, false), early[2].clone()]);
    // Merged, all of it is the trunk's own.
    git(&["merge", "-q", "-X", "theirs", "--no-edit", "claude/sea"]);
    let told = said();
    assert!(told.iter().all(|t| !t.3) && told[3..] == reef(false), "{told:?}");
}

/// The plans' own page and those it links, as they are in this checkout.
#[test]
fn every_plan_named_in_the_docs_has_its_phases() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let page = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default().replace("\r\n", "\n");
    let all = plans(&page(INDEX), |files| {
        for f in files {
            assert!(root.join(f).exists(), "{INDEX} links {f}, which is not there");
        }
        files.iter().map(|f| page(f)).collect()
    });
    assert!(all.len() > 5, "{INDEX}: its table is not read");
    for p in &all {
        for f in &p.phases {
            println!("{} | {} {:?} {:?} {} | {} | {}", p.name, f.label, f.at(), f.hours, f.name, f.plain, f.ends);
        }
        // (The clock is one step.)
        assert!(!p.phases.is_empty(), "{}: no phase read of its page: does its link name the section that lists them?", p.name);
        assert!(p.phases.iter().all(|f| !f.name.is_empty()), "{}: a phase with no name", p.name);
    }
}

/// Whose each plan is: only the names written, and those written are of a plan there is.
#[test]
fn whose_a_plan_is_comes_from_the_docs_alone() {
    let said = |index: &str, page: &str| {
        hands(index, |files| {
            assert_eq!(files, ["docs/a/now.md"]);
            vec![page.into()]
        })
        .into_iter()
        .map(|h| format!("{} / {} / {}", h.plan, h.phase, h.who))
        .collect::<Vec<_>>()
    };
    let index = "| Plan | Its phases |\n|---|---|\n| The sea | [steps](a/sea.md) |\n\n## Who\n\n| Plan | Whose |\n|---|---|\n| Now | [by phase](a/now.md#them) |\n| The sea | Sea waves, World - Plants |\n| Reefs | |\n";
    let page = "| Phase | Whose | What |\n|---|---|---|\n| 1. The land | Sea waves | hills |\n| 2. The **suns** | | light |\n\n| Phase | What |\n|---|---|\n| 3. No | Sea waves |\n";
    assert_eq!(said(index, page), ["The sea /  / Sea waves", "The sea /  / World - Plants", "Now / The land / Sea waves"]);
    assert_eq!(hands("No table.", |_| panic!("no page to read")), []);

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let page = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default().replace("\r\n", "\n");
    let index = page(INDEX);
    let ours = hands(&index, |files| files.iter().map(|f| page(f)).collect());
    let named: Vec<String> = plans(&index, |files| files.iter().map(|f| page(f)).collect()).into_iter().map(|p| p.name).collect();
    assert!(ours.iter().any(|h| h.phase.is_empty()), "{INDEX}: its table of whose they are is not read: {ours:?}");
    for h in ours.iter().filter(|h| h.phase.is_empty()) {
        assert!(named.contains(&h.plan), "{INDEX}: no plan is called {:?}", h.plan);
    }
}

/// A session in a folder of the Rust game is one of its own; one elsewhere, only where the turns or the docs name it.
#[test]
fn a_session_elsewhere_is_told_of_once_it_is_named() {
    use overview::read::place::Place;
    let f = Folder::new("sessions");
    let now = overview::clock::now();
    let at = |name: &str| f.0.join(name).to_string_lossy().into_owned();
    f.write("repo/trees/sea/rust/desk/Cargo.toml", "");
    for (id, title, cwd) in [("1", "Sea waves", at("repo/trees/sea")), ("2", "Debug - Speed", at("repo")), ("3", "The web", at("repo"))] {
        let said = json!({"sessionId": id, "cliSessionId": format!("kept-{id}"), "title": title, "cwd": cwd, "lastActivityAt": now});
        f.write(&format!("app/one/claude-code-sessions/a/b/local_{id}.json"), &said.to_string());
    }
    let place = Place { app: f.0.join("app"), records: f.0.join("records"), turns: f.0.join("turns"), ..Place::of(&f.0.join("repo")) };
    let told = |names: &[&str]| {
        let names: Vec<String> = names.iter().map(|n| slug(n)).collect();
        let mut all: Vec<String> = overview::read::sessions::Reading::default().read(&place, &names, now).into_iter().map(|s| s.title).collect();
        all.sort();
        all
    };
    assert_eq!(told(&[]), ["Sea waves"]);
    assert_eq!(told(&["Debug - Speed"]), ["Debug - Speed", "Sea waves"]);
    // (One that has had a turn: the turns keep the name it goes by, under its record's id.)
    f.write("turns/names/kept-3", "web\n");
    let all = overview::read::sessions::Reading::default().read(&place, &[], now);
    let mut names: Vec<(&str, &str)> = all.iter().map(|s| (s.title.as_str(), s.name())).collect();
    names.sort();
    assert_eq!(names, [("Sea waves", "sea-waves"), ("The web", "web")]);
    // (Deleted in the app while the overview is open: gone at the next look, its title kept.)
    let mut open = overview::read::sessions::Reading::default();
    assert_eq!(open.read(&place, &[], now).len(), 2);
    std::fs::remove_file(f.0.join("app/one/claude-code-sessions/a/b/local_1.json")).expect("deleted");
    assert_eq!(open.read(&place, &[], now + 4000).iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["The web"]);
    assert_eq!(open.titles["kept-1"], "Sea waves");
}

#[test]
fn files_asked_of_git_together_come_apart_by_their_lengths() {
    assert_eq!(held("abc blob 4\né\n\n\nmain:x missing\nabd blob 2\nab\n", 3), ["é\n\n", "", "ab"]);
}

#[test]
fn git_tells_the_commits_and_the_branches_of_the_rust_game_alone() {
    let c = commits("abc\u{1f}100\u{1f}p1 p2\u{1f}Merge claude/plants (def), into rust-conversion: the bushes\nabd\u{1f}99\u{1f}p1\u{1f}The land: a rule\n");
    assert_eq!((c[0].merged.as_deref(), c[0].at, c[1].merged.as_deref()), (Some("claude/plants"), 100_000, None));
    let named = |words: &str| commits(&format!("a\u{1f}1\u{1f}p q\u{1f}{words}\n"))[0].merged.clone();
    assert_eq!(["Merge branch 'claude/sea' into rust-conversion", "Merge the sea's work", "The sea"].map(named), [Some("claude/sea".into()), Some(String::new()), Some(String::new())]);
    let b = branches(
        "claude/plants\u{1f}5\u{1f}a\u{1f}x\nmain\u{1f}5\u{1f}a\u{1f}x\nrebuild\u{1f}5\u{1f}a\u{1f}x\nclaude/rust-web-two\u{1f}5\u{1f}a\u{1f}x\nclaude/rust-into-rebuild\u{1f}5\u{1f}a\u{1f}x\nclaude/rust-plants\u{1f}5\u{1f}a\u{1f}x\n",
    );
    assert_eq!(b.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["claude/plants", "claude/rust-plants"]);
}

#[test]
fn what_each_merge_brought_is_told_of_it_alone() {
    // The trunk t0..t3; a branch a1, a2 merged by t1, then went on: it took t1 in (am), a3, merged by t3.
    let line = |id: &str, at: i64, parents: &str| format!("{id}\u{1f}{at}\u{1f}{parents}\u{1f}{id} says\n");
    let mut trunk = commits(&[line("t3", 9, "t2 a3"), line("t2", 6, "t1"), line("t1", 4, "t0 a2"), line("t0", 1, "z")].concat());
    let all = commits(
        &[line("t3", 9, "t2 a3"), line("a3", 8, "am"), line("am", 7, "a2 t1"), line("t2", 6, "t1"), line("t1", 4, "t0 a2"), line("a2", 3, "a1"), line("a1", 2, "t0")].concat(),
    );
    let with = brought(&mut trunk, &all);
    let of = |k: usize| trunk[k].brought.iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
    assert_eq!([of(0), of(1), of(2), of(3)], [vec!["a3"], vec![], vec!["a2", "a1"], vec![]]);
    assert_eq!(["am", "a1", "t2"].map(|id| with.get(id).copied()), [Some(0), Some(2), Some(1)]);
}

#[test]
fn the_folder_of_each_branch_and_the_files_written_there_are_gits_own() {
    let t =
        trees("worktree Q:/repo\nHEAD ab\nbranch refs/heads/rebuild\n\nworktree Q:/trial\nHEAD cd\ndetached\n\nworktree Q:/repo/w/sea\nHEAD ef\nbranch refs/heads/claude/sea\n");
    assert_eq!(
        t.into_iter().map(|(b, p)| (b, p.to_string_lossy().into_owned())).collect::<Vec<_>>(),
        [("claude/sea".to_string(), "Q:/repo/w/sea".to_string()), ("rebuild".to_string(), "Q:/repo".to_string())]
    );
    assert_eq!(names(" M rust/a.rs\nR  rust/b.rs -> rust/c.rs\n?? \"docs/d e.md\"\n"), ["rust/a.rs", "rust/c.rs", "docs/d e.md"]);
}

#[test]
fn what_is_told_is_added_to_what_was_brought() {
    let plan = json!({"dials": [{"name": "Finishing the game", "phases": []}, {"name": "The first plan", "phases": [
        {"n": 1, "name": "Land", "lo": 2, "hi": 4, "steps": [{"id": "p1-01", "name": "one", "state": "done"}, {"id": "p1-02", "name": "two", "state": "todo"}]}]}],
        "waits": [{"id": "w1", "at": 1, "who": "sea", "text": "Look at it"}], "figures": [{"name": "A frame", "is": 9.0, "was": 12.0, "unit": "ms"}]});
    let since = [
        json!({"at": 10, "who": "sea", "step": "p1-02", "state": "now", "note": "half"}),
        json!({"at": 13, "who": "sea", "ask": "Which blue?", "id": "t1"}),
        json!({"at": 14, "who": "sea", "settled": "w1"}),
        json!({"at": 15, "who": "sea", "figure": "A frame", "is": 7.5, "unit": "ms"}),
    ];
    let t = told(&plan, &since);
    let land = &t.plans[0].phases[0];
    assert_eq!((t.plans.len(), t.plans[0].name.as_str(), land.part(), land.steps[1].at), (1, "The first plan", 0.5, At::Ahead), "steps are told no more; the sum is made of the plans");
    assert_eq!(t.waits.iter().map(|w| (w.id.as_str(), w.to_try)).collect::<Vec<_>>(), [("t1", false)]);
    assert_eq!((t.figures.len(), t.figures[0].is, t.figures[0].was), (1, 7.5, Some(9.0)));
}

#[test]
fn a_title_and_a_report_are_cut_to_plain_words() {
    assert_eq!(slug("Load time: 2nd try"), "load-time-2nd-try");
    assert_eq!(bare("**Done**: see [the page](docs/a.md) and `x`. \u{23ce} More."), "Done: see the page and x.");
}

/// A run's own log, two seconds a line, read on as it is written; and the log of a report from before there was one.
#[test]
fn a_run_of_the_game_is_read_from_its_log_as_it_is_written() {
    use overview::read::runs::{End, Reading};
    const GB: u64 = 1 << 30;
    let at = overview::clock::now() - 60_000;
    let f = Folder::new("runs");
    let stretch = |t: f64, frames: u32, sky: f64| {
        format!(
            "{}\n",
            json!({"t": t, "for": 2.0, "frames": frames, "longest": 20.0 + t, "world": "3000", "high": 1.7, "foot": true,
        "times": [[10.0, frames - 1], [20.0 + t * 10.0, 1]], "card": [["sky", sky], ["the land", 3.0]], "work": 2.5, "wait": 1.0, "cpu": [["drawn", 4.0]], "ram": [2 * GB, 32 * GB], "vram": [GB, 8 * GB]})
        )
    };
    let head = format!("{}\n{}\n", json!({"at": at, "t": 1.0, "who": "a trial", "size": [1600, 900], "facts": {"world": "3000", "card": "one"}}), json!({"t": 4.5, "first": true}))
        + &stretch(6.5, 4, 90.0)
        + &format!("{}\n", json!({"t": 6.6, "late": 900.0, "of": [["pages", 890.0]]}))
        + &stretch(12.5, 60, 30.0);
    let name = ".claude/worktrees/sea/rust/logs/runs/1.jsonl";
    let last = stretch(18.5, 40, 3.0);
    let (whole, cut) = last.split_at(30);
    f.write(name, &(head.clone() + &stretch(16.5, 120, 1.0) + whole));
    f.write(
        ".claude/worktrees/old/rust/logs/fault-1.txt",
        "Stargate Galaxy, a fault\nfault: the run did not end\nafter: 40.0 s\nworld: 7\ncard: two\nlog:\n      \
2.100 s  3 frames a second, the land 80.0 ms, 1.7 m up, on foot\n      12.000 s  9 frames a second, the land 80.0 ms, 1.7 m up, on foot\n      12.500 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n      13.000 s  60 frames a second, the land 4.0 ms, 2.5 km up\n      13.100 s  the card was lost\n",
    );
    f.write(".claude/worktrees/old/rust/logs/fault-2.txt", "Stargate Galaxy, a fault\nfault: one\nafter: 1.0 s\nlog:\n");
    let mut r = Reading::default();
    let now = overview::clock::now();
    let kept = f.0.join("runs.jsonl");
    let all = r.read(&f.0, &kept, true, now).to_vec();
    assert_eq!(all.len(), 2, "one that tells of no frame is left out");
    let sea = all.iter().find(|r| r.tree == "sea").expect("its run");
    assert_eq!(
        (sea.points.len(), sea.first, sea.at, sea.world.as_str(), sea.size, sea.end),
        (1, Some(4.5), at - 1000, "3000", [1600, 900], End::None),
        "a line cut short waits for its end; what came before the world was settled counts for nothing"
    );
    assert_eq!((sea.points[0].rate, sea.points[0].card, sea.points[0].ram, sea.points[0].vram), (60.0, 4.0, 2.0, 1.0));
    let old = all.iter().find(|r| r.tree == "old").expect("its report");
    assert_eq!((old.old, old.points.len(), old.rate(), old.points[1].high, old.points[0].foot, old.said.len()), (true, 2, 45.0, 2500.0, true, 1));

    let late = json!({"t": 19.0, "late": 312.0, "of": [["pages", 250.0]]});
    f.write(name, &(head + &stretch(16.5, 120, 1.0) + whole + cut + &format!("{late}\n{}\n", json!({"t": 19.5, "end": true}))));
    let all = r.read(&f.0, &kept, false, now).to_vec();
    let sea = all.iter().find(|r| r.tree == "sea").expect("its run");
    assert_eq!((sea.points.len(), sea.rate(), sea.longest, sea.end), (2, 40.0, 312.0, End::Well));
    assert_eq!(sea.card, [("the land".to_string(), 3.0), ("sky".to_string(), 1.5)], "a mean over its frames, the greatest first");
    assert_eq!((sea.late[0].took, sea.late[0].of[0].0.as_str(), sea.lates()), (312.0, "pages", 1));
    assert_eq!(sea.rates().map(|r| r.map(f32::round)), [Some(40.0), Some(5.0), Some(5.0)], "its frames' own times, both stretches of them");

    // Over, it is kept: its checkout may go. It is told the same, by this reading and by one begun anew.
    assert!(!kept.exists(), "none is over yet");
    let was = sea.clone();
    let told = |all: &[std::sync::Arc<overview::read::runs::Run>]| {
        let r = all.iter().find(|r| r.tree == "sea").expect("kept").clone();
        assert_eq!((r.as_ref(), &r.times, &r.late, &r.card, &r.facts, &r.points), (was.as_ref(), &was.times, &was.late, &was.card, &was.facts, &was.points));
        assert_eq!((r.first, r.size, r.world.as_str(), r.time, r.longest), (was.first, was.size, "3000", was.time, was.longest));
        all.len()
    };
    let later = now + 60_000;
    assert_eq!(told(r.read(&f.0, &kept, true, later)), 2);
    assert_eq!(told(r.read(&f.0, &kept, true, later + 1)), 2);
    let page = std::fs::read_to_string(&kept).expect("kept");
    assert_eq!(page.lines().count(), 2, "each once");
    std::fs::remove_dir_all(f.0.join(".claude")).expect("the checkouts gone");
    assert_eq!(told(Reading::default().read(&f.0, &kept, true, later)), 2);
    assert_eq!(std::fs::read_to_string(&kept).expect("still there"), page);
}

/// A run that stopped on a fault says so in its own log, and what it tells of what was done is no fault of the reading's.
#[test]
fn a_run_that_failed_is_told_as_one() {
    use overview::read::runs::Reading;
    let f = Folder::new("failed");
    let now = overview::clock::now();
    let lines = [
        json!({"at": now, "t": 0.0, "first": true}),
        json!({"computer": {"threads": 16}, "version": "0.1.0", "fresh": true, "t": 0.1}),
        json!({"settings": {"graphics.trees": "Low"}, "t": 0.2}),
        json!({"loaded": 9.0, "world": "3000", "steps": [["its trees", 0.0, 9.0]], "t": 9.0}),
        json!({"did": "taken off", "t": 12.0}),
        json!({"t": 14.0, "for": 2.0, "frames": 100, "world": "3000"}),
        json!({"fault": "Stargate Galaxy, a fault", "t": 15.0}),
        json!({"end": false, "how": "a fault", "t": 15.0}),
    ];
    f.write(".claude/worktrees/sea/rust/logs/runs/1.jsonl", &lines.map(|l| l.to_string() + "\n").concat());
    // (The one that may be sent is the same run told again.)
    f.write(".claude/worktrees/sea/rust/logs/sent/1.jsonl", &lines.map(|l| l.to_string() + "\n").concat());
    let all = Reading::default().read(&f.0, &f.0.join("runs.jsonl"), true, now).to_vec();
    assert_eq!(all.iter().map(|r| (r.end, r.points.len(), r.frames)).collect::<Vec<_>>(), [(End::Fault, 1, 100.0)]);
}

/// Two reports of one run are one; and what is kept stays within its bounds while the overview is open, not only as it starts.
#[test]
fn the_runs_kept_are_the_newest_and_each_once() {
    use overview::read::kept::{MANY, MOST};
    use overview::read::runs::Reading;
    let f = Folder::new("many");
    let now = overview::clock::now();
    let kept = f.0.join("runs.jsonl");
    let line = |k: usize| json!({"path": format!("Q:/{k}.jsonl"), "at": k, "last": k + 1, "from": 0.0, "points": [[1.0, 60.0, 60.0]]}).to_string() + "\n";
    f.write("runs.jsonl", &(0..MANY).map(line).collect::<String>());
    let report = |after: &str, more: &str| format!("Stargate Galaxy, a fault\nfault: one\nafter: {after} s\nworld: 7\nlog:\n      1.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n      12.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n{more}");
    f.write(".claude/worktrees/old/rust/logs/fault-1.txt", &report("1.0", ""));
    f.write(".claude/worktrees/old/rust/logs/fault-2.txt", &report("1.0", "      13.000 s  30 frames a second, the land 8.0 ms, 1.7 m up, on foot\n"));
    let mut r = Reading::default();
    let all = r.read(&f.0, &kept, true, now).to_vec();
    assert_eq!((all.len(), all.iter().filter(|r| r.old).map(|r| r.points.len()).collect::<Vec<_>>()), (MOST + 1, vec![2]), "the longer of the two");
    for k in 0..MANY - MOST {
        f.write(&format!(".claude/worktrees/sea/rust/logs/runs/{k}.jsonl"), &format!("{}\n{}\n", json!({"at": now, "t": 0.0, "first": true}), json!({"t": 14.0, "for": 2.0, "frames": 100})));
    }
    r.read(&f.0, &kept, true, now + 60_000);
    let lines = |f: &std::path::Path| std::fs::read_to_string(f).expect("kept").lines().count();
    assert!(lines(&kept) <= MOST, "{} lines kept", lines(&kept));
    let was = lines(&kept);
    r.read(&f.0, &kept, true, now + 60_001);
    assert_eq!(lines(&kept), was, "those let go are not taken up again");
}

/// Another time picked, or its page opened: said at once, though nothing new was read.
#[test]
fn what_is_asked_for_is_said_at_the_next_look() {
    use overview::read::place::Place;
    use overview::reader::{Reader, Want};
    use overview::view::runs::Span;
    let f = Folder::new("asked");
    let file = |n: &str| f.0.join(n);
    let place = Place {
        repo: f.0.clone(),
        turns: file("turns"),
        told: file("told"),
        issues: file("issues"),
        pasted: file("pasted"),
        runs: file("runs.jsonl"),
        web: file("web"),
        app: file("app"),
        records: file("records"),
        own: true,
        small: false,
    };
    let (mut reader, now) = (Reader::default(), overview::clock::now());
    assert!(reader.look(&place, now).is_some_and(|v| v.runs.is_none()), "nobody asks for the runs");
    assert!(reader.look(&place, now + 10).is_none(), "nothing new");
    for span in [Span::Week, Span::Today] {
        reader.ask(Want { runs: Some(span), ..Want::default() });
        assert_eq!(reader.look(&place, now + 20).and_then(|v| v.runs).map(|r| r.span), Some(span));
    }
    reader.ask(Want { turns: Some(Span::Today), ..Want::default() });
    assert!(reader.look(&place, now + 30).is_some_and(|v| v.past.is_some() && v.runs.is_none()));
}

/// How many frames a second the slowest of them make: a hundredth, a thousandth, one at least; the share of them in each step.
#[test]
fn the_slowest_frames_tell_of_the_stutters() {
    use overview::read::paces::Times;
    let of = |v: serde_json::Value| Times::of(Some(&v));
    let t = of(json!([[16.0, 989], [40.0, 10], [500.0, 1]]));
    let round = |v: Option<f32>| v.map(f32::round);
    assert_eq!((t.frames(), round(t.slowest(100)), round(t.slowest(1000))), (1000, Some(12.0), Some(2.0)), "ten frames in 860 ms; one in 500");
    assert_eq!(of(json!([[20.0, 3]])).slowest(1000), Some(50.0), "of a few frames, the slowest one");
    assert_eq!(Times::default().slowest(100), None, "not known is not told");
    assert_eq!(t.shares().map(|s| (s * 1000.0).round()), [989.0, 0.0, 0.0, 10.0, 1.0]);
    let mut more = of(json!([[40.0, 5], [12.0, 1]]));
    more.add(&t);
    assert_eq!(more, Times::all([&t, &of(json!([[12.0, 1], [40.0, 5]]))].into_iter()));
    assert_eq!((more.frames(), more.told()), (1006, json!([[12.0, 1], [16.0, 989], [40.0, 15], [500.0, 1]])));
}

/// One plan is pinned at a time, and let go.
#[test]
fn one_plan_is_pinned_at_a_time() {
    let f = Folder::new("pinned");
    let mut r = told::Reading::default();
    assert_eq!(r.read(&f.0).pinned, None);
    for plan in [Some("The tide"), Some("Reefs"), None] {
        told::pin(&f.0, plan).expect("written");
        assert_eq!(r.read(&f.0).pinned.as_deref(), plan);
    }
}

/// Each answer is counted once, though a record says it on several lines and a copied conversation says it again; what is added is read alone; the sums
/// are kept, and outlive the records.
#[test]
fn an_answer_s_tokens_are_counted_once_and_kept() {
    use overview::read::place::Place;
    use overview::read::tokens::Reading;
    let f = Folder::new("tokens");
    let now = overview::clock::now();
    let repo = f.0.join("repo");
    let project: String = repo.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let place = Place { records: f.0.join("records"), told: f.0.join("told"), ..Place::of(&repo) };
    std::fs::create_dir_all(&place.told).expect("a folder");
    let line = |id: &str, written: i64, helper: bool| {
        let usage = json!({"input_tokens": 1, "cache_creation_input_tokens": 9, "cache_creation": {"ephemeral_1h_input_tokens": 6}, "cache_read_input_tokens": 50, "output_tokens": written});
        json!({"type": "assistant", "effort": "high", "timestamp": "2026-12-23T05:16:38.809Z", "isSidechain": helper, "message": {"id": id, "model": "claude-opus-5-6", "usage": usage}}).to_string() + "\n"
    };
    let one = format!("records/{project}/one.jsonl");
    let first = format!("{}{}{}", line("m1", 5, false), line("m1", 5, false), line("m2", 7, false));
    f.write(&one, &first);
    f.write(&format!("records/{project}--claude-worktrees-sea/two.jsonl"), &format!("{}{}", line("m1", 5, false), line("m3", 11, false)));
    f.write(&format!("records/{project}/one/subagents/agent-1.jsonl"), &line("m4", 100, true));
    f.write("records/another/three.jsonl", &line("m5", 1000, false));
    let sums = |t: &overview::read::tokens::Tokens| {
        let of = |helper: bool| t.by.iter().filter(|(o, _)| o.helper == helper).map(|(_, s)| s.written).sum::<i64>();
        (of(false), of(true), t.by.values().map(|s| (s.fresh(), s.again, s.answers)).fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2)))
    };
    let names = std::collections::BTreeMap::from([("one".to_string(), "Sea waves".to_string())]);
    let mut reading = Reading::default();
    assert_eq!(sums(reading.read(&place, &names, now)), (23, 100, (40, 200, 4)));
    f.write(&one, &(first + &line("m6", 2, false)));
    assert_eq!(sums(reading.read(&place, &names, now + 20 * overview::clock::MINUTE)), (25, 100, (50, 250, 5)));
    let of = |s: &overview::read::tokens::Spent| (s.hour, s.five, s.plain);
    let by = &reading.read(&place, &names, now).by;
    assert_eq!(by.values().map(of).fold((0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2)), (30, 15, 5), "kept an hour, five minutes, not at all");
    assert!(by.keys().all(|o| o.effort == "high" && !o.fast && !o.large && !o.old));
    // Kept by the version before: made anew from the records; of a session that has none left, as it was, with no price.
    let v1 = json!({"by": [[0, "one", "claude-opus-5-6", false, 900, 900, 900, 900], [0, "lost", "claude-opus-5-6", false, 8, 70, 6, 2]], "names": {"lost": "Old"}, "read": {}, "seen": ""});
    let before = Place { told: f.0.join("before"), ..Place { records: place.records.clone(), ..Place::of(&repo) } };
    f.write("before/tokens.json", &v1.to_string());
    let mut anew = Reading::default();
    let told = anew.read(&before, &names, now);
    assert_eq!(sums(told), (31, 100, (58, 320, 7)));
    let lost = told.by.iter().find(|(o, _)| o.who == "lost").expect("it stays");
    assert_eq!((overview::read::prices::cost(lost.0, lost.1), told.names["lost"].as_str()), (None, "Old"));
    std::fs::remove_dir_all(&place.records).expect("gone");
    let mut again = Reading::default();
    let told = again.read(&place, &std::collections::BTreeMap::new(), now);
    assert_eq!((sums(told), told.names["one"].as_str()), ((25, 100, (50, 250, 5)), "Sea waves"));
}

/// How long all this computer's records take to be read, a look at a time, and their sums: run by hand (`--ignored --nocapture`), it checks nothing.
/// What it keeps goes in the folder `TOKENS_TOLD`.
#[test]
#[ignore = "reads some 12 GB"]
fn every_record_of_this_computer_is_read() {
    use overview::read::place::Place;
    use overview::read::tokens::{Reading, Spent};
    let (Some(place), Some(told)) = (Place::found(), std::env::var_os("TOKENS_TOLD")) else { return };
    let place = Place { told: told.into(), ..place };
    let (mut reading, mut now, mut longest, begun) = (Reading::default(), overview::clock::now(), 0, std::time::Instant::now());
    for look in 1.. {
        let at = std::time::Instant::now();
        let read = reading.read(&place, &std::collections::BTreeMap::new(), now);
        longest = longest.max(at.elapsed().as_millis());
        now += overview::clock::MINUTE;
        if read.part.is_none() && look > 3 {
            let mut all = Spent::default();
            read.by.values().for_each(|s| all += *s);
            println!("{look} looks, {} ms in all, {longest} ms the longest: {all:?}", begun.elapsed().as_millis());
            break;
        }
    }
}
