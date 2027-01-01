//! The gate room's computer (docs/UI_STYLE.md, its example `docs/ui-style/terminal.html`): its colours, its two typefaces, and the parts every
//! screen is made of: the frame with cut corners, a heading after its lime square, a button, a bar cut in segments, a key's hint.
use std::sync::Arc;

use egui::epaint::{ClippedShape, FontFamily, FontId, PathShape, PathStroke, Shape};
use egui::{Align2, Color32, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2};

pub const GROUND: Color32 = Color32::from_rgb(0x01, 0x07, 0x0d);
pub const GLASS: [Color32; 2] = [Color32::from_rgb(0x04, 0x14, 0x21), Color32::from_rgb(0x0a, 0x2c, 0x47)];
pub const FRAME: Color32 = Color32::from_rgb(0x12, 0x80, 0x9b);
pub const LINE: Color32 = Color32::from_rgb(0x2a, 0xa9, 0xcf);
pub const CYAN: Color32 = Color32::from_rgb(0x7f, 0xe9, 0xff);
pub const BLUE: Color32 = Color32::from_rgb(0x2c, 0x7d, 0xff);
pub const HEADING: Color32 = Color32::from_rgb(0x6f, 0xa8, 0xff);
pub const TEXT: Color32 = Color32::from_rgb(0xd3, 0xf4, 0xff);
pub const SECOND: Color32 = Color32::from_rgb(0x7f, 0xb6, 0xcb);
pub const WHITE: Color32 = Color32::WHITE;
pub const GREEN: Color32 = Color32::from_rgb(0x3d, 0xff, 0x8f);
pub const LIME: Color32 = Color32::from_rgb(0xcb, 0xe8, 0x3a);
pub const AMBER: Color32 = Color32::from_rgb(0xff, 0xb0, 0x2e);
/// The key's letters on its filled rectangle: dark, as the ground.
pub const ON_CYAN: Color32 = GROUND;

/// One unit of the screen in egui's points: the sizes below are written in units (UI_STYLE, "Letters").
pub const UNIT: f32 = 16.0;
/// How many of the window's pixels a point is: the smaller of 0.86 % of its width and 1.62 % of its height, a unit, over `UNIT`.
pub fn pixels_per_point(size: [u32; 2]) -> f32 {
    (0.0086 * size[0] as f32).min(0.0162 * size[1] as f32).max(6.0) / UNIT
}

pub fn faded(c: Color32, by: f32) -> Color32 {
    c.gamma_multiply(by)
}

static MICHROMA: &[u8] = include_bytes!("fonts/Michroma-Regular.ttf");
static CHAKRA: &[u8] = include_bytes!("fonts/ChakraPetch-Medium.ttf");
static CHAKRA_SEMI: &[u8] = include_bytes!("fonts/ChakraPetch-SemiBold.ttf");
/// The gate's symbols: the font the DHD is drawn from (`forms`' `dhd/picture/font.rs`), credited on /legal.
static GLYPHS: &[u8] = include_bytes!("../../forms/src/dhd/picture/sg1-glyphs.ttf");

/// Michroma: titles, headings, the great figures.
pub fn titled(units: f32) -> FontId {
    FontId::new(units * UNIT, FontFamily::Name("michroma".into()))
}
/// Chakra Petch 500: all that is read.
pub fn read(units: f32) -> FontId {
    FontId::new(units * UNIT, FontFamily::Proportional)
}
/// Chakra Petch 600: a key's name, what is chosen.
pub fn strong(units: f32) -> FontId {
    FontId::new(units * UNIT, FontFamily::Name("semi".into()))
}

/// The gate's symbols, a letter each.
pub fn glyphs(units: f32) -> FontId {
    FontId::new(units * UNIT, FontFamily::Name("glyphs".into()))
}

