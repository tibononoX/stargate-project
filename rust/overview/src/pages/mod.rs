//! The pages, and what is round them: the heading that moves the window, the pages' names, the keys.
mod alerts;
pub mod came;
pub mod computer;
pub mod game;
mod figures;
mod home;
pub mod inside;
pub mod issues;
pub mod jobs;
mod laptop;
pub mod large;
mod line;
pub mod openers;
mod order;
mod past;
pub mod plan;
pub mod players;
mod plans;
mod spending;
pub mod sessions;
pub mod telemetry;
mod together;
mod tokens;
mod switches;
mod ticket;
pub mod tips;
mod trends;
mod turns;

use std::collections::BTreeMap;
use std::path::PathBuf;

use egui::{Align2, Key, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::live::{Live, Watch};
use crate::opens::What;
use crate::parts;
use crate::pictures::Pictures;
use crate::read::Come;
use crate::read::issues::{Draft, State};
use crate::reader::Want;
use crate::view::{Person, View};
use crate::view::past::OVER;
use crate::view::runs::Span;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Home,
    Turns,
    Game,
    Sessions,
    Plans,
    Telemetry,
    Issues,
    Tokens,
}
/// What stands where something has not been read yet.
const READING: &str = "Reading…";
impl Page {
    /// What must have been read for it to be shown.
    fn needs(self) -> Come {
        match self {
            Page::Home | Page::Turns => Come::Turns,
            Page::Sessions | Page::Issues | Page::Telemetry | Page::Tokens => Come::Own,
            Page::Game | Page::Plans => Come::All,
        }
    }
    /// How closely the computer is looked at for it.
    pub fn watch(self) -> Watch {
        match self {
            Page::Turns => Watch::Shown,
            Page::Home => Watch::Dials,
            _ => Watch::Kept,
        }
    }
}
/// In the owner's own order (2026-12-24).
pub const PAGES: [(Page, &str, Key); 8] = [
    (Page::Home, "Overview", Key::Num1),
    (Page::Turns, "Turns", Key::Num2),
    (Page::Game, "Game", Key::Num3),
    (Page::Sessions, "Sessions", Key::Num4),
    (Page::Plans, "Plans", Key::Num5),
    (Page::Telemetry, "Telemetry", Key::Num6),
    (Page::Issues, "Issues", Key::Num7),
    (Page::Tokens, "Tokens", Key::Num8),
];

/// What the owner asked of the window by a click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Drag,
    PutAway,
    Full,
    Close,
    /// The Claude app, at its sessions that wait.
    Claude,
    /// The same, at one session, by its name there.
    Session(String),
    Open(What),
    /// One of those that wait, gone from here for good.
    Settle(String),
    /// What a notice opens: a page of the web or a folder.
    Page(String),
    /// The one plan the first page shows; none, the one followed now.
    Pin(Option<String>),
    /// The kinds of sessions whose jobs go sooner; none, all alike.
    Favour(Vec<String>),
    /// The turn of that number is put before all that wait.
    First(String),
    /// Those numbers are put before all that wait, in that order.
    Order(Vec<String>),
    /// The sessions in the order they go on where the plan has not enough for all, by their names in the Claude app.
    Rank(Vec<String>),
    /// How much of the plan is to be used by its end, percent.
    Goal(i64),
    /// The turns at the computer paused, or started again.
    Pause(bool),
    /// The game's hidden runs seen in a window, or not.
    Seen(bool),
    /// The sessions' open copies heard while one's window has the focus, or not.
    Heard(bool),
    /// The timings on, or off: gathered in line.
    Timings(bool),
    /// Those gathered by now let go, one after another.
    RunTimings,
    /// The laptop given jobs, or not.
    Laptop(bool),
    /// What came in with that commit is hidden from the friends' page, or shown there again.
    Hide(String, bool),
    /// How much of the computer they may take.
    Mode(crate::read::turns::Mode),
    /// A file or a picture, in the program Windows opens it with.
    Show(PathBuf),
    /// Files to add to a ticket, chosen from the disk.
    Files,
    Write(Writing),
}

