//! The tool's icons, in the drawings' thin lines, no square round them, each one's name said as it is pointed at (docs/UI_STYLE.md at the
//! root of the repository: "Shortcut"); and the small tag that marks a tile whose frame is kept already.
use egui::{Color32, Painter, Pos2, Response, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Folder,
    Before,
    After,
    Save,
    Copy,
    Clear,
    Paste,
    Reread,
    Undo,
    Settings,
    /// A picture's video.
    Film,
    /// Back to the tiles.
    Tiles,
    /// Another program.
    Elsewhere,
    Done,
    Scan,
    Stop,
}

/// An icon to click, `name` said under it as it is pointed at; faint where it can do nothing now (`can`).
pub fn icon(ui: &mut Ui, what: Icon, name: &str, can: bool) -> Response {
    ui.add_enabled_ui(can, |ui| {
        let (r, response) = ui.allocate_exact_size(Vec2::splat(1.8 * UNIT), Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, can, name));
        let c = if !can {
            look::faded(look::SECOND, 0.35)
        } else if response.hovered() || response.has_focus() {
            look::CYAN
        } else {
            look::SECOND
        };
        draw(ui.painter(), r.center(), 0.58 * UNIT, what, c);
        response.on_hover_text(name)
    })
    .inner
}

/// The icon in lines, `h` its half height.
fn draw(p: &Painter, at: Pos2, h: f32, what: Icon, c: Color32) {
    let pen = Stroke::new(1.5, c);
    let on = |(x, y): (f32, f32)| at + vec2(x, y) * h;
    let path = |points: &[(f32, f32)]| {
        p.add(Shape::line(points.iter().copied().map(on).collect(), pen));
    };
    let shut = |points: &[(f32, f32)]| {
        p.add(Shape::closed_line(points.iter().copied().map(on).collect(), pen));
    };
    let square = |x0: f32, y0: f32, x1: f32, y1: f32| shut(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    // (From one angle to another, in turns from the right, clockwise.)
    let arc = |x: f32, y: f32, r: f32, from: f32, to: f32| {
        let points: Vec<(f32, f32)> = (0..=16).map(|i| (from + (to - from) * i as f32 / 16.0) * std::f32::consts::TAU).map(|a| (x + r * a.cos(), y + r * a.sin())).collect();
        path(&points);
    };
    match what {
        Icon::Folder => shut(&[(-1.0, 0.75), (-1.0, -0.7), (-0.3, -0.7), (-0.05, -0.4), (1.0, -0.4), (1.0, 0.75)]),
        Icon::Before => path(&[(0.4, -0.8), (-0.4, 0.0), (0.4, 0.8)]),
        Icon::After => path(&[(-0.4, -0.8), (0.4, 0.0), (-0.4, 0.8)]),
        Icon::Save => {
            path(&[(0.0, -0.95), (0.0, 0.35)]);
            path(&[(-0.45, -0.1), (0.0, 0.35), (0.45, -0.1)]);
            path(&[(-0.9, 0.3), (-0.9, 0.9), (0.9, 0.9), (0.9, 0.3)]);
        }
        Icon::Copy => {
            square(-0.35, -0.35, 0.85, 0.95);
            path(&[(-0.35, 0.45), (-0.85, 0.45), (-0.85, -0.9), (0.35, -0.9), (0.35, -0.35)]);
        }
        Icon::Clear => {
            path(&[(-0.65, -0.65), (0.65, 0.65)]);
            path(&[(0.65, -0.65), (-0.65, 0.65)]);
        }
        Icon::Paste => {
            path(&[(-0.35, -0.75), (-0.8, -0.75), (-0.8, 0.95), (0.8, 0.95), (0.8, -0.75), (0.35, -0.75)]);
            square(-0.35, -1.0, 0.35, -0.5);
            path(&[(-0.4, 0.0), (0.4, 0.0)]);
            path(&[(-0.4, 0.45), (0.4, 0.45)]);
        }
        Icon::Reread => {
            arc(0.0, 0.0, 0.8, 0.05, 0.85);
            path(&[(0.1, -0.7), (0.52, -0.6), (0.62, -1.02)]);
        }
        Icon::Undo => {
            path(&[(-0.85, -0.3), (0.25, -0.3)]);
            arc(0.25, 0.25, 0.55, -0.25, 0.25);
            path(&[(0.25, 0.8), (-0.35, 0.8)]);
            path(&[(-0.4, -0.75), (-0.85, -0.3), (-0.4, 0.15)]);
        }
        Icon::Settings => {
            for (y, x) in [(-0.65, 0.35), (0.0, -0.35), (0.65, 0.15)] {
                path(&[(-0.95, y), (x - 0.22, y)]);
                path(&[(x + 0.22, y), (0.95, y)]);
                p.circle_stroke(on((x, y)), 0.22 * h, pen);
            }
        }
        Icon::Film => {
            square(-1.0, -0.75, 1.0, 0.75);
            shut(&[(-0.3, -0.4), (0.4, 0.0), (-0.3, 0.4)]);
        }
        Icon::Tiles => {
            for (x, y) in [(-0.85, -0.85), (0.15, -0.85), (-0.85, 0.15), (0.15, 0.15)] {
                square(x, y, x + 0.7, y + 0.7);
            }
        }
        Icon::Elsewhere => {
            path(&[(-0.1, -0.7), (-0.85, -0.7), (-0.85, 0.85), (0.7, 0.85), (0.7, 0.1)]);
            path(&[(-0.15, 0.15), (0.9, -0.9)]);
            path(&[(0.3, -0.9), (0.9, -0.9), (0.9, -0.3)]);
        }
        Icon::Done => path(&[(-0.8, 0.05), (-0.25, 0.6), (0.85, -0.6)]),
        Icon::Scan => {
            p.circle_stroke(on((-0.2, -0.2)), 0.62 * h, pen);
            path(&[(0.27, 0.27), (0.9, 0.9)]);
        }
        Icon::Stop => square(-0.6, -0.6, 0.6, 0.6),
    }
}

/// The small tag, `h` its half height, its hole the ground's.
pub fn tag(p: &Painter, at: Pos2, h: f32, c: Color32) {
    let points = [(-1.0, -0.65), (0.35, -0.65), (1.0, 0.0), (0.35, 0.65), (-1.0, 0.65)].map(|(x, y)| at + vec2(x, y) * h);
    p.add(egui::epaint::PathShape::convex_polygon(points.to_vec(), c, egui::epaint::PathStroke::NONE));
    p.circle_filled(pos2(at.x + 0.35 * h, at.y), 0.2 * h, look::GROUND);
}
