//! What each order of a list hangs on and leaves behind it, told to whoever keeps the pictures of an old game from one run to the next (`tools/before.mjs`;
//! docs/ascended-editor-plan/13-driving-better.md, DG13): which of them are the same whatever the rest of the list has become.
use std::path::Path;

use super::orders::Order;
use crate::commands::Command;

/// Whether it leaves nothing behind it but the eye, the world and the hour. (A turn moves a ship only from a seat, where another order has put one.)
fn still(o: &Order) -> bool {
    use Order::*;
    let looks = matches!(o, Look(_) | Find(_) | What(_) | Shot(..) | Sheet(_) | Turn(..) | Face(..) | Mouse(..) | Screen(..) | Here(_) | Held | Frames(_));
    let goes = matches!(o, Does(Command::World(_) | Command::Go(..) | Command::Hour(_)) | Spot(_) | Wait(..) | Expect(_) | Stay(_) | Help | Close);
    looks || goes || lasts(o) || matches!(o, Grounds(..) | Wormholes(..) | Sounds(..))
}
/// Whether what it asks holds for all that comes after it.
fn lasts(o: &Order) -> bool {
    matches!(o, Order::Does(Command::Weather(_)) | Order::Worn(_) | Order::Flare(..) | Order::Stops)
}
/// The picture it writes, if it writes one.
fn picture(o: &Order) -> Option<&Path> {
    match o {
        Order::Shot(to, _) | Order::Sheet(to) | Order::Grounds(_, to) | Order::Wormholes(_, to) => Some(to),
        Order::Look(l) => Some(&l.to),
        _ => None,
    }
}
/// A line of it, as JSON: the order as it was written; its picture; whether a list may begin anew with it, whether it puts the eye somewhere of its own,
/// at an hour of its own; the world it names; whether it sets the hour, lasts, leaves nothing behind (`still`), gathers the pictures of others.
pub(super) fn told(line: &str, o: &Order) -> String {
    let eyes = |all: fn(&super::look::Eye) -> bool| matches!(o, Order::Look(l) if l.eyes.iter().all(|e| all(&e.1)));
    let on = match o {
        Order::Does(Command::World(w)) => Some(*w),
        Order::Spot(s) => Some(s.which),
        Order::Look(l) => l.eyes.last().and_then(|e| e.1.which()),
        _ => None,
    };
    let sheets = matches!(o, Order::Grounds(..) | Order::Wormholes(..));
    serde_json::json!({
        "line": line,
        "picture": picture(o).map(|p| p.to_string_lossy().replace('\\', "/")),
        "anew": o.begins_anew(false),
        "places": sheets || matches!(o, Order::Does(Command::World(_)) | Order::Spot(_) | Order::Does(Command::Go(..))) || eyes(|e| e.place.is_some()),
        "timed": sheets || matches!(o, Order::Spot(_)) || eyes(|e| e.hour.is_some()),
        "on": on.map(crate::resume::named),
        "sets": matches!(o, Order::Does(Command::Hour(_)) | Order::Spot(_)) || matches!(o, Order::Look(l) if l.eyes.iter().any(|e| e.1.hour.is_some())),
        "lasts": lasts(o),
        "still": still(o),
        "gathers": matches!(o, Order::Sheet(_)),
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    /// Of each line: its picture, and those of its facts that are so.
    fn of(line: &str) -> (String, Vec<String>) {
        let all = super::super::orders_of(line).expect("an order");
        let v: serde_json::Value = serde_json::from_str(&super::told(&all[0].0, &all[0].1)).expect("JSON");
        assert_eq!(v["line"], line);
        let mut so: Vec<String> = ["anew", "places", "timed", "sets", "lasts", "still", "gathers"].iter().filter(|k| v[**k] == true).map(|k| k.to_string()).collect();
        so.extend(v["on"].as_str().map(|w| format!("on {w}")));
        (v["picture"].as_str().unwrap_or_default().into(), so)
    }
    #[test]
    fn what_an_order_hangs_on_and_leaves_is_told() {
        for (line, picture, so) in [
            ("look a.png \"20 76.8N 23.4E\" 30 m at 13", "a.png", "anew places timed sets still on 20"),
            ("look sub/a.png \"the jumper\"", "sub/a.png", "anew places still"),
            ("look a.png north", "a.png", "anew still"),
            ("world 43", "", "anew places still on 43"),
            ("go 5,-6.5 400", "", "anew places still"),
            ("hour 12", "", "sets still"),
            ("weather off", "", "lasts still"),
            ("sheet all.png", "all.png", "still gathers"),
            ("key W 2", "", ""),
            ("be \"the pilot's seat\"", "", "anew"),
            ("dial \"Chulak\"", "", ""),
            ("wormholes in.png", "in.png", "anew places timed still"),
        ] {
            assert_eq!(
                of(line),
                (
                    picture.to_string(),
                    so.split(" on ").next().unwrap_or_default().split_whitespace().map(String::from).chain(so.split_once(" on ").map(|(_, w)| format!("on {w}"))).collect()
                ),
                "{line}"
            );
        }
    }
}
