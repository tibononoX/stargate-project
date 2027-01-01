//! Orders done on a program of the test's own: what it hears and when, by a clock of its own, 60 frames a second.
use std::path::PathBuf;

use super::look::Where;
use super::*;
use ui::told::Control;

#[derive(Default)]
struct Page {
    now: f64,
    frame: u32,
    heard: Vec<(u32, f64, Input)>,
    screen: Screen,
    /// Where it looks; what turned it is seen a frame after.
    way: [f64; 2],
    turned: [f64; 2],
    /// A bar's share, its button held on it.
    share: f64,
    at: [f64; 2],
    down: bool,
    waits_till: f64,
    asked: u32,
    /// Its "Lean" stands as far left as this share of where the pointer is: a view leaning after it.
    leans: f64,
    /// The button to be held for the mouse to turn it.
    by: Option<(Button, [f64; 2])>,
    /// A click in the view it waits for before the mouse turns it; a menu open, that has it.
    free: bool,
    menu: bool,
    /// Its lamp, that L lights.
    lamp: bool,
    /// Sat in a ship: its head's key to be tapped, or its stick, that turns it the faster the farther it is pushed (`spins`, degrees a second).
    sat: Option<Sat>,
    spins: [f64; 2],
    /// How many looks it let go of.
    looks: u32,
    /// Its ground comes in lower once.
    lower: bool,
}
fn control(id: u64, what: &str, name: &str, at: Option<[f32; 4]>) -> Control {
    Control { id, what: what.into(), name: name.into(), value: String::new(), row: String::new(), at, clicks: true, dimmed: false }
}
impl Page {
    fn new() -> Page {
        let mut p = Page::default();
        p.screen.controls = vec![
            control(1, "button", "Go", Some([100.0, 10.0, 40.0, 20.0])),
            control(2, "button", "Save", Some([200.0, 10.0, 40.0, 20.0])),
            control(3, "slider", "Height", Some([100.0, 100.0, 200.0, 10.0])),
            control(4, "button", "Far", None),
            control(5, "key", "Lean", None),
        ];
        p.screen.controls[1].dimmed = true;
        p.drawn();
        p
    }
    /// A frame ends: what it shows told.
    fn drawn(&mut self) {
        (self.frame, self.now) = (self.frame + 1, self.now + 1.0 / 60.0);
        if let Some(Sat::Stick(at, _)) = self.sat {
            // (It takes up its turn over a tenth of a second or so, and does not look higher than 20 degrees.)
            self.spins = [0, 1].map(|k| self.spins[k] + ([60.0, -40.0][k] * at[k] - self.spins[k]) / 8.0);
            self.way = [self.way[0] + self.spins[0] / 60.0, (self.way[1] + self.spins[1] / 60.0).min(20.0)];
        }
        let turned = std::mem::take(&mut self.turned);
        self.way = [0, 1].map(|k| self.way[k] + turned[k]);
        if self.down && (100.0..=110.0).contains(&self.at[1]) {
            self.share = ((self.at[0] - 100.0) / 200.0).clamp(0.0, 1.0);
        }
        if self.leans > 0.0 {
            // (A third of the way there each frame.)
            let at = self.screen.controls[4].at.get_or_insert([600.0, 200.0, 2.0, 2.0]);
            at[0] += (600.0 - (self.leans * self.at[0]) as f32 - at[0]) / 3.0;
        }
        self.screen.controls[2].value = format!("{:.0} cm", self.share * 1000.0);
    }
    fn buttons(&self) -> Vec<(bool, [f64; 2])> {
        let mut at = [0.0; 2];
        let mut out = Vec::new();
        for (_, _, i) in &self.heard {
            match i {
                Input::Pointer(p) => at = *p,
                Input::Button(_, down) => out.push((*down, at)),
                _ => {}
            }
        }
        out
    }
}
impl Drives for Page {
    fn hears(&mut self, i: Input) {
        match &i {
            Input::Mouse(_) if self.by.is_some() && !self.down => {}
            Input::Mouse([x, y]) if matches!(self.sat, Some(Sat::Stick(..))) => {
                let Some(Sat::Stick(at, most)) = &mut self.sat else { return };
                *at = [at[0] + x / *most, at[1] + y / *most].map(|v| v.clamp(-1.0, 1.0));
            }
            Input::Key { code: KeyCode::AltLeft, down: false, .. } => self.sat = None,
            Input::Mouse([x, y]) => self.turned = [self.turned[0] + x * 0.1, self.turned[1] - y * 0.1],
            Input::Pointer(at) => self.at = *at,
            Input::Button(_, down) => (self.down, self.free) = (*down, self.free && !*down),
            Input::Key { code: KeyCode::KeyL, down: true, .. } => self.lamp = !self.lamp,
            Input::Ask(_) => {
                self.screen.controls[3].at = Some([300.0, 300.0, 40.0, 20.0]);
                // (Two of its name: the one in sight is told first.)
                if self.screen.controls[0].name == "Far" {
                    self.screen.controls.swap(0, 3);
                }
            }
            _ => {}
        }
        self.heard.push((self.frame, self.now, i));
    }
    fn screen(&self) -> &Screen {
        &self.screen
    }
    fn size(&self) -> [u32; 2] {
        [800, 600]
    }
    fn facing(&self) -> Result<Facing, String> {
        if self.free {
            return Err("the mouse does not turn it".into());
        }
        Ok(Facing { way: self.way, each: [0.1, -0.1], by: self.by, sat: self.sat, open: false })
    }
    fn toward(&self, name: &str) -> Result<[f64; 2], String> {
        if name == "gate" { Ok([30.0 - self.way[0], 5.0 - self.way[1]]) } else { Err(format!("no \"{name}\"")) }
    }
    fn catches(&self) -> Result<Option<[f64; 2]>, String> {
        if self.menu { Err("a menu has the mouse".into()) } else { Ok(self.free.then_some([400.0, 300.0])) }
    }
    fn states(&self) -> Vec<State> {
        vec![("the page".into(), "shown".into()), ("the lamp".into(), if self.lamp { "lit" } else { "out" }.into())]
    }
    fn waits(&self) -> Option<String> {
        (self.now < self.waits_till).then(|| "its trees".into())
    }
    fn here(&mut self, all: bool) -> String {
        if all { "World 3000\nFrames: 60" } else { "World 3000" }.into()
    }
    fn does(&mut self, order: &Order, first: bool) -> Poll<Result<String, String>> {
        self.asked = if first { 1 } else { self.asked + 1 };
        match order {
            Order::Does(Command::Hour(_)) if self.asked == 3 => Poll::Ready(Ok("14:30".into())),
            Order::Does(Command::Hour(_)) => Poll::Pending,
            Order::Shot(to, _) if self.asked == 2 => Poll::Ready(Ok(to.display().to_string())),
            Order::Shot(..) => Poll::Pending,
            // (A look's: its eye there at the second frame.)
            Order::Eye(e) if e.place == Some(Where::By("the moon".into())) => Poll::Ready(Err("no \"the moon\" here".into())),
            Order::Eye(e) if e.told => Poll::Ready(Ok("Largest lake, 12 km\u{b2}\nseen from  spot \"3000 5N 6E\"".into())),
            Order::What(None) => Poll::Ready(Ok("a birch, 9.0 m tall, 12.1 m off".into())),
            Order::Eye(_) if self.asked == 2 => Poll::Ready(Ok(String::new())),
            Order::Eye(_) => Poll::Pending,
            Order::Level => Poll::Ready(Ok(if std::mem::take(&mut self.lower) { "its ground came in 2.0 m lower: put over it again".into() } else { String::new() })),
            Order::Looked => {
                self.looks += 1;
                Poll::Ready(Ok(String::new()))
            }
            Order::SheetOf(to, many) => Poll::Ready(Ok(format!("{}, {many} on it", to.display()))),
            _ => Poll::Ready(Err("not here".into())),
        }
    }
}

