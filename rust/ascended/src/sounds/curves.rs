//! Two of the game's rules drawn as curves: how a sound's level falls with distance, by the way it takes to the ear; how often a voice calls by the hour and
//! the season, as many squares as half hours, the lighter the more.
use base::glam::Vec3;
use egui::{Align2, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use rules::environment::Season;
use sound::covers::{Lot, lot_of};
use sound::life::{Moment, activity, by_covers, life_of};
use sound::own::Figures;
use sound::place::{Air, Nothing, UNHEARD, way};
use sound::score::World;
use ui::look;

use super::map::{far, hour};
use super::pictured::shade;
use super::places::sun;
use super::strip::{OTHER, TODAYS};
use crate::families::rows::words;

/// How far it is drawn, m.
const NEAR: f32 = 1.0;
const FAR: f32 = 3000.0;

/// dB at the ear so far from it, on open ground with nothing between.
pub fn heard_at(f: &Figures, m: f32, air: &Air) -> f32 {
    way(Vec3::new(0.0, 0.0, m), f.spl, f.width, air, &Nothing).spl
}

/// Its level by its distance: the game's faint under the one tried.
pub fn falls(ui: &mut Ui, (game, tried): (&Figures, &Figures), air: &Air) {
    let u = look::UNIT;
    let (all, response) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0 * u), Sense::hover());
    let r = Rect::from_min_max(all.min + vec2(2.6 * u, 0.6 * u), all.max - vec2(0.6 * u, 1.6 * u));
    let p = ui.painter_at(all);
    if heard_at(tried, 1.0, air) <= UNHEARD {
        p.text(r.center(), Align2::CENTER_CENTER, "Nothing is heard without air", look::read(0.9), look::SECOND);
        return;
    }
    let most = heard_at(game, NEAR, air).max(heard_at(tried, NEAR, air));
    let high = (most / 20.0).ceil() * 20.0;
    let share = |m: f32| (m / NEAR).ln() / (FAR / NEAR).ln();
    let at = |m: f32, db: f32| pos2(r.left() + share(m) * r.width(), egui::remap_clamp(db, 0.0..=high, r.bottom()..=r.top()));
    let grid = Stroke::new(1.0, look::faded(look::LINE, 0.2));
    for k in 0..=(high / 20.0) as usize {
        let db = 20.0 * k as f32;
        p.hline(r.x_range(), at(NEAR, db).y, grid);
        p.text(pos2(r.left() - 0.3 * u, at(NEAR, db).y), Align2::RIGHT_CENTER, format!("{db:.0}"), look::read(0.75), look::SECOND);
    }
    for m in [1.0, 10.0, 100.0, 1000.0] {
        p.vline(at(m, 0.0).x, r.y_range(), grid);
        p.text(pos2(at(m, 0.0).x, r.bottom() + 0.2 * u), Align2::CENTER_TOP, if m < 1000.0 { format!("{m:.0} m") } else { "1 km".into() }, look::read(0.75), look::SECOND);
    }
    let line = |f: &Figures| (0..=60).map(|k| NEAR * (FAR / NEAR).powf(k as f32 / 60.0)).map(|m| at(m, heard_at(f, m, air))).collect::<Vec<_>>();
    p.add(Shape::line(line(game), Stroke::new(2.0, look::faded(TODAYS, if game == tried { 1.0 } else { 0.6 }))));
    if game != tried {
        p.add(Shape::line(line(tried), Stroke::new(2.0, OTHER)));
        for (k, (name, c)) in [("Today's", TODAYS), ("As tried", OTHER)].into_iter().enumerate() {
            let at = r.right_top() + vec2(0.0, (0.2 + 1.2 * k as f32) * u);
            let there = p.text(at, Align2::RIGHT_TOP, name, look::read(0.8), look::TEXT);
            p.hline(there.left() - 1.1 * u..=there.left() - 0.3 * u, there.center().y, Stroke::new(2.0, c));
        }
    }
    if let Some(q) = response.hover_pos().filter(|q| r.x_range().contains(q.x)) {
        let m = NEAR * (FAR / NEAR).powf((q.x - r.left()) / r.width());
        p.vline(q.x, r.y_range(), Stroke::new(1.0, look::faded(look::TEXT, 0.5)));
        let said = format!("{}: {:.0} dB", far(m), heard_at(tried, m, air));
        response.on_hover_text_at_pointer(if game == tried { said } else { format!("{said}; the game's {:.0} dB", heard_at(game, m, air)) });
    }
}