/// The faces, by the families above (the HUD's letters are drawn from them too: `letters.rs`).
pub(crate) fn faces() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::empty();
    for (name, bytes) in [("michroma", MICHROMA), ("chakra", CHAKRA), ("semi", CHAKRA_SEMI), ("glyphs", GLYPHS)] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
    }
    fonts.families.insert(FontFamily::Proportional, vec!["chakra".into()]);
    fonts.families.insert(FontFamily::Monospace, vec!["chakra".into()]);
    fonts.families.insert(FontFamily::Name("michroma".into()), vec!["michroma".into(), "chakra".into()]);
    fonts.families.insert(FontFamily::Name("semi".into()), vec!["semi".into(), "chakra".into()]);
    fonts.families.insert(FontFamily::Name("glyphs".into()), vec!["glyphs".into(), "chakra".into()]);
    fonts
}

/// The context set to the look: its letters, square corners, the colours of what egui draws itself (a text box, a tip).
pub fn set(ctx: &egui::Context) {
    ctx.set_fonts(faces());
    let mut v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = GLASS[0];
    v.window_stroke = Stroke::new(1.0, LINE);
    v.extreme_bg_color = GROUND;
    v.selection.bg_fill = faded(LINE, 0.5);
    v.selection.stroke = Stroke::new(1.0, CYAN);
    v.text_cursor.stroke = Stroke::new(2.0, CYAN);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = 0.into();
        w.bg_stroke = Stroke::new(1.0, faded(LINE, 0.5));
        w.fg_stroke = Stroke::new(1.0, TEXT);
        w.bg_fill = GROUND;
        w.weak_bg_fill = GROUND;
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, CYAN);
    v.widgets.active.bg_stroke = Stroke::new(1.0, CYAN);
    v.window_corner_radius = 0.into();
    v.popup_shadow = Default::default();
    v.window_shadow = Default::default();
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.text_styles.insert(egui::TextStyle::Body, read(1.0));
        s.text_styles.insert(egui::TextStyle::Button, read(1.0));
        s.text_styles.insert(egui::TextStyle::Small, read(0.8));
        s.spacing.item_spacing = vec2(0.5 * UNIT, 0.35 * UNIT);
        s.spacing.interact_size.y = 1.4 * UNIT;
        s.interaction.tooltip_delay = 0.15;
    });
}

