//! What the player set, for a run's log: all of it as it begins, then what changes, once it is left so. Of the keys, which were changed, not to what; of a
//! controller, its model.
use serde_json::{Map, Value, json};
use ui::settings::Settings;
use ui::stored::Stored;

#[derive(Default)]
pub struct Options {
    /// As they were last told, by their names; how many controllers there were then.
    told: Option<(Settings, Map<String, Value>, usize)>,
    /// As they were when last looked at: a slider on its way is told where it is let go of.
    last: Option<Settings>,
}
impl Options {
    /// Looked at now and then: `pads`, how many controllers there are, and their models, asked for where that is another number.
    pub fn told(&mut self, now: &Settings, (many, models): (usize, impl FnOnce() -> Vec<String>)) -> Option<Value> {
        let still = self.last.as_ref() == Some(now);
        if !still {
            self.last = Some(now.clone());
        }
        let Some((told, by_name, had)) = &mut self.told else {
            let mut by_name = all(now);
            by_name.insert("controllers".into(), json!(models()));
            self.told = Some((now.clone(), by_name.clone(), many));
            return Some(json!({ "settings": by_name }));
        };
        if (!still || told == now) && *had == many {
            return None;
        }
        let mut by_now = all(now);
        by_now.insert("controllers".into(), if *had == many { by_name["controllers"].clone() } else { json!(models()) });
        let changed: Map<String, Value> = by_now.iter().filter(|(name, is)| by_name.get(*name) != Some(is)).map(|(name, is)| (name.clone(), is.clone())).collect();
        (*told, *by_name, *had) = (now.clone(), by_now, many);
        (!changed.is_empty()).then(|| json!({ "set": changed }))
    }
}

/// Each by its section and its name: `graphics.trees`.
fn all(s: &Settings) -> Map<String, Value> {
    let mut out = Map::new();
    for (section, of) in [("graphics", json!(s.graphics)), ("game", json!(s.game)), ("interface", json!(s.interface)), ("sound", json!(s.sound))] {
        for (name, is) in of.as_object().into_iter().flatten() {
            out.insert(format!("{section}.{name}"), short(is));
        }
    }
    // (Its kind alone: never the name of what one hears it by.)
    out.insert("sound.heard by".into(), s.sound.found.name().into());
    out.insert("keys".into(), json!(changed(&s.controls)));
    out
}
/// Numbers as one reads them: 0.8, not 0.800000011920929.
fn short(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => ((n.as_f64().unwrap_or(0.0) * 1000.0).round() / 1000.0).into(),
        Value::Array(list) => list.iter().map(short).collect(),
        v => v.clone(),
    }
}
/// The keys, buttons and speeds that are not the game's own, by their names.
fn changed(is: &Stored) -> Vec<String> {
    use ui::controls::{AXES, BUTTONS, FOOT, OWN};
    let (is, own) = (json!(is), json!(Stored::default()));
    let names: [(&str, &[&str]); 4] = [("foot", &FOOT), ("own", &OWN), ("axes", &AXES), ("buttons", &BUTTONS)];
    let mut out = Vec::new();
    for (key, now) in is.as_object().into_iter().flatten().filter(|(key, now)| own.get(*key) != Some(*now)) {
        match names.iter().find(|n| n.0 == key) {
            Some((_, names)) => out.extend(names.iter().enumerate().filter(|(k, _)| now.get(*k).is_some_and(|n| own[key].get(*k) != Some(n))).map(|(_, n)| (*n).to_string())),
            None => out.push(key.clone()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui::settings::Level;

    #[test]
    fn what_is_set_is_told_whole_then_what_changes_once_it_is_left() {
        let (mut o, mut s) = (Options::default(), Settings::default());
        let pads = |n: usize| (n, move || vec!["a stick".to_string(); n]);
        let first = o.told(&s, pads(0)).expect("all of it")["settings"].clone();
        assert_eq!((&first["graphics.trees"], &first["sound.whole"], &first["keys"], &first["controllers"]), (&json!("High"), &json!(0.8), &json!([]), &json!([])));
        assert_eq!(o.told(&s, pads(0)), None);
        for glass in [0.5, 0.4, 0.3] {
            s.interface.glass = glass;
            assert_eq!(o.told(&s, pads(0)), None, "on its way");
        }
        s.graphics.trees = Level::Low;
        assert_eq!(o.told(&s, pads(0)), None);
        assert_eq!(o.told(&s, pads(0)), Some(json!({ "set": { "graphics.trees": "Low", "interface.glass": 0.3 } })));
        assert_eq!(o.told(&s, pads(0)), None);
        assert_eq!(o.told(&s, pads(1)), Some(json!({ "set": { "controllers": ["a stick"] } })));
    }

    #[test]
    fn a_key_changed_is_told_by_what_it_does_and_not_by_the_key() {
        let mut s = Settings::default();
        s.controls.foot[6] = "KeyQ".into();
        s.controls.own[2] = "KeyQ".into();
        s.controls.mouse += 0.5;
        let keys = json!(changed(&s.controls));
        let mut all: Vec<&str> = keys.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        all.sort_unstable();
        assert_eq!(all, ["Jump", "Star map", "mouse"]);
    }
}
