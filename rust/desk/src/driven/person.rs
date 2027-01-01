//! `person`: the one played made of another build, or put in other clothes, where they stand: what a set or a garment is looked at by, on the ends of what looks may ask.
use forms::person::made::{HER, HIM};
use forms::person::worn::{SETS, UNIFORM};
use sim::person::holds::Figure;

use crate::flown::Flown;
use crate::personed::Personed;

pub(super) fn made(f: &mut Flown, words: &[String]) -> Result<String, String> {
    let mut who = f.walking.person.as_ref().ok_or("nobody is played")?.who;
    let mut set = UNIFORM;
    let (mut asked, ordered) = (Vec::new(), !words.is_empty());
    let mut words = words.iter();
    while let Some(w) = words.next() {
        match w.as_str() {
            "man" => who = Figure::Man,
            "woman" => who = Figure::Woman,
            w if SETS.iter().any(|s| s.name == w) => set = *SETS.iter().find(|s| s.name == w).unwrap_or(&UNIFORM),
            _ => asked.push((w, words.next().and_then(|v| v.parse::<f64>().ok()).ok_or_else(|| format!("{w}: how much, from 0 to 1? Or no such set"))?.clamp(0.0, 1.0))),
        }
    }
    let mut looks = match who {
        Figure::Man => HIM,
        Figure::Woman => HER,
    };
    for (w, v) in asked {
        *match w.as_str() {
            "weight" => &mut looks.weight,
            "muscle" => &mut looks.muscle,
            "height" => &mut looks.height,
            "old" => &mut looks.old,
            _ => return Err(format!("{w}: a build is told by weight, muscle, height, old")),
        } = v;
    }
    let mut new = Personed::of(who, &looks, &set)?;
    new.ordered = ordered;
    let said = format!("{}, {:.2} m tall, eyes at {:.2} m, {} triangles", set.name, new.tall(), new.eyes(), new.triangles());
    let higher = f.walking.taken_over(new);
    f.stands_as_high(higher);
    Ok(said)
}