/// How far from its end a list longer than its place begins to fade, units, and in how many bands.
const FADES: f32 = 2.0;
const BANDS: u32 = 16;
/// A list that goes on past where it is seen: what it is seen through, and how much of it is past its top and its bottom, points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fade {
    clip: Rect,
    past: [f32; 2],
}
impl Fade {
    /// How much is seen of what is this far from an end, of 1: nothing at the end itself where there is more past it, little by little as it is scrolled.
    fn seen(&self, end: usize, far: f32) -> f32 {
        let of = |v: f32| (v / (FADES * UNIT)).clamp(0.0, 1.0);
        1.0 - of(self.past[end]) * (1.0 - of(far))
    }
}
fn fading() -> egui::Id {
    egui::Id::NULL.with("fading")
}
/// A list, scrolled where it is longer than its place, its ends fading to nothing where there is more past them (`fade`): never cut through a row
/// (the owner, 2026-12-23; docs/UI_STYLE.md).
pub fn list(ui: &mut Ui, area: egui::ScrollArea, inside: impl FnOnce(&mut Ui)) {
    let out = area.show(ui, |ui| {
        inside(ui);
        ui.clip_rect()
    });
    let down = out.state.clamped_offset().y;
    goes_on(ui, out.inner, [down, out.content_size.y - out.inner_rect.height() - down]);
}
/// A dropdown whose list fades as `list` does: egui scrolls it by itself, once it is longer than the dropdown's `height`.
pub fn dropped(ui: &mut Ui, of: egui::ComboBox, inside: impl FnOnce(&mut Ui)) {
    of.show_ui(ui, |ui| {
        inside(ui);
        let (clip, all) = (ui.clip_rect(), ui.min_rect());
        goes_on(ui, clip, [clip.top() - all.top(), all.bottom() - clip.bottom()]);
    });
}
/// A list told to `fade`, if there is more of it past its top or its bottom, points.
pub fn goes_on(ui: &Ui, clip: Rect, past: [f32; 2]) {
    let fade = Fade { clip, past: past.map(|p| p.max(0.0)) };
    if fade.past != [0.0; 2] {
        ui.data_mut(|d| d.get_temp_mut_or_default::<Vec<Fade>>(fading()).push(fade));
    }
}
/// A pass's lists faded, before it is made into triangles: what is near such an end is drawn band by band, each more see-through than the last.
pub fn fade(ctx: &egui::Context, shapes: &mut Vec<ClippedShape>) {
    let fades: Vec<Fade> = ctx.data_mut(|d| d.remove_temp(fading())).unwrap_or_default();
    if fades.is_empty() {
        return;
    }
    let mut all = Vec::with_capacity(shapes.len());
    for s in shapes.drain(..) {
        let Some(f) = fades.iter().find(|f| f.clip == s.clip_rect) else {
            all.push(s);
            continue;
        };
        let (at, clip) = (s.shape.visual_bounding_rect(), f.clip);
        let deep = f.past.map(|p| if p > 0.0 { (FADES * UNIT).min(clip.height() / 2.0) } else { 0.0 });
        let mut cut = |top: f32, bottom: f32, by: f32| {
            if at.top() < bottom && at.bottom() > top {
                let clip_rect = Rect::from_min_max(pos2(clip.left(), top), pos2(clip.right(), bottom));
                all.push(ClippedShape { clip_rect, shape: if by < 1.0 { thinned(s.shape.clone(), by) } else { s.shape.clone() }, ..s.clone() });
            }
        };
        cut(clip.top() + deep[0], clip.bottom() - deep[1], 1.0);
        for band in 0..BANDS {
            let [a, b] = [band, band + 1].map(|b| b as f32 / BANDS as f32);
            if deep[0] > 0.0 {
                cut(clip.top() + a * deep[0], clip.top() + b * deep[0], f.seen(0, (a + b) / 2.0 * deep[0]));
            }
            if deep[1] > 0.0 {
                cut(clip.bottom() - b * deep[1], clip.bottom() - a * deep[1], f.seen(1, (a + b) / 2.0 * deep[1]));
            }
        }
    }
    *shapes = all;
}
/// A shape so much seen, of 1.
fn thinned(mut s: Shape, by: f32) -> Shape {
    match &mut s {
        Shape::Text(t) => t.opacity_factor *= by,
        other => egui::epaint::shape_transform::adjust_colors(other, move |c| *c = c.gamma_multiply(by)),
    }
    s
}

/// A rectangle's corners, each cut at 45 degrees by `cut`, from the top left round.
pub fn cut(r: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(r.width() / 2.0).min(r.height() / 2.0);
    vec![
        pos2(r.left() + c, r.top()),
        pos2(r.right() - c, r.top()),
        pos2(r.right(), r.top() + c),
        pos2(r.right(), r.bottom() - c),
        pos2(r.right() - c, r.bottom()),
        pos2(r.left() + c, r.bottom()),
        pos2(r.left(), r.bottom() - c),
        pos2(r.left(), r.top() + c),
    ]
}
/// Two corners cut, the top left and the bottom right: a button's.
pub fn cut_two(r: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(r.width() / 2.0).min(r.height() / 2.0);
    vec![pos2(r.left() + c, r.top()), r.right_top(), pos2(r.right(), r.bottom() - c), pos2(r.right() - c, r.bottom()), r.left_bottom(), pos2(r.left(), r.top() + c)]
}

/// The frame: black glass lit from its middle, one teal edge with notches along it, a grid of hair lines hardly seen. `open`, 0 to 1: how far
/// it is switched on (a bright line across, opened up and down).
pub fn frame(ui: &Ui, r: Rect, open: f32) {
    ui.painter().extend(framed(r, open, glassed(ui)));
}

/// The frames' glass for this frame, as the settings have it (0 clear, 1 solid).
pub fn glass(ui: &Ui, glass: f32) {
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::NULL.with("glass"), glass));
}
pub fn glassed(ui: &Ui) -> f32 {
    ui.ctx().data(|d| d.get_temp::<f32>(egui::Id::NULL.with("glass"))).unwrap_or(crate::settings::GLASS)
}

