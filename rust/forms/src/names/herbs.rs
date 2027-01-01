//! The small plants' names (`super`): kin by their form, a genus' ending for each sort of them; what one would notice of one, its flowers and their
//! markings, its leaves, its stature. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, stature, when, within};
use crate::flora::herbs::{Form, Head, Herb, Mark, Tip};
use crate::pigment::Guise;

/// Its genera's endings, each of a sort of them: ferns, horsetails, rayed flowers, cups, bulbs, flags, faces, bells, plates, balls, spikes, froths, lichens, cushions, mosses,
/// creeping mats, thick leaves, paddles, hearts, reeds, clubs, mops, rushes, pads, a salt marsh's candles, what is like grass, cotton.
pub const ENDINGS: [&str; 27] = [
    "opteris", "oseta", "anthemis", "anemone", "oscilla", "iris", "orchis", "ocampana", "angelica", "osphaera", "ostachys", "ospiraea", "ocladonia", "osilene", "obryella", "ovinca", "aloe", "omusa",
    "ocasia", "arundina", "otypha", "opapyra", "oscirpa", "onymphaea", "osalsola", "agrostis", "eriophora",
];

/// A form's genus' ending, by its number among them, and its plain noun; none for the roots a tree breathes by, which are that tree's.
pub fn of_form(form: Form) -> Option<(usize, &'static str)> {
    Some(match form {
        Form::Vase => (0, "crownfern"),
        Form::Shuttlecock => (0, "plumefern"),
        Form::Tongue => (0, "strapfern"),
        Form::OakFern => (0, "lacefern"),
        Form::Bracken => (0, "bracken"),
        Form::Horsetail => (1, "jointweed"),
        Form::Daisy => (2, "rayflower"),
        Form::Coneflower => (2, "coneflower"),
        Form::Marigold => (2, "ruffleflower"),
        Form::Thistle => (2, "thistle"),
        Form::Cup => (3, "cupflower"),
        Form::Lily => (4, "lily"),
        Form::Tulip => (4, "chaliceflower"),
        Form::Swords => (5, "flag"),
        Form::Orchid => (6, "orchid"),
        Form::Bell => (7, "bellflower"),
        Form::Umbel => (8, "plateflower"),
        Form::TallHerb => (8, "giantwort"),
        Form::Globe => (9, "ballflower"),
        Form::Spire => (10, "spireflower"),
        Form::Wand => (10, "wandflower"),
        Form::Torch => (10, "torchflower"),
        Form::Froth => (11, "frothflower"),
        Form::Lichen => (12, "lichen"),
        Form::Cushion => (13, "starcushion"),
        Form::Moss => (14, "moss"),
        Form::Creeper => (15, "matweed"),
        Form::Rosette => (16, "rosette"),
        Form::Paddles => (17, "paddleleaf"),
        Form::Hearts => (18, "heartleaf"),
        Form::Reed => (19, "reed"),
        Form::Plume => (19, "plumereed"),
        Form::Clubs => (20, "clubreed"),
        Form::Mops => (21, "mopreed"),
        Form::Rushes => (22, "marshrush"),
        Form::Pads => (23, "padlily"),
        Form::Candles => (24, "saltcandle"),
        Form::Tuft => (25, "tuftgrass"),
        Form::Tussock => (25, "tussock"),
        Form::Feather => (25, "feathergrass"),
        Form::Hummock => (25, "hummockgrass"),
        Form::Cotton => (26, "cottonsedge"),
        Form::Pencils | Form::Knees => return None,
    })
}

/// The names of a world's small plants; the roots a tree breathes by, none.
pub fn names_of(kinds: &[&Herb], world: u32) -> Vec<Option<Name>> {
    let (at, all): (Vec<usize>, Vec<Told>) = kinds.iter().enumerate().filter_map(|(i, k)| Some((i, told(k)?))).unzip();
    let mut names = vec![None; kinds.len()];
    at.into_iter().zip(named(Family::Herbs, &all, world)).for_each(|(i, n)| names[i] = Some(n));
    names
}
fn told(k: &Herb) -> Option<Told> {
    of_form(k.form).map(|(ending, noun)| Told { own: k.seed, genus: k.form as u32, ending: ENDINGS[ending], noun, traits: traits_of(k) })
}
/// What one would notice of its flowers: their markings, their petals, their colour (a few sorts in a field: many-coloured).
fn of_flowers(k: &Herb) -> Vec<Trait> {
    let Some(s) = k.sorts.first().filter(|_| k.ranges.flowers.head != Head::None && !k.form.grassy()) else { return Vec::new() };
    let (hue, petals) = (hue_of(s.hue), matches!(k.ranges.flowers.head, Head::Cup | Head::Daisy | Head::Petals | Head::Double));
    vec![
        (hue.latin, hue.plain, 0.68 + 0.26 * hue.rare),
        when(k.sorts.len() > 2, "versicolor", "Motley", 0.83),
        when(s.mark == Mark::Spots, "maculata", "Spotted", 0.92),
        when(s.mark == Mark::Stripe, "striata", "Striped", 0.9),
        when(s.mark == Mark::Edge, "marginata", "Edged", 0.86),
        when(s.mark == Mark::Throat && k.form != Form::Torch, "oculata", "Eyed", 0.78),
        when(petals && s.tip == Tip::Fringed, "fimbriata", "Fringed", 0.91),
        when(petals && s.tip == Tip::Pointed, "stellata", "Starry", 0.73),
        when(petals && s.tip == Tip::Notched, "incisa", "Notched", 0.71),
        when(petals && s.rows > 1, "plena", "Double", 0.8),
        when(within(k.ranges.flowers.size, k.head[0]) > 0.85, "grandiflora", "Great", 0.79),
        when(k.closes(), "diurna", "Daylight", 0.56),
    ]
}
/// What one would notice of it, the strongest first.
pub fn traits_of(k: &Herb) -> Vec<Trait> {
    let (g, c, skin) = (&k.ranges, &k.colours, hue_of(k.skin));
    let [pairs, _, _, deep, _, again] = k.cut;
    let leafy = k.leaves > 0 && g.skins.is_empty();
    let all = [
        when(!g.skins.is_empty(), skin.latin, skin.plain, 0.9),
        when(leafy && c.guise == Guise::Red, "sanguinea", "Blood", 0.96),
        when(leafy && c.guise == Guise::Silver, "argentea", "Silver", 0.94),
        when(leafy && c.guise == Guise::Wax, "glauca", "Blue-grey", 0.77),
        when(leafy && pairs > 0.0 && again > 0.5, "bipinnata", "Lacy", 0.7),
        when(leafy && pairs > 0.0 && deep > 0.85, "dissecta", "Cutleaf", 0.62),
        when(leafy && pairs > 0.0 && deep < 0.5, "crenata", "Scalloped", 0.6),
        when(leafy && within(g.slim, k.slim) < 0.15, "angustifolia", "Narrowleaf", 0.57),
        when(leafy && within(g.slim, k.slim) > 0.85, "latifolia", "Broadleaf", 0.58),
        when(leafy && within(g.leaves, f64::from(k.leaves)) > 0.85, "foliosa", "Leafy", 0.5),
        when(g.droop > 0.5, "cernua", "Nodding", 0.45),
        when(within(g.many, f64::from(k.many)) > 0.85, "gregaria", "Crowded", 0.48),
        when(within(g.wide, k.wide) > 0.85, "effusa", "Spreading", 0.47),
    ];
    sorted(all.into_iter().chain(of_flowers(k)).chain(stature(within(g.tall, k.high))).chain(LEFT))
}
