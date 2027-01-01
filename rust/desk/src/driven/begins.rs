//! Where a copy opened for a list of orders is to begin: at the list's own first place, whatever stands before it that needs none, so that nothing is waited
//! for round a gate nobody looks at (docs/ascended-editor-plan/13-driving-better.md, DG12). `tools/drive.mjs` opens it so.
use world::other_world::{Body, Which};

use super::orders::{For, Order};
use crate::commands::Command;

/// The options it is opened with, and whether they are all that this first order asks: it is then done by them.
#[derive(Clone, Debug, PartialEq)]
pub struct Begins {
    pub options: Vec<String>,
    pub done: bool,
}
/// Whether an order is done the same wherever one is.
fn anywhere(o: &Order) -> bool {
    matches!(o, Order::Wait(For::Seconds(_) | For::Settled(_), _) | Order::Does(Command::Hour(_)) | Order::Does(Command::Weather(_)) | Order::Stay(_) | Order::Stops)
}
/// None: where a run begins, by its gate.
pub fn begins(all: &[(String, Order)]) -> Option<Begins> {
    let (line, order) = all.iter().find(|(_, o)| !anywhere(o))?;
    let world = |w: Which| format!("--world={}", crate::resume::named(w));
    let over = |[lat, lon]: [f64; 2], high: f64| [format!("--at={lat},{lon}"), format!("--from=0,0,{high},0,5")];
    let (options, done) = match order {
        // (As `world` leaves the eye, once it is open: `opening::START`.)
        Order::Does(Command::World(w)) => (vec![world(*w), format!("--from={}", crate::opening::START.map(|v| v.to_string()).join(","))], true),
        Order::Spot(_) => (vec![format!("--spot={}", line.split_once(char::is_whitespace)?.1.trim().trim_matches('"'))], false),
        Order::Does(Command::Go(on, high)) => (over(*on, *high).into(), false),
        Order::Look(l) | Order::Find(l) => {
            let eye = &l.eyes.first()?.1;
            let mut options: Vec<String> = eye.which().map(world).into_iter().collect();
            // (`--at` is by the map of a gate's world.)
            if let Some(on) = eye.on().filter(|_| eye.which().is_none_or(|w| w.body == Body::Gate)) {
                options.extend(over(on, eye.high.unwrap_or(1.7)));
            }
            (options, false)
        }
        _ => return None,
    };
    (!options.is_empty()).then_some(Begins { options, done })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(list: &str) -> Option<(Vec<String>, bool)> {
        begins(&super::super::orders_of(list).expect("orders")).map(|b| (b.options, b.done))
    }
    #[test]
    fn a_copy_opened_for_a_list_begins_at_its_first_place() {
        let told = |options: &[&str], done: bool| Some((options.iter().map(|o| o.to_string()).collect::<Vec<_>>(), done));
        assert_eq!(of("wait settled\nhour 12\nworld 43\nshot a.png"), told(&["--world=43", "--from=0,12,60,0,5"], true));
        assert_eq!(of("wait settled\nspot \"3000 5.5N 29.25W 1.7m h94.5 d12.5 t29561280 foot\""), told(&["--spot=3000 5.5N 29.25W 1.7m h94.5 d12.5 t29561280 foot"], false));
        assert_eq!(of("go 5,-6.5 400"), told(&["--at=5,-6.5", "--from=0,0,400,0,5"], false));
        assert_eq!(of("look a.png \"20 76.8N 23.4E\" 30 m"), told(&["--world=20", "--at=76.8,23.4", "--from=0,0,30,0,5"], false));
        assert_eq!(of("look a.png \"20 a lake\""), told(&["--world=20"], false));
        for by_the_gate in ["wait settled\nbe \"the pilot's seat\"\nworld 43", "key W 3\nworld 43", "look a.png \"the jumper\"", "shot a.png\nworld 43", "wait settled"] {
            assert_eq!(of(by_the_gate), None, "{by_the_gate}");
        }
    }
    /// What it is opened with is read as it was meant.
    #[test]
    fn its_options_are_the_program_s_own() {
        for list in ["world 43", "world 3000,planet-3000-3-moon-3", "spot \"3000 5.5N 29.25W 1.7m h94.5 d12.5 t29561280 foot\"", "go 5,-6.5 400", "look a.png \"20 76.8N 23.4E\""] {
            let told = crate::told::Told::of(of(list).expect("a place").0.into_iter());
            assert!(told.is_ok_and(|t| t.window()), "{list}");
        }
    }
}
