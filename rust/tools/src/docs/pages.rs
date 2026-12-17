use std::collections::BTreeMap;

use super::code::Code;
use crate::tree::Tree;

pub const HEADINGS: [&str; 9] = ["Job", "Owns", "In and out", "How it is built", "What is modular", "What must hold", "Why so", "Cost", "State"];
pub const PAGE: usize = 120;

fn section<'a>(text: &'a str, name: &str) -> &'a str {
    let Some(from) = text.find(&format!("\n## {name}\n")) else { return "" };
    let rest = &text[from + name.len() + 5..];
    &rest[..rest.find("\n## ").unwrap_or(rest.len())]
}

fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.lines().flat_map(|l| l.split('`').skip(1).step_by(2))
}

/// The files a page says are its own: a path each, or a folder's with `*`.
pub fn owned(tree: &Tree, page: &str) -> Vec<String> {
    let mut out = Vec::new();
    for q in section(page, "Owns").lines().filter(|l| l.starts_with("- `")).flat_map(quoted) {
        match q.strip_suffix('*') {
            Some(start) => out.extend(tree.sources().map(|(p, _)| p).filter(|p| p.starts_with(start)).map(String::from)),
            None => out.push(q.into()),
        }
    }
    out
}

pub fn check(tree: &Tree, code: &Code, wrong: &mut Vec<String>) {
    let mut by: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (page, text) in tree.pages() {
        shape(page, text, wrong);
        let mine = owned(tree, text);
        for f in &mine {
            if !tree.files.contains_key(f) {
                wrong.push(format!("{page}: {f} is not there"));
            }
            by.entry(f.clone()).or_default().push(page);
        }
        let door = code.door(&mine);
        if !section(text, "Owns").contains(&format!("Door sum: `{door}`")) {
            wrong.push(format!("{page}: its door changed: read the page again, put it right, then Door sum: `{door}`"));
        }
        held(page, text, code, wrong);
    }
    for (path, _) in tree.sources() {
        match by.get(path).map(Vec::as_slice) {
            None | Some([]) => wrong.push(format!("{path}: no page has it")),
            Some([_]) => {}
            Some(all) => wrong.push(format!("{path}: {} have it", all.join(" and "))),
        }
    }
    for (page, text) in tree.files.iter().filter(|(p, _)| p.starts_with("docs/") && p.ends_with(".md") && !p.starts_with("docs/made/")) {
        named(page, text, tree, code, wrong);
        if text.lines().count() > PAGE {
            wrong.push(format!("{page}: {} lines, over {PAGE}", text.lines().count()));
        }
    }
}

fn shape(page: &str, text: &str, wrong: &mut Vec<String>) {
    let have: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("## ")).collect();
    if have != HEADINGS {
        wrong.push(format!("{page}: its headings are to be {}, in this order", HEADINGS.join(", ")));
    }
}

/// Each rule under "What must hold" names the test that holds it.
fn held(page: &str, text: &str, code: &Code, wrong: &mut Vec<String>) {
    let tests: Vec<&str> = code.files.values().flat_map(|f| &f.tests).map(String::as_str).collect();
    let rules = section(text, "What must hold");
    for rule in rules.split("\n- ").skip(1) {
        if !quoted(rule).any(|q| tests.contains(&q)) {
            wrong.push(format!("{page}: no test holds \"{}\"", rule.lines().next().unwrap_or("")));
        }
    }
    if !rules.contains("\n- ") {
        wrong.push(format!("{page}: nothing must hold?"));
    }
}

/// The files, functions and types a page names are there.
fn named(page: &str, text: &str, tree: &Tree, code: &Code, wrong: &mut Vec<String>) {
    let folders = |q: &str| tree.files.keys().any(|f| f.starts_with(q));
    for q in quoted(text) {
        let file = [".rs", ".wgsl", ".mjs", ".js", ".toml", ".md"].iter().any(|e| q.ends_with(e)) && !q.contains(['*', '<', ' ']);
        if file {
            if !tree.files.keys().any(|f| f == q || f.ends_with(&format!("/{q}"))) {
                wrong.push(format!("{page}: names {q}, which is not there"));
            }
            continue;
        }
        let bare = q.strip_suffix("()").unwrap_or(q);
        let code_name = bare.split("::").all(|w| !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || c == '_'));
        let sure = q.ends_with("()") || q.contains("::") || (bare.starts_with(|c: char| c.is_uppercase()) && bare.contains(|c: char| c.is_lowercase()));
        if code_name && sure && !bare.split("::").all(|w| code.names.contains(w) || folders(&format!("{w}/"))) {
            wrong.push(format!("{page}: names {q}, which is not in the code"));
        }
    }
}
