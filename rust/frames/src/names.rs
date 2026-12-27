//! The frames' file names, short and with no space, saying what each is to a session that reads the folder (the owner, 2026-12-22: "it
//! should rename each frames with relevant informations for Claude (and keep the names short, without spaces)"): the show and the episode,
//! the time from its start to the millisecond (so two frames never share one), the tags it was kept with, as many as fit in `MOST`:
//! `sg1-s01e02_12-34.000_gate-dhd.png`. The index keeps the rest (the video's whole name and path, its frame, its tags).
use crate::spacing::time_written;

/// A name's most letters, its `.png` with them.
pub const MOST: usize = 40;

/// The show a video is of, by its name and then its three nearest folders, the nearest first ("…\Stargate Universe and more\Stargate
/// Atlantis\Season 1\…": Atlantis, not Universe).
pub fn show_of(source: &str) -> Option<&'static str> {
    source.rsplit(['/', '\\']).take(4).find_map(|part| {
        let p = part.to_lowercase();
        let has = |w: &str| p.contains(w);
        if has("atlantis") || p.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "sga") {
            Some("sga")
        } else if has("sg-1") || has("sg1") || has("sg 1") {
            Some("sg1")
        } else if (has("universe") && !has("the stargate universe")) || p.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w == "sgu") {
            Some("sgu")
        } else if has("infinity") {
            Some("sgi")
        } else if has("origins") {
            Some("sgo")
        } else {
            None
        }
    })
}

/// The episode in a video's name: `S01E02`, `s1e2`, `1x02` give `s01e02`; none if it has none.
pub fn episode_of(name: &str) -> Option<String> {
    let b = name.to_lowercase().into_bytes();
    let digits = |from: usize| -> (u32, usize) {
        let mut i = from;
        let mut n = 0u32;
        while i < b.len() && b[i].is_ascii_digit() && i - from < 3 {
            n = n * 10 + u32::from(b[i] - b'0');
            i += 1;
        }
        (n, i - from)
    };
    for at in 0..b.len() {
        let before_ok = at == 0 || !b[at - 1].is_ascii_alphanumeric();
        if b[at] == b's' && before_ok {
            let (season, ns) = digits(at + 1);
            if (1..=2).contains(&ns) && b.get(at + 1 + ns) == Some(&b'e') {
                let (ep, ne) = digits(at + 2 + ns);
                if ne > 0 {
                    return Some(format!("s{season:02}e{ep:02}"));
                }
            }
        }
        if b[at].is_ascii_digit() && before_ok {
            let (season, ns) = digits(at);
            if ns <= 2 && b.get(at + ns) == Some(&b'x') {
                let (ep, ne) = digits(at + ns + 1);
                if ne >= 2 {
                    return Some(format!("s{season:02}e{ep:02}"));
                }
            }
        }
    }
    None
}

/// Words as a name has them: small letters and figures, `-` between words, accents dropped ("Gate Room" gives `gate-room`).
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// What a video is called in a name: its show and episode (`sga-s01e01`), else its name's first words, 16 letters at most.
pub fn video_short(video: &str, source: &str) -> String {
    let stem = video.rsplit_once('.').map_or(video, |(s, _)| s);
    let show = show_of(source).or_else(|| show_of(video));
    match (show, episode_of(stem)) {
        (Some(s), Some(e)) => format!("{s}-{e}"),
        (None, Some(e)) => e,
        (_, None) => {
            let mut s = slug(stem);
            s.truncate(16);
            let s = s.trim_end_matches('-').to_string();
            if s.is_empty() { "video".into() } else { s }
        }
    }
}

/// A frame's name: the video, the time, the tags that fit (each whole, in their order); `MOST` letters at most.
pub fn frame_name(video: &str, source: &str, seconds: f64, tags: &[String]) -> String {
    let base = format!("{}_{}", video_short(video, source), time_written(seconds, '-'));
    let mut tagged = String::new();
    for t in tags.iter().map(|t| slug(t)).filter(|t| !t.is_empty()) {
        let more = if tagged.is_empty() { t } else { format!("{tagged}-{t}") };
        if base.len() + 1 + more.len() + 4 > MOST {
            break;
        }
        tagged = more;
    }
    if tagged.is_empty() { format!("{base}.png") } else { format!("{base}_{tagged}.png") }
}

/// A name not taken: `name`, else `name-2`, `name-3`… before its extension.
pub fn free(name: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(name) {
        return name.to_string();
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    (2..).map(|k| format!("{stem}-{k}.{ext}")).find(|n| !taken(n)).unwrap_or_else(|| name.to_string())
}

/// A video's name as shown: its show, then its file's name without its kind: `SG1 S05E17 - Impact (Fail Safe)`.
pub fn titled(video: &str, source: &str) -> String {
    let stem = video.rsplit_once('.').map_or(video, |(s, _)| s);
    show_of(source).map_or_else(|| stem.to_string(), |s| format!("{} {stem}", s.to_uppercase()))
}
