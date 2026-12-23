//! The docs read as lists: the Rust game's bugs, what was put off, the figures measured beside what is aimed at.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mend {
    Open,
    /// Mended, till the owner has seen it right in the game.
    ToConfirm,
    Done,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Bug {
    pub mend: Mend,
    /// The heading it stands under ("Light and looks").
    pub under: String,
    /// Its first words, and the whole.
    pub short: String,
    pub text: String,
    /// When it was seen, and by whom, as written.
    pub seen: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Later {
    pub name: String,
    pub text: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Budget {
    pub name: String,
    pub measured: String,
    pub aim: String,
}

/// The heading of the Rust game's own part of docs/BUGS.md.
const RUST: &str = "Stargate Galaxy, the Rust game";
const SAID: [&str; 6] = ["The Rust game: ", "The Rust game, ", "The Rust game's ", "The Rust game ", "In the Rust game, ", "In the Rust game: "];

fn plain(text: &str) -> String {
    let mut t = text.replace("**", "").replace('`', "").replace("(Rust game) ", "").replace(" (Rust game)", "");
    if let Some(rest) = SAID.iter().find_map(|s| t.strip_prefix(s)) {
        t = rest.to_string();
    }
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}
/// The first words of a long text, up to where its details begin.
pub fn short(text: &str) -> String {
    const MOST: usize = 130;
    // (Too few words before that say too little; and never inside a bracket.)
    const LEAST: usize = 40;
    let ends = [" (", "; ", ": ", ". "];
    let whole = |n: usize| text[..n].matches('(').count() == text[..n].matches(')').count();
    let at = ends.iter().filter_map(|e| text.match_indices(e).map(|(n, _)| n).find(|n| *n >= LEAST && whole(*n))).min().unwrap_or(text.len());
    let cut = &text[..at];
    if cut.chars().count() <= MOST {
        return cut.trim_end_matches('.').to_string();
    }
    let to: String = cut.chars().take(MOST).collect();
    format!("{}\u{2026}", to.rsplit_once(' ').map_or(to.as_str(), |t| t.0))
}

pub fn bugs(page: &str) -> Vec<Bug> {
    let mut out = Vec::new();
    let (mut mine, mut part, mut under) = (false, Mend::Open, String::new());
    for l in page.lines() {
        if let Some(h) = l.strip_prefix("# ") {
            mine = h.trim() == RUST;
        } else if let Some(h) = l.strip_prefix("## ") {
            part = match h.trim() {
                "To confirm" => Mend::ToConfirm,
                "Done" => Mend::Done,
                _ => Mend::Open,
            };
            under.clear();
        } else if !mine {
            continue;
        } else if let Some(h) = l.strip_prefix("**") {
            under = h.split("**").next().unwrap_or("").to_string();
        } else if let Some(t) = l.strip_prefix("- [") {
            let (Some(ticked), Some(t)) = (t.chars().next(), t.get(3..)) else { continue };
            let (t, seen) = t.rsplit_once(" \u{b7} *").map_or((t, ""), |(a, b)| (a, b.trim_end_matches('*')));
            let text = plain(t);
            let mend = if ticked == ' ' { Mend::Open } else { part.max(Mend::ToConfirm) };
            out.push(Bug { mend, under: under.clone(), short: short(&text), text, seen: seen.replace('*', "") });
        }
    }
    out
}

/// What was put off, the Rust game's: the parts of the backlog that name it.
pub fn later(pages: &[String]) -> Vec<Later> {
    let mut out = Vec::new();
    for page in pages {
        for part in page.split("\n### ").skip(1) {
            let part = part.split("\n## ").next().unwrap_or(part);
            if !part.contains("Rust game") {
                continue;
            }
            let (name, text) = part.split_once('\n').unwrap_or((part, ""));
            let name = name.split(" (").next().unwrap_or(name).trim().replace(": what is left", "");
            out.push(Later { name, text: unwrapped(&text.replace("**", "").replace('`', "")) });
        }
    }
    out
}

/// Lines as they were meant: one cut by the page's width goes on with the next; a paragraph, or a line of a list, is its own.
fn unwrapped(text: &str) -> String {
    let mut out = String::new();
    for l in text.trim().lines() {
        let l = l.trim();
        let new = out.is_empty() || l.is_empty() || l.starts_with("- ") || out.ends_with('\n');
        out.push_str(if out.is_empty() || out.ends_with('\n') && !l.is_empty() {
            ""
        } else if new {
            "\n"
        } else {
            " "
        });
        out.push_str(l);
    }
    out
}

/// The table of docs/rust-plan/05-fast-and-sound.md: what is measured, beside what is aimed at.
pub fn budgets(page: &str) -> Vec<Budget> {
    let table = page.split("\n## Budgets").nth(1).unwrap_or("").split("\n## ").next().unwrap_or("");
    let rows = table.lines().filter(|l| l.starts_with("| ") && !l.contains("Today, measured"));
    rows.filter_map(|l| {
        let cells: Vec<String> = l.trim().trim_matches('|').split('|').map(|c| links(c.trim())).collect();
        let [name, measured, aim] = &cells[..] else { return None };
        (!name.trim_matches(['-', ':']).is_empty()).then(|| Budget { name: name.clone(), measured: measured.clone(), aim: aim.clone() })
    })
    .collect()
}
fn links(text: &str) -> String {
    super::sessions::bare(text)
}
