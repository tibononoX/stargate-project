//! The two folders the player chooses: where the game is, where their own files are. What they pick is looked at before it is taken; what is moved is copied
//! and looked at whole before anything of the old place goes, and nothing that is not ours is ever touched.
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;

use crate::brings::{Fault, Way};
use crate::home::{FOLDER, Home, OURS, SAVE, patient};
use crate::list::Branch;
use crate::{marks, sums};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Game,
    Saved,
}
/// What tells a folder of a player's own files: their settings (desk: `screened`), their save.
const SAVED: [&str; 2] = ["settings.json", SAVE];

/// There while a player's files are being copied: found later, that copy was cut short, and is no save.
const MOVING: &str = "moving.txt";

/// Whether a player's own files are there already, of either branch.
pub fn saves(folder: &Path) -> bool {
    !folder.join(MOVING).exists() && Branch::ALL.iter().any(|b| SAVED.iter().any(|f| folder.join(b.name()).join(f).exists()))
}
/// The folder itself of what was picked: one of its own name in it, so that nothing is ever strewn among somebody's other files.
fn within(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case(FOLDER)) { picked.into() } else { picked.join(FOLDER) }
}
/// Two names of one place, or the first inside the second. (Windows makes no difference of a letter's case.)
fn in_it(a: &Path, b: &Path) -> bool {
    let low = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
    low(a).starts_with(low(b))
}
fn alike(a: &Path, b: &Path) -> bool {
    in_it(a, b) && in_it(b, a)
}

/// The folder that would be used of the one picked, `other` being the one of the other kind; or why it can't be.
pub fn taken(which: Which, picked: &Path, other: &Path) -> Result<PathBuf, String> {
    if picked.to_str().is_none() || !picked.is_absolute() || picked.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("This folder can't be used: pick another".into());
    }
    let folder = match which {
        Which::Game => within(picked),
        Which::Saved if saves(picked) => picked.into(),
        // (Picked for both, the player's own have their place beside the game's.)
        Which::Saved => Some(within(picked)).filter(|p| !alike(p, other)).unwrap_or_else(|| other.join("player")),
    };
    let (game, saved) = if which == Which::Game { (folder.as_path(), other) } else { (other, folder.as_path()) };
    if alike(game, saved) || OURS.iter().any(|d| in_it(saved, &game.join(d))) {
        return Err("The game's own files are kept there: pick another".into());
    }
    if in_it(game, saved) {
        return Err("One can't be inside the other: pick another".into());
    }
    // (Its folders have the same names as theirs, and what is in them goes when the game does.)
    if which == Which::Game && (saves(&folder) || folder.join(MOVING).exists()) {
        return Err(format!("There are saves in {}: pick another", folder.display()));
    }
    if which == Which::Game && !Home(folder.clone()).ours() {
        return Err(format!("There is something else in {}: pick another", folder.display()));
    }
    writes(&folder).map_err(|_| "Windows doesn't let anything be written there: pick another".to_string())?;
    Ok(folder)
}
/// Whether something can be written there; nothing of the try is left, nor the folders made for it.
fn writes(folder: &Path) -> io::Result<()> {
    let lacks: Vec<&Path> = folder.ancestors().take_while(|d| !d.exists()).collect();
    let probe = folder.join(format!("stargate-{}.try", std::process::id()));
    let done = fs::create_dir_all(folder).and_then(|()| fs::write(&probe, b"a try")).and_then(|()| patient(|| fs::remove_file(&probe)));
    lacks.iter().for_each(|d| _ = fs::remove_dir(d));
    done
}
/// How much is free where a folder is, or will be.
pub fn free(folder: &Path) -> Option<u64> {
    folder.ancestors().find(|d| d.exists()).and_then(marks::free)
}