/// The frame's shapes, for a frame drawn behind what it holds once that is laid out.
pub fn framed(r: Rect, open: f32, glass: f32) -> Vec<Shape> {
    let mut out = Vec::new();
    let mid = r.center().y;
    let half = r.height() / 2.0 * open.clamp(0.0, 1.0);
    let shown = Rect::from_min_max(pos2(r.left(), mid - half), pos2(r.right(), mid + half));
    if open < 1.0 {
        out.push(Shape::line_segment([pos2(r.left(), mid), pos2(r.right(), mid)], Stroke::new(2.0, CYAN)));
    }
    if half < 2.0 {
        return out;
    }
    let c = 1.2 * UNIT;
    out.push(PathShape::convex_polygon(cut(shown, c), faded(GLASS[0], glass), PathStroke::NONE).into());
    let grid = faded(LINE, 0.05);
    let step = 2.0 * UNIT;
    let mut x = shown.left() + step;
    while x < shown.right() {
        out.push(Shape::line_segment([pos2(x, shown.top() + c), pos2(x, shown.bottom() - c)], Stroke::new(1.0, grid)));
        x += step;
    }
    let mut y = shown.top() + step;
    while y < shown.bottom() {
        out.push(Shape::line_segment([pos2(shown.left() + c, y), pos2(shown.right() - c, y)], Stroke::new(1.0, grid)));
        y += step;
    }
    let mut edge = cut(shown, c);
    edge.push(edge[0]);
    out.push(PathShape::line(edge, Stroke::new(2.0, FRAME)).into());
    // (Notches along its sides.)
    for k in [0.3, 0.7] {
        let x = shown.left() + shown.width() * k;
        out.push(Shape::line_segment([pos2(x - UNIT, shown.top() + 3.0), pos2(x + UNIT, shown.top() + 3.0)], Stroke::new(3.0, LINE)));
        out.push(Shape::line_segment([pos2(x - UNIT, shown.bottom() - 3.0), pos2(x + UNIT, shown.bottom() - 3.0)], Stroke::new(3.0, LINE)));
    }
    out
}

/// The deep fill of a big entry or a tab; a tab chosen.
pub const DEEP: Color32 = Color32::from_rgb(0x0b, 0x40, 0x56);
pub const CHOSEN: Color32 = Color32::from_rgb(0x17, 0x80, 0x9c);

/// A big entry of the pause menu, the width it is given, its words at the left: deep with a line round it, cyan when the pointer is on it;
/// `first`, cyan always.
pub fn big(ui: &mut Ui, text: &str, first: bool) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 3.0 * UNIT), egui::Sense::click());
    let lit = response.hovered() || response.has_focus();
    let p = ui.painter();
    let (fill, words) = if first || lit { (if first && lit { WHITE } else { CYAN }, ON_CYAN) } else { (DEEP, TEXT) };
    p.rect_filled(r, 0.0, fill);
    if !(first || lit) {
        p.rect_stroke(r, 0.0, Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
    }
    p.text(pos2(r.left() + 1.1 * UNIT, r.center().y), Align2::LEFT_CENTER, text, strong(1.25), words);
    response
}

/// A tab of the options, down their left side: deep; chosen, lighter with a white edge and a white bar at its left.
pub fn tab(ui: &mut Ui, text: &str, on: bool) -> egui::Response {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 2.9 * UNIT), egui::Sense::click());
    let p = ui.painter();
    if on {
        p.rect_filled(r, 0.0, CHOSEN);
        p.rect_stroke(r, 0.0, Stroke::new(2.0, WHITE), egui::StrokeKind::Inside);
        p.rect_filled(Rect::from_min_size(r.min, vec2(0.35 * UNIT, r.height())), 0.0, WHITE);
    } else {
        p.rect_filled(r, 0.0, DEEP);
        let edge = if response.hovered() { CYAN } else { LINE };
        p.rect_stroke(r, 0.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    }
    p.text(pos2(r.left() + 1.0 * UNIT, r.center().y), Align2::LEFT_CENTER, text, strong(1.15), TEXT);
    response
}

