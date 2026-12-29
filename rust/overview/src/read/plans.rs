//! The Rust game's plans, from the docs they are written in. docs/RUST_PLANS.md names each and links the pages of its phases; where a phase stands is
//! what its own row or heading says there, or a sentence of those pages ("Step 3, done").
use super::record::At;
use super::sessions::bare;
use super::told::{Gone, Phase, Plan, Under};

/// The page that names them.
pub const INDEX: &str = "docs/RUST_PLANS.md";

/// One of those "Finishing the game" is cut in: a heading there, "## 1. The land", and the line under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Category {
    pub n: i64,
    pub name: String,
    pub line: String,
}
/// What a heading of that page holds the plans of; none, where it is no heading of its second rank.
fn holds(line: &str) -> Option<(Under, &str)> {
    let text = line.strip_prefix("## ")?.trim();
    let numbered = text.split_once(". ").and_then(|(n, name)| Some((Under::Category(n.parse().ok()?), name)));
    Some(numbered.unwrap_or((if text.starts_with("Finished before") { Under::Before } else { Under::Nothing }, text)))
}
pub fn categories(index: &str) -> Vec<Category> {
    let mut out: Vec<Category> = Vec::new();
    let mut open = false;
    for l in index.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some((under, name)) = holds(l) {
            open = matches!(under, Under::Category(_));
            if let Under::Category(n) = under {
                out.push(Category { n, name: bare(name), line: String::new() });
            }
        } else if std::mem::take(&mut open) && !l.starts_with(['|', '#']) {
            out.last_mut().expect("just added").line = bare(l);
        }
    }
    out
}

/// A plan as its row there names it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listed {
    pub name: String,
    pub under: Under,
    pub line: String,
    /// The pages of its phases by their path, each with the section that lists them; no section, the whole page.
    pub pages: Vec<(String, String)>,
    pub said: String,
}
pub fn listed(index: &str) -> Vec<Listed> {
    let mut under = Under::Nothing;
    let rows = index.lines().filter_map(|l| {
        under = holds(l).map_or(under, |h| h.0);
        Some((under, cells(l).filter(|c| c.len() == 4 && c[2].contains("]("))?))
    });
    rows.map(|(under, c)| {
        let links = c[2].split("](").skip(1).filter_map(|l| l.split(')').next());
        let pages = links.map(|l| l.split_once('#').unwrap_or((l, ""))).map(|(file, at)| (format!("docs/{file}"), at.to_string())).collect();
        Listed { name: bare(c[0]), under, line: bare(c[1]), pages, said: bare(c[3]) }
    })
    .collect()
}

/// A session whose work a plan is, by its title, as the docs name it; of one phase of it, or, no phase named, of all of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hand {
    pub plan: String,
    pub phase: String,
    pub who: String,
}
/// Whose the plans are: the index's table with a column "Whose", a plan a row; where that links a page, the page's own says it phase by phase.
pub fn hands(index: &str, read: impl FnOnce(&[String]) -> Vec<String>) -> Vec<Hand> {
    let (apart, whole): (Vec<_>, Vec<_>) = whose(index).into_iter().partition(|(_, cell)| cell.contains("]("));
    let linked = |cell: &str| cell.split_once("](").and_then(|l| l.1.split([')', '#']).next()).map_or(String::new(), |file| format!("docs/{file}"));
    let files: Vec<String> = apart.iter().map(|(_, cell)| linked(cell)).collect();
    let pages = if files.is_empty() { Vec::new() } else { read(&files) };
    let mut out = Vec::new();
    let mut add = |plan: &str, phase: &str, cell: &str| {
        let names = cell.split(',').map(bare).filter(|who| !who.is_empty());
        out.extend(names.map(|who| Hand { plan: plan.into(), phase: phase.into(), who }));
    };
    for (plan, cell) in &whole {
        add(plan, "", cell);
    }
    for ((plan, _), page) in apart.iter().zip(&pages) {
        for (phase, cell) in whose(page) {
            let name = called(&phase).map_or(phase.as_str(), |(_, rest)| rest.trim_start_matches(['.', ',', ':', ' ']));
            add(plan, name, &cell);
        }
    }
    out
}
/// The rows of a page's tables that have a column "Whose": what each is of, and that column's words.
fn whose(page: &str) -> Vec<(String, String)> {
    let (mut out, mut head) = (Vec::new(), None);
    for l in page.lines() {
        match (cells(l), head) {
            (Some(c), None) => head = Some(c.iter().position(|c| *c == "Whose")),
            (Some(c), Some(Some(at))) => out.extend(c.get(at).map(|cell| (bare(c[0]), cell.to_string()))),
            (None, _) if !l.trim_start().starts_with('|') => head = None,
            _ => {}
        }
    }
    out
}

