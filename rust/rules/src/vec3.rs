use base::sums::{cos, length, pow, sin};

pub type Vec3 = [f64; 3];

pub fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn dot3(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn scale3(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn length3(a: Vec3) -> f64 {
    length(a)
}
pub fn unit3(a: Vec3) -> Vec3 {
    let l = length3(a);
    scale3(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}

/// Where a body is round what it goes round, `angle` from its orbit's nearest point, AU.
pub fn orbit_at(distance: f64, e: f64, p: Vec3, q: Vec3, angle: f64) -> Vec3 {
    let r = (distance * (1.0 - pow(e, 2.0))) / (1.0 + e * cos(angle));
    let (c, s) = (r * cos(angle), r * sin(angle));
    [p[0] * c + q[0] * s, p[1] * c + q[1] * s, p[2] * c + q[2] * s]
}