/// What the owner writes of a ticket: a new one, no number; a state it is given; the short name of the session told of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Writing {
    pub n: Option<u32>,
    pub title: String,
    pub draft: Draft,
    pub to: Option<State>,
    pub tell: String,
}
impl Writing {
    /// What the session is told, once it is ticket `n`.
    pub fn note(&self, n: u32) -> String {
        let what = match (self.n, self.to) {
            (None, None) => "opened by the owner",
            (None, Some(_)) => "the owner has seen it mended: tick it in docs/BUGS.md",
            (_, Some(State::Fixed)) => "the owner says it is fixed, and has closed it",
            (_, Some(State::Dropped)) => "dropped by the owner",
            (_, Some(_)) => "not fixed, says the owner",
            (_, None) => "the owner has said more",
        };
        let words = if self.n.is_some() && !self.draft.text.trim().is_empty() { format!(": {}", self.draft.text.trim()) } else { String::new() };
        format!("Ticket {n}, \"{}\", {what}{words}. All of it: node F:/devWeb/stargate-react/scripts/issue.mjs show {n}", self.title.trim())
    }
}

/// What is shown of each page.
#[derive(Clone, Default)]
pub struct Shown {
    pub page: Page,
    /// All that waits, over the page's rest.
    pub all: bool,
    /// The plan opened, by its name (none, the first), and its phase.
    pub plan: Option<String>,
    pub phase: Option<usize>,
    /// Which issues, by their button; the words sought among them, what they are about (none, anything); the one opened, which the list is to go to.
    pub which: usize,
    pub sought: String,
    pub about: Option<String>,
    pub issue: Option<issues::Picked>,
    pub reveal: bool,
    /// The one after it in the list: opened once it is closed.
    pub next: Option<issues::Picked>,
    /// The ticket new to the owner that is open: new until it is left, or its mark would go before it is understood.
    pub reading: Option<String>,
    /// What is being written to the one opened, and what was to others, not sent yet.
    pub reply: Draft,
    pub replies: BTreeMap<u32, Draft>,
    /// A new ticket being written, and whose it is to be; none, whoever takes it.
    pub draft: Option<Draft>,
    pub whose: Option<Person>,
    /// Its first box is to be written in at once.
    pub focus: bool,
    /// A ticket is being written on the disk; why it couldn't be.
    pub busy: bool,
    pub failed: Option<String>,
    pub pictures: Pictures,
    /// The picture opened in the page's place.
    pub large: Option<large::Large>,
    /// Words are being written: the keys are theirs.
    pub typing: bool,
    /// The branch, or the commit of the trunk's, opened: its name.
    pub branch: Option<String>,
    /// The game's run opened, by its file, or what stands beside them, by its name; none, all of them together.
    pub run: Option<String>,
    /// Among the trends, the place whose runs are shown one by one; none, the most run.
    pub place: Option<String>,
    /// The time they are looked at over.
    pub span: Span,
    /// The time the turns are looked back on over, by its menu's line; how far down their page is, units, and how far it is to be taken.
    pub over: usize,
    /// How the game's page is looked at.
    pub game: game::Game,
    /// The same of the tokens; and whether what changed in them is looked at.
    pub used: usize,
    pub trends: bool,
    pub at: f32,
    pub down: Option<f32>,
    /// The places of the turns that run, side by side: since when each does, and whose.
    pub places: Vec<Option<(i64, String)>>,
    /// The same of the laptop's.
    pub far: Vec<Option<(i64, String)>>,
    /// The session picked, by its name in the Claude app.
    pub session: Option<String>,
    /// They are listed in the owner's order, not by name.
    pub ordered: bool,
    /// The computer's last two minutes; the processor's threads shown one by one.
    pub live: Live,
    pub threads: bool,
    pub asked: Vec<Asked>,
    /// The notices shown last, and when one last came, s.
    pub rang: (Vec<crate::view::alerts::Alert>, f64),
}