/// A table's line cut in its cells; none, not one, or the line under its head.
fn cells(line: &str) -> Option<Vec<&str>> {
    let inside = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    let rule = inside.chars().all(|c| matches!(c, '-' | ':' | '|' | ' ')) && inside.contains("--");
    (!rule).then(|| inside.split('|').map(str::trim).collect())
}
fn level(line: &str) -> usize {
    let n = line.bytes().take_while(|b| *b == b'#').count();
    if line[n..].starts_with(' ') { n } else { 0 }
}
/// A heading's name in a link.
fn anchor(heading: &str) -> String {
    bare(heading.trim()).to_lowercase().chars().filter_map(|c| if c == ' ' { Some('-') } else { (c.is_alphanumeric() || matches!(c, '-' | '_')).then_some(c) }).collect()
}
/// The part of a page under a heading, up to the next as high.
fn section<'a>(page: &'a str, at: &str) -> &'a str {
    if at.is_empty() {
        return page;
    }
    let mut from = None;
    let mut place = 0;
    for l in page.split_inclusive('\n') {
        let deep = level(l);
        match from {
            None if deep > 0 && anchor(&l[deep..]) == at => from = Some((place + l.len(), deep)),
            Some((start, high)) if deep > 0 && deep <= high => return &page[start..place],
            _ => {}
        }
        place += l.len();
    }
    from.map_or("", |(start, _)| &page[start..])
}

/// What a phase is called by ("5", "1b", "A5", "AT", "MPG"), and what follows it.
fn called(text: &str) -> Option<(&str, &str)> {
    let t = text.trim().trim_start_matches('*');
    let letters = t.bytes().take_while(u8::is_ascii_uppercase).count();
    let digits = t[letters..].bytes().take_while(u8::is_ascii_digit).count();
    if letters > 3 || digits > 2 || (digits == 0 && letters < 2) {
        return None;
    }
    let small = digits > 0 && t[letters + digits..].bytes().next().is_some_and(|b| b.is_ascii_lowercase());
    let (id, rest) = t.split_at(letters + digits + usize::from(small));
    (rest.is_empty() || rest.starts_with(['.', ',', ':', '*'])).then_some((id, rest))
}

