//! A line's words: what is in quotes one.

/// A line's words, what is in quotes one (told apart: `true`).
pub fn cut(line: &str) -> Result<Vec<(String, bool)>, String> {
    let (mut out, mut rest) = (Vec::new(), line.trim());
    while !rest.is_empty() && !rest.starts_with('#') {
        let (word, quoted, after) = match rest.strip_prefix('"') {
            Some(r) => {
                let end = r.find('"').ok_or("a quote is not closed")?;
                (&r[..end], true, &r[end + 1..])
            }
            None => {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                (&rest[..end], false, &rest[end..])
            }
        };
        out.push((word.to_string(), quoted));
        rest = after.trim_start();
    }
    Ok(out)
}

/// The words after the first, taken one by one.
pub struct Words {
    pub(crate) all: std::iter::Peekable<std::vec::IntoIter<(String, bool)>>,
}
impl Iterator for Words {
    type Item = (String, bool);
    fn next(&mut self) -> Option<(String, bool)> {
        self.all.next()
    }
}
impl Words {
    /// (`words`: those after the first.)
    pub fn of(words: impl IntoIterator<Item = (String, bool)>) -> Words {
        Words { all: words.into_iter().collect::<Vec<_>>().into_iter().peekable() }
    }
    pub fn rest(&mut self) -> Vec<String> {
        self.all.by_ref().map(|w| w.0).collect()
    }
    pub fn number(&mut self) -> Option<f64> {
        let v = self.all.peek().filter(|w| !w.1).and_then(|w| w.0.parse::<f64>().ok()).filter(|v| v.is_finite())?;
        self.all.next();
        Some(v)
    }
    pub fn needed(&mut self, what: &str) -> Result<f64, String> {
        self.number().ok_or(format!("{what}?"))
    }
    pub fn word(&mut self, is: &str) -> bool {
        self.all.next_if(|w| !w.1 && w.0 == is).is_some()
    }
    pub fn text(&mut self, what: &str) -> Result<String, String> {
        self.all.next().map(|w| w.0).ok_or(format!("{what}?"))
    }
    pub fn quoted(&mut self) -> Option<String> {
        self.all.next_if(|w| w.1).map(|w| w.0)
    }
    /// "812,300", or "812 300".
    pub fn pair(&mut self) -> Option<[f64; 2]> {
        if let Some(at) = self.all.peek().filter(|w| !w.1).and_then(|w| pair(&w.0)) {
            self.all.next();
            return Some(at);
        }
        Some([self.number()?, self.number()?])
    }
    pub fn on(&mut self) -> Result<bool, String> {
        if self.word("on") {
            Ok(true)
        } else if self.word("off") {
            Ok(false)
        } else {
            Err("on, or off?".into())
        }
    }
}
pub fn pair(text: &str) -> Option<[f64; 2]> {
    let (a, b) = text.split_once(',')?;
    Some([a.parse().ok()?, b.parse().ok()?])
}