/// So many orders given in a file, done to their end: all that was answered (the short of it, where nothing was done).
fn answered_to(p: &mut Page, d: &mut Driver, text: &str) -> String {
    let all = d.files.folder.join("answer.txt");
    let _ = std::fs::remove_file(&all);
    let short = shortly(p, d, text);
    std::fs::read_to_string(&all).unwrap_or(short)
}
/// The same: the short of it.
fn shortly(p: &mut Page, d: &mut Driver, text: &str) -> String {
    let answer = d.files.folder.join("a.answer");
    let _ = std::fs::remove_file(&answer);
    std::fs::write(d.files.folder.join("a.orders"), text).expect("written");
    for _ in 0..60 * 60 {
        d.beat(p, p.now);
        p.drawn();
        if let Ok(said) = std::fs::read_to_string(&answer) {
            return said;
        }
    }
    panic!("no answer to {text}");
}
fn driver(name: &str) -> (Driver, PathBuf) {
    let folder = std::env::temp_dir().join(format!("stargate-driven-{name}-{}", std::process::id()));
    (Driver::new(&folder, Some("a test")).expect("driven"), folder)
}

#[test]
fn keys_are_held_as_long_as_asked_and_let_go_of() {
    let ((mut d, folder), mut p) = (driver("keys"), Page::new());
    let said = answered_to(&mut p, &mut d, "key W+Shift 0.5\nkey F6\nhold KeyD\n# a remark\nwait 0.2\nrelease");
    assert!(said.starts_with("done 5 of 5\nok"), "{said}");
    let of = |code: KeyCode| {
        let all: Vec<(u32, f64, bool)> =
            p.heard.iter().filter_map(|(k, s, i)| if let Input::Key { code: c, down, .. } = i { (*c == code).then_some((*k, *s, *down)) } else { None }).collect();
        let [(a, from, true), (b, to, false)] = all[..] else { panic!("{code:?}: {all:?}") };
        (b - a, to - from)
    };
    assert!((of(KeyCode::KeyW).1 - 0.5).abs() < 0.05 && (of(KeyCode::ShiftLeft).1 - 0.5).abs() < 0.05);
    let (frames, s) = of(KeyCode::F6);
    assert!(frames >= 2 && (0.06..0.12).contains(&s), "a tap is seen by a beat: {frames} frames, {s} s");
    assert!(of(KeyCode::KeyD).1 >= 0.2);
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn the_second_of_two_out_of_sight_is_still_the_one_clicked_once_in_view() {
    let ((mut d, folder), mut p) = (driver("second"), Page::new());
    p.screen.controls[0] = control(6, "button", "Far", None);
    let said = answered_to(&mut p, &mut d, "click \"Far\" 2");
    assert!(said.starts_with("done 1 of 1\n"), "{said}");
    assert_eq!(p.buttons(), [(true, [320.0, 310.0]), (false, [320.0, 310.0])]);
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn a_control_is_clicked_by_its_name_and_a_wrong_order_stops_the_rest() {
    let ((mut d, folder), mut p) = (driver("clicks"), Page::new());
    let said = answered_to(&mut p, &mut d, "click \"go\"\nclick \"Far\"\nhold W\nclick \"Save\"\nkey F6");
    assert!(said.starts_with("3 of 5 done; the 4th not: click \"Save\": ") && said.contains("dimmed") && said.contains("not done  key F6"), "{said}");
    assert_eq!(p.buttons(), [(true, [120.0, 20.0]), (false, [120.0, 20.0]), (true, [320.0, 310.0]), (false, [320.0, 310.0])], "the one out of sight brought into view first");
    assert!(d.held.keys.is_empty() && matches!(p.heard.last(), Some((_, _, Input::Key { code: KeyCode::KeyW, down: false, .. }))), "what was held let go of");
    let said = answered_to(&mut p, &mut d, "click \"No such\"");
    assert!(said.starts_with("0 of 1 done; the 1st not") && said.contains("nothing named \"No such\""), "{said}");
    let before = p.heard.len();
    let said = answered_to(&mut p, &mut d, "key F6\njump\nkey Hyper");
    assert!(said.starts_with("nothing done") && said.contains("line 2: jump") && said.contains("line 3") && p.heard.len() == before, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn the_view_turned_ends_where_it_was_asked() {
    let ((mut d, folder), mut p) = (driver("turns"), Page::new());
    p.way = [350.0, 0.0];
    let said = answered_to(&mut p, &mut d, "turn 40 -5 0.5");
    assert!((p.way[0] - 390.0).abs() < 0.06 && (p.way[1] + 5.0).abs() < 0.06, "{:?}", p.way);
    assert!(said.contains("facing 30.0\u{b0}, 5.0\u{b0} down"), "{said}");
    // (Where a button has to be held for it: held there, then let go of.)
    p.by = Some((Button::Right, [400.0, 300.0]));
    answered_to(&mut p, &mut d, "turn -30 0 0.2");
    assert!((p.way[0] - 360.0).abs() < 0.06 && !p.down, "{:?}", p.way);
    assert_eq!(p.buttons(), [(true, [400.0, 300.0]), (false, [400.0, 300.0])]);
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn from_a_seat_the_ship_is_turned_by_its_stick_or_the_head_once_it_is_free() {
    let ((mut d, folder), mut p) = (driver("sat"), Page::new());
    p.sat = Some(Sat::Stick([0.0; 2], 250.0));
    let said = shortly(&mut p, &mut d, "face \"gate\"\nhere");
    let still = |p: &Page| matches!(p.sat, Some(Sat::Stick(at, _)) if at.iter().all(|a| a.abs() < 1e-9));
    assert!(said.starts_with("done 2") && (p.way[0] - 30.0).abs() < 0.6 && (p.way[1] - 5.0).abs() < 0.6 && still(&p), "{:?}: {said}", p.way);
    // (Farther up than it goes: said so, let go of.)
    let said = answered_to(&mut p, &mut d, "turn -90 60");
    assert!(said.contains("as far as it goes") && (p.way[0] + 60.0).abs() < 1.0 && p.way[1] == 20.0 && still(&p), "{:?}: {said}", p.way);
    (p.sat, p.way) = (Some(Sat::Tap(KeyCode::AltLeft)), [0.0; 2]);
    let said = answered_to(&mut p, &mut d, "turn 40");
    assert!(said.contains("facing 40.0") && p.sat.is_none(), "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn after_a_wrong_order_the_list_goes_on_where_it_begins_anew() {
    let ((mut d, folder), mut p) = (driver("goes-on"), Page::new());
    // (The page does no `go` nor `world`: `hour` and `shot` alone.)
    let list = "shot a.png\nclick \"No such\"\nkey L\nhour 14.5\nsound Woods\nshot b.png\nwormhole Earth\nshot c.png";
    let said = shortly(&mut p, &mut d, list);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "2 of 8 done; the 2nd not: click \"No such\": nothing named \"No such\" on the screen (wrong.png); left with it: key L", "{said}");
    assert_eq!(lines[1..], ["the 5th not: sound Woods: not here (wrong-2.png); left with it: shot b.png", "the 7th not: wormhole Earth: not here (wrong-3.png); left with it: shot c.png", "a.png"], "{said}");
    assert!(!p.lamp && said.lines().count() < 10, "{said}");
    // (Told to stop at the first.)
    let said = shortly(&mut p, &mut d, &format!("stop at the first\n{list}\nclose"));
    assert!(said.starts_with("3 of 10 done; the 3rd not") && !said.contains("the 6th") && d.closes, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn on_another_world_than_was_meant_nothing_is_done_till_one_is_named() {
    let read = |l: &str| orders::read(l).expect(l).expect(l);
    let left = |failed: &str, list: &[&str]| {
        let left = list.iter().map(|l| (l.to_string(), read(l))).collect();
        let mut b = Batch { name: String::new(), left, many: 0, hand: None, answer: Answer::default(), was: Vec::new(), stops: false, alone: false, wrong: None, lacks: false };
        (b.leaves(read(failed).moves_world()), b.left.into_iter().map(|l| l.0).collect::<Vec<_>>())
    };
    let list = ["through", "hour 5", "go 1,2", "shot a.png", "world 3001", "go 3,4"];
    assert_eq!(left("world 3000", &list), (list[..4].iter().filter(|l| **l != "hour 5").map(|l| l.to_string()).collect(), vec!["hour 5".into(), "world 3001".into(), "go 3,4".into()]));
    assert_eq!(left("sit \"the pilot's seat\"", &["hour 5", "go 1,2"]), (vec![], vec!["hour 5".to_string(), "go 1,2".into()]));
    assert_eq!(left("sit \"the pilot's seat\"", &["through", "go 1,2", "close"]), (vec!["through".to_string(), "go 1,2".into()], vec!["close".into()]));
    assert_eq!(left("sit \"the pilot's seat\"", &["hour 5", "shot a.png"]).1.len(), 0);
}

#[test]
fn a_bar_is_moved_till_its_figure_is_the_one_asked() {
    let ((mut d, folder), mut p) = (driver("bars"), Page::new());
    let said = answered_to(&mut p, &mut d, "set \"Height\" 2.5\nset \"Height\" 40%");
    assert!(said.contains("set \"Height\" 2.5  ->  250 cm") && said.contains("40%  ->  4") && !p.down, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

/// What is expected is so or not, by its state, a figure, the words shown; one wrong has its picture taken, and all after it is done all the same.
#[test]
fn what_is_expected_is_told_right_or_wrong_and_the_list_goes_on() {
    let ((mut d, folder), mut p) = (driver("expects"), Page::new());
    let said = shortly(&mut p, &mut d, "expect \"Height\" under 1\nexpect \"Height\" over 1\nexpect \"Speed\" over 1\nset \"Height\" 2.5\nexpect \"Height\" about 2.5");
    assert!(said.starts_with("3 of 5 done") && said.contains("Height is 0, not over 1") && said.contains("no figure \"Speed\" here") && said.contains("wrong.png"), "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

/// One line, one picture (`look.rs`): its eye put there, all of it waited for, its height put right, taken; several, on one sheet; a wrong one costs its own alone.
#[test]
fn a_look_is_one_line_and_several_are_one_sheet() {
    let ((mut d, folder), mut p) = (driver("looks"), Page::new());
    p.waits_till = 1.0;
    let said = shortly(&mut p, &mut d, "look a.png 5,6 30 m north");
    assert!(p.now > 1.0 && said == "done 1 of 1\na.png\n" && p.looks == 1, "waited for: {said}");
    p.lower = true;
    let said = shortly(&mut p, &mut d, "look a.png 5,6 30 m north");
    assert!(said.contains("a.png; its ground came in 2.0 m lower"), "{said}");
    p.lower = true;
    let said = shortly(&mut p, &mut d, "look a.png 5,6 hours 6 13 19");
    assert!(said.contains("a.png, 3 on it") && said.contains("1 6 h: its ground came in 2.0 m lower") && !said.contains("13 h"), "the sheet, and what is to be said of one: {said}");
    let (from, said) = (p.now, shortly(&mut p, &mut d, "film a.png 4 every 0.5 5,6"));
    assert!(said.contains("a.png, 4 on it") && p.now - from > 1.5, "{said}");
    // (One it cannot do is said, let go of, and the next goes on: it says where itself.)
    p.looks = 0;
    let said = shortly(&mut p, &mut d, "look a.png \"the moon\"\nlook b.png 5,6");
    assert!(said.starts_with("1 of 2 done; the 1st not") && said.contains("no \"the moon\" here") && said.contains("b.png") && p.looks == 2, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn what_is_waited_for_and_what_the_program_does_itself_are_answered_when_done() {
    let ((mut d, folder), mut p) = (driver("waits"), Page::new());
    p.waits_till = 1.0;
    let said = answered_to(&mut p, &mut d, "wait settled\nhour 14.5\nhere\nscreen\nwait \"no such\" 0.3");
    assert!(p.now > 1.5 && said.contains("->  14:30") && said.contains("here  ->  World 3000") && said.contains("    button \"Go\" at 120,20"), "{said}");
    assert!(said.starts_with("4 of 5 done") && said.contains("no \"no such\" on the screen, after 0.3 s"), "{said}");
    p.waits_till = 1e9;
    let said = answered_to(&mut p, &mut d, "wait settled 0.5 or stop\nkey L");
    assert!(said.starts_with("0 of 2 done") && said.contains("still waited for: its trees"), "{said}");
    // (Else gone on, the picture saying what is not in.)
    let said = shortly(&mut p, &mut d, "wait settled 0.5\nshot a.png\nhere");
    assert_eq!(said, "done 3 of 3\nwait settled 0.5  ->  still waited for: its trees, after 0.5 s: gone on\na.png; not all in yet: its trees\nhere\n    World 3000\n    still waited for: its trees\n");
    assert!(!d.closes);
    assert!(answered_to(&mut p, &mut d, "close").starts_with("done 1 of 1") && d.closes, "answered before it shuts");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn a_folder_drives_one_program_alone() {
    let (d, folder) = driver("one");
    assert!(Driver::new(&folder, None).is_err_and(|e| e.contains("another program")) || cfg!(not(windows)));
    let ready = std::fs::read_to_string(folder.join("ready")).expect("read by who sends orders");
    assert!(ready.contains(&format!("pid: {}", std::process::id())) && ready.contains("who: a test"), "{ready}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn what_leans_away_from_the_pointer_is_pressed_where_it_comes_to_rest() {
    let ((mut d, folder), mut p) = (driver("leans"), Page { leans: 0.3, ..Page::new() });
    p.drawn();
    let said = answered_to(&mut p, &mut d, "click \"Lean\"\n");
    let pressed = p.buttons()[0].1;
    // (Where the pointer and the key are the same: 600 - 0.3 x, its middle a pixel on.)
    assert!(said.starts_with("done") && (pressed[0] - 601.0 / 1.3).abs() < 2.0, "{pressed:?}: {said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn a_thing_of_the_world_is_faced_by_its_name() {
    let ((mut d, folder), mut p) = (driver("faced"), Page::new());
    let said = answered_to(&mut p, &mut d, "turn 80 0\nface \"gate\"\nface \"moon\"\n");
    assert!((p.way[0] - 30.0).abs() < 0.1 && (p.way[1] - 5.0).abs() < 0.1 && said.contains("no \"moon\""), "{:?}: {said}", p.way);
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn the_view_is_clicked_by_itself_when_the_mouse_is_to_turn_it() {
    let ((mut d, folder), mut p) = (driver("caught"), Page { free: true, ..Page::new() });
    let said = answered_to(&mut p, &mut d, "turn 40 -5 0.2\nturn 10 0 0.1");
    assert!(said.starts_with("done 2 of 2") && (p.way[0] - 50.0).abs() < 0.1, "{:?}: {said}", p.way);
    assert_eq!(p.buttons(), [(true, [400.0, 300.0]), (false, [400.0, 300.0])], "clicked once, let go of");
    // (A menu open: said so, nothing clicked. The mouse moved over it all the same.)
    (p.free, p.menu) = (true, true);
    let said = answered_to(&mut p, &mut d, "mouse 10 0 0.1\nturn 10 0");
    assert!(said.starts_with("1 of 2 done") && said.contains("a menu has the mouse") && p.buttons().len() == 2, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn an_order_tells_what_it_changed_and_one_gone_wrong_where_one_is_with_a_picture() {
    let ((mut d, folder), mut p) = (driver("told"), Page::new());
    let said = answered_to(&mut p, &mut d, "key L\nkey K\nclick \"No such\"\nkey L");
    assert!(said.contains("key L  ->  the lamp: lit\n") && said.contains("key K\n") && !said.contains("the page"), "what changed, that alone: {said}");
    let end = said.split("click \"No such\"\n").nth(1).expect("it went wrong");
    assert_eq!(end, "    nothing named \"No such\" on the screen\n    World 3000\n    as it was: wrong.png\nnot done  key L\n");
    // (The next begins with what is so by then.)
    let said = answered_to(&mut p, &mut d, "key K\nhere\nhere all\nscreen \"height\"\nscreen \"moon\"");
    assert!(!said.contains("lamp") && said.contains("here  ->  World 3000\n") && said.contains("    Frames: 60\n"), "{said}");
    assert!(said.contains("screen \"height\"  ->  slider \"Height\"") && said.contains("->  no \"moon\" on the screen"), "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

/// A place found, and what one looks at, are the short answer's too: they were asked for.
#[test]
fn a_place_found_is_told_and_so_is_what_one_looks_at() {
    let ((mut d, folder), mut p) = (driver("finds"), Page::new());
    let said = answered_to(&mut p, &mut d, "find \"a lake\"\nwhat");
    assert!(said.contains("find \"a lake\"\n    Largest lake, 12 km\u{b2}\n    seen from  spot \"3000 5N 6E\"\n") && said.contains("what  ->  a birch, 9.0 m tall"), "{said}");
    assert_eq!(p.looks, 1, "the clock goes on after it");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
fn a_list_that_ends_in_close_closes_whatever_goes_wrong_before_it() {
    let ((mut d, folder), mut p) = (driver("closes"), Page::new());
    let said = answered_to(&mut p, &mut d, "key F6\njump");
    assert!(said.starts_with("nothing done") && !d.closes, "not asked to close, it stays: {said}");
    let said = answered_to(&mut p, &mut d, "click \"No such\"\nkey F6\nclose");
    assert!(said.starts_with("1 of 3 done") && said.contains("not done  key F6\n") && !said.contains("not done  close") && d.closes, "{said}");
    d.closes = false;
    let said = answered_to(&mut p, &mut d, "key F6\njump\nclose  # and then\n\n");
    assert!(said.starts_with("nothing done") && said.contains("line 2: jump") && said.ends_with(CLOSED) && d.closes, "{said}");
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn close_sent_alone_is_heard_while_a_list_is_in_hand() {
    let ((mut d, folder), mut p) = (driver("at-once"), Page::new());
    std::fs::write(folder.join("a.orders"), "hold W\nwait 50\nkey F6").expect("written");
    let mut frames = |d: &mut Driver, many: u32| {
        (0..many).for_each(|_| {
            let now = p.now;
            d.beat(&mut p, now);
            p.drawn();
        });
    };
    frames(&mut d, 30);
    assert!(d.doing().starts_with("wait 50 (2 of 3, 0:00)"), "{}", d.doing());
    // (Another list sent behind it waits its turn: `close` alone goes before.)
    std::fs::write(folder.join("b.orders"), "key F6\nclose").expect("written");
    std::fs::write(folder.join("c.orders"), "close\n").expect("written");
    frames(&mut d, 60);
    let told = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap_or_default();
    assert!(d.closes && d.rests().is_some() && d.held.keys.is_empty() && told("c.answer").starts_with("done 1 of 1"), "{}", told("c.answer"));
    assert!(told("a.answer").starts_with("closed at 2 of 3\n") && told("a.answer").ends_with("not done  wait 50\nnot done  key F6\n"), "{}", told("a.answer"));
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn left_with_no_order_it_closes_by_itself_later_if_told_to_stay() {
    let ((mut d, folder), mut p) = (driver("left"), Page::new());
    answered_to(&mut p, &mut d, "key F6");
    let from = p.now;
    d.beat(&mut p, from + LEFT - 1.0);
    assert!(!d.closes && d.doing() == "no order for 2:59, closes by itself at 3:00", "{}", d.doing());
    p.now = from + LEFT - 1.0;
    answered_to(&mut p, &mut d, "stay 10");
    let from = p.now;
    d.beat(&mut p, from + 590.0);
    assert!(!d.closes, "{}", d.doing());
    d.beat(&mut p, from + 601.0);
    assert!(d.closes);
    drop(d);
    std::fs::remove_dir_all(folder).expect("its folder let go of");
}
