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
