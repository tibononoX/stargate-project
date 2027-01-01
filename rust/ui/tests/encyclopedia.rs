//! The encyclopedia as the player goes about in it: from the pause menu, by its links, by its search, and out to the star map.
use sim::binds::Key;
use ui::settings::Settings;
use ui::{Here, Input, MapLevel, Screens, Shown};

const SIZE: [u32; 2] = [1920, 1080];

struct Tried {
    s: Screens,
    t: f64,
    here: Here,
}
impl Tried {
    /// Open, on that world, its first frames gone by.
    fn on(world: &str) -> Tried {
        let mut s = Screens::new(Settings::default(), false);
        s.tells();
        s.show(Some(Shown::Encyclopedia));
        let mut t = Tried { s, t: 0.0, here: Here { world: world.into(), ..Here::default() } };
        t.idle(25);
        t
    }
    fn beat(&mut self, i: Input) {
        self.t += 0.05;
        self.s.frame(&mut Input { size: SIZE, time: self.t, ..i }, &self.here);
    }
    fn idle(&mut self, n: usize) {
        (0..n).for_each(|_| self.beat(Input::default()));
    }
    fn key(&mut self, code: &str) {
        self.beat(Input { keys: vec![(Key::of(code), true), (Key::of(code), false)], ..Input::default() });
        self.idle(8);
    }
    /// A control clicked by its name, the first of it that can be reached.
    fn click(&mut self, name: &str) {
        let told = self.s.told.as_ref().expect("told");
        let at = told.controls.iter().filter(|c| c.name == name && c.clicks).find_map(|c| c.at).unwrap_or_else(|| panic!("no {name}: {}", told.told(false)));
        let p = Some([at[0] + at[2] / 2.0, at[1] + at[3] / 2.0]);
        for clicks in [vec![], vec![(0, true)], vec![(0, false)]] {
            self.beat(Input { pointer: p, clicks, ..Input::default() });
        }
        self.beat(Input { pointer: Some([5.0, 5.0]), ..Input::default() });
        self.idle(8);
    }
    fn says(&self, words: &str) -> bool {
        self.s.told.as_ref().expect("told").says(words)
    }
    fn read(&self) -> &str {
        self.s.lore.read().unwrap_or("")
    }
}

#[test]
fn it_opens_from_the_menu_and_esc_leads_back_there() {
    let mut t = Tried::on("");
    t.s.show(Some(Shown::Paused));
    t.idle(25);
    t.click("Encyclopedia");
    assert_eq!(t.s.shown(), Some(Shown::Encyclopedia));
    assert!(t.says("The Goa'uld") && t.says("Timeline"));
    t.key("Escape");
    assert_eq!(t.s.shown(), Some(Shown::Paused));
}

#[test]
fn one_goes_from_link_to_link_and_back_and_finds_by_a_name() {
    let mut t = Tried::on("Abydos");
    assert_eq!(t.read(), "Abydos", "on the world one is on");
    t.click("Jaffa, Tok'ra, Unas");
    let jaffa = t.read().to_string();
    assert_ne!(jaffa, "Abydos");
    // (The tabs' own keys: what was read before, and after.)
    let keys = |t: &Tried, w: usize| {
        t.s.settings.controls.controls().binds.buttons[w].iter().find_map(|p| if let sim::binds::Press::Key(k) = p { Some(k.code().to_string()) } else { None }).expect("a key")
    };
    let [back, on] = [keys(&t, sim::binds::TAB_LEFT), keys(&t, sim::binds::TAB_RIGHT)];
    t.key(&back);
    assert_eq!(t.read(), "Abydos");
    t.key(&on);
    assert_eq!(t.read(), jaffa);
    // (Typed in the search, those keys are letters, and Esc empties it before it leaves.)
    t.click("Search");
    t.beat(Input { text: "thor".into(), keys: vec![(Key::of(&back), true)], ..Input::default() });
    t.idle(8);
    assert_eq!(t.read(), jaffa);
    assert!(t.says("found"), "{}", t.s.told.as_ref().expect("told").told(false));
    t.click("Thor");
    assert_eq!(t.read(), "Thor");
    t.key("Escape");
    assert_eq!((t.s.shown(), t.s.lore.query.as_str()), (Some(Shown::Encyclopedia), ""));
    t.key("Escape");
    assert_eq!(t.s.shown(), Some(Shown::Paused));
}