const STANDS: [(&str, At); 5] = [("done", At::Done), ("built", At::Done), ("begun", At::Now), ("at work", At::Now), ("in hand", At::Now)];
const GONE: [(&str, Gone); 2] = [("moved", Gone::Moved), ("dropped", Gone::Dropped)];
fn more(a: At, b: At) -> At {
    let far = |at| match at {
        At::Done => 2,
        At::Now => 1,
        At::Ahead => 0,
    };
    if far(b) > far(a) { b } else { a }
}
/// Every word of a text that says how something stands, of those of a table: its place, what it says. "Done when" says nothing yet.
fn words<T: Copy>(low: &str, table: &'static [(&'static str, T)]) -> impl Iterator<Item = (usize, T)> {
    table.iter().flat_map(move |&(w, at)| {
        let whole = move |n: usize| {
            let round = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            round(low[..n].chars().next_back()) && round(low[n + w.len()..].chars().next()) && !low[n + w.len()..].starts_with(" when")
        };
        low.match_indices(w).map(|(n, _)| n).filter(move |n| whole(*n)).map(move |n| (n, at))
    })
}
/// What a phase's own row or section says of it: in bold, or, in its `name`, after a comma or a colon.
fn own<T: Copy>(text: &str, name: bool, table: &'static [(&'static str, T)]) -> Vec<T> {
    // (As many bytes as it had: only its plain letters are made small.)
    let low = text.to_ascii_lowercase();
    let said = |n: usize| low[..n].ends_with("**") || (name && (low[..n].ends_with(", ") || low[..n].ends_with(": ")));
    words(&low, table).filter(|(n, _)| said(*n)).map(|w| w.1).collect()
}
fn stands(text: &str, name: bool) -> At {
    own(text, name, &STANDS).into_iter().fold(At::Ahead, more)
}
/// Whether another plan has it now, or it was given up.
fn gone(text: &str, name: bool) -> Option<Gone> {
    own(text, name, &GONE).first().copied()
}

/// What the sentences of a page say of phases by what they are called by: "Steps 0 to 5 are done", "A7, A8 and A9 built", "Step 6, at work".
pub fn stated(page: &str) -> Vec<(String, At)> {
    sentences(page, &STANDS).into_iter().map(|(id, at, _)| (id, at)).collect()
}
/// The same, of those that count no more: "Item 5 moved: ...", "Item 2 dropped." Not "Step 3 moved the sea": the word ends what is said of it.
pub fn left_out(page: &str) -> Vec<(String, Gone)> {
    let ends = |n: usize| {
        let rest = page[n..].trim_start_matches(|c: char| c.is_ascii_alphabetic());
        rest.is_empty() || rest.starts_with([':', '.', ',', ';', ')', '*', '\n']) || rest.starts_with(" to ") || rest.starts_with(" (")
    };
    sentences(page, &GONE).into_iter().filter(|s| ends(s.2)).map(|(id, gone, _)| (id, gone)).collect()
}
/// Each phase a sentence names, what it says of it, and where that word stands.
fn sentences<T: Copy>(page: &str, table: &'static [(&'static str, T)]) -> Vec<(String, T, usize)> {
    const NOUNS: [&str; 7] = ["step", "phase", "slice", "item", "part", "stage", "weather"];
    /// "Once step 3 is done" says nothing of today.
    const IF: [&str; 7] = ["once", "when", "until", "till", "after", "if", "as"];
    let low = page.to_ascii_lowercase();
    let mut out = Vec::new();
    for (n, at) in words(&low, table) {
        // (Back from the word: the ids, till what they are of.)
        let (mut ids, mut to, mut noun): (Vec<String>, bool, bool) = (Vec::new(), false, false);
        let mut back = page[..n].split_whitespace().rev().enumerate();
        while let Some((k, w)) = back.next() {
            let w = w.trim_start_matches(['*', '(']);
            let bare = w.trim_end_matches([',', ':', '*']);
            if matches!(bare, "is" | "are" | "was" | "were") && k == 0 || bare == "and" && !ids.is_empty() {
                continue;
            } else if bare == "to" && !ids.is_empty() {
                to = true;
            } else if let Some((id, _)) = called(bare).filter(|(id, _)| *id == bare) {
                let last = ids.last().cloned().filter(|_| std::mem::take(&mut to));
                ids.extend(last.map_or(vec![id.to_string()], |last| between(id, &last)));
            } else {
                noun = NOUNS.contains(&bare.to_lowercase().trim_end_matches('s'));
                let before = if noun { back.next().map_or("", |b| b.1) } else { bare };
                if IF.contains(&before.trim_start_matches(['*', '(']).to_lowercase().as_str()) {
                    ids.clear();
                }
                break;
            }
        }
        out.extend(ids.into_iter().filter(|id| noun || id.starts_with(|c: char| c.is_ascii_uppercase()) && id.len() > 1).map(|id| (id, at, n)));
    }
    out
}
/// From one to another before it, that one left out: "0 to 5".
fn between(first: &str, last: &str) -> Vec<String> {
    let cut = |id: &str| {
        let letters = id.bytes().take_while(u8::is_ascii_uppercase).count();
        Some((id[..letters].to_string(), id[letters..].parse::<u32>().ok()?))
    };
    let (Some((a, from)), Some((_, to))) = (cut(first), cut(last)) else { return vec![first.into()] };
    (from..to).map(|n| format!("{a}{n}")).collect()
}

