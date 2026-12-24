use std::path::Path;

use crate::join::{Joined, Library};
use crate::tables;
use crate::wgsl::{Parsed, parsed};

type Swaps = Vec<(String, String)>;

/// One program's texts, whole.
#[derive(Clone, Debug)]
pub struct Program {
    /// `colour.living.0`: what it is, its world's kind, its tiles'.
    pub name: String,
    pub corners: Option<Joined>,
    pub pixels: Option<Joined>,
    pub run: Option<Joined>,
    /// Where `run` begins.
    pub entry: String,
}

pub struct Programs {
    pub library: Library,
    pub list: Vec<Program>,
}

struct Told<'a> {
    every: Swaps,
    worlds: Vec<(&'a str, Swaps)>,
    tiles: Vec<(&'a str, Swaps)>,
    programs: Vec<Vec<&'a str>>,
}

fn told(text: &str) -> Result<Told<'_>, String> {
    let mut t = Told { every: Vec::new(), worlds: Vec::new(), tiles: Vec::new(), programs: Vec::new() };
    for l in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let w: Vec<&str> = l.split_whitespace().collect();
        let swaps = |from: usize| {
            w[from..].iter().map(|s| s.split_once('=').map(|(a, b)| (a.to_string(), b.to_string())).ok_or(format!("programs.txt: {s}?"))).collect::<Result<Swaps, _>>()
        };
        match w[0] {
            "every" => t.every = swaps(1)?,
            "world" => t.worlds.push((w[1], swaps(2)?)),
            "tile" => t.tiles.push((w[1], swaps(2)?)),
            "draw" | "run" => t.programs.push(w),
            _ => return Err(format!("programs.txt: {l}?")),
        }
    }
    Ok(t)
}

impl Programs {
    /// `shaders`: the folder of `programs.txt`; `rules`: the world's.
    pub fn read(shaders: &Path, rules: &Path) -> Result<Programs, String> {
        let text = std::fs::read_to_string(shaders.join("programs.txt")).map_err(|e| format!("programs.txt: {e}"))?;
        Programs::of(&text, Library::read(&[shaders, rules])?)
    }

    pub fn of(text: &str, library: Library) -> Result<Programs, String> {
        let t = told(text)?;
        let mut list = Vec::new();
        for w in &t.programs {
            let by =
                |k: &str, all: &[(&str, Swaps)]| if w.contains(&k) { all.iter().map(|(n, s)| (format!(".{n}"), s.clone())).collect() } else { vec![(String::new(), Swaps::new())] };
            // (Modules in the place of others in this one alone, told on its own line.)
            let own: Swaps = w[2..].iter().filter_map(|s| s.split_once('=')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
            for (world, ws) in by("world", &t.worlds) {
                for (tile, ts) in by("tile", &t.tiles) {
                    let swaps: Swaps = own.iter().chain(&t.every).chain(&ws).chain(&ts).cloned().collect();
                    list.push(one(&library, w, format!("{}{world}{tile}", w[1]), &swaps)?);
                }
            }
        }
        Ok(Programs { library, list })
    }

    pub fn get(&self, name: &str) -> Option<&Program> {
        self.list.iter().find(|p| p.name == name)
    }
}

fn one(l: &Library, w: &[&str], name: String, swaps: &Swaps) -> Result<Program, String> {
    let of = |root: &str, entry: &str| if root == "-" { Ok(None) } else { l.joined_with(root, &[entry], true, swaps).map(Some).map_err(|e| format!("{name}: {e}")) };
    Ok(if w[0] == "run" {
        let (root, entry) = w[2].split_once('.').ok_or(format!("programs.txt: {}: which of {}?", w[1], w[2]))?;
        Program { run: of(root, entry)?, corners: None, pixels: None, entry: entry.into(), name: name.clone() }
    } else {
        Program { corners: of(w[2], "corners")?, pixels: of(w[3], "pixels")?, run: None, entry: String::new(), name: name.clone() }
    })
}

impl Program {
    pub fn texts(&self) -> impl Iterator<Item = (&'static str, &Joined)> {
        [("corners", &self.corners), ("pixels", &self.pixels), ("run", &self.run)].into_iter().filter_map(|(n, j)| Some((n, j.as_ref()?)))
    }

