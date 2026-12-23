#![allow(unsafe_code, unused_unsafe)]
use core::arch::x86_64::*;
use core::ops::*;

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct F8(__m256);
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct I8(__m256i);
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct U8(__m256i);
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct M8(__m256);

macro_rules! op {
    ($t:ty, $($op:ident $f:ident ($a:ident, $b:ident) $e:expr;)*) => { $(
        impl $op for $t {
            type Output = $t;
            #[inline(always)]
            fn $f(self, o: $t) -> $t {
                let ($a, $b) = (self.0, o.0);
                // SAFETY: the whole program is built for AVX2 (.cargo/config.toml), and only then is this file in it.
                Self(unsafe { $e })
            }
        }
    )* };
}
macro_rules! get {
    ($(($($v:tt)*) $t:ty: $f:ident($($p:ident: $pt:ty),*) -> $r:ty = $e:expr;)*) => { $(
        impl $t {
            #[inline(always)]
            $($v)* fn $f(self, $($p: $pt),*) -> $r {
                // SAFETY: as above.
                unsafe { $e(self) }
            }
        }
    )* };
}

op!(F8, Add add (a, b) _mm256_add_ps(a, b); Sub sub (a, b) _mm256_sub_ps(a, b); Mul mul (a, b) _mm256_mul_ps(a, b); Div div (a, b) _mm256_div_ps(a, b););
op!(I8, Add add (a, b) _mm256_add_epi32(a, b); Sub sub (a, b) _mm256_sub_epi32(a, b); Mul mul (a, b) _mm256_mullo_epi32(a, b);
    BitAnd bitand (a, b) _mm256_and_si256(a, b); BitOr bitor (a, b) _mm256_or_si256(a, b); BitXor bitxor (a, b) _mm256_xor_si256(a, b););
op!(U8, Add add (a, b) _mm256_add_epi32(a, b); Sub sub (a, b) _mm256_sub_epi32(a, b); Mul mul (a, b) _mm256_mullo_epi32(a, b);
    BitAnd bitand (a, b) _mm256_and_si256(a, b); BitOr bitor (a, b) _mm256_or_si256(a, b); BitXor bitxor (a, b) _mm256_xor_si256(a, b);
    Shl shl (a, b) _mm256_sllv_epi32(a, b); Shr shr (a, b) _mm256_srlv_epi32(a, b););
op!(M8, BitAnd bitand (a, b) _mm256_and_ps(a, b); BitOr bitor (a, b) _mm256_or_ps(a, b); BitXor bitxor (a, b) _mm256_xor_ps(a, b););

impl Shl<U8> for I8 {
    type Output = I8;
    #[inline(always)]
    fn shl(self, o: U8) -> I8 {
        // SAFETY: as above.
        I8(unsafe { _mm256_sllv_epi32(self.0, o.0) })
    }
}
impl Shr<U8> for I8 {
    type Output = I8;
    #[inline(always)]
    fn shr(self, o: U8) -> I8 {
        // SAFETY: as above.
        I8(unsafe { _mm256_srav_epi32(self.0, o.0) })
    }
}
impl Neg for F8 {
    type Output = F8;
    #[inline(always)]
    fn neg(self) -> F8 {
        // SAFETY: as above.
        F8(unsafe { _mm256_xor_ps(self.0, _mm256_set1_ps(-0.0)) })
    }
}
impl Neg for I8 {
    type Output = I8;
    #[inline(always)]
    fn neg(self) -> I8 {
        I8::all(0) - self
    }
}
impl Not for M8 {
    type Output = M8;
    #[inline(always)]
    fn not(self) -> M8 {
        self ^ M8::all(true)
    }
}

