//! A species' year in the Nature Viewer (the web's tree maker's YearChart.tsx; docs/seeded-trees-plan/04-their-seasons.md): its time of year, a bar
//! that moves the world's own date (as the day bar moves its hour); its season in a word, its warmth and rain then; and the year's chart: its
//! place's warmth and rain through it, and its leaves, their own colour as high as there are leaves on it; one scale each, a line where it is now.
use egui::{Color32, Rect, Shape, Stroke, Ui, pos2, vec2};
use forms::age::AGES;
use forms::place::TreePlace;
use forms::species::Whole;
use forms::year::{LeafYear, STEPS, through};
use ui::look;

/// A view's trees' time of year set to `phase`: the world's clock moved by as much of its year (`rules::calendar::year_of`), whole days of it,
/// so that its hour stays.
pub fn set(view: &mut crate::view::View, phase: f64) {
    let sky = &view.flown.over.light.sky;
    let year = rules::calendar::year_of(&sky.env, sky.seed);
    let day = view.flown.over.place().gate.env.day.minutes / 60.0;
    let by = (phase - view.year() + 0.5).rem_euclid(1.0) - 0.5;
    let days = (by * year.hours / day.max(1e-6)).round();
    if days != 0.0 {
        view.flown.later(days * 24.0);
    }
}

/// The chart's plots, units high: warmth, rain; leaves.
const HIGH: [f32; 2] = [2.2, 1.8];

/// A species' year where it grows: its place's warmth, °C, and rain, m a year, step by step from its spring's equinox; its leaves, how many
/// are on it and their colour.
pub struct Year {
    pub warmth: [f64; STEPS],
    pub rain: [f64; STEPS],
    pub leaves: Vec<(f64, Color32)>,
}

impl Year {
    pub fn of(place: &TreePlace, whole: &Whole) -> Year {
        let grown = AGES[2];
        let colour = |v: [f64; 3]| Color32::from_rgb((v[0].clamp(0.0, 1.0) * 255.0) as u8, (v[1].clamp(0.0, 1.0) * 255.0) as u8, (v[2].clamp(0.0, 1.0) * 255.0) as u8);
        let leaves = (0..STEPS)
            .map(|k| {
                let l = whole.look((k as f64 + 0.5) / STEPS as f64, grown);
                let c = whole.colours.cols[0];
                (l.leaves, colour([c[0] * l.tone[0][0], c[1] * l.tone[0][1], c[2] * l.tone[0][2]]))
            })
            .collect();
        Year { warmth: through(&place.warmth), rain: through(&place.rain).map(|r| r.max(0.0)), leaves }
    }
    fn span(v: &[f64]) -> (f64, f64) {
        v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(*x), hi.max(*x)))
    }
    /// The time of year in a word: its season; where warmth hardly changes, its rains'.
    pub fn word(&self, phase: f64) -> &'static str {
        let ((cold, hot), (least, _)) = (Year::span(&self.warmth), Year::span(&self.rain));
        if hot - cold > 9.0 && cold < 14.0 {
            return ["Spring", "Summer", "Autumn", "Winter"][((phase.rem_euclid(1.0) * 4.0).round() as usize) % 4];
        }
        if least > 0.6 {
            return if hot - cold < 6.0 {
                "No seasons to speak of"
            } else if LeafYear::at(&self.warmth, phase) > (hot + cold) / 2.0 {
                "The hot season"
            } else {
                "The cooler season"
            };
        }
        if LeafYear::at(&self.rain, phase) > 0.6 { "The rains" } else { "The dry season" }
    }
    /// Its word and its warmth and rain at a time of year.
    pub fn told(&self, phase: f64) -> String {
        format!("{}: {:.0} °C, rain {:.1} m a year", self.word(phase), LeafYear::at(&self.warmth, phase), LeafYear::at(&self.rain, phase))
    }
}

/// The year's chart, `when` its line: warmth (on a scale of 9° at the least, so that a steady year looks steady), rain, its leaves.
pub fn chart(ui: &mut Ui, year: &Year, when: f64) {
    let ((cold, hot), (least, most)) = (Year::span(&year.warmth), Year::span(&year.rain));
    let mid = (cold + hot) / 2.0;
    plot(ui, ("Warmth", &format!("{cold:.0} to {hot:.0} °C")), HIGH[0], when, |p, r| {
        let (lo, hi) = (cold.min(mid - 4.5), hot.max(mid + 4.5));
        p.add(Shape::line(line(&year.warmth, (lo, hi), r), Stroke::new(1.5, look::AMBER)));
    });
    plot(ui, ("Rain", &format!("{least:.1} to {most:.1} m a year")), HIGH[0], when, |p, r| {
        let points = line(&year.rain, (0.0, most.max(1.0)), r);
        for k in 0..STEPS {
            let [a, b] = [points[k], points[k + 1]];
            // (Each a little over the next, so that no seam shows between them.)
            let (x0, x1) = (a.x - 0.3, b.x + 0.3);
            p.add(Shape::convex_polygon(vec![pos2(x0, a.y), pos2(x1, b.y), pos2(x1, r.bottom()), pos2(x0, r.bottom())], RAIN, Stroke::NONE));
        }
    });
    plot(ui, ("Its leaves", ""), HIGH[1], when, |p, r| {
        let w = r.width() / STEPS as f32;
        for (k, (leaves, colour)) in year.leaves.iter().enumerate() {
            let x = r.left() + k as f32 * w;
            let top = r.bottom() - r.height() * *leaves as f32;
            p.rect_filled(Rect::from_min_max(pos2(x, top), pos2(x + w + 0.5, r.bottom())), 0.0, *colour);
        }
    });
}

/// The rain's fill.
const RAIN: Color32 = Color32::from_rgb(52, 120, 220);

/// A year's values as points across `r`, `lo` at its foot and `hi` at its top, the first again at the end.
fn line(v: &[f64; STEPS], (lo, hi): (f64, f64), r: Rect) -> Vec<egui::Pos2> {
    (0..=STEPS)
        .map(|k| {
            let t = ((v[k % STEPS] - lo) / (hi - lo).max(1e-6)) as f32;
            pos2(r.left() + r.width() * k as f32 / STEPS as f32, r.bottom() - 1.0 - t * (r.height() - 2.0))
        })
        .collect()
}

/// One plot: its name and range over it, a dark ground, what `body` draws, the line of now.
fn plot(ui: &mut Ui, (name, range): (&str, &str), high: f32, when: f64, body: impl FnOnce(&egui::Painter, Rect)) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(name).font(look::read(0.85)).color(look::TEXT));
        ui.label(egui::RichText::new(range).font(look::read(0.85)).color(look::SECOND));
    });
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), high * look::UNIT), egui::Sense::hover());
    // (Never a clip of its own: its tab's end would cut it and not fade it, `look::fade`.)
    let p = ui.painter().clone();
    p.rect_filled(r, 0.0, look::faded(look::LINE, 0.25));
    body(&p, r);
    let x = r.left() + r.width() * when.rem_euclid(1.0) as f32;
    p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], Stroke::new(1.0, look::TEXT));
}