impl Shown {
    /// What the reader is to look at for the page shown.
    pub fn want(&self, folders: usize) -> Want {
        let on = |page: Page| self.page == page;
        Want {
            folders: if on(Page::Game) { folders } else { 0 },
            runs: if on(Page::Home) || on(Page::Game) { Some(Span::Today) } else { on(Page::Telemetry).then_some(self.span) },
            players: on(Page::Telemetry) && players::on(self.run.as_deref()),
            turns: on(Page::Turns).then(|| OVER[self.over.min(OVER.len() - 1)].0),
            tokens: on(Page::Tokens).then(|| OVER[self.used.min(OVER.len() - 1)].0),
        }
    }
    /// Whether the reader is to look at something else than `told`, which then says what.
    pub fn wants_else(&self, told: &mut Want) -> bool {
        let want = self.want(1);
        std::mem::replace(told, want) != want
    }
    /// Files handed to the window: the ticket being written has them, else the one opened, else a new one is begun with them.
    pub fn add(&mut self, files: impl IntoIterator<Item = PathBuf>) {
        if self.draft.is_none() && !(self.page == Page::Issues && matches!(self.issue, Some(issues::Picked::Ticket(_)))) {
            issues::begin(self, Draft::default());
        }
        self.page = Page::Issues;
        self.draft.as_mut().unwrap_or(&mut self.reply).files.extend(files);
    }
}

