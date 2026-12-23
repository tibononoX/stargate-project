#[cfg(target_feature = "avx2")]
#[path = "avx2.rs"]
mod lanes;
#[cfg(target_feature = "simd128")]
#[path = "simd128.rs"]
mod lanes;
#[cfg(not(any(target_feature = "avx2", target_feature = "simd128")))]
#[path = "plain.rs"]
mod lanes;
mod vectors;

pub use lanes::{F8, I8, M8, U8};
pub use vectors::{M3, Pad, V2, V3, V4, cross, dot, length, length2, m3, normalize, transpose};

use core::ops::{Add, BitAnd, BitOr, Div, Mul, Neg, Not, Sub};

/// A part of a block, as its shader has it: `many` of `each` numbers, `step` bytes from one to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: &'static str,
    pub at: usize,
    pub each: usize,
    pub many: usize,
    pub step: usize,
    pub whole: bool,
}
/// A block read from what was written of it before it grew: the rest of it 0.
pub fn as_far<T: bytemuck::Pod>(bytes: &[u8]) -> T {
    let mut block = T::zeroed();
    let n = bytes.len().min(size_of::<T>());
    bytemuck::bytes_of_mut(&mut block)[..n].copy_from_slice(&bytes[..n]);
    block
}
/// Numbers put in a block by a part's name. False: it has no such part.
pub fn told<T: bytemuck::Pod>(block: &mut T, parts: &[Part], name: &str, values: &[f64]) -> bool {
    let Some(p) = parts.iter().find(|p| p.name == name) else { return false };
    let bytes = bytemuck::bytes_of_mut(block);
    for (k, v) in values.iter().take(p.each * p.many).enumerate() {
        let at = p.at + k / p.each * p.step + k % p.each * 4;
        let four = if p.whole { (*v as i64 as i32).to_le_bytes() } else { (*v as f32).to_le_bytes() };
        bytes[at..at + 4].copy_from_slice(&four);
    }
    true
}

pub trait Mask: Copy + BitAnd<Output = Self> + BitOr<Output = Self> + Not<Output = Self> {
    fn any(self) -> bool;
}
impl Mask for bool {
    #[inline(always)]
    fn any(self) -> bool {
        self
    }
}
impl Mask for M8 {
    #[inline(always)]
    fn any(self) -> bool {
        self.any()
    }
}

pub trait Pick<T> {
    fn pick(self, yes: T, no: T) -> T;
}
impl<T> Pick<T> for bool {
    #[inline(always)]
    fn pick(self, yes: T, no: T) -> T {
        if self { yes } else { no }
    }
}
macro_rules! pick {
    ($($t:ty: $f:ident;)*) => { $(impl Pick<$t> for M8 {
        #[inline(always)]
        fn pick(self, yes: $t, no: $t) -> $t { self.$f(yes, no) }
    })* };
}
pick!(F8: f32; I8: i32; U8: u32;);
impl Pick<M8> for M8 {
    #[inline(always)]
    fn pick(self, yes: M8, no: M8) -> M8 {
        (self & yes) | (!self & no)
    }
}
impl<T: Copy, const N: usize> Pick<[T; N]> for M8
where
    M8: Pick<T>,
{
    #[inline(always)]
    fn pick(self, yes: [T; N], no: [T; N]) -> [T; N] {
        core::array::from_fn(|k| self.pick(yes[k], no[k]))
    }
}

pub trait Real: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> {
    type M: Mask + Pick<Self>;
    type I: Copy;
    type U: Copy;
    fn all(v: f32) -> Self;
    fn least(self, o: Self) -> Self;
    fn most(self, o: Self) -> Self;
    fn down(self) -> Self;
    fn root(self) -> Self;
    fn size(self) -> Self;
    fn is_lt(self, o: Self) -> Self::M;
    fn is_le(self, o: Self) -> Self::M;
    fn is_eq(self, o: Self) -> Self::M;
    fn is_ne(self, o: Self) -> Self::M;
    fn whole(self) -> Self::I;
    fn bits_i(self) -> Self::I;
    fn bits_u(self) -> Self::U;
    #[inline(always)]
    fn within(self, lo: Self, hi: Self) -> Self {
        self.most(lo).least(hi)
    }
    #[inline(always)]
    fn smooth(self, e0: Self, e1: Self) -> Self {
        let t = ((self - e0) / (e1 - e0)).within(Self::all(0.0), Self::all(1.0));
        t * t * (Self::all(3.0) - Self::all(2.0) * t)
    }
    #[inline(always)]
    fn mixed(self, o: Self, t: Self) -> Self {
        self * (Self::all(1.0) - t) + o * t
    }
    #[inline(always)]
    fn part(self) -> Self {
        self - self.down()
    }
    #[inline(always)]
    fn sign(self) -> Self {
        let zero = Self::all(0.0);
        zero.is_lt(self).pick(Self::all(1.0), self.is_lt(zero).pick(Self::all(-1.0), zero))
    }
    #[inline(always)]
    fn step(self, edge: Self) -> Self {
        edge.is_le(self).pick(Self::all(1.0), Self::all(0.0))
    }
}

