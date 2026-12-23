#![allow(unsafe_code)]
use core::arch::wasm32::*;
use core::ops::*;

/// Eight as two fours: what a browser works out at once.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct F8(v128, v128);
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct I8(v128, v128);
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct U8(v128, v128);
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct M8(v128, v128);

macro_rules! op {
    ($t:ident, $o:ident, $($op:ident $f:ident $e:expr;)*) => { $(
        impl $op<$o> for $t {
            type Output = $t;
            #[inline(always)]
            fn $f(self, o: $o) -> $t { $t($e(self.0, o.0), $e(self.1, o.1)) }
        }
    )* };
}
op!(F8, F8, Add add f32x4_add; Sub sub f32x4_sub; Mul mul f32x4_mul; Div div f32x4_div;);
op!(I8, I8, Add add i32x4_add; Sub sub i32x4_sub; Mul mul i32x4_mul; BitAnd bitand v128_and; BitOr bitor v128_or; BitXor bitxor v128_xor;);
op!(U8, U8, Add add i32x4_add; Sub sub i32x4_sub; Mul mul i32x4_mul; BitAnd bitand v128_and; BitOr bitor v128_or; BitXor bitxor v128_xor;
    Shl shl |a, b| shifted(a, b, i32x4_shl, |a, b| a.checked_shl(b).unwrap_or(0)); Shr shr |a, b| shifted(a, b, u32x4_shr, |a, b| a.checked_shr(b).unwrap_or(0)););
op!(I8, U8, Shl shl |a, b| shifted(a, b, i32x4_shl, |a, b| a.checked_shl(b).unwrap_or(0)); Shr shr |a, b| shifted(a, b, i32x4_shr, |a, b| (a.cast_signed() >> b.min(31)).cast_unsigned()););
op!(M8, M8, BitAnd bitand v128_and; BitOr bitor v128_or; BitXor bitxor v128_xor;);

/// Each by its own: a browser shifts four by one same number, which the rules' are but for a few (told as they are built, for a number written there).
#[inline(always)]
fn shifted(a: v128, by: v128, four: fn(v128, u32) -> v128, one: fn(u32, u32) -> u32) -> v128 {
    let b = u32x4_extract_lane::<0>(by);
    if b < 32 && i32x4_all_true(i32x4_eq(by, u32x4_splat(b))) { four(a, b) } else { apart(a, by, one) }
}
#[inline(never)]
fn apart(a: v128, by: v128, one: fn(u32, u32) -> u32) -> v128 {
    let l = u32x4_extract_lane::<0>;
    let (m, n) = (u32x4_extract_lane::<1>, u32x4_extract_lane::<2>);
    let o = u32x4_extract_lane::<3>;
    u32x4(one(l(a), l(by)), one(m(a), m(by)), one(n(a), n(by)), one(o(a), o(by)))
}

impl Neg for F8 {
    type Output = F8;
    #[inline(always)]
    fn neg(self) -> F8 {
        F8(f32x4_neg(self.0), f32x4_neg(self.1))
    }
}
impl Neg for I8 {
    type Output = I8;
    #[inline(always)]
    fn neg(self) -> I8 {
        I8(i32x4_neg(self.0), i32x4_neg(self.1))
    }
}
impl Not for M8 {
    type Output = M8;
    #[inline(always)]
    fn not(self) -> M8 {
        M8(v128_not(self.0), v128_not(self.1))
    }
}

macro_rules! two {
    ($($t:ident: $f:ident($($p:ident: $pt:ident)?) -> $r:ident = $e:expr;)*) => { $(
        impl $t {
            #[inline(always)]
            pub fn $f(self $(, $p: $pt)?) -> $r { $r($e(self.0 $(, $p.0)?), $e(self.1 $(, $p.1)?)) }
        }
    )* };
}
two! {
    // (`pmin`: b if b < a, else a; `pmax`: b if a < b, else a.)
    F8: least(o: F8) -> F8 = f32x4_pmin;
    F8: most(o: F8) -> F8 = f32x4_pmax;
    F8: floor() -> F8 = f32x4_floor;
    F8: root() -> F8 = f32x4_sqrt;
    F8: abs() -> F8 = f32x4_abs;
    F8: lt(o: F8) -> M8 = f32x4_lt;
    F8: le(o: F8) -> M8 = f32x4_le;
    F8: eq(o: F8) -> M8 = f32x4_eq;
    F8: ne(o: F8) -> M8 = f32x4_ne;
    F8: to_i32() -> I8 = i32x4_trunc_sat_f32x4;
    F8: bits_i32() -> I8 = same;
    F8: bits_u32() -> U8 = same;
    I8: lt(o: I8) -> M8 = i32x4_lt;
    I8: eq(o: I8) -> M8 = i32x4_eq;
    I8: least(o: I8) -> I8 = i32x4_min;
    U8: least(o: U8) -> U8 = u32x4_min;
    I8: most(o: I8) -> I8 = i32x4_max;
    U8: most(o: U8) -> U8 = u32x4_max;
    I8: to_f32() -> F8 = f32x4_convert_i32x4;
    I8: to_u32() -> U8 = same;
    I8: bits_f32() -> F8 = same;
    U8: eq(o: U8) -> M8 = i32x4_eq;
    U8: to_i32() -> I8 = same;
    U8: bits_f32() -> F8 = same;
}
#[inline(always)]
fn same(v: v128) -> v128 {
    v
}

impl M8 {
    #[inline(always)]
    pub fn any(self) -> bool {
        v128_any_true(v128_or(self.0, self.1))
    }
    #[inline(always)]
    pub fn every(self) -> bool {
        i32x4_all_true(v128_and(self.0, self.1))
    }
    #[inline(always)]
    pub fn bits(self) -> u8 {
        i32x4_bitmask(self.0) | i32x4_bitmask(self.1) << 4
    }
    #[inline(always)]
    pub fn f32(self, yes: F8, no: F8) -> F8 {
        F8(v128_bitselect(yes.0, no.0, self.0), v128_bitselect(yes.1, no.1, self.1))
    }
    #[inline(always)]
    pub fn i32(self, yes: I8, no: I8) -> I8 {
        I8(v128_bitselect(yes.0, no.0, self.0), v128_bitselect(yes.1, no.1, self.1))
    }
    #[inline(always)]
    pub fn u32(self, yes: U8, no: U8) -> U8 {
        U8(v128_bitselect(yes.0, no.0, self.0), v128_bitselect(yes.1, no.1, self.1))
    }
    #[inline(always)]
    pub fn all(v: bool) -> M8 {
        let v = i32x4_splat(-i32::from(v));
        M8(v, v)
    }
    #[inline(always)]
    pub fn of(v: [bool; 8]) -> M8 {
        let v = I8::of(v.map(|b| -i32::from(b)));
        M8(v.0, v.1)
    }
}
macro_rules! all {
    ($($t:ident $v:ty, $splat:ident;)*) => { $(
        impl $t {
            #[inline(always)]
            pub fn all(v: $v) -> $t { $t($splat(v), $splat(v)) }
            #[inline(always)]
            pub fn of(v: [$v; 8]) -> $t {
                // SAFETY: the same bytes, in the same order.
                unsafe { core::mem::transmute::<[$v; 8], $t>(v) }
            }
            #[inline(always)]
            pub fn array(self) -> [$v; 8] {
                // SAFETY: as above.
                unsafe { core::mem::transmute::<$t, [$v; 8]>(self) }
            }
        }
    )* };
}
all!(F8 f32, f32x4_splat; I8 i32, i32x4_splat; U8 u32, u32x4_splat;);