/// The hours a cell guesses, from and to.
fn hours(cell: &str, told: bool) -> Option<(i64, i64)> {
    let cell = cell.trim_start_matches('*');
    let (under, cell) = cell.strip_prefix("under ").map_or((false, cell), |c| (true, c));
    let figure = |t: &str| t.bytes().take_while(u8::is_ascii_digit).count();
    let n = figure(cell);
    let lo: i64 = cell[..n].parse().ok()?;
    let rest = &cell[n..];
    if let Some(rest) = rest.strip_prefix(" to ") {
        return Some((lo, rest[..figure(rest)].parse().ok()?));
    }
    (rest.starts_with(" h") || (told && rest.is_empty())).then_some((if under { 0 } else { lo }, lo))
}
/// The first words of a phase's own: those in bold, else up to where its details begin.
fn name(text: &str) -> String {
    if let Some(bold) = text.strip_prefix("**").and_then(|t| t.split("**").next()) {
        return bare(bold).trim_end_matches(['.', ':', ',']).to_string();
    }
    let t = bare(text);
    let at = [": ", "; ", " (", ". "].iter().filter_map(|e| t.find(e)).min().unwrap_or(t.len());
    capital(t[..at].trim_end_matches('.'))
}
/// A phase's name without where it stands, which its square shows: "What each part costs (Done, 2026-12-23)", "One description of a sun. Begun, 2026-12-24".
fn unsaid(name: &str) -> &str {
    let low = name.to_ascii_lowercase();
    let ends = |rest: &str| rest.is_empty() || rest.starts_with([',', ':', ';', ')', '.']) || rest.starts_with(" 20");
    let told = |at: usize, word: &str| [" (", ". ", ", ", ": "].iter().find(|by| low[..at].ends_with(**by)).filter(|_| ends(&low[at + word.len()..])).map(|by| at - by.len());
    let first = words(&low, &STANDS).filter_map(|(n, _)| STANDS.iter().filter(|(w, _)| low[n..].starts_with(w)).find_map(|(w, _)| told(n, w))).min();
    name[..first.filter(|n| *n > 0).unwrap_or(name.len())].trim_end()
}
fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}
fn phase(id: &str, name: String, plain: String, at: At) -> Phase {
    let n = id.trim_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0);
    Phase { n, label: id.into(), name: unsaid(&name).into(), plain, closed: at == At::Done, hand: at == At::Now, ..Phase::default() }
}

