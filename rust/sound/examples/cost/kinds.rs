//! Every kind of source, as a point and as a wide sound.
use std::sync::Arc;

use base::stream::Stream;
use sound::RATE;
use sound::beasts::Beast;
use sound::calls::{Chorus, ChorusKind, Phrase, SongKind, call_of};
use sound::clips::Clips;
use sound::flowing::{Flowing, Voice, nature};
use sound::made::{ClipPlay, Drone, DroneKind, Engine, Gen, Leaves, River, Sea, Surf, Wind};
use sound::nights;
use sound::rare::{Event, Rare};
use sound::shore::{Open, Shore};
use sound::songs::Song;
use sound::swarm::Swarm;

fn phrase(kind: SongKind) -> Gen {
    Gen::Phrase(Phrase::new(kind, 2000.0, 7))
}
fn chorus(kind: ChorusKind, k: u32) -> Gen {
    Gen::Chorus(Chorus::new(call_of(kind, &mut Stream::new(9, 1)), 3, k, RATE))
}
fn crowd(kind: ChorusKind, k: u32) -> Gen {
    Gen::Swarm(Swarm::new(kind, call_of(kind, &mut Stream::new(9, 1)), k, RATE))
}
fn caller(v: nights::Voice, kind: ChorusKind, k: u32) -> Gen {
    Gen::Caller(nights::Caller::new((v, nights::nature(v)), call_of(kind, &mut Stream::new(k, 1)), (9, k), 0.0, 1.0))
}
pub type Make = Box<dyn Fn(u32) -> Gen>;
pub fn points(clips: &Arc<Clips>) -> Vec<(&'static str, Make)> {
    let clips = clips.clone();
    vec![
        ("a recording", Box::new(|_| Gen::Clip(ClipPlay { clip: 0, at: 0.0, pitch: 1.0, looped: true }))),
        ("a whistled song", Box::new(|_| phrase(SongKind::Whistle))),
        ("a coo (four tones)", Box::new(|_| phrase(SongKind::Coo))),
        ("a caw (rough)", Box::new(|_| phrase(SongKind::Caw))),
        ("a bird's own song", Box::new(|k| Gen::Song(Song::new(SongKind::Whistle, 2700.0, (k, 7))))),
        ("a crow's own", Box::new(|k| Gen::Song(Song::new(SongKind::Caw, 700.0, (k, 7))))),
        ("a pack howling", Box::new(|k| Gen::Beast(Beast::new(SongKind::Howl, 420.0, (k, 7))))),
        ("a beast that roars", Box::new(|k| Gen::Beast(Beast::new(SongKind::Roar, 160.0, (k, 7))))),
        ("a rockfall", Box::new(|k| Gen::Rare(Rare::new(Event::Rockfall, k)))),
        ("a dune that booms", Box::new(|k| Gen::Rare(Rare::new(Event::Dune, k)))),
        ("the wind on a thing", Box::new(|k| Gen::Wind(Wind::new(k, 6.0)))),
        ("a tree's leaves", Box::new(|k| Gen::Leaves(Leaves::new(k, 6.0, RATE)))),
        ("three crickets", Box::new(|k| chorus(ChorusKind::Crickets, k))),
        ("three frogs", Box::new(|k| chorus(ChorusKind::Frogs, k))),
        ("a brook", Box::new(|k| Gen::River(River::new(k, 0.6, RATE)))),
        ("a brook's reach, proposed", Box::new(|k| Gen::Flowing(Flowing::new((Voice::Brook, nature(Voice::Brook)), k, 0.15, 0.0, RATE)))),
        ("a torrent's reach", Box::new(|k| Gen::Flowing(Flowing::new((Voice::Brook, nature(Voice::Brook)), k, 0.3, 0.0, RATE).white(1.0)))),
        ("a shingle beach's wash, proposed", Box::new(|k| Gen::Flowing(Flowing::beach((Voice::Shingle, nature(Voice::Shingle)), (k, 11), 0.6, 9.0, 0.0, RATE)))),
        ("a cricket, proposed", Box::new(|k| caller(nights::Voice::Cricket, ChorusKind::Crickets, k))),
        ("a cicada", Box::new(|k| caller(nights::Voice::Cicada, ChorusKind::Cicadas, k))),
        ("a grasshopper", Box::new(|k| caller(nights::Voice::Grasshopper, ChorusKind::Grasshoppers, k))),
        ("a frog, proposed", Box::new(|k| caller(nights::Voice::Frog, ChorusKind::Frogs, k))),
        ("the jumper", Box::new(move |k| Gen::Engine(Engine::new(&clips, 0, true, k, RATE)))),
    ]
}
pub fn wides() -> Vec<(&'static str, Make)> {
    vec![
        ("the wind", Box::new(|k| Gen::Wind(Wind::new(k, 6.0)))),
        ("leaves", Box::new(|k| Gen::Leaves(Leaves::new(k, 6.0, RATE)))),
        ("the sea", Box::new(|k| Gen::Sea(Sea::new(k, 9.0, RATE)))),
        ("surf", Box::new(|k| Gen::Surf(Surf::new(k, 9.0, 0.5)))),
        ("the open water", Box::new(|k| Gen::Open(Open::new(k, 6.0, 9.0, RATE)))),
        ("a shore afar", Box::new(|k| Gen::Shore(Shore::new((k, 11), 0.5, 9.0, 0.0, RATE)))),
        ("a river", Box::new(|k| Gen::River(River::new(k, 0.6, RATE)))),
        ("crickets", Box::new(|k| chorus(ChorusKind::Crickets, k))),
        ("a crowd of crickets", Box::new(|k| crowd(ChorusKind::Crickets, k))),
        ("a crowd of cicadas", Box::new(|k| crowd(ChorusKind::Cicadas, k))),
        ("a crowd of grasshoppers", Box::new(|k| crowd(ChorusKind::Grasshoppers, k))),
        ("a crowd of frogs", Box::new(|k| crowd(ChorusKind::Frogs, k))),
        ("cicadas", Box::new(|k| chorus(ChorusKind::Cicadas, k))),
        ("frogs", Box::new(|k| chorus(ChorusKind::Frogs, k))),
        ("bees", Box::new(|k| Gen::Drone(Drone::new(DroneKind::Bees(220.0), k, RATE)))),
    ]
}
