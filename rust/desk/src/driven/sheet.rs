//! The pictures taken since the last sheet laid out in one, small, each with its name over it: one look in place of six.
use super::pictured::Picture;

/// How wide a sheet is, px; how far its pictures are apart; the room for a name, and its letters' size.
const WIDE: u32 = 1600;
const APART: u32 = 8;
const NAME: (u32, f32) = (24, 17.0);
/// How wide a picture is kept for it, how many at the most.
const KEPT: (u32, usize) = (800, 36);

#[derive(Default)]
pub struct Kept(Vec<(String, Picture)>);
impl Kept {
    pub fn keep(&mut self, name: &str, p: &Picture) {
        if self.0.len() >= KEPT.1 {
            self.0.remove(0);
        }
        self.0.push((name.to_string(), smaller(p, KEPT.0)));
    }
    /// The last so many alone.
    pub fn last(&mut self, many: usize) {
        self.0.drain(..self.0.len().saturating_sub(many));
    }
    pub fn ordered(&mut self, names: &[String]) {
        self.0.sort_by_key(|k| names.iter().position(|n| *n == k.0));
    }
    /// All of them in one, and none kept from then on; their names in their order.
    pub fn sheet(&mut self) -> Option<(Picture, String)> {
        self.sheet_of(WIDE, None)
    }
    /// So wide, so many across (none: as many as their number asks).
    pub fn sheet_of(&mut self, wide: u32, across: Option<u32>) -> Option<(Picture, String)> {
        let all = std::mem::take(&mut self.0);
        let names = all.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join(", ");
        (!all.is_empty()).then(|| (laid(&all, wide, across), names))
    }
}

/// No wider than so, each pixel the mean of those it takes the place of.
fn smaller((w, h, rgb): &Picture, most: u32) -> Picture {
    let to = [(*w).min(most).max(1), (u64::from(*h) * u64::from((*w).min(most)) / u64::from((*w).max(1))).max(1) as u32];
    let share = |k: u32, of: u32, from: u32| {
        let (a, b) = (u64::from(k) * u64::from(from) / u64::from(of), u64::from(k + 1) * u64::from(from) / u64::from(of));
        a as usize..(b.max(a + 1) as usize)
    };
    let mut out = Vec::with_capacity(to[0] as usize * to[1] as usize * 3);
    for y in 0..to[1] {
        let rows = share(y, to[1], *h);
        for x in 0..to[0] {
            let columns = share(x, to[0], *w);
            let mut sum = [0u32; 3];
            for r in rows.clone() {
                let from = (r * *w as usize + columns.start) * 3;
                for p in rgb[from..from + columns.len() * 3].chunks_exact(3) {
                    (0..3).for_each(|k| sum[k] += u32::from(p[k]));
                }
            }
            let many = (rows.len() * columns.len()) as u32;
            out.extend(sum.map(|s| (s / many) as u8));
        }
    }
    (to[0], to[1], out)
}

/// In rows, as many across as keeps each large enough to be read.
fn laid(all: &[(String, Picture)], wide: u32, across: Option<u32>) -> Picture {
    let across = across.unwrap_or(match all.len() {
        1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    });
    let cell = (wide - APART * (across + 1)) / across;
    let small: Vec<Picture> = all.iter().map(|a| smaller(&a.1, cell)).collect();
    let rows: Vec<u32> = small.chunks(across as usize).map(|r| r.iter().map(|p| p.1).max().unwrap_or(0) + NAME.0 + APART).collect();
    let mut out = (wide, rows.iter().sum::<u32>() + APART, Vec::new());
    out.2.resize(out.0 as usize * out.1 as usize * 3, 24u8);
    let letters = ui::letters::made(&[NAME.1]);
    let mut top = 0;
    for (j, row) in rows.iter().enumerate() {
        for (i, k) in (j * across as usize..all.len().min((j + 1) * across as usize)).enumerate() {
            let left = APART + i as u32 * (cell + APART);
            lettered(&mut out, &letters, &all[k].0, [left, top + NAME.0 - 6]);
            let p = &small[k];
            for y in 0..p.1 {
                let (to, from) = (((top + NAME.0 + y) * out.0 + left) as usize * 3, (y * p.0) as usize * 3);
                let long = p.0 as usize * 3;
                out.2[to..to + long].copy_from_slice(&p.2[from..from + long]);
            }
        }
        top += row;
    }
    out
}
/// A name's letters, light, on the line that begins there.
pub fn lettered(out: &mut Picture, letters: &ui::letters::Letters, name: &str, [left, line]: [u32; 2]) {
    let mut pen = left as f32;
    for (c, l) in name.chars().filter_map(|c| Some((c, letters.of(0, c)?))) {
        for y in 0..u32::from(l.size[1]) {
            for x in 0..u32::from(l.size[0]) {
                let cover = letters.picture[(((u32::from(l.at[1]) + y) * letters.size[0] + u32::from(l.at[0]) + x) * 2) as usize];
                let (px, py) = ((pen + l.from[0]) as i64 + i64::from(x), i64::from(line) + l.from[1] as i64 + i64::from(y));
                if cover > 0 && (0..i64::from(out.0)).contains(&px) && (0..i64::from(out.1)).contains(&py) {
                    let at = (py as usize * out.0 as usize + px as usize) * 3;
                    out.2[at..at + 3].iter_mut().for_each(|b| *b = (*b).max(cover));
                }
            }
        }
        pen += letters.advance(0, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_since_the_last_sheet_lie_side_by_side_each_with_its_name() {
        let plain = |w: u32, h: u32, c: [u8; 3]| (w, h, c.repeat((w * h) as usize));
        let mut k = Kept::default();
        assert!(k.sheet().is_none(), "none taken");
        for (name, c) in [("a.png", [200, 0, 0]), ("b.png", [0, 200, 0]), ("c.png", [0, 0, 200])] {
            k.keep(name, &plain(1600, 900, c));
        }
        let ((w, h, rgb), names) = k.sheet().expect("three");
        assert_eq!((w, names.as_str(), rgb.len()), (1600, "a.png, b.png, c.png", (w * h * 3) as usize));
        let at = |x: u32, y: u32| -> [u8; 3] { std::array::from_fn(|i| rgb[((y * w + x) * 3) as usize + i]) };
        assert_eq!([at(400, 200), at(1200, 200), at(400, 650), at(1200, 650)], [[200, 0, 0], [0, 200, 0], [0, 0, 200], [24; 3]], "two by two, the last place empty");
        assert!((8..80).flat_map(|x| (0..24).map(move |y| (x, y))).any(|(x, y)| at(x, y)[0] > 150), "its name over it");
        assert!(k.sheet().is_none(), "begun anew");
    }

    #[test]
    fn a_smaller_picture_is_the_mean_of_what_it_was() {
        let p = (4, 2, (0..8).flat_map(|k| [k * 10; 3]).collect::<Vec<u8>>());
        assert_eq!(smaller(&p, 2), (2, 1, vec![25, 25, 25, 45, 45, 45]));
        assert_eq!(smaller(&p, 9), p, "never larger");
    }
}
