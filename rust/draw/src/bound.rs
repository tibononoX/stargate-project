/// What is bound at a place, made from the shaders' own words as the crate builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bind {
    pub at: u32,
    pub name: &'static str,
    pub what: What,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A block of numbers.
    Numbers,
    /// A draw's own block, told where it begins.
    Draw,
    /// A list of numbers; whether it is written.
    List(bool),
    Picture(Shape, Of),
    /// Whether it compares.
    Sampler(bool),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    D2,
    D2Array,
    Cube,
    CubeArray,
    /// A block: the rocks' grain.
    D3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Broken,
    Whole,
    Depth,
    /// A depth of several samples a pixel.
    Samples,
}

pub struct Program {
    pub name: &'static str,
    pub corners: Option<&'static str>,
    pub pixels: Option<&'static str>,
    pub run: Option<&'static str>,
    /// Where `run` begins.
    pub entry: &'static str,
    pub own: &'static [Bind],
}

pub mod made {
    #![allow(non_snake_case, non_camel_case_types, clippy::all)]
    use super::{Bind, Of, Program, Shape, What};
    use base::num::{Pad, Part, V2, V3, V4};
    include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
}

#[cfg(test)]
mod tests {
    /// Each program's text once in what is built: a list written as a `const` was copied wherever it was read, twelve times in the game (153 of its 177 MB, 2026-12-27).
    #[test]
    fn a_text_is_in_the_program_once() {
        let all = std::fs::read(std::env::current_exe().expect("a path")).expect("itself");
        let text = super::made::PROGRAMS.iter().filter_map(|p| p.pixels).max_by_key(|t| t.len()).expect("a text").as_bytes();
        // (Whole: many share most of theirs. Looked for by its first eight letters.)
        let found = all.windows(8).enumerate().filter(|(k, w)| *w == &text[..8] && all[*k..].starts_with(text)).count();
        assert_eq!(found, 1, "the shaders' texts are in the program {found} times over");
    }
}
