//! A colour's words in the names (`super`): in Latin, in plain English, and as a fruit's or a spine's. Pure.

/// What a colour is called: in Latin; plainly; of a berry; of a spine; how seldom a flower is of it, 0 to 1 (F214: yellow and white the most, green and blue the least).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hue {
    pub latin: &'static str,
    pub plain: &'static str,
    pub berry: (&'static str, &'static str),
    pub spine: (&'static str, &'static str),
    pub rare: f64,
}
const fn hue([latin, plain]: [&'static str; 2], berry: (&'static str, &'static str), spine: (&'static str, &'static str), rare: f64) -> Hue {
    Hue { latin, plain, berry, spine, rare }
}
const WHITE: Hue = hue(["alba", "White"], ("leucocarpa", "White-berried"), ("leucacantha", "White-spined"), 0.1);
const CREAM: Hue = hue(["ochroleuca", "Cream"], ("leucocarpa", "White-berried"), ("leucacantha", "White-spined"), 0.2);
const GREY: Hue = hue(["cinerea", "Ash-grey"], ("glaucocarpa", "Grey-berried"), ("tephracantha", "Grey-spined"), 0.5);
const BLACK: Hue = hue(["nigra", "Black"], ("melanocarpa", "Black-berried"), ("melanacantha", "Black-spined"), 1.0);
const SCARLET: Hue = hue(["coccinea", "Scarlet"], ("erythrocarpa", "Red-berried"), ("erythracantha", "Red-spined"), 0.7);
const WINE: Hue = hue(["atrorubens", "Wine"], ("erythrocarpa", "Red-berried"), ("erythracantha", "Red-spined"), 0.8);
const PINK: Hue = hue(["rosea", "Pink"], ("rhodocarpa", "Pink-berried"), ("rhodacantha", "Pink-spined"), 0.4);
const ORANGE: Hue = hue(["aurantiaca", "Orange"], ("chrysocarpa", "Gold-berried"), ("chrysacantha", "Golden-spined"), 0.5);
const PEACH: Hue = hue(["persicina", "Peach"], ("rhodocarpa", "Pink-berried"), ("rhodacantha", "Pink-spined"), 0.5);
const BROWN: Hue = hue(["fusca", "Brown"], ("phaeocarpa", "Brown-berried"), ("phaeacantha", "Brown-spined"), 0.6);
const GOLDEN: Hue = hue(["aurea", "Golden"], ("chrysocarpa", "Gold-berried"), ("chrysacantha", "Golden-spined"), 0.3);
const YELLOW: Hue = hue(["lutea", "Yellow"], ("xanthocarpa", "Yellow-berried"), ("xanthacantha", "Yellow-spined"), 0.1);
const FAWN: Hue = hue(["cervina", "Fawn"], ("phaeocarpa", "Brown-berried"), ("phaeacantha", "Straw-spined"), 0.4);
const OLIVE: Hue = hue(["olivacea", "Olive"], ("chlorocarpa", "Green-berried"), ("chloracantha", "Green-spined"), 0.7);
const GREEN: Hue = hue(["viridis", "Green"], ("chlorocarpa", "Green-berried"), ("chloracantha", "Green-spined"), 0.9);
const SEA: Hue = hue(["thalassina", "Sea-green"], ("cyanocarpa", "Blue-berried"), ("cyanacantha", "Blue-spined"), 1.0);
const SKY: Hue = hue(["azurea", "Sky-blue"], ("cyanocarpa", "Blue-berried"), ("cyanacantha", "Blue-spined"), 0.9);
const BLUE: Hue = hue(["caerulea", "Blue"], ("cyanocarpa", "Blue-berried"), ("cyanacantha", "Blue-spined"), 0.9);
const VIOLET: Hue = hue(["violacea", "Violet"], ("porphyrocarpa", "Purple-berried"), ("porphyracantha", "Purple-spined"), 0.6);
const LILAC: Hue = hue(["lilacina", "Lilac"], ("porphyrocarpa", "Purple-berried"), ("porphyracantha", "Purple-spined"), 0.5);
const PURPLE: Hue = hue(["purpurea", "Purple"], ("porphyrocarpa", "Purple-berried"), ("porphyracantha", "Purple-spined"), 0.5);

/// A colour's, as the eye sorts it: how strong it is, how bright, then which way round the wheel.
pub fn hue_of(c: [f64; 3]) -> Hue {
    let (most, least) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let strong = if most > 0.0 { (most - least) / most } else { 0.0 };
    if most < 0.2 {
        return BLACK;
    }
    if strong < 0.1 {
        return if most > 0.8 { WHITE } else { GREY };
    }
    let way = match most {
        m if m == c[0] => ((c[1] - c[2]) / (most - least)).rem_euclid(6.0),
        m if m == c[1] => (c[2] - c[0]) / (most - least) + 2.0,
        _ => (c[0] - c[1]) / (most - least) + 4.0,
    } * 60.0;
    let (pale, dark) = (strong < 0.3, most < 0.62);
    match way {
        w if !(12.0..330.0).contains(&w) => if pale && !dark { PINK } else if dark { WINE } else if strong > 0.68 { SCARLET } else { PINK },
        w if w < 34.0 => if dark { BROWN } else if strong > 0.62 { ORANGE } else if pale { CREAM } else { PEACH },
        w if w < 49.0 => if dark { BROWN } else if strong > 0.5 { GOLDEN } else if most > 0.82 { CREAM } else { FAWN },
        w if w < 68.0 => if dark { OLIVE } else if strong > 0.4 { YELLOW } else { CREAM },
        w if w < 160.0 => GREEN,
        w if w < 195.0 => SEA,
        w if w < 252.0 => if most > 0.8 && strong < 0.65 { SKY } else { BLUE },
        w if w < 290.0 => if pale { LILAC } else { VIOLET },
        _ => if pale { LILAC } else { PURPLE },
    }
}