    /// Each of its texts read and checked: that it is right, that no table is left in it, and that its corners give its pixels all they ask for.
    pub fn checked(&self) -> Result<Vec<Parsed>, String> {
        let all = self
            .texts()
            .map(|(stage, j)| {
                let p = parsed(&self.name, &j.text).map_err(|e| format!("{} {stage}: {}", self.name, placed(&e, j)))?;
                match tables::left(&p)[..] {
                    [] => Ok(p),
                    ref all => Err(format!("{} {stage}: a table read by an index in {}", self.name, all.join(", "))),
                }
            })
            .collect::<Result<Vec<_>, String>>()?;
        // (Each text is right by itself where the two do not meet: the card alone would say so, at an opening.)
        if let (Some(_), Some(_), [corners, pixels]) = (&self.corners, &self.pixels, &all[..]) {
            let given = passed(corners, false);
            match passed(pixels, true).iter().find(|a| !given.contains(a)) {
                Some((at, kind)) => return Err(format!("{}: its pixels ask for @location({at}), {kind}, which its corners do not give", self.name)),
                None => return Ok(all),
            }
        }
        Ok(all)
    }
}

/// What a stage takes (`asked`) or gives, at which location: its kind.
fn passed(p: &Parsed, asked: bool) -> Vec<(u32, String)> {
    use naga::{Binding, TypeInner};
    let mut out = Vec::new();
    let Some(entry) = p.module.entry_points.first() else { return out };
    let ends: Vec<(Option<&Binding>, naga::Handle<naga::Type>)> =
        if asked { entry.function.arguments.iter().map(|a| (a.binding.as_ref(), a.ty)).collect() } else { entry.function.result.iter().map(|r| (r.binding.as_ref(), r.ty)).collect() };
    let mut told = |binding: Option<&Binding>, ty: naga::Handle<naga::Type>| {
        if let Some(Binding::Location { location, .. }) = binding {
            out.push((*location, format!("{:?}", p.module.types[ty].inner)));
        }
    };
    for (binding, ty) in ends {
        match &p.module.types[ty].inner {
            TypeInner::Struct { members, .. } => members.iter().for_each(|m| told(m.binding.as_ref(), m.ty)),
            _ => told(binding, ty),
        }
    }
    out
}

/// What a compiler says of a joined text, with where each line it names is from.
pub fn placed(said: &str, j: &Joined) -> String {
    let mut out = String::new();
    for l in said.lines() {
        out += l;
        let number = l.split_once("─ ").and_then(|(_, r)| r.rsplit(':').nth(1)).and_then(|n| n.parse().ok());
        if let Some(n) = number {
            out += &format!("  ({})", j.place(n));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "world wet\nworld dry sea=no_sea\ntile 0\ndraw land corners land world\ndraw pond corners land sea=no_sea\nrun sort sort.tiles\n";

    fn programs() -> Result<Programs, String> {
        let files = [
            ("corners", "@vertex fn corners() -> @builtin(position) vec4f { return vec4f(0.0); }"),
            ("land", "//! uses: sea\n@fragment fn pixels() -> @location(0) vec4f { return sea(); }"),
            ("sea", "fn sea() -> vec4f { return deep(); }\nfn deep() -> vec4f { return vec4f(1.0); }"),
            ("no_sea", "fn sea() -> vec4f { return vec4f(0.0); }"),
            ("sort", "const T = array<f32, 2>(1.0, 2.0);\nvar<private> x: f32;\n@compute @workgroup_size(1) fn tiles(@builtin(local_invocation_index) i: u32) { x = T[i]; }"),
        ];
        Programs::of(TABLE, Library::of(files.map(|(a, b)| (a.to_string(), b.to_string())))?)
    }

    #[test]
    fn a_kind_holds_only_its_own_modules() {
        let p = programs().expect("read");
        let text = |n: &str| p.get(n).and_then(|p| p.pixels.as_ref()).expect("there").text.clone();
        assert!(text("land.wet").contains("deep") && !text("land.dry").contains("deep"));
        assert!(!text("pond").contains("deep"), "a line's own swap");
        p.list.iter().for_each(|p| drop(p.checked().expect("right")));
    }

    #[test]
    fn a_table_left_in_a_text_is_refused() {
        let p = programs().expect("read");
        let j = p.library.joined("sort", &["tiles"], false).expect("joined");
        let left = Program { name: "sort".into(), run: Some(j), corners: None, pixels: None, entry: "tiles".into() };
        assert!(left.checked().map(drop).expect_err("refused").contains("a table read by an index"));
    }

    #[test]
    fn pixels_that_ask_for_what_no_corner_gives_are_refused() {
        let files = [
            ("corners", "struct Seen { @builtin(position) at: vec4f, @location(1) c: vec3f }\n@vertex fn corners() -> Seen { return Seen(vec4f(0.0), vec3f(0.0)); }"),
            ("right", "@fragment fn pixels(@location(1) c: vec3f) -> @location(0) vec4f { return vec4f(c, 1.0); }"),
            ("wrong", "@fragment fn pixels(@location(0) c: vec3f) -> @location(0) vec4f { return vec4f(c, 1.0); }"),
        ];
        let p = Programs::of("draw right corners right\ndraw wrong corners wrong\n", Library::of(files.map(|(a, b)| (a.to_string(), b.to_string()))).expect("read")).expect("joined");
        assert!(p.get("right").expect("there").checked().is_ok());
        assert!(p.get("wrong").expect("there").checked().map(drop).expect_err("refused").contains("@location(0)"));
    }
}