/// What the "?" says of the page shown.
pub fn help(page: Page) -> &'static str {
    match page {
        Page::Home => {
            "The essentials of every page; a heading opens its page, a line opens what it tells of. All of it is read from what is on this computer; the overview stops and deletes nothing.\n\n\
A bar in amber over every page: something to act on soon; under 30 GB free on F:, 10 on C:, too. Its cross takes it away.\n\n\
Waits for you: questions left open, tickets to review, things to try, sessions stopped with steps left. The cross takes one away from here and changes nothing for its session.\n\n\
The gate: the sum of every plan left, or the plan you pinned on the page Plans. A chevron locks at each ninth of it that is done, by its hours, in the order of the show; the ninth once all of it is.\n\n\
Telemetry and tokens are today's.\n\nThe icons: the newest finished game and Ascended Editor, built again first where they are behind, and the launcher. One already open comes to the front."
        }
        Page::Sessions => {
            "Every session of the Rust game, by the Claude app's own list, always in the same place, by name.\n\n\
Your order: who goes on first when the plan has not enough for all. Drag one to move it. Green: goes on. Amber: ends what it has in hand, then waits, and goes on by itself. Grey: at rest. What you ask of one is always done.\n\n\
In amber: it asks you something, has a turn at the computer, or waits for one. A lamp: at work. Two bars: stopped with steps left. A tick: nothing left.\n\n\
Today: over the line, the tokens it wrote each hour, the highest its busiest; under it, amber when it had the computer, faint while it waited, white where that failed.\n\n\
Its answer is its last one whole, under what you last told it. A line of its work or of what it did lately opens the page that has it."
        }
        Page::Turns => {
            "Two jobs run at once, a third while there is room (its padlock tells), a timing alone. Two run the game at most. A weight marks those that build; an open copy holds its turn until closed.\n\n\
Slower: 50 % of the processor, one game at a time, no timing. Slow: 75 %. Normal: all of it. It holds what runs already.\n\n\
Pause: what runs ends, nothing new starts until Start. Your own game goes first, alone.\n\n\
The laptop does a job of tests beside all that; its icon switches it off.\n\n\
Next in line: before the line of now, how long each has waited; after it, when it should run, how long. Drag one to move it.\n\n\
Jobs of a minute go first, until longer ones have waited 15. While a timing waits, only what should be over before it can start does.\n\n\
Bars: a job's steps and time.\n\n\
Looking back, below: a timing counts for two. This week: since your plan's reset.\n\n\
Task Manager counts raised speed: it tells more."
        }
        Page::Plans => {
            "At the left, every plan under its category, always in the same place; a click opens it. A lamp: a session at work on it. The gate, or Esc, goes back to all of them; the line on top of a plan says where it is.\n\n\
Finishing the game is the sum of every plan left. Shares and hours go by what was guessed; a phase nobody guessed counts as the mean of its plan's. A chevron locks at each ninth of the whole that is done.\n\n\
In a plan's bar, a piece a phase: green once done, amber in hand; in the plan opened, a click on one picks it. The pin puts a plan on the first page.\n\n\
All is read from the plans' own pages, seconds after a session commits them, on its own branch too: \"Done, to be merged\" is not in the game yet."
        }
        Page::Game => {
            "The game you play, the branch rust-conversion.\n\n\
What came in: the days from left to right; the wheel goes back. A card is a finished piece merged into it; a click opens it whole, one on its picture the picture.\n\n\
Lime: new since you last played, here or in a release, from the lime line on. The big number counts it and takes you there; a part's name beside it, to that part alone.\n\n\
Live: in the release your friends have, up to the green line; those before end at the thin ones. To come: in none yet; the amber number, by the page's name too, counts it and takes you to the line.\n\n\
Pictures: those its session showed you or handed over; many pieces have none.\n\n\
All work: the tools, the docs and small mends too. What is in it: what you can do or see today.\n\n\
On its way, at the foot: work not in the game yet; a click opens it."
        }
        Page::Issues => {
            "The tickets you and the sessions open. A new one is told to the session you choose, or to the one that looks after them; so is what you say of it. Either of you can close it, and open it again.\n\n\
Yours to check: what no session could check itself, why at its top. The amber number by the page's name: those of them you have not read yet, each marked New in the list until you go on to another.\n\n\
Always in the same order: the newest first, those closed by when they were. The search looks in their words, their numbers and all that was said.\n\n\
The bar: the way of a ticket, green for what is done, amber for where it is. A session's name under it opens that session.\n\n\
Words you leave unsent stay with their ticket. Its pictures, videos and logs are copied beside it, on this computer alone."
        }
        Page::Telemetry => {
            "56fps/23fps/4fps: the average; the slowest hundredth of the frames; the slowest thousandth, the stutters. Green from 60, lime from 45, amber from 30, red under. A dash: not known.\n\n\
Play alone counts: a world's load and its first 10 s are left out; so is a session's copy that waits for an order.\n\n\
Amber: played by you; the others are the sessions'. In the chart a bar is a run, from its 1% low up to its average; a click opens it.\n\n\
Now against before: each place's later runs against its earlier ones, like for like, yours apart. Under 3 % is steady; runs under 20 s are left out. Heavy jobs beside a run slow it too.\n\n\
Players: the runs of friends who said yes, 30 days at most, asked of the site while you look; in no other figure here.\n\nThis week: since your plan last started again. All stays on this computer."
        }
        Page::Tokens => {
            "Your plan's week: asked of the Claude app about once an hour, reckoned between by what the sessions cost. Bright: used. Dim: where the pace of now leads. White mark: an even pace. Green: your goal. Amber: it runs out too soon.\n\n\
The rest: what this project's sessions used, by their records here, at Anthropic's list prices. You are not billed by them.\n\n\
Than before: as long a time before; for This week, the last one. By what was done: an answer doing several things is under the heaviest.\n\n\
Written: what the model wrote, its thinking too. New to the model: sent for the first time. Read again: kept from before, sent with each answer.\n\n\
Conversation: the tokens it held at an answer, the mean. A merged piece: what a session cost between two merges, to be held against its own earlier ones.\n\nTrends: the time picked against as long a time before, else its later half against its earlier one."
        }
    }
}

