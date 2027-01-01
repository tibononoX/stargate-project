//! The screens by a controller (rust/docs/systems/screens.md; the owner, 2026-12-25: "make use of D-pad to navigate through menus, and classic X/A to
//! validate, O to go back"): its cross goes from one control to the nearest that way, A does it, B goes back a step as Esc does, Menu opens and shuts Esc's
//! menu, the tabs' own keys (its bumpers) turn the options' pages and the map's
//! levels. The control in hand is lit as one pointed at is: the pointer is told to be on it. On the star map its cross and A are the arrows and Enter.
use egui::{Context, Event, EventFilter, Id, Modifiers, Order, Popup, Pos2, Rect, Response, Sense, Ui, Vec2};
use sim::binds::{Key, Press};

use crate::look::{UNIT, WHITE};
use crate::{Input, MapLevel, Page, Shown};

const A: usize = 0;
const B: usize = 1;
pub const VIEW: usize = 8;
const MENU: usize = 9;
/// The cross: up, down, left, right, from this one on.
const CROSS: usize = 12;
const WAYS: [(Vec2, &str, egui::Key); 4] = [
    (Vec2::UP, "ArrowUp", egui::Key::ArrowUp),
    (Vec2::DOWN, "ArrowDown", egui::Key::ArrowDown),
    (Vec2::LEFT, "ArrowLeft", egui::Key::ArrowLeft),
    (Vec2::RIGHT, "ArrowRight", egui::Key::ArrowRight),
];
/// A way held goes on by itself after so long, then so often, s.
const AGAIN: [f64; 2] = [0.4, 0.09];

/// What is open for it to go about in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Nothing,
    Controls,
    Map,
}
#[derive(Default)]
pub struct Padded {
    /// A controller was the last thing touched.
    pub on: bool,
    /// When each way held next goes on by itself.
    held: [Option<f64>; 4],
    /// The control a dropdown was opened from: back to it as that shuts.
    from: Option<Id>,
}
/// A control one can go to: where it is; part of it is out of its list's sight.
#[derive(Clone, Copy, Debug)]
struct There {
    id: Id,
    r: Rect,
    cut: bool,
}

/// The controls of the last frame that do something as they are pressed; with a dropdown open, its own alone.
fn there(ctx: &Context) -> Vec<There> {
    let popup = Popup::is_any_open(ctx);
    ctx.viewport(|v| {
        let layers = v.prev_pass.widgets.layers().filter(|(l, _)| (l.order == Order::Foreground) == popup);
        let does = layers.flat_map(|(_, all)| all).filter(|w| w.enabled && w.sense.contains(Sense::click()) && w.rect.is_positive());
        does.map(|w| There { id: w.id, r: w.rect, cut: w.interact_rect.height() < w.rect.height() - 1.0 }).collect()
    })
}
/// The nearest that way: what lies straight on before what is aside.
fn next(all: &[There], from: Rect, way: Vec2) -> Option<There> {
    let (along, aside) = if way.x == 0.0 { (1, 0) } else { (0, 1) };
    let sign = way[along];
    let far = |t: &There| {
        let goes = sign * (t.r.center()[along] - from.center()[along]);
        let gap = if sign > 0.0 { t.r.min[along] - from.max[along] } else { from.min[along] - t.r.max[along] };
        // (Half over it is still that way: not what holds it, nor what it holds.)
        let past = gap > -0.5 * from.size()[along].min(t.r.size()[along]);
        let off = (t.r.min[aside] - from.max[aside]).max(from.min[aside] - t.r.max[aside]).max(0.0);
        (goes > 0.0 && past).then_some(gap.max(0.0) + 3.0 * off)
    };
    all.iter().filter_map(|t| far(t).map(|f| (f, *t))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1)
}
/// Where a bar in hand says it is one: left and right set it.
fn bars() -> Id {
    Id::NULL.with("a bar in hand")
}
/// A bar's own: in hand, how many steps left and right set it by, this frame.
pub fn stepped(ui: &Ui, bar: &Response) -> f32 {
    if !bar.has_focus() {
        return 0.0;
    }
    ui.data_mut(|d| d.insert_temp(bars(), bar.id));
    ui.memory_mut(|m| m.set_focus_lock_filter(bar.id, EventFilter { horizontal_arrows: true, ..EventFilter::default() }));
    ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f32 - i.num_presses(egui::Key::ArrowLeft) as f32)
}