#[test]
fn the_timeline_and_the_net_map_lead_to_what_they_show() {
    let mut t = Tried::on("");
    t.click("Timeline");
    assert!(t.says("The first gates"), "{}", t.s.told.as_ref().expect("told").told(false));
    t.click("Net map");
    t.click("Goa'uld");
    assert!(!t.says("Read it"), "a people alone, nobody chosen");
    t.click("Apophis");
    t.idle(10);
    t.click("Read it");
    assert_eq!(t.read(), "Apophis");
    t.click("On the net map");
    assert!(t.says("Read it"));
    // (From a page found by a search too: the map is not left under the search.)
    t.click("Search");
    t.beat(Input { text: "abydos".into(), ..Input::default() });
    t.idle(8);
    t.click("Abydos");
    assert_eq!(t.read(), "Abydos");
    t.click("On the net map");
    assert!(t.says("Read it") && t.s.lore.query.is_empty());
}

/// A world of the address book is shown on the star map from its page; its address is told nowhere in the encyclopedia.
#[test]
fn a_world_s_page_leads_to_the_star_map() {
    let entry = |id: u32, name: &str| ui::book::Entry { id, name: name.into(), address: "aBcDeF".into(), ..Default::default() };
    let mut t = Tried::on("Abydos");
    t.here.map = Some(ui::Map { book: Some(ui::book::Book { here: entry(3, "Abydos"), others: vec![entry(41, "Chulak")], lit: None }), seed: 3, ..Default::default() });
    t.idle(2);
    assert!(!t.says("aBcDeF"));
    t.click("On the star map");
    assert_eq!(t.s.shown(), Some(Shown::Map(MapLevel::Galaxy)));
    assert!(t.says("Set destination") || t.says("You are here"), "its card: {}", t.s.told.as_ref().expect("told").told(false));
    // (None for what is no world of the book.)
    t.s.show(Some(Shown::Encyclopedia));
    t.idle(25);
    t.click("The Goa'uld");
    assert!(!t.says("On the star map"));
}

/// A people, its world and the episode of one name lead to one another.
#[test]
fn what_else_a_name_means_is_led_to() {
    let text = r#"{"volumes":[{"key":"earth","name":"Earth","holds":"Us","sections":[""]}],
        "entries":[{"id":"a","name":"Home","kind":"world","volume":0,"section":0,"same":["b","gone"],"facts":[["Dunes."]]},
        {"id":"b","name":"The homely","kind":"people","volume":0,"section":0,"same":["a"],"facts":[["They dig."]]},
        {"id":"c","name":"Other","kind":"","volume":0,"section":0,"facts":[["Alone."]]}],
        "episodes":{},"lines":[],"times":[],"ages":[],"races":[],"map":{},"drawings":[]}"#;
    let lore = ui::lore::Lore::read(text).expect("a small lore");
    assert_eq!(lore.entries.iter().map(|e| e.same.clone()).collect::<Vec<_>>(), [vec![1], vec![0], vec![]], "what is not there is left out");
    let mut t = Tried::on("Home");
    t.s.lore = ui::lore::State::with(lore);
    t.s.lore.opened();
    t.idle(3);
    assert!(t.read() == "Home" && t.says("See also"));
    t.click("Other");
    assert!(t.read() == "Other" && !t.says("See also"));
}

/// With less in it, it shows less: what one knows of, when it fills as one plays.
#[test]
fn a_lore_with_less_in_it_shows_less() {
    let text = r#"{"volumes":[{"key":"earth","name":"Earth","holds":"Us","sections":[""]}],
        "entries":[{"id":"a","name":"One thing","kind":"thing","volume":0,"section":0,"facts":[["Made with ",["gone","another"],"."]]}],
        "episodes":{},"lines":[],"times":[],"ages":[],"races":[],"map":{},"drawings":[]}"#;
    let mut t = Tried::on("");
    t.s.lore = ui::lore::State::with(ui::lore::Lore::read(text).expect("a small lore"));
    t.s.lore.opened();
    t.idle(3);
    assert!(t.says("One thing") && t.says("Made with"));
    assert!(!t.says("Timeline") && !t.says("Net map") && !t.says("Every episode") && !t.says("Tied to"));
    t.s.lore = ui::lore::State::with(ui::lore::Lore::default());
    t.idle(3);
    t.key("Escape");
    assert_eq!(t.s.shown(), Some(Shown::Paused), "empty, it is left all the same");
}