get! {
    (pub) F8: least(o: F8) -> F8 = |a: F8| F8(_mm256_min_ps(o.0, a.0));
    (pub) F8: most(o: F8) -> F8 = |a: F8| F8(_mm256_max_ps(o.0, a.0));
    (pub) F8: floor() -> F8 = |a: F8| F8(_mm256_floor_ps(a.0));
    (pub) F8: root() -> F8 = |a: F8| F8(_mm256_sqrt_ps(a.0));
    (pub) F8: abs() -> F8 = |a: F8| F8(_mm256_andnot_ps(_mm256_set1_ps(-0.0), a.0));
    (pub) F8: lt(o: F8) -> M8 = |a: F8| M8(_mm256_cmp_ps::<_CMP_LT_OQ>(a.0, o.0));
    (pub) F8: le(o: F8) -> M8 = |a: F8| M8(_mm256_cmp_ps::<_CMP_LE_OQ>(a.0, o.0));
    (pub) F8: eq(o: F8) -> M8 = |a: F8| M8(_mm256_cmp_ps::<_CMP_EQ_OQ>(a.0, o.0));
    (pub) F8: ne(o: F8) -> M8 = |a: F8| M8(_mm256_cmp_ps::<_CMP_NEQ_UQ>(a.0, o.0));
    (pub) F8: to_i32() -> I8 = |a: F8| I8(_mm256_cvttps_epi32(a.0));
    (pub) F8: bits_i32() -> I8 = |a: F8| I8(_mm256_castps_si256(a.0));
    (pub) F8: bits_u32() -> U8 = |a: F8| U8(_mm256_castps_si256(a.0));
    (pub) F8: array() -> [f32; 8] = |a: F8| core::mem::transmute(a.0);
    (pub) I8: lt(o: I8) -> M8 = |a: I8| M8(_mm256_castsi256_ps(_mm256_cmpgt_epi32(o.0, a.0)));
    (pub) I8: eq(o: I8) -> M8 = |a: I8| M8(_mm256_castsi256_ps(_mm256_cmpeq_epi32(a.0, o.0)));
    (pub) I8: least(o: I8) -> I8 = |a: I8| I8(_mm256_min_epi32(a.0, o.0));
    (pub) U8: least(o: U8) -> U8 = |a: U8| U8(_mm256_min_epu32(a.0, o.0));
    (pub) I8: most(o: I8) -> I8 = |a: I8| I8(_mm256_max_epi32(a.0, o.0));
    (pub) U8: most(o: U8) -> U8 = |a: U8| U8(_mm256_max_epu32(a.0, o.0));
    (pub) I8: to_f32() -> F8 = |a: I8| F8(_mm256_cvtepi32_ps(a.0));
    (pub) I8: to_u32() -> U8 = |a: I8| U8(a.0);
    (pub) I8: bits_f32() -> F8 = |a: I8| F8(_mm256_castsi256_ps(a.0));
    (pub) I8: array() -> [i32; 8] = |a: I8| core::mem::transmute(a.0);
    (pub) U8: eq(o: U8) -> M8 = |a: U8| M8(_mm256_castsi256_ps(_mm256_cmpeq_epi32(a.0, o.0)));
    (pub) U8: to_i32() -> I8 = |a: U8| I8(a.0);
    (pub) U8: bits_f32() -> F8 = |a: U8| F8(_mm256_castsi256_ps(a.0));
    (pub) U8: array() -> [u32; 8] = |a: U8| core::mem::transmute(a.0);
    (pub) M8: any() -> bool = |a: M8| _mm256_movemask_ps(a.0) != 0;
    (pub) M8: every() -> bool = |a: M8| _mm256_movemask_ps(a.0) == 255;
    (pub) M8: bits() -> u8 = |a: M8| _mm256_movemask_ps(a.0) as u8;
    (pub) M8: f32(yes: F8, no: F8) -> F8 = |a: M8| F8(_mm256_blendv_ps(no.0, yes.0, a.0));
    (pub) M8: i32(yes: I8, no: I8) -> I8 = |a: M8| I8(_mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(no.0), _mm256_castsi256_ps(yes.0), a.0)));
    (pub) M8: u32(yes: U8, no: U8) -> U8 = |a: M8| U8(_mm256_castps_si256(_mm256_blendv_ps(_mm256_castsi256_ps(no.0), _mm256_castsi256_ps(yes.0), a.0)));
}

impl F8 {
    #[inline(always)]
    pub fn all(v: f32) -> F8 {
        // SAFETY: as above.
        F8(unsafe { _mm256_set1_ps(v) })
    }
    #[inline(always)]
    pub fn of(v: [f32; 8]) -> F8 {
        // SAFETY: as above.
        F8(unsafe { _mm256_loadu_ps(v.as_ptr()) })
    }
}
impl I8 {
    #[inline(always)]
    pub fn all(v: i32) -> I8 {
        // SAFETY: as above.
        I8(unsafe { _mm256_set1_epi32(v) })
    }
    #[inline(always)]
    pub fn of(v: [i32; 8]) -> I8 {
        // SAFETY: the same bytes.
        I8(unsafe { core::mem::transmute::<[i32; 8], __m256i>(v) })
    }
}
impl U8 {
    #[inline(always)]
    pub fn all(v: u32) -> U8 {
        I8::all(v.cast_signed()).to_u32()
    }
    #[inline(always)]
    pub fn of(v: [u32; 8]) -> U8 {
        // SAFETY: the same bytes.
        U8(unsafe { core::mem::transmute::<[u32; 8], __m256i>(v) })
    }
}
impl M8 {
    #[inline(always)]
    pub fn all(v: bool) -> M8 {
        I8::all(if v { -1 } else { 0 }).bits_mask()
    }
    #[inline(always)]
    pub fn of(v: [bool; 8]) -> M8 {
        I8::of(v.map(|b| if b { -1 } else { 0 })).bits_mask()
    }
}
impl I8 {
    #[inline(always)]
    fn bits_mask(self) -> M8 {
        M8(self.bits_f32().0)
    }
}