/// The whole window; `full`, whether it takes the whole screen.
pub fn draw(ui: &mut Ui, v: &View, shown: &mut Shown, full: bool) {
    let screen = ui.max_rect();
    parts::fades_anew(ui.ctx());
    edge(ui.painter(), screen);
    if v.small {
        return small(ui, screen, v, shown, full);
    }
    keys(ui, shown);
    header(ui, Rect::from_min_max(screen.min + vec2(2.4, 0.9) * UNIT, pos2(screen.right() - 1.6 * UNIT, screen.top() + 3.3 * UNIT)), v, shown, full);
    let body = Rect::from_min_max(screen.min + vec2(2.8, 5.4) * UNIT, screen.max - vec2(2.8, 3.0) * UNIT);
    let body = alerts::draw(ui, body, &v.alerts, shown);
    // (Opened, it is at its top.)
    if shown.page != Page::Turns {
        (shown.at, shown.down) = (0.0, Some(0.0));
    }
    if shown.page != Page::Game {
        (shown.game.go, shown.game.at) = (came::Go::Now, None);
        shown.pictures.none_filled();
    }
    if let Some(l) = shown.large.clone() {
        large::draw(ui, body, &l, shown);
        let foot = pos2(screen.right() - 2.4 * UNIT, screen.bottom() - 1.3 * UNIT);
        let left = look::hint(ui.painter(), foot, "Esc", "back to the page", 0.85);
        if l.all.len() > 1 {
            look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Left Right", "the others", 0.85);
        }
        return;
    }
    shown.pictures.none_large();
    let read = shown.reading.take();
    match shown.page {
        Page::Home => home::draw(ui, body, v, shown),
        page if v.come < page.needs() => {
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| parts::none(ui, READING));
        }
        Page::Sessions => sessions::draw(ui, body, v, shown),
        Page::Turns => turns::draw(ui, body, v, shown),
        Page::Plans => plans::draw(ui, body, v, shown),
        Page::Game => game::draw(ui, body, v, shown),
        Page::Issues => issues::draw(ui, body, v, shown),
        Page::Telemetry => telemetry::draw(ui, body, v, shown),
        Page::Tokens => tokens::draw(ui, body, v, shown),
    }
    if let Some(name) = read.filter(|n| shown.reading.as_ref() != Some(n)) {
        shown.asked.push(Asked::Settle(name));
    }
    let foot = pos2(screen.right() - 2.4 * UNIT, screen.bottom() - 1.3 * UNIT);
    let opened = shown.page == Page::Game && (shown.branch.is_some() || shown.game.way);
    let within = plans::inside(shown);
    let left = look::hint(ui.painter(), foot, "Esc", if opened { "back" } else if within { "all plans" } else { "put it away" }, 0.85);
    let left = look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "1 to 8", "the pages", 0.85);
    if shown.page == Page::Sessions {
        look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Up Down", "the sessions", 0.85);
    }
    if plans::whole(shown) {
        look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Up Down", "the phases", 0.85);
    }
    if shown.page == Page::Issues {
        let left = look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Ctrl V", "paste a picture or files, or drop them here", 0.85);
        look::hint(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Up Down", "the tickets", 0.85);
    }
    if shown.page == Page::Game && !opened && shown.game.which != game::Which::Inside {
        look::hinted(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Turn", "Wheel", "through the days", 0.85);
    }
    if shown.page == Page::Turns && shown.at < 1.0 {
        look::hinted(ui.painter(), pos2(left - 1.2 * UNIT, foot.y), "Turn", "Wheel", "to look back", 0.85);
    }
    shown.typing = ui.ctx().text_edit_focused();
}

/// The laptop's own overview, all of it: its page, no other.
fn small(ui: &mut Ui, screen: Rect, v: &View, shown: &mut Shown, full: bool) {
    shown.page = Page::Turns;
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        shown.asked.push(Asked::PutAway);
    }
    header(ui, Rect::from_min_max(screen.min + vec2(2.4, 0.9) * UNIT, pos2(screen.right() - 1.6 * UNIT, screen.top() + 3.3 * UNIT)), v, shown, full);
    laptop::page(ui, Rect::from_min_max(screen.min + vec2(2.8, 5.4) * UNIT, screen.max - vec2(2.8, 3.0) * UNIT), v, shown);
    look::hint(ui.painter(), pos2(screen.right() - 2.4 * UNIT, screen.bottom() - 1.3 * UNIT), "Esc", "put it away", 0.85);
}

