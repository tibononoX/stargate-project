use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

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
    let from = Instant::now();
    let mut scene = Scene::new(&card.device, &card.queue, pool, given, screen, trust)?;
    waited(&mut scene)?;
    println!("ready in {:.2} s", from.elapsed().as_secs_f64());
    for s in &scene.programs.slots {
        println!("  {:<18} {:>6.0} ms", s.program.name, s.took as f64 / 1e6);
    }
    Ok(scene)
}

pub fn waited(scene: &mut Scene) -> Result<(), String> {
    loop {
        let (_, wrong) = scene.programs.take();
        if !wrong.is_empty() {
            return Err(wrong.into_iter().map(|(_, e)| e).collect::<Vec<_>>().join("\n"));
        }
        if !scene.programs.waiting() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