impl Real for f32 {
    type M = bool;
    type I = i32;
    type U = u32;
    #[inline(always)]
    fn all(v: f32) -> f32 {
        v
    }
    #[inline(always)]
    fn least(self, o: f32) -> f32 {
        if o < self { o } else { self }
    }
    #[inline(always)]
    fn most(self, o: f32) -> f32 {
        if o > self { o } else { self }
    }
    #[inline(always)]
    fn down(self) -> f32 {
        self.floor()
    }
    #[inline(always)]
    fn root(self) -> f32 {
        self.sqrt()
    }
    #[inline(always)]
    fn size(self) -> f32 {
        self.abs()
    }
    #[inline(always)]
    fn is_lt(self, o: f32) -> bool {
        self < o
    }
    #[inline(always)]
    fn is_le(self, o: f32) -> bool {
        self <= o
    }
    #[inline(always)]
    fn is_eq(self, o: f32) -> bool {
        self == o
    }
    #[inline(always)]
    fn is_ne(self, o: f32) -> bool {
        self != o
    }
    #[inline(always)]
    fn whole(self) -> i32 {
        self as i32
    }
    #[inline(always)]
    fn bits_i(self) -> i32 {
        self.to_bits().cast_signed()
    }
    #[inline(always)]
    fn bits_u(self) -> u32 {
        self.to_bits()
    }
}
impl Real for F8 {
    type M = M8;
    type I = I8;
    type U = U8;
    #[inline(always)]
    fn all(v: f32) -> F8 {
        F8::all(v)
    }
    #[inline(always)]
    fn least(self, o: F8) -> F8 {
        self.least(o)
    }
    #[inline(always)]
    fn most(self, o: F8) -> F8 {
        self.most(o)
    }
    #[inline(always)]
    fn down(self) -> F8 {
        self.floor()
    }
    #[inline(always)]
    fn root(self) -> F8 {
        self.root()
    }
    #[inline(always)]
    fn size(self) -> F8 {
        self.abs()
    }
    #[inline(always)]
    fn is_lt(self, o: F8) -> M8 {
        self.lt(o)
    }
    #[inline(always)]
    fn is_le(self, o: F8) -> M8 {
        self.le(o)
    }
    #[inline(always)]
    fn is_eq(self, o: F8) -> M8 {
        self.eq(o)
    }
    #[inline(always)]
    fn is_ne(self, o: F8) -> M8 {
        self.ne(o)
    }
    #[inline(always)]
    fn whole(self) -> I8 {
        self.to_i32()
    }
    #[inline(always)]
    fn bits_i(self) -> I8 {
        self.bits_i32()
    }
    #[inline(always)]
    fn bits_u(self) -> U8 {
        self.bits_u32()
    }
}