fn edge(p: &Painter, r: Rect) {
    let r = r.shrink(1.0);
    let mut edge = look::cut(r, 1.2 * UNIT);
    edge.push(edge[0]);
    p.add(egui::epaint::PathShape::line(edge, Stroke::new(2.0, look::FRAME)));
    for k in [0.3, 0.7] {
        let x = r.left() + r.width() * k;
        for y in [r.top() + 3.0, r.bottom() - 3.0] {
            p.hline(x - UNIT..=x + UNIT, y, Stroke::new(3.0, look::LINE));
        }
    }
}

fn keys(ui: &Ui, shown: &mut Shown) {
    // (Told of the picture before too: Escape has left the words by now.)
    if shown.typing || ui.ctx().text_edit_focused() {
        return;
    }
    let menu = egui::Popup::is_any_open(ui.ctx());
    ui.input(|i| {
        for (page, _, key) in PAGES {
            if i.key_pressed(key) {
                (shown.page, shown.all, shown.large) = (page, false, None);
            }
        }
        if let Some(l) = shown.large.as_mut().filter(|l| l.all.len() > 1) {
            for (key, on) in [(Key::ArrowLeft, false), (Key::ArrowRight, true)] {
                if i.key_pressed(key) {
                    l.step(on);
                }
            }
        }
        if i.key_pressed(Key::Escape) && !menu {
            // (What is opened over a page is shut first.)
            if shown.large.take().is_none() && !(shown.page == Page::Game && game::shut_one(shown)) && !plans::shut_one(shown) {
                if shown.all { shown.all = false } else { shown.asked.push(Asked::PutAway) }
            }
        }
    });
}

/// What stands over a page's name, and why: tickets to look at; how much of the game is to come live (the owner, 2026-12-26: "Show a "+191" on the game tab title"); the plan, if it warns.
pub fn mark(page: Page, v: &View) -> Option<(String, String)> {
    match page {
        Page::Issues => Some(v.counts.new).filter(|n| *n > 0).map(|n| (if n > 9 { "9+".into() } else { n.to_string() }, issues::news(v))),
        Page::Game => v.tree.live.as_ref().filter(|l| l.to_come > 0).map(|l| (format!("+{}", l.to_come), format!("{} to come live: not in {} yet", l.to_come, l.when))),
        Page::Tokens => v.week.as_ref().filter(|w| w.warns()).map(|w| ("!".into(), format!("Your plan: {}", w.says))),
        _ => None,
    }
}

