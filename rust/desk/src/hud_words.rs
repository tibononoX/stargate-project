//! The words on the jumper's glass, read back from the marks laid this frame: for a copy driven by orders and for the tests, which then know what is shown, where and how
//! strong, without a picture (rust/docs/systems/the-jumpers-hud.md). Nothing of it is in a frame: only when it is asked.
use std::collections::HashMap;

use ui::letters::{Letters, MORE};

use crate::hud_painter::Painter;

/// Words of one line, one after another: where they begin and end, how high their letters go over their line and under it (px), how strong they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub words: String,
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub strong: f64,
}
/// A letter laid: which, at which size, where its pen was, how much larger it is than it was made, how strong.
struct Laid {
    c: char,
    size: usize,
    pen: [f64; 2],
    by: f64,
    corners: [f64; 4],
    strong: f64,
}

/// All the words laid, in their order.
pub fn words(p: &Painter) -> Vec<Said> {
    let Some(l) = p.letters.as_ref() else { return Vec::new() };
    let sizes = l.caps.len();
    let all = || (32u8..=126).map(char::from).chain(MORE);
    let known: HashMap<[u16; 2], (usize, char)> = (0..sizes).flat_map(|s| all().filter_map(move |c| Some((l.of(s, c)?.at, (s, c))))).collect();
    let mut out: Vec<Said> = Vec::new();
    let mut last: Option<Laid> = None;
    for m in p.marks.iter().filter(|m| m[3][0] == 1.0 || m[3][0] == 9.0) {
        let Some(new) = letter(m, l, &known) else { continue };
        let room = |s: &Laid| s.by * f64::from(l.advance(s.size, ' '));
        // (How far the pen went over what the letter before moves it: the letters' own spacing, a space, or another word somewhere else.)
        let gap = last.as_ref().filter(|b| b.size == new.size && (b.pen[1] - new.pen[1]).abs() < 1.5).map(|b| new.pen[0] - b.pen[0] - b.by * f64::from(l.advance(b.size, b.c)));
        let [x0, y0, x1, y1] = new.corners;
        match (gap, out.last_mut()) {
            (Some(gap), Some(s)) if gap > -2.0 && gap < 2.6 * room(&new) => {
                if gap > 0.75 * room(&new) {
                    s.words.push(' ');
                }
                s.words.push(new.c);
                (s.from[1], s.to) = (s.from[1].min(y0), [x1, s.to[1].max(y1)]);
                s.strong = s.strong.max(new.strong);
            }
            _ => out.push(Said { words: new.c.into(), from: [x0, y0], to: [x1, y1], strong: new.strong }),
        }
        last = Some(new);
    }
    out
}
fn letter(m: &[[f32; 4]; 4], l: &Letters, known: &HashMap<[u16; 2], (usize, char)>) -> Option<Laid> {
    let f = |v: f32| f64::from(v);
    let (size, c) = *known.get(&[m[1][0] as u16, m[1][1] as u16])?;
    let g = l.of(size, c)?;
    let by = f(m[0][2]) / f64::from(g.size[0]);
    let inside = 0.5 * (f(l.advance(size, c)) - f(g.advance));
    let pen = [f(m[0][0]) - by * (inside + f(g.from[0])), f(m[0][1]) - by * f(g.from[1])];
    // (Its room round it left out: three pixels a side as it is made.)
    let room = 3.0 * by;
    let corners = [f(m[0][0]) + room, f(m[0][1]) + room, f(m[0][0] + m[0][2]) - room, f(m[0][1] + m[0][3]) - room];
    // (A mark is seen as strong as its strength's square: `hud.wgsl`.)
    Some(Laid { c, size, pen, by, corners, strong: f(m[2][3]).powi(2) })
}

/// The same as text, a line each: where they are on the window, how strong when they are fainter than half.
pub fn told(p: &Painter) -> String {
    words(p)
        .iter()
        .filter(|s| s.strong > 0.02)
        .map(|s| {
            let faint = if s.strong < 0.5 { format!(" ({:.0} %)", 100.0 * s.strong) } else { String::new() };
            format!("\non the glass at {:.0},{:.0}: {}{faint}", 0.5 * (s.from[0] + s.to[0]), 0.5 * (s.from[1] + s.to[1]), s.words)
        })
        .collect()
}
impl crate::flown::Flown {
    /// What its HUD says on the glass this frame, a line each; nothing, not up.
    pub fn hud_said(&self) -> String {
        if self.hud.lit { told(&self.hud.painter) } else { String::new() }
    }
    /// The words on its glass that run over one another, each at least so strong.
    pub fn hud_crossed(&self, strong: f64) -> Vec<(String, String)> {
        over_each_other(&self.hud.painter, strong)
    }
}
/// Those that run over another, of those as strong as this and more.
pub fn over_each_other(p: &Painter, strong: f64) -> Vec<(String, String)> {
    let all: Vec<Said> = words(p).into_iter().filter(|s| s.strong >= strong).collect();
    let mut out = Vec::new();
    for (k, a) in all.iter().enumerate() {
        for b in &all[k + 1..] {
            // (A pixel or two of a neighbour's edge is no matter.)
            let deep = [0, 1].map(|i| a.to[i].min(b.to[i]) - a.from[i].max(b.from[i]));
            if deep[0] > 2.0 && deep[1] > 2.0 {
                out.push((a.words.clone(), b.words.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_painter::{Align, Ink, WHITE};

    /// Words laid are read back as they were written, with their spaces; two apart are two; those that run over each other are told.
    #[test]
    fn what_is_laid_is_read_back() {
        let mut p = Painter { letters: Some(ui::letters::made(&crate::hud::SIZES.map(|s| s as f32))), unit: 1.0, ..Painter::default() };
        p.begin(1.0);
        let ink = Ink { size: 0, colour: WHITE, alpha: 1.0, spacing: 0.0 };
        p.word([100.0, 100.0], "River mouth", &ink, Align::Start);
        p.word([400.0, 100.0], "1,240 km", &ink, Align::End);
        p.grown([100.0, 200.0], "In 6 s", 15.5, &ink, Align::Start);
        p.word([100.0, 300.0], "SPACE", &Ink { spacing: 3.0, alpha: 0.2, ..ink }, Align::Start);
        let said: Vec<String> = words(&p).into_iter().map(|s| s.words).collect();
        assert_eq!(said, ["River mouth", "1,240 km", "In 6 s", "SPACE"]);
        assert_eq!(over_each_other(&p, 0.0), []);
        assert!(told(&p).contains("SPACE (4 %)"), "{}", told(&p));
        p.word([110.0, 104.0], "Moon", &ink, Align::Start);
        assert_eq!(over_each_other(&p, 0.0), [("River mouth".to_string(), "Moon".to_string())]);
    }
}