/// A faint link: dim words, cyan with the pointer on them.
pub fn faint(ui: &mut Ui, text: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.into(), read(1.0), SECOND);
    let (r, response) = ui.allocate_exact_size(galley.size(), egui::Sense::click());
    let c = if response.hovered() { CYAN } else { SECOND };
    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, text, read(1.0), c);
    response
}

/// While a menu is open, a faint dark towards the screen's edges, the same at each corner, so the words at the top right read over any sky.
/// A fine grid, each point's dark from how far it is from the middle, eased: no seams. `open`, how far the menu is.
pub fn vignette(p: &egui::Painter, screen: Rect, open: f32) {
    const ACROSS: u32 = 32;
    const DOWN: u32 = 18;
    let mut m = egui::Mesh::default();
    for j in 0..=DOWN {
        for i in 0..=ACROSS {
            let (u, v) = (i as f32 / ACROSS as f32 * 2.0 - 1.0, j as f32 / DOWN as f32 * 2.0 - 1.0);
            let t = (((u * u + v * v).sqrt() - 0.45) / (std::f32::consts::SQRT_2 - 0.45)).clamp(0.0, 1.0);
            let dark = 0.55 * t * t * (3.0 - 2.0 * t) * open;
            m.colored_vertex(pos2(screen.left() + screen.width() * (u + 1.0) / 2.0, screen.top() + screen.height() * (v + 1.0) / 2.0), faded(GROUND, dark));
        }
    }
    let at = |i: u32, j: u32| j * (ACROSS + 1) + i;
    for j in 0..DOWN {
        for i in 0..ACROSS {
            m.add_triangle(at(i, j), at(i + 1, j), at(i, j + 1));
            m.add_triangle(at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
        }
    }
    p.add(Shape::mesh(m));
}

/// A soft dark round a middle, in `r`: `dark` at its middle, none at its edge (an ellipse filling it), eased: no seams. Under the compass, so
/// its marks read over a bright sky or fog.
pub fn shade(p: &egui::Painter, r: Rect, dark: f32) {
    const ACROSS: u32 = 24;
    const DOWN: u32 = 8;
    let mut m = egui::Mesh::default();
    for j in 0..=DOWN {
        for i in 0..=ACROSS {
            let (u, v) = (i as f32 / ACROSS as f32 * 2.0 - 1.0, j as f32 / DOWN as f32 * 2.0 - 1.0);
            let t = (1.0 - (u * u + v * v).sqrt()).clamp(0.0, 1.0);
            m.colored_vertex(pos2(r.left() + r.width() * (u + 1.0) / 2.0, r.top() + r.height() * (v + 1.0) / 2.0), faded(GROUND, dark * t * t * (3.0 - 2.0 * t)));
        }
    }
    let at = |i: u32, j: u32| j * (ACROSS + 1) + i;
    for j in 0..DOWN {
        for i in 0..ACROSS {
            m.add_triangle(at(i, j), at(i + 1, j), at(i, j + 1));
            m.add_triangle(at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
        }
    }
    p.add(Shape::mesh(m));
}
/// The gear, the sign of the settings, one everywhere (the owner, 2026-12-30: "use the same one as the ship's setting gear in their HUD"): its ring, how thick that is,
/// its teeth from there to there, how thick they are; so many. Teeth apart from a thin ring are a sun.
pub const GEAR: ([f64; 2], [f64; 3], usize) = ([3.7, 1.9], [4.6, 6.9, 2.1], 8);
pub fn gear(p: &egui::Painter, c: Pos2, half: f32, colour: Color32) {
    let ([ring, line], [from, to, wide], many) = GEAR;
    let k = f64::from(half) / to;
    p.circle_stroke(c, (ring * k) as f32, egui::Stroke::new((line * k) as f32, colour));
    for a in 0..many {
        let (y, x) = (std::f64::consts::TAU * a as f64 / many as f64).sin_cos();
        let at = |r: f64| c + egui::vec2((x * r * k) as f32, (y * r * k) as f32);
        p.line_segment([at(from), at(to)], egui::Stroke::new((wide * k) as f32, colour));
    }
}

/// A heading: small, blue, after a lime square.
pub fn heading(ui: &mut Ui, text: &str) {
    let font = titled(0.82);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.4 * UNIT), egui::Sense::hover());
    let s = 0.45 * UNIT;
    ui.painter().rect_filled(Rect::from_center_size(pos2(r.left() + s / 2.0, r.center().y), Vec2::splat(s)), 0.0, LIME);
    ui.painter().text(pos2(r.left() + s * 2.0, r.center().y), Align2::LEFT_CENTER, text.to_uppercase(), font, HEADING);
}
/// The same, no wider than its words: others come after it on its line.
pub fn heading_in(ui: &mut Ui, text: &str) {
    let wide = ui.painter().layout_no_wrap(text.to_uppercase(), titled(0.82), HEADING).size().x + 1.4 * UNIT;
    ui.allocate_ui(vec2(wide, 1.4 * UNIT), |ui| heading(ui, text));
}

