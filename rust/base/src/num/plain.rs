use core::ops::*;

#[derive(Clone, Copy, Debug)]
#[repr(align(32))]
pub struct F8([f32; 8]);
#[derive(Clone, Copy, Debug)]
#[repr(align(32))]
pub struct I8([i32; 8]);
#[derive(Clone, Copy, Debug)]
#[repr(align(32))]
pub struct U8([u32; 8]);
#[derive(Clone, Copy, Debug)]
#[repr(align(32))]
pub struct M8([bool; 8]);

#[inline(always)]
fn two<A: Copy, B: Copy, R>(a: [A; 8], b: [B; 8], f: impl Fn(A, B) -> R) -> [R; 8] {
    core::array::from_fn(|k| f(a[k], b[k]))
}
macro_rules! op {
    ($t:ty, $o:ty, $($op:ident $f:ident $e:expr;)*) => { $(
        impl $op<$o> for $t {
            type Output = $t;
            #[inline(always)]
            fn $f(self, o: $o) -> $t { Self(two(self.0, o.0, $e)) }
        }
    )* };
}
op!(F8, F8, Add add |a, b| a + b; Sub sub |a, b| a - b; Mul mul |a, b| a * b; Div div |a, b| a / b;);
op!(I8, I8, Add add |a, b| a.wrapping_add(b); Sub sub |a, b| a.wrapping_sub(b); Mul mul |a, b| a.wrapping_mul(b); BitAnd bitand |a, b| a & b; BitOr bitor |a, b| a | b; BitXor bitxor |a, b| a ^ b;);
op!(U8, U8, Add add |a, b| a.wrapping_add(b); Sub sub |a, b| a.wrapping_sub(b); Mul mul |a, b| a.wrapping_mul(b); BitAnd bitand |a, b| a & b; BitOr bitor |a, b| a | b; BitXor bitxor |a, b| a ^ b;
    Shl shl |a, b| a.checked_shl(b).unwrap_or(0); Shr shr |a, b| a.checked_shr(b).unwrap_or(0););
op!(I8, U8, Shl shl |a, b| a.checked_shl(b).unwrap_or(0); Shr shr |a, b| a >> b.min(31););
op!(M8, M8, BitAnd bitand |a, b| a & b; BitOr bitor |a, b| a | b; BitXor bitxor |a, b| a ^ b;);

impl Neg for F8 {
    type Output = F8;
    #[inline(always)]
    fn neg(self) -> F8 {
        F8(self.0.map(|v| -v))
    }
}
impl Neg for I8 {
    type Output = I8;
    #[inline(always)]
    fn neg(self) -> I8 {
        I8(self.0.map(i32::wrapping_neg))
    }
}
impl Not for M8 {
    type Output = M8;
    #[inline(always)]
    fn not(self) -> M8 {
        M8(self.0.map(|v| !v))
    }
}

macro_rules! get {
    ($($t:ty: $f:ident($($p:ident: $pt:ty),*) -> $r:ty = $e:expr;)*) => { $(
        impl $t {
            #[inline(always)]
            pub fn $f(self, $($p: $pt),*) -> $r { $e(self) }
        }
    )* };
}
get! {
    F8: least(o: F8) -> F8 = |a: F8| F8(two(a.0, o.0, |a, b| if b < a { b } else { a }));
    F8: most(o: F8) -> F8 = |a: F8| F8(two(a.0, o.0, |a, b| if b > a { b } else { a }));
    F8: floor() -> F8 = |a: F8| F8(a.0.map(f32::floor));
    F8: root() -> F8 = |a: F8| F8(a.0.map(f32::sqrt));
    F8: abs() -> F8 = |a: F8| F8(a.0.map(f32::abs));
    F8: lt(o: F8) -> M8 = |a: F8| M8(two(a.0, o.0, |a, b| a < b));
    F8: le(o: F8) -> M8 = |a: F8| M8(two(a.0, o.0, |a, b| a <= b));
    F8: eq(o: F8) -> M8 = |a: F8| M8(two(a.0, o.0, |a, b| a == b));
    F8: ne(o: F8) -> M8 = |a: F8| M8(two(a.0, o.0, |a, b| a != b));
    F8: to_i32() -> I8 = |a: F8| I8(a.0.map(|v| v as i32));
    F8: bits_i32() -> I8 = |a: F8| I8(a.0.map(|v| v.to_bits().cast_signed()));
    F8: bits_u32() -> U8 = |a: F8| U8(a.0.map(f32::to_bits));
    F8: array() -> [f32; 8] = |a: F8| a.0;
    I8: lt(o: I8) -> M8 = |a: I8| M8(two(a.0, o.0, |a, b| a < b));
    I8: eq(o: I8) -> M8 = |a: I8| M8(two(a.0, o.0, |a, b| a == b));
    I8: least(o: I8) -> I8 = |a: I8| I8(two(a.0, o.0, i32::min));
    U8: least(o: U8) -> U8 = |a: U8| U8(two(a.0, o.0, u32::min));
    I8: most(o: I8) -> I8 = |a: I8| I8(two(a.0, o.0, i32::max));
    U8: most(o: U8) -> U8 = |a: U8| U8(two(a.0, o.0, u32::max));
    I8: to_f32() -> F8 = |a: I8| F8(a.0.map(|v| v as f32));
    I8: to_u32() -> U8 = |a: I8| U8(a.0.map(i32::cast_unsigned));
    I8: bits_f32() -> F8 = |a: I8| F8(a.0.map(|v| f32::from_bits(v.cast_unsigned())));
    I8: array() -> [i32; 8] = |a: I8| a.0;
    U8: eq(o: U8) -> M8 = |a: U8| M8(two(a.0, o.0, |a, b| a == b));
    U8: to_i32() -> I8 = |a: U8| I8(a.0.map(u32::cast_signed));
    U8: bits_f32() -> F8 = |a: U8| F8(a.0.map(f32::from_bits));
    U8: array() -> [u32; 8] = |a: U8| a.0;
    M8: any() -> bool = |a: M8| a.0.contains(&true);
    M8: every() -> bool = |a: M8| !a.0.contains(&false);
    M8: bits() -> u8 = |a: M8| a.0.iter().enumerate().fold(0, |n, (k, v)| n | u8::from(*v) << k);
    M8: f32(yes: F8, no: F8) -> F8 = |a: M8| F8(core::array::from_fn(|k| if a.0[k] { yes.0[k] } else { no.0[k] }));
    M8: i32(yes: I8, no: I8) -> I8 = |a: M8| I8(core::array::from_fn(|k| if a.0[k] { yes.0[k] } else { no.0[k] }));
    M8: u32(yes: U8, no: U8) -> U8 = |a: M8| U8(core::array::from_fn(|k| if a.0[k] { yes.0[k] } else { no.0[k] }));
}
macro_rules! all {
    ($($t:ident $v:ty;)*) => { $(
        impl $t {
            #[inline(always)]
            pub fn all(v: $v) -> $t { $t([v; 8]) }
            #[inline(always)]
            pub fn of(v: [$v; 8]) -> $t { $t(v) }
        }
    )* };
}
all!(F8 f32; I8 i32; U8 u32; M8 bool;);
