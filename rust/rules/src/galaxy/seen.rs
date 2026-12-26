//! Which constellation a star is in, seen from Earth: the one whose middle is nearest its way (docs/STAR_NAMES.md).
use super::SUN;
use super::place::way_of;
use crate::light::V3;
use crate::vec3::dot3;

/// Each constellation's short name as the astronomers write it, its middle: hours, degrees.
const CONSTELLATIONS: [(&str, f64, f64); 72] = [
    ("And", 0.8, 37.0),
    ("Aqr", 22.3, -11.0),
    ("Aql", 19.7, 3.0),
    ("Ara", 17.3, -56.0),
    ("Ari", 2.6, 21.0),
    ("Aur", 6.1, 42.0),
    ("Boo", 14.7, 31.0),
    ("Cam", 8.9, 69.0),
    ("Cnc", 8.6, 20.0),
    ("CVn", 13.1, 40.0),
    ("CMa", 6.8, -22.0),
    ("CMi", 7.7, 6.0),
    ("Cap", 21.0, -18.0),
    ("Car", 8.7, -63.0),
    ("Cas", 1.3, 62.0),
    ("Cen", 13.1, -47.0),
    ("Cep", 2.5, 71.0),
    ("Cet", 1.7, -7.0),
    ("Cir", 14.6, -63.0),
    ("Col", 5.9, -35.0),
    ("Com", 12.8, 23.0),
    ("CrA", 18.6, -41.0),
    ("CrB", 15.8, 33.0),
    ("Crv", 12.4, -18.0),
    ("Crt", 11.4, -16.0),
    ("Cru", 12.4, -60.0),
    ("Cyg", 20.6, 45.0),
    ("Del", 20.7, 12.0),
    ("Dor", 5.2, -59.0),
    ("Dra", 15.1, 67.0),
    ("Equ", 21.2, 8.0),
    ("Eri", 3.3, -29.0),
    ("Gem", 7.1, 23.0),
    ("Gru", 22.5, -46.0),
    ("Her", 17.4, 27.0),
    ("Hya", 11.6, -14.0),
    ("Hyi", 2.3, -70.0),
    ("Ind", 21.9, -59.0),
    ("Lac", 22.5, 46.0),
    ("Leo", 10.7, 13.0),
    ("Lep", 5.6, -19.0),
    ("Lib", 15.2, -15.0),
    ("Lup", 15.2, -42.0),
    ("Lyn", 8.0, 47.0),
    ("Lyr", 18.9, 36.0),
    ("Mon", 7.1, 1.0),
    ("Mus", 12.6, -70.0),
    ("Nor", 16.0, -52.0),
    ("Oph", 17.4, -8.0),
    ("Ori", 5.6, 6.0),
    ("Pav", 19.6, -66.0),
    ("Peg", 22.7, 20.0),
    ("Per", 3.2, 45.0),
    ("Phe", 0.9, -49.0),
    ("Psc", 0.5, 14.0),
    ("PsA", 22.3, -31.0),
    ("Pup", 7.3, -31.0),
    ("Pyx", 8.9, -27.0),
    ("Scl", 0.4, -32.0),
    ("Sco", 16.9, -31.0),
    ("Sct", 18.7, -10.0),
    ("Ser", 15.8, 11.0),
    ("Sex", 10.3, -3.0),
    ("Sge", 19.7, 19.0),
    ("Sgr", 18.4, -29.0),
    ("Tau", 4.7, 15.0),
    ("TrA", 16.1, -65.0),
    ("Tri", 2.2, 31.0),
    ("UMa", 11.3, 51.0),
    ("Vel", 9.6, -47.0),
    ("Vir", 13.4, -4.0),
    ("Vul", 20.2, 24.0),
];

/// The short name of the constellation a place is in from Earth, light years.
pub fn constellation(at: V3) -> &'static str {
    let to: V3 = core::array::from_fn(|i| at[i] - SUN[i]);
    let near = |c: &(&str, f64, f64)| dot3(way_of(c.1, c.2), to);
    CONSTELLATIONS.iter().map(|c| (near(c), c.0)).max_by(|a, b| a.0.total_cmp(&b.0)).map_or("Sgr", |c| c.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The galaxy's middle is in Sagittarius, what is right away from it in Auriga or Taurus, what is above us in Coma Berenices, below us in Sculptor.
    #[test]
    fn stars_are_in_the_constellation_they_are_seen_in() {
        assert_eq!(constellation([0.0; 3]), "Sgr");
        assert!(["Aur", "Tau"].contains(&constellation(SUN.map(|v| v * 1.5))));
        assert_eq!([1000.0, -1000.0].map(|z| constellation([SUN[0], SUN[1], SUN[2] + z])), ["Com", "Scl"]);
    }
}