/// What a setting does, told as it is pointed at, for the options' box at the top right (kept till another is pointed at).
pub fn tell(ui: &Ui, name: &str, does: &str) {
    let key = egui::Id::NULL.with("told");
    if ui.ctx().data(|d| d.get_temp::<(String, String)>(key)).is_none_or(|(n, _)| n != name) {
        ui.ctx().data_mut(|d| d.insert_temp(key, (name.to_string(), does.to_string())));
    }
}
/// What was last told; none, nothing yet (or since it was `untold`).
pub fn told(ui: &Ui) -> Option<(String, String)> {
    ui.ctx().data(|d| d.get_temp(egui::Id::NULL.with("told")))
}
pub fn untold(ui: &Ui) {
    ui.ctx().data_mut(|d| d.remove::<(String, String)>(egui::Id::NULL.with("told")));
}
/// A setting's place laid out in `r`: marked behind (the shape kept for it, `behind`) if it is `lit`, lit too while pointed at, then told.
pub fn marked(ui: &Ui, behind: egui::layers::ShapeIdx, r: Rect, lit: bool, name: &str, does: &str) {
    let pointed = ui.rect_contains_pointer(r);
    if lit || pointed {
        let fill = faded(LINE, if lit { 0.16 } else { 0.07 });
        let mut shapes = vec![Shape::rect_filled(r.expand2(vec2(0.3 * UNIT, 0.1 * UNIT)), 0.0, fill)];
        if lit {
            shapes.push(Shape::line_segment([pos2(r.left() - 0.3 * UNIT, r.top()), pos2(r.left() - 0.3 * UNIT, r.bottom())], Stroke::new(2.0, CYAN)));
        }
        ui.painter().set(behind, Shape::Vec(shapes));
    }
    if pointed {
        tell(ui, name, does);
    }
}

/// A heading that opens and shuts what is under it: the lime square, its words, a chevron at its right, a faint line under it. Gives whether it is open.
pub fn section(ui: &mut Ui, text: &str, open: &mut bool) -> bool {
    ui.add_space(0.25 * UNIT);
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0 * UNIT), egui::Sense::click());
    if response.clicked() {
        *open = !*open;
    }
    let lit = response.hovered();
    let p = ui.painter();
    let s = 0.45 * UNIT;
    p.rect_filled(Rect::from_center_size(pos2(r.left() + s / 2.0, r.center().y), Vec2::splat(s)), 0.0, LIME);
    p.text(pos2(r.left() + s * 2.0, r.center().y), Align2::LEFT_CENTER, text.to_uppercase(), titled(0.82), if lit { CYAN } else { HEADING });
    let (x, y, w) = (r.right() - 1.0 * UNIT, r.center().y, 0.3 * UNIT);
    let tip = if *open { -w } else { w };
    let stroke = Stroke::new(1.5, if lit { CYAN } else { SECOND });
    p.line_segment([pos2(x - w, y - tip / 2.0), pos2(x, y + tip / 2.0)], stroke);
    p.line_segment([pos2(x, y + tip / 2.0), pos2(x + w, y - tip / 2.0)], stroke);
    p.line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], Stroke::new(1.0, faded(LINE, 0.3)));
    ui.add_space(0.25 * UNIT);
    *open
}