/// The phases a part of a page lists, in their order there: its headings and its tables' rows; with neither, its numbered list.
pub fn phases(part: &str) -> Vec<Phase> {
    let mut out: Vec<Phase> = Vec::new();
    let mut head: Vec<String> = Vec::new();
    let mut place = 0;
    for l in part.split_inclusive('\n') {
        let after = place + l.len();
        let deep = level(l);
        // (A page's own number, in its title, is no phase's.)
        if deep > 0 {
            if let Some((id, rest)) = called(&l[deep..]).filter(|(_, rest)| deep > 1 && rest.starts_with('.')) {
                let body = &part[after..];
                let ends = body.split_inclusive('\n').scan(0, |at, l| Some((std::mem::replace(at, *at + l.len()), level(l)))).find(|(_, d)| *d > 0 && *d <= deep);
                let body = &body[..ends.map_or(body.len(), |e| e.0)];
                let at = more(stands(rest, true), stands(body, false));
                let parts: Vec<&str> = body.split("\n\n").map(str::trim).filter(|p| !p.is_empty() && !p.starts_with(['|', '#'])).collect();
                // (What it is: its first words, and the names of what it lists right after them.)
                let mut plain = joined(parts.first().copied().unwrap_or(""));
                for (n, text) in parts.get(1).map_or(Vec::new(), |p| list(p)) {
                    plain += &format!("\n{n}. {}", name(&text));
                }
                let mut p = phase(id, name(rest.trim_start_matches(['.', ' '])), plain, at);
                p.gone = gone(rest, true).or_else(|| gone(body, false));
                p.ends = parts.iter().find_map(|t| t.strip_prefix("**Done when**")).map_or(String::new(), |t| capital(&joined(t)));
                out.push(p);
            }
        } else if let Some(c) = cells(l) {
            if head.is_empty() {
                head = c.iter().map(|c| c.to_lowercase()).collect();
            } else if let Some((id, rest)) = called(c[0]) {
                out.push(row(id, rest, &c, &head));
            }
        }
        if !l.starts_with('|') {
            head.clear();
        }
        place = after;
    }
    if out.is_empty() {
        out = list(part).into_iter().map(|(id, t)| Phase { gone: gone(&t, false), ..phase(id, name(&t), after_name(&t), stands(&t, false)) }).collect();
    }
    out
}
/// A numbered list: each one's number and words, up to the first line that is none of it.
fn list(part: &str) -> Vec<(&str, String)> {
    let mut items: Vec<(&str, String)> = Vec::new();
    for l in part.lines() {
        let figures = l.bytes().take_while(u8::is_ascii_digit).count();
        if figures > 0 && l[figures..].starts_with(". ") {
            items.push((&l[..figures], l[figures + 2..].to_string()));
        } else if let Some((_, text)) = items.last_mut().filter(|_| l.starts_with(' ')) {
            *text += " ";
            *text += l.trim();
        } else if !l.trim().is_empty() && level(l) == 0 && !items.is_empty() {
            break;
        }
    }
    items
}
fn joined(text: &str) -> String {
    bare(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}
/// A phase's words without those that name it.
fn after_name(text: &str) -> String {
    let rest = text.strip_prefix("**").and_then(|t| t.split_once("**")).map_or(text, |t| t.1);
    joined(rest.trim_start_matches([':', '.', ',', ';', ' ']))
}
/// A row: its id, its name beside it or in the cell after, then what its other cells hold, by the table's head.
fn row(id: &str, rest: &str, c: &[&str], head: &[String]) -> Phase {
    let of = |k: usize| head.get(k).map_or("", String::as_str);
    let own = rest.trim_start_matches(['.', '*', ' ', ':']).trim_end_matches('*');
    let own = if own.starts_with(',') { "" } else { own };
    let first = if own.is_empty() { 1 } else { 0 };
    let words = c.get(first).copied().unwrap_or("");
    let mut at = stands(c[0], true);
    let mut p = phase(id, if first == 0 { bare(own).trim_end_matches('.').into() } else { name(words) }, String::new(), At::Ahead);
    let mut plain = Vec::new();
    if first == 1 {
        // (The whole cell: a name cut from it alone says too little.)
        plain.push(if words.starts_with("**") {
            after_name(words)
        } else if bare(words).trim_end_matches('.') == p.name {
            String::new()
        } else {
            joined(words)
        });
    }
    for (k, cell) in c.iter().enumerate().skip(first + 1) {
        at = more(at, stands(cell, false));
        let (h, told) = (of(k), matches!(of(k), "hours" | "time"));
        p.hours = p.hours.or(hours(cell, told));
        if h == "done" {
            at = more(at, if cell.is_empty() { At::Ahead } else { At::Done });
            p.results.extend((!cell.is_empty()).then(|| joined(cell)));
        } else if h.ends_with(" when") || h.contains("judged") {
            p.ends = capital(&joined(cell));
        } else if !told && !cell.is_empty() {
            // (Said by its column's name, but for the one that says what it is.)
            let own = h.is_empty() || h.starts_with("what");
            plain.push(if own { joined(cell) } else { format!("{}: {}", capital(h), joined(cell)) });
        }
    }
    at = more(at, stands(words, false));
    p.plain = plain.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
    (p.closed, p.hand) = (at == At::Done, at == At::Now);
    p.gone = c.iter().enumerate().find_map(|(k, cell)| gone(cell, k == 0));
    p
}

/// Every plan with its phases; `read` gives pages by their paths.
pub fn plans(index: &str, read: impl FnOnce(&[String]) -> Vec<String>) -> Vec<Plan> {
    let listed = listed(index);
    let mut files: Vec<String> = listed.iter().flat_map(|l| &l.pages).map(|p| p.0.clone()).collect();
    files.sort();
    files.dedup();
    let pages = read(&files);
    let page = |file: &str| files.iter().position(|f| f == file).and_then(|k| pages.get(k)).map_or("", String::as_str);
    let one = |l: Listed| {
        let mut all: Vec<Phase> = Vec::new();
        let (mut said, mut out) = (stated(&l.said), left_out(&l.said));
        for (file, at) in &l.pages {
            said.extend(stated(page(file)));
            out.extend(left_out(page(file)));
            // (A page linked whole only says how those before it went, once the phases are known.)
            if at.is_empty() && !all.is_empty() {
                continue;
            }
            for p in phases(section(page(file), at)) {
                if !all.iter().any(|a| a.label == p.label) {
                    all.push(p);
                }
            }
        }
        for p in &mut all {
            let at = said.iter().filter(|(id, _)| *id == p.label).fold(p.at(), |a, (_, b)| more(a, *b));
            (p.closed, p.hand) = (at == At::Done, at == At::Now);
            p.gone = p.gone.or_else(|| out.iter().find(|(id, _)| *id == p.label).map(|o| o.1));
        }
        // (Those count nowhere: only the plan's own list still names them.)
        let (gone, phases) = all.into_iter().partition(|p| p.gone.is_some());
        Plan { name: l.name, line: l.line, said: l.said, under: l.under, phases, gone, early: false }
    };
    listed.into_iter().map(one).collect()
}

/// The plans, what they are sorted under and whose they are, as a commit has them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stand {
    pub categories: Vec<Category>,
    pub plans: Vec<Plan>,
    pub hands: Vec<Hand>,
}
impl Stand {
    /// What a branch not merged yet says that `base`, where it left the trunk, did not: its new plans, new phases, those further along. What it only
    /// has as it was then says nothing: the trunk may have gone on.
    pub fn early(&mut self, base: &Stand, own: &Stand) {
        for p in &own.plans {
            let was = base.plans.iter().find(|w| w.name == p.name);
            let Some(ours) = self.plans.iter_mut().find(|o| o.name == p.name) else {
                // (One there was before is gone from the trunk since.)
                if was.is_none() {
                    self.plans.push(Plan { early: true, ..p.clone() });
                }
                continue;
            };
            let mut after = 0;
            for one in &p.phases {
                let before = was.and_then(|w| w.phases.iter().find(|f| f.label == one.label)).map(Phase::at);
                match ours.phases.iter().position(|f| f.label == one.label) {
                    Some(k) => {
                        let (at, new) = (ours.phases[k].at(), one.at());
                        if before != Some(new) && more(at, new) != at {
                            (ours.phases[k].closed, ours.phases[k].hand, ours.phases[k].early) = (new == At::Done, new == At::Now, true);
                        }
                        after = k + 1;
                    }
                    None if before.is_none() && !ours.gone.iter().any(|f| f.label == one.label) => {
                        ours.phases.insert(after, Phase { early: true, ..one.clone() });
                        after += 1;
                    }
                    None => {}
                }
            }
        }
        for h in &own.hands {
            if !base.hands.contains(h) && !self.hands.contains(h) {
                self.hands.push(h.clone());
            }
        }
    }
}