impl Padded {
    /// A frame of it: what its buttons ask put in `input` as the keys that ask it. True where a control was done.
    pub fn read(&mut self, input: &mut Input, of: Of, ctx: &Context) -> bool {
        let mut down = input.pad.iter().filter(|(device, _)| device.is_none()).fold(0u32, |m, (_, k)| m | 1 << (*k).min(31));
        if down == 0 && (input.moved != [0.0; 2] || !input.clicks.is_empty() || input.keys.iter().any(|k| k.1)) {
            if core::mem::take(&mut self.on) {
                ctx.memory_mut(|m| m.focused().into_iter().for_each(|id| m.surrender_focus(id)));
            }
            return false;
        }
        self.on |= down != 0;
        for (k, next) in self.held.iter_mut().enumerate() {
            let is = input.pads.iter().any(|p| p.standard && p.buttons.get(CROSS + k).copied().unwrap_or(false));
            *next = match *next {
                _ if !is => None,
                Some(t) if input.time >= t => {
                    down |= 1 << (CROSS + k);
                    Some(input.time + AGAIN[1])
                }
                Some(t) => Some(t),
                None => Some(input.time + AGAIN[0]),
            };
        }
        let is = |k: usize| down >> k & 1 == 1;
        let ways = (0..WAYS.len()).filter(|k| is(CROSS + k));
        if is(MENU) || (is(B) && of == Of::Map) {
            press(input, "Escape");
        }
        match of {
            Of::Nothing => false,
            Of::Map => {
                ways.for_each(|k| press(input, WAYS[k].1));
                if is(A) {
                    press(input, "Enter");
                }
                false
            }
            Of::Controls => self.on && self.goes(input, ctx, (is(A), is(B)), ways),
        }
    }
    /// Among the controls of what is open; true where one was done.
    fn goes(&mut self, input: &mut Input, ctx: &Context, (does, back): (bool, bool), ways: impl Iterator<Item = usize>) -> bool {
        if back {
            if Popup::is_any_open(ctx) {
                Popup::close_all(ctx);
            } else {
                press(input, "Escape");
            }
            return false;
        }
        let all = there(ctx);
        let find = |id: Option<Id>| id.and_then(|id| all.iter().find(|t| t.id == id)).copied();
        // (None in hand, as a screen opens, a dropdown opens or shuts: where one was, or the first.)
        let first = || all.iter().min_by(|a, b| a.r.min.y.total_cmp(&b.r.min.y).then(a.r.min.x.total_cmp(&b.r.min.x))).copied();
        let was = find(ctx.memory(|m| m.focused()));
        let Some(mut at) = was.or_else(|| find(self.from)).or_else(first) else { return false };
        for k in ways.filter(|_| was.is_some()) {
            if WAYS[k].0.x != 0.0 && ctx.data(|d| d.get_temp::<Id>(bars())) == Some(at.id) {
                tap(input, WAYS[k].2);
            } else if let Some(t) = next(&all, at.r, WAYS[k].0) {
                at = t;
            }
        }
        if was.is_none_or(|w| w.id != at.id) {
            ctx.memory_mut(|m| m.request_focus(at.id));
            if at.cut {
                input.asks.push(crate::told::into_view(at.id.value()));
            }
        } else if does {
            if !Popup::is_any_open(ctx) {
                self.from = Some(at.id);
            }
            tap(input, egui::Key::Enter);
            return true;
        }
        false
    }
    /// The control in hand, with a white line round it: a button chosen among others is lit too, and must not pass for it.
    pub fn outlined(&self, ctx: &Context) {
        let at = ctx.memory(|m| m.focused()).filter(|_| self.on).and_then(|id| ctx.read_response(id)).map(|r| r.interact_rect).filter(Rect::is_positive);
        if let Some(r) = at {
            let over = ctx.layer_painter(egui::LayerId::new(Order::Tooltip, Id::NULL.with("in hand")));
            over.rect_stroke(r.expand(0.2 * UNIT), 0.0, egui::Stroke::new(2.0, WHITE), egui::StrokeKind::Outside);
        }
    }
    /// Where the pointer is said to be: on the control in hand.
    pub fn points(&self, ctx: &Context) -> Option<Pos2> {
        let id = ctx.memory(|m| m.focused())?;
        ctx.viewport(|v| v.prev_pass.widgets.get(id).map(|w| w.interact_rect)).filter(Rect::is_positive).map(|r| r.center())
    }
}
/// The tabs' own keys, to the left and to the right, as they are bound: the options' page or the map's level before or after the one shown; the first and the
/// last are ends.
pub fn turned(input: &Input, shown: Option<Shown>, binds: &sim::binds::Binds) -> Option<Shown> {
    let on = |i: usize, n: usize| match turns(input, binds)? {
        true => i.checked_sub(1),
        false => Some(i + 1).filter(|i| *i < n),
    };
    match shown? {
        Shown::Options(p) => on(p as usize, Page::ALL.len()).map(|i| Shown::Options(Page::ALL[i])),
        Shown::Map(l) => on(l as usize, MapLevel::ALL.len()).map(|i| Shown::Map(MapLevel::ALL[i])),
        Shown::Paused | Shown::Encyclopedia => None,
    }
}
/// Those keys by themselves: to the left (true) or to the right.
pub fn turns(input: &Input, binds: &sim::binds::Binds) -> Option<bool> {
    let by = |which: usize| {
        let its = &binds.buttons[which];
        let keyed = input.keys.iter().any(|(k, down)| *down && its.contains(&Press::Key(*k)));
        keyed
            || its.iter().any(|p| input.pushed.contains(p))
            || input.pad.iter().any(|(device, b)| its.iter().any(|p| matches!(p, Press::Button(d, i) if i == b && d.as_deref() == device.as_deref())))
    };
    match [by(sim::binds::TAB_LEFT), by(sim::binds::TAB_RIGHT)] {
        [true, false] => Some(true),
        [false, true] => Some(false),
        _ => None,
    }
}
/// A key pressed and let go, for the screens.
fn press(input: &mut Input, code: &str) {
    input.keys.extend([(Key::of(code), true), (Key::of(code), false)]);
}
/// The same for the control in hand alone.
fn tap(input: &mut Input, key: egui::Key) {
    input.asks.extend([true, false].map(|pressed| Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;

    /// Down a list, one at a time; across, to what is on the same row; not to what is behind, nor to what holds it.
    #[test]
    fn the_nearest_that_way_is_next() {
        let at = |n: u64, x: f32, y: f32, w: f32, h: f32| There { id: Id::NULL.with(n), r: Rect::from_min_size(egui::pos2(x, y), vec2(w, h)), cut: false };
        let all = [at(0, 0.0, 0.0, 100.0, 20.0), at(1, 0.0, 30.0, 100.0, 20.0), at(2, 0.0, 60.0, 100.0, 20.0), at(3, 200.0, 32.0, 40.0, 16.0), at(4, -10.0, -10.0, 300.0, 200.0)];
        let to = |from: usize, way: Vec2| next(&all, all[from].r, way).map(|t| all.iter().position(|a| a.id == t.id).unwrap_or(99));
        assert_eq!([to(0, Vec2::DOWN), to(1, Vec2::DOWN), to(2, Vec2::DOWN)], [Some(1), Some(2), None]);
        assert_eq!([to(1, Vec2::UP), to(1, Vec2::RIGHT), to(3, Vec2::LEFT), to(1, Vec2::LEFT)], [Some(0), Some(3), Some(1), None]);
    }
}