/// A button: cyan, dark letters, two corners cut; `lesser`, faint text that lights when pointed at. `on`: the one chosen among others.
pub fn button(ui: &mut Ui, text: &str, lesser: bool, on: bool) -> egui::Response {
    let font = if lesser { read(1.0) } else { strong(1.0) };
    let galley = ui.painter().layout_no_wrap(text.into(), font.clone(), TEXT);
    let size = vec2(galley.size().x + 1.6 * UNIT, 1.8 * UNIT);
    let (r, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), text));
    let lit = response.hovered() || response.has_focus();
    let p = ui.painter();
    if lesser && !on {
        let c = if lit { CYAN } else { SECOND };
        if lit {
            p.add(PathShape::convex_polygon(cut_two(r, 0.4 * UNIT), faded(LINE, 0.15), PathStroke::NONE));
        }
        p.text(r.center(), Align2::CENTER_CENTER, text, font, c);
    } else {
        let fill = if lit || on { CYAN } else { faded(CYAN, 0.8) };
        p.add(PathShape::convex_polygon(cut_two(r, 0.4 * UNIT), fill, PathStroke::NONE));
        p.text(r.center(), Align2::CENTER_CENTER, text, font, ON_CYAN);
    }
    response
}

/// A key's hint, flat: "Press", the key in dark letters on a filled cyan rectangle, what it does. Laid from `right`, its right edge, leftwards;
/// gives its left edge.
pub fn hint(p: &egui::Painter, right: Pos2, key: &str, does: &str, size: f32) -> f32 {
    hinted(p, right, "Press", key, does, size)
}

/// How wide a hint is (`hinted`'s), points.
pub fn hint_width(p: &egui::Painter, verb: &str, key: &str, does: &str, size: f32) -> f32 {
    let (font, w) = (read(size), |g: std::sync::Arc<egui::Galley>| g.size().x);
    w(p.layout_no_wrap(does.into(), font.clone(), TEXT))
        + w(p.layout_no_wrap(key.into(), strong(size * 0.9), ON_CYAN))
        + w(p.layout_no_wrap(verb.into(), font, SECOND))
        + 1.8 * UNIT
}

/// A hint whose verb is another than "Press" (a key held, a wheel turned: `ui::help::Verb`).
pub fn hinted(p: &egui::Painter, right: Pos2, verb: &str, key: &str, does: &str, size: f32) -> f32 {
    let font = read(size);
    let words = p.layout_no_wrap(does.into(), font.clone(), TEXT);
    let mut x = right.x - words.size().x;
    p.galley(pos2(x, right.y - words.size().y / 2.0), words, TEXT);
    let keyed = p.layout_no_wrap(key.into(), strong(size * 0.9), ON_CYAN);
    let k = Rect::from_min_size(pos2(x - 0.5 * UNIT - keyed.size().x - 0.8 * UNIT, right.y - 0.75 * UNIT * size), vec2(keyed.size().x + 0.8 * UNIT, 1.5 * UNIT * size));
    p.rect_filled(k, 2.0, CYAN);
    p.galley(k.center() - keyed.size() / 2.0, keyed, ON_CYAN);
    x = k.left() - 0.5 * UNIT;
    let press = p.layout_no_wrap(verb.into(), font, SECOND);
    x -= press.size().x;
    p.galley(pos2(x, right.y - press.size().y / 2.0), press, SECOND);
    x
}

/// The "?" itself, lit while it is pointed at.
pub fn asked(p: &egui::Painter, at: Pos2, lit: bool) {
    let c = if lit { CYAN } else { SECOND };
    p.circle_stroke(at, 0.5 * UNIT, Stroke::new(1.0, c));
    p.text(at, Align2::CENTER_CENTER, "?", read(0.8), c);
}
/// A "?" whose words show as it is pointed at.
pub fn help(ui: &mut Ui, text: &str) {
    let (r, response) = ui.allocate_exact_size(Vec2::splat(1.2 * UNIT), egui::Sense::hover());
    asked(ui.painter(), r.center(), response.hovered());
    response.on_hover_ui(|ui| {
        ui.set_max_width(22.0 * UNIT);
        ui.label(egui::RichText::new(text).font(read(0.95)).color(TEXT));
    });
}