pub trait Whole: Copy {
    type M: Mask;
    type F: Real;
    type I: Copy;
    type U: Copy;
    fn plus(self, o: Self) -> Self;
    fn less(self, o: Self) -> Self;
    fn times(self, o: Self) -> Self;
    fn over(self, o: Self) -> Self;
    fn rest(self, o: Self) -> Self;
    fn below(self, o: Self) -> Self::M;
    fn same(self, o: Self) -> Self::M;
    fn real(self) -> Self::F;
    fn signed(self) -> Self::I;
    fn unsigned(self) -> Self::U;
    fn bits_f(self) -> Self::F;
}
macro_rules! whole {
    ($($t:ident $bits:expr;)*) => { $(impl Whole for $t {
        type M = bool;
        type F = f32;
        type I = i32;
        type U = u32;
        #[inline(always)]
        fn plus(self, o: $t) -> $t { self.wrapping_add(o) }
        #[inline(always)]
        fn less(self, o: $t) -> $t { self.wrapping_sub(o) }
        #[inline(always)]
        fn times(self, o: $t) -> $t { self.wrapping_mul(o) }
        #[inline(always)]
        fn over(self, o: $t) -> $t { if o == 0 { self } else { self.wrapping_div(o) } }
        #[inline(always)]
        fn rest(self, o: $t) -> $t { if o == 0 { 0 } else { self.wrapping_rem(o) } }
        #[inline(always)]
        fn below(self, o: $t) -> bool { self < o }
        #[inline(always)]
        fn same(self, o: $t) -> bool { self == o }
        #[inline(always)]
        fn real(self) -> f32 { self as f32 }
        #[inline(always)]
        fn signed(self) -> i32 { self as i32 }
        #[inline(always)]
        fn unsigned(self) -> u32 { self as u32 }
        #[inline(always)]
        fn bits_f(self) -> f32 { f32::from_bits($bits(self)) }
    })* };
}
whole!(i32 i32::cast_unsigned; u32 core::convert::identity;);
macro_rules! whole8 {
    ($($t:ident $e:ty, $below:expr, $real:expr, $signed:expr, $unsigned:expr;)*) => { $(impl Whole for $t {
        type M = M8;
        type F = F8;
        type I = I8;
        type U = U8;
        #[inline(always)]
        fn plus(self, o: $t) -> $t { self + o }
        #[inline(always)]
        fn less(self, o: $t) -> $t { self - o }
        #[inline(always)]
        fn times(self, o: $t) -> $t { self * o }
        #[inline(always)]
        fn over(self, o: $t) -> $t { let (a, b) = (self.array(), o.array()); $t::of(core::array::from_fn(|k| <$e as Whole>::over(a[k], b[k]))) }
        #[inline(always)]
        fn rest(self, o: $t) -> $t { let (a, b) = (self.array(), o.array()); $t::of(core::array::from_fn(|k| <$e as Whole>::rest(a[k], b[k]))) }
        #[inline(always)]
        fn below(self, o: $t) -> M8 { $below(self, o) }
        #[inline(always)]
        fn same(self, o: $t) -> M8 { self.eq(o) }
        #[inline(always)]
        fn real(self) -> F8 { $real(self) }
        #[inline(always)]
        fn signed(self) -> I8 { $signed(self) }
        #[inline(always)]
        fn unsigned(self) -> U8 { $unsigned(self) }
        #[inline(always)]
        fn bits_f(self) -> F8 { self.bits_f32() }
    })* };
}
whole8!(
    I8 i32, |a: I8, b: I8| a.lt(b), |a: I8| a.to_f32(), |a: I8| a, |a: I8| a.to_u32();
    U8 u32, |a: U8, b: U8| (a ^ U8::all(1 << 31)).to_i32().lt((b ^ U8::all(1 << 31)).to_i32()), |a: U8| (a >> U8::all(16)).to_i32().to_f32() * F8::all(65536.0) + (a & U8::all(65535)).to_i32().to_f32(), |a: U8| a.to_i32(), |a: U8| a;
);

pub trait Wide {
    type W: Copy;
    fn wide(self) -> Self::W;
    fn lanes(f: impl Fn(usize) -> Self) -> Self::W;
}
macro_rules! wide {
    ($($t:ty, $w:ident;)*) => { $(impl Wide for $t {
        type W = $w;
        #[inline(always)]
        fn wide(self) -> $w { $w::all(self) }
        #[inline(always)]
        fn lanes(f: impl Fn(usize) -> $t) -> $w { $w::of(core::array::from_fn(f)) }
    })* };
}
wide!(f32, F8; i32, I8; u32, U8; bool, M8;);
impl<T: Wide + Copy, const N: usize> Wide for [T; N] {
    type W = [T::W; N];
    #[inline(always)]
    fn wide(self) -> [T::W; N] {
        self.map(T::wide)
    }
    #[inline(always)]
    fn lanes(f: impl Fn(usize) -> [T; N]) -> [T::W; N] {
        core::array::from_fn(|n| T::lanes(|k| f(k)[n]))
    }
}

/// An index held within its list, as the card holds it.
#[inline(always)]
pub fn at(i: impl Whole<I = i32>, many: usize) -> usize {
    (i.signed().max(0) as usize).min(many - 1)
}
#[inline(always)]
pub fn gather<T: Wide + Copy>(from: &[T], at: I8) -> T::W {
    let at = at.array();
    T::lanes(|k| from[(at[k].max(0) as usize).min(from.len() - 1)])
}
#[inline(always)]
pub fn lane_of<W: Copy>(from: &[W], at: I8) -> W
where
    M8: Pick<W>,
{
    let mut out = from[0];
    for (k, v) in from.iter().enumerate().skip(1) {
        out = I8::all(k as i32).eq(at).pick(*v, out);
    }
    out
}
#[inline(always)]
pub fn scatter<W: Copy>(into: &mut [W], at: I8, on: M8, v: W)
where
    M8: Pick<W>,
{
    for (k, o) in into.iter_mut().enumerate() {
        *o = (on & I8::all(k as i32).eq(at)).pick(v, *o);
    }
}

#[cfg(test)]
mod tests;
