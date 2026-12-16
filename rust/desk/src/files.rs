//! Files on the disk, as `draw` asks for them, and when they last changed.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct Folder(pub PathBuf);

impl draw::Files for Folder {
    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.0.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

impl Folder {
    /// When any file in it or one folder down last changed.
    pub fn changed(&self) -> Option<SystemTime> {
        fn newest(dir: &Path, deep: u32) -> Option<SystemTime> {
            std::fs::read_dir(dir)
                .ok()?
                .flatten()
                .filter_map(|e| {
                    let of = e.metadata().ok()?;
                    if of.is_dir() && deep > 0 { newest(&e.path(), deep - 1) } else { of.modified().ok() }
                })
                .max()
        }
        newest(&self.0, 1)
    }
}

/// rust/, wherever the program is started from.
pub fn root() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let built = std::env::current_exe().map_err(|e| e.to_string())?;
    here.ancestors()
        .chain(built.ancestors())
        .flat_map(|d| [d.to_path_buf(), d.join("rust")])
        .find(|d| d.join("shaders").is_dir() && d.join("draw").is_dir())
        .ok_or("rust/shaders is not found from here".into())
}

/// DirectX's new shader compiler, of the Windows SDK: the newest there is.
pub fn dxc() -> Option<String> {
    if let Ok(path) = std::env::var("DXC") {
        return Some(path);
    }
    let kits = PathBuf::from(std::env::var("ProgramFiles(x86)").ok()?).join("Windows Kits/10/bin");
    let mut all: Vec<PathBuf> = std::fs::read_dir(kits).ok()?.flatten().map(|d| d.path().join("x64/dxcompiler.dll")).filter(|p| p.exists()).collect();
    all.sort();
    all.pop().map(|p| p.to_string_lossy().into_owned())
}