/// Every file of a folder, by its way from it.
fn files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut all = Vec::new();
    let mut look = vec![PathBuf::new()];
    while let Some(d) = look.pop() {
        for e in fs::read_dir(folder.join(&d))? {
            let e = e?;
            let (path, kind) = (d.join(e.file_name()), e.file_type()?);
            if kind.is_dir() {
                look.push(path);
            } else if kind.is_file() {
                all.push(path);
            }
        }
    }
    Ok(all)
}
/// Copied, each file looked at once it is there. A fault, or stopped: nothing of it is left in the new place, and the old one is as it was. The files copied.
pub fn copied(from: &Path, to: &Path, only: impl Fn(&Path) -> bool, way: &Way) -> Result<Vec<PathBuf>, Fault> {
    copied_on((from, to), only, way, false)
}
/// The same, over what a copy cut short left there (`cut`): else a file that is there already is somebody's, and never written over.
fn copied_on((from, to): (&Path, &Path), only: impl Fn(&Path) -> bool, way: &Way, cut: bool) -> Result<Vec<PathBuf>, Fault> {
    let all: Vec<PathBuf> = files(from)?.into_iter().filter(|f| only(f)).collect();
    let long = |f: &PathBuf| fs::metadata(from.join(f)).map_or(0, |m| m.len());
    let needs: u64 = all.iter().map(long).sum();
    way.came.store(0, Ordering::Relaxed);
    way.of.store(needs, Ordering::Relaxed);
    if let Some(room) = free(to).filter(|r| *r < needs + (50 << 20)) {
        return Err(Fault::Disk(format!("it needs {} MB there, {} MB are free", (needs >> 20) + 50, room >> 20)));
    }
    let lacks: Vec<PathBuf> = to.ancestors().take_while(|d| !d.exists()).map(Path::to_path_buf).collect();
    let mut made: Vec<PathBuf> = Vec::new();
    let mut one = |f: &PathBuf| -> Result<(), Fault> {
        if way.stop.load(Ordering::Relaxed) {
            return Err(Fault::Stopped);
        }
        let (a, b) = (from.join(f), to.join(f));
        if b.exists() && !cut {
            return Err(Fault::Disk(format!("{} is there already", b.display())));
        }
        if let Some(d) = b.parent() {
            fs::create_dir_all(d)?;
        }
        made.push(f.clone());
        fs::copy(&a, &b)?;
        fs::File::options().write(true).open(&b).and_then(|w| w.sync_all())?;
        if sums::of_file(&a)? != sums::of_file(&b)? {
            return Err(Fault::Disk(format!("{} was not copied as it is", f.display())));
        }
        way.came.fetch_add(long(f), Ordering::Relaxed);
        Ok(())
    };
    let done = all.iter().try_for_each(&mut one);
    match done {
        Ok(()) => Ok(all),
        Err(e) => {
            cleared(to, &made);
            lacks.iter().for_each(|d| _ = fs::remove_dir(d));
            Err(e)
        }
    }
}
/// Those files let go of, then the folders they leave empty; whatever else is there stays.
pub fn cleared(folder: &Path, files: &[PathBuf]) {
    let mut dirs: Vec<&Path> = files.iter().flat_map(|f| f.ancestors().skip(1)).collect();
    files.iter().for_each(|f| _ = patient(|| fs::remove_file(folder.join(f))));
    // (The deepest first, the folder itself the last.)
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    dirs.dedup();
    dirs.iter().for_each(|d| _ = fs::remove_dir(folder.join(d)));
}

/// The player's own files kept elsewhere from now on; what is to be said of it. Some are there already, of another time: they are used, those here stay.
pub fn saved_to(home: &Home, to: &Path, way: &Way) -> Result<String, Fault> {
    let from = home.saved();
    if alike(&from, to) {
        return Ok("Your files are there already".into());
    }
    if saves(to) {
        home.saves(to)?;
        return Ok(format!("The files that were there are used now; the others stay in {}", from.display()));
    }
    let lacks: Vec<PathBuf> = to.ancestors().take_while(|d| !d.exists()).map(Path::to_path_buf).collect();
    let moving = to.join(MOVING);
    let cut = moving.exists();
    // (Taken away once they are said to be there: cut before, they are where they were, and copied again another time.)
    let undone = || {
        patient(|| fs::remove_file(&moving)).ok();
        lacks.iter().for_each(|d| _ = fs::remove_dir(d));
    };
    fs::create_dir_all(to).and_then(|()| fs::write(&moving, "The files here are being copied.")).inspect_err(|_| undone())?;
    let moved = if from.exists() { copied_on((&from, to), |_| true, way, cut).inspect_err(|_| undone())? } else { Vec::new() };
    if let Err(e) = home.saves(to) {
        cleared(to, &moved);
        undone();
        return Err(e.into());
    }
    patient(|| fs::remove_file(&moving)).ok();
    cleared(&from, &moved);
    Ok("Your files are in their new folder".into())
}
/// The game put elsewhere, whole, this launcher with it: the one there is to be opened, which lets go of this one (`Home::left`).
pub fn game_to(home: &Home, to: &Path, way: &Way) -> Result<Home, Fault> {
    let ours = |f: &Path| f.components().next().is_some_and(|c| OURS.iter().any(|o| c.as_os_str() == *o));
    if alike(&home.0, to) {
        return Err(Fault::Disk("it is there already".into()));
    }
    // (One inside what the other lets go of would go with it.)
    if OURS.iter().any(|d| in_it(to, &home.0.join(d)) || in_it(&home.0, &to.join(d))) {
        return Err(Fault::Disk("it can't be put inside itself".into()));
    }
    if saves(to) {
        return Err(Fault::Disk("there are saves there".into()));
    }
    let new = Home(to.into());
    if to.exists() {
        // (A try before this one, that a power cut stopped: `taken` saw that nothing else is there.)
        new.left();
    }
    copied(&home.0, to, ours, way)?;
    Ok(new)
}