/// What calls in a world: each kind's name, how often it does at a moment, a minute (a chorus, which never stops: how much of it there is, 0 to 1).
pub struct Caller {
    pub name: String,
    chorus: bool,
    rate: Box<dyn Fn(&Moment) -> f32>,
}
/// On a cover, those it has; else those of its biome.
pub fn callers(w: &World, cover: Option<usize>) -> Vec<Caller> {
    let lot = match cover.filter(|_| by_covers(w.biome)) {
        Some(k) => lot_of(k, w),
        None => Lot::whole(&life_of(w.biome, w.variant, w.lives, w.habitability, w.seed)),
    };
    let sings = lot.singers.into_iter().map(|s| Caller { name: format!("{}, {:.0} Hz", words(&format!("{:?}", s.kind)), s.pitch), chorus: false, rate: Box::new(move |m| s.rate * activity(s.class, s.active, m)) });
    let hums = lot.crowds.into_iter().flatten().map(|(c, _)| Caller { name: words(&format!("{:?}", c.kind)), chorus: true, rate: Box::new(move |m| activity(c.class, c.active, m)) });
    sings.chain(hums).collect()
}
const YEAR: [(&str, Season); 4] = [("Spring", Season::Spring), ("Summer", Season::Summer), ("Autumn", Season::Autumn), ("Winter", Season::Winter)];
/// Half hours in a day.
const HALVES: usize = 48;
impl Caller {
    /// At an hour of a season, in this warmth and wind.
    pub fn at(&self, hour: f64, season: Season, (celsius, wind): (f32, f32)) -> f32 {
        let (high, up) = sun(hour, Some(season));
        (self.rate)(&Moment { sun: high as f32, rising: Some(up), season: Some(season), celsius, wind })
    }
    fn said(&self, v: f32) -> String {
        if self.chorus { format!("{:.0} % of it", 100.0 * v) } else { format!("{v:.1} a minute") }
    }
    /// Its day in each season, the hour heard marked.
    pub fn drawn(&self, ui: &mut Ui, now: f64, air: (f32, f32)) {
        let u = look::UNIT;
        let (all, response) = ui.allocate_exact_size(vec2(ui.available_width(), 7.4 * u), Sense::hover());
        let r = Rect::from_min_max(all.min + vec2(4.4 * u, 0.3 * u), all.max - vec2(0.6 * u, 1.5 * u));
        let p = ui.painter_at(all);
        let each: Vec<f32> = YEAR.iter().flat_map(|s| (0..HALVES).map(|k| self.at(k as f64 / 2.0, s.1, air))).collect();
        let most = each.iter().fold(0.0f32, |a, v| a.max(*v)).max(1e-6);
        let (w, h) = (r.width() / HALVES as f32, r.height() / YEAR.len() as f32);
        for (n, v) in each.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(r.left() + (n % HALVES) as f32 * w, r.top() + (n / HALVES) as f32 * h), vec2(w - 1.0, h - 2.0));
            let [a, b, c] = shade(v / most);
            p.rect_filled(cell, 0.0, egui::Color32::from_rgb(a, b, c));
        }
        for (k, s) in YEAR.iter().enumerate() {
            p.text(pos2(all.left(), r.top() + (k as f32 + 0.5) * h), Align2::LEFT_CENTER, s.0, look::read(0.8), look::SECOND);
        }
        for t in [0, 6, 12, 18, 24] {
            let align = if t == 0 { Align2::LEFT_TOP } else if t == 24 { Align2::RIGHT_TOP } else { Align2::CENTER_TOP };
            p.text(pos2(r.left() + t as f32 / 24.0 * r.width(), r.bottom() + 0.1 * u), align, format!("{t} h"), look::read(0.75), look::SECOND);
        }
        p.vline(r.left() + (now / 24.0) as f32 * r.width(), r.y_range(), Stroke::new(1.5, look::AMBER));
        if let Some(q) = response.hover_pos().filter(|q| r.contains(*q)) {
            let (k, s) = ((((q.x - r.left()) / w) as usize).min(HALVES - 1), (((q.y - r.top()) / h) as usize).min(YEAR.len() - 1));
            response.on_hover_text_at_pointer(format!("{}, {}: {}", YEAR[s].0, hour(k as f64 / 2.0), self.said(each[s * HALVES + k])));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::environment::Biome;
    use rules::system::Life as Lives;
    use sound::own::Own;
    use sound::place::EARTH;

    #[test]
    fn a_sound_falls_by_six_decibels_each_time_it_is_twice_as_far() {
        let f = Own::default().named("song");
        let fall = heard_at(&f, 20.0, &EARTH) - heard_at(&f, 40.0, &EARTH);
        assert!((fall - 6.0).abs() < 0.1, "{fall}");
        assert!(heard_at(&f, 1.0, &sound::place::NO_AIR) <= UNHEARD);
    }

    #[test]
    fn a_woods_birds_sing_most_at_dawn_in_spring() {
        let all = callers(&World { biome: Biome::Forest, variant: None, lives: Lives::Complex, habitability: 0.8, seed: 3 }, Some(4));
        let bird = all.iter().find(|c| !c.chorus).unwrap_or_else(|| panic!("no bird"));
        let at = |h, s| bird.at(h, s, (16.0, 2.0));
        assert!(at(6.0, Season::Spring) > 2.0 * at(12.0, Season::Spring), "{}", bird.name);
        assert!(at(6.0, Season::Spring) > 5.0 * at(6.0, Season::Winter));
    }
}
