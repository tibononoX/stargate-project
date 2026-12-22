//! The Nature Viewer's grass as its own view shows it (`families::grass`, docs/ascended-editor-plan/01-the-tree-viewer.md §10): a kind's rows as
//! tried, one kind alone on every cover, the far pictures of all the world's kinds painted anew, over a copy of the world's own block, put on the
//! card in the view's own frame. Nothing written where the game reads.
use forms::grass::genes::ROWS;
use forms::grass::{HIGH, PER_KIND, WIDE};
use world::given::World_;

/// What the view is asked to show of the grass, put on the card in its own frame (`View::frame`): a kind's rows as tried, one kind alone on
/// every cover, the far pictures of all its kinds painted anew. Applied over the world's own block once the game has given it its pictures.
#[derive(Default)]
pub struct Sown {
    /// The block as the world's own grass has it, kept the first time it is changed.
    own: Option<World_>,
    tried: Vec<(usize, [[f32; 4]; ROWS])>,
    only: Option<usize>,
    pictures: Option<(u32, Vec<Vec<u8>>)>,
    changed: bool,
}
impl Sown {
    /// The kinds' rows as tried (none: their own), the kind alone if one is, put on the card at the view's next frame.
    pub fn ask(&mut self, tried: Vec<(usize, [[f32; 4]; ROWS])>, only: Option<usize>) {
        (self.tried, self.only, self.changed) = (tried, only, true);
    }
    /// The far pictures of all the world's kinds painted anew: how many kinds, each size's bytes.
    pub fn pictured(&mut self, kinds: u32, sizes: Vec<Vec<u8>>) {
        (self.pictures, self.changed) = (Some((kinds, sizes)), true);
    }
    /// Its block and pictures given to the scene, once the game gave its own (the far grass's pictures there).
    pub fn beat(&mut self, card: &desk::card::Card, scene: &mut draw::scene::Scene) {
        if !self.changed || scene.meadow_layers() == 0 {
            return;
        }
        self.changed = false;
        let own = *self.own.get_or_insert(*scene.world_block());
        scene.world_anew(&card.queue, block(own, &self.tried, self.only));
        if let Some((kinds, sizes)) = self.pictures.take() {
            let sizes: Vec<&[u8]> = sizes.iter().map(Vec::as_slice).collect();
            let layers = kinds * PER_KIND as u32;
            if scene.meadow_pictured(&card.device, &card.queue, (WIDE as u32, HIGH as u32, layers), &sizes).is_err() {
                self.changed = true;
            }
        }
    }
    /// A lost card met: given again to the new one.
    pub fn again(&mut self) {
        self.changed = self.own.is_some() || !self.tried.is_empty() || self.only.is_some();
    }
}

/// The world's block as the view is asked to show its grass: the kinds' rows as tried over their own; one kind alone, every cover's first slot
/// it at every summer, the others empty, it under every wood.
pub fn block(mut w: World_, tried: &[(usize, [[f32; 4]; ROWS])], only: Option<usize>) -> World_ {
    for (k, rows) in tried {
        for (r, row) in rows.iter().enumerate() {
            if let Some(v) = w.grassKinds_.get_mut(k * ROWS + r) {
                (v.x, v.y, v.z, v.w) = (row[0], row[1], row[2], row[3]);
            }
        }
    }
    if let Some(k) = only {
        let one = k as f32 + 1.0;
        for (s, v) in w.grassSlots_.iter_mut().enumerate() {
            (v.x, v.y, v.z, v.w) = if s % 4 == 0 { (one, 1.0, -100.0, 100.0) } else { (0.0, 0.0, 0.0, 0.0) };
        }
        for v in &mut w.grassShade_ {
            (v.x, v.y, v.z, v.w) = (one, one, one, one);
        }
    }
    w
}