fn header(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown, full: bool) {
    // (The row moves the window, as a title bar would: first, so what lies on it is pointed at before it.)
    let bar = ui.interact(r, ui.scope_id().with("bar"), Sense::click_and_drag());
    if bar.double_clicked() {
        shown.asked.push(Asked::Full);
    } else if bar.drag_started() && !full {
        shown.asked.push(Asked::Drag);
    }
    let title = ui.painter().text(pos2(r.left(), r.center().y), Align2::LEFT_CENTER, if v.small { "STARGATE GALAXY // LAPTOP" } else { "STARGATE GALAXY // OVERVIEW" }, look::titled(1.25), look::CYAN);
    let mut x = title.right() + 3.0 * UNIT;
    for (page, name, _) in PAGES.into_iter().filter(|_| !v.small) {
        let words = parts::laid(ui.painter(), name, look::strong(1.15), look::SECOND, r.width(), 1);
        let place = Rect::from_min_size(pos2(x, r.top()), vec2(words.size().x + 1.6 * UNIT, r.height()));
        let seen = ui.interact(place, ui.scope_id().with(("tab", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        if seen.clicked() {
            (shown.page, shown.all, shown.large) = (page, false, None);
        }
        let on = shown.page == page;
        let colour = if on {
            look::WHITE
        } else if seen.hovered() {
            look::CYAN
        } else {
            look::SECOND
        };
        ui.painter().text(place.center(), Align2::CENTER_CENTER, name, look::strong(1.15), colour);
        // (Over its corner, in the room between two names: none moves as it comes and goes.)
        if let Some((mark, why)) = mark(page, v) {
            // (A long one in the middle of that room.)
            let middle = if mark.len() > 2 { 0.0 } else { 0.45 };
            parts::badge(ui.painter(), pos2(place.right() - middle * UNIT, place.top() + 0.1 * UNIT), &mark);
            seen.on_hover_ui(|ui| parts::tip(ui, &why));
        }
        if on {
            ui.painter().rect_filled(
                Rect::from_min_max(pos2(place.left() + 0.5 * UNIT, place.bottom() + 0.2 * UNIT), pos2(place.right() - 0.5 * UNIT, place.bottom() + 0.45 * UNIT)),
                0.0,
                look::CYAN,
            );
        }
        x = place.right();
    }
    if let Some(f) = v.far.as_ref().filter(|_| v.small) {
        laptop::joined(ui, pos2(x, r.center().y), f);
    }
    ui.painter().hline(r.left()..=r.right() - 0.8 * UNIT, r.bottom() + 0.45 * UNIT, Stroke::new(1.0, look::faded(look::LINE, 0.6)));
    let mut right = r.right();
    for (what, does) in [("close", Asked::Close), ("full", Asked::Full), ("away", Asked::PutAway)] {
        let place = Rect::from_min_max(pos2(right - 2.3 * UNIT, r.top()), pos2(right, r.bottom()));
        right = place.left();
        if corner(ui, place, what, full) {
            shown.asked.push(does);
        }
    }
    let mark = Rect::from_center_size(pos2(right - 1.2 * UNIT, r.center().y), vec2(1.3, 1.3) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(mark), |ui| look::help(ui, if v.small { laptop::HELP } else { help(shown.page) }));
    let hour = ui.painter().text(pos2(mark.left() - 1.0 * UNIT, r.center().y), Align2::RIGHT_CENTER, format!("{}  {}", v.day, v.hour), look::strong(1.15), look::LIME);
    if v.small {
        return;
    }
    if let Some(what) = openers::draw(ui, pos2(hour.left() - 1.6 * UNIT, r.center().y)) {
        shown.asked.push(Asked::Open(what));
    }
}

/// One of the window's three, lit where pointed at; whether it was clicked.
fn corner(ui: &mut Ui, r: Rect, what: &str, full: bool) -> bool {
    let seen = ui.interact(r, ui.scope_id().with(what), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::GLASS[1]);
    }
    let pen = Stroke::new(1.6, if seen.hovered() { look::CYAN } else { look::SECOND });
    let g = Rect::from_center_size(r.center(), vec2(0.75, 0.75) * UNIT);
    match what {
        "away" => {
            p.line_segment([g.left_bottom(), g.right_bottom()], pen);
        }
        "full" => {
            p.rect_stroke(if full { g.shrink(0.1 * UNIT) } else { g }, 0.0, pen, StrokeKind::Middle);
        }
        _ => {
            p.line_segment([g.left_top(), g.right_bottom()], pen);
            p.line_segment([g.right_top(), g.left_bottom()], pen);
        }
    }
    seen.clicked()
}
