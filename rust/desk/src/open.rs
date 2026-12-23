use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use base::jobs::Pool;
use draw::dxil::Dxil;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;

use crate::card::Card;
use crate::kept::Kept;
use crate::told::By;

/// How its texts are given to a card: by Direct3D 12 as code kept in `folder`, where its compiler is.
pub fn trust(card: &Card, by: By, folder: &Path) -> Trust {
    let kept = card.adapter.get_info().backend == wgpu::Backend::Dx12 && !by.text && !by.fxc;
    let dxil = kept.then(|| Kept::new(folder.join("dxil"))).flatten().map(|k| Arc::new(k) as Arc<dyn Dxil>);
    Trust { dxil, unchecked: by.unchecked, salt: by.salt }
}

/// A view with all its programs, waited for: how long each took is told.
pub fn opened(card: &Card, pool: &Pool, given: Given, screen: wgpu::TextureFormat, trust: Trust) -> Result<Scene, String> {
    let mut scene = Scene::new(&card.device, &card.queue, pool, given, screen, trust)?;
    waited_told(&mut scene, pool, &mut |_| {})?;
    whole(&mut scene, pool)?;
    Ok(scene)
}
/// A view's programs waited for, but those another draws for meanwhile (`Programs::more`): how long each took is told, and `told` again and again
/// with the view while they are compiled (`Flown::new_told`: a loading screen's frame drawn, and all of its world made that needs none of them).
pub fn waited_told(scene: &mut Scene, pool: &Pool, told: &mut dyn FnMut(&mut Scene)) -> Result<(), String> {
    let from = Instant::now();
    while taken(scene, pool, told)? {}
    println!("ready in {:.2} s", from.elapsed().as_secs_f64());
    for s in scene.programs.slots.iter().filter(|s| s.took > 0) {
        println!("  {:<18} {:>6.0} ms", s.program.name, s.took as f64 / 1e6);
    }
    Ok(())
}

/// Those asked for again (a file changed) waited for.
pub fn waited(scene: &mut Scene, pool: &Pool) -> Result<(), String> {
    while taken(scene, pool, &mut |_| {})? {}
    Ok(())
}
/// Those left for later waited for too: what is drawn is then drawn by each one's own (a picture, a measure).
pub fn whole(scene: &mut Scene, pool: &Pool) -> Result<(), String> {
    while scene.programs.more(pool, usize::MAX) {
        taken(scene, pool, &mut |_| {})?;
    }
    Ok(())
}
/// Those that came taken in, and a moment waited if some are still being made: whether they are.
fn taken(scene: &mut Scene, pool: &Pool, told: &mut dyn FnMut(&mut Scene)) -> Result<bool, String> {
    told(scene);
    let (_, wrong) = scene.programs.take();
    if !wrong.is_empty() {
        return Err(wrong.into_iter().map(|(_, e)| e).collect::<Vec<_>>().join("\n"));
    }
    let waits = scene.programs.waiting();
    if waits {
        rest(pool, 2);
    }
    Ok(waits)
}

/// A moment given to what is made beside: slept, where the pool has its threads; in a page, which has none, spent making it.
pub fn rest(pool: &Pool, ms: u64) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = pool;
        std::thread::sleep(Duration::from_millis(ms));
    }
    #[cfg(target_arch = "wasm32")]
    helped(pool, ms);
}
/// So many ms of the pool's jobs done by the one who asks, or fewer if there are none (a page, where it has no threads); none elsewhere.
pub fn helped(pool: &Pool, ms: u64) {
    if pool.threads() > 0 {
        return;
    }
    let until = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < until && pool.help(1) > 0 {}
}
