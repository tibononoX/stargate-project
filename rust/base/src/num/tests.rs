use super::*;

const A: [f32; 8] = [0.0, -0.5, 1.5, -2.5, 3.25e7, -1e-3, 7.0, 0.999];
const B: [f32; 8] = [1.0, -0.5, -1.5, 2.0, 3.0, 1e-3, 7.5, -4.0];

#[test]
fn eight_answer_as_one() {
    let (a, b) = (F8::of(A), F8::of(B));
    let two = |f: fn(f32, f32) -> f32, g: fn(F8, F8) -> F8| assert_eq!(core::array::from_fn::<u32, 8, _>(|k| f(A[k], B[k]).to_bits()), g(a, b).array().map(f32::to_bits));
    two(|a, b| a + b, |a, b| a + b);
    two(|a, b| a / b, |a, b| a / b);
    two(Real::least, Real::least);
    two(Real::most, Real::most);
    two(|a, b| a.smooth(b, 3.0), |a, b| Real::smooth(a, b, F8::all(3.0)));
    two(|a, b| a.mixed(b, 0.3), |a, b| Real::mixed(a, b, F8::all(0.3)));
    two(|a, _| a.down(), |a, _| a.floor());
    two(|a, b| a.is_lt(b).pick(a, b), |a, b| a.lt(b).pick(a, b));
    two(|a, _| a.sign(), |a, _| Real::sign(a));
}

#[test]
fn whole_numbers_wrap_alike() {
    let (a, b) = ([1, -7, i32::MAX, i32::MIN, 12, -1, 374_761_393, 5], [3, 2, 5, -1, 0, 9, -668_265_263, 31]);
    let (x, y) = (I8::of(a), I8::of(b));
    let two = |f: fn(i32, i32) -> i32, g: fn(I8, I8) -> I8| assert_eq!(core::array::from_fn::<i32, 8, _>(|k| f(a[k], b[k])), g(x, y).array());
    two(Whole::plus, Whole::plus);
    two(Whole::times, Whole::times);
    two(Whole::over, Whole::over);
    two(Whole::rest, Whole::rest);
    let u = [0, 1, 65_535, 65_536, u32::MAX, 1 << 31, 4_294_967_040, 16_777_217];
    assert_eq!(u.map(|v| v as f32), U8::of(u).real().array());
    assert_eq!(u.map(|v| v < 65_536), core::array::from_fn(|k| U8::of(u).below(U8::all(65_536)).bits() >> k & 1 == 1));
}

#[test]
fn lanes_read_and_write_apart() {
    let at = I8::of([0, 1, 2, 3, 3, 2, 1, 9]);
    assert_eq!(gather(&[10, 20, 30, 40_i32], at).array(), [10, 20, 30, 40, 40, 30, 20, 40]);
    let mut into = [F8::all(0.0); 4];
    scatter(&mut into, at, M8::of([true, true, false, true, true, true, true, true]), F8::of(A));
    assert_eq!(into[2].array(), [0.0, 0.0, 0.0, 0.0, 0.0, A[5], 0.0, 0.0]);
    assert_eq!(lane_of(&into, at).array()[5], A[5]);
}

#[test]
fn vectors_and_matrices() {
    let m = M3::new(V3::new(1.0, 2.0, 3.0), V3::new(0.0, 1.0, 4.0), V3::new(5.0, 6.0, 0.0));
    let v = V3::new(1.0, -1.0, 2.0);
    assert_eq!(m * v, v * transpose(m));
    assert_eq!((m * v).array(), [11.0, 13.0, -1.0]);
    let w = m.wide() * v.wide();
    assert_eq!(w.map(|f| f.array()[3]), m * v);
    assert_eq!(dot(cross(v, m.c[0]), v), 0.0);
}
