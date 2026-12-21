use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct Folder(pub PathBuf);

impl draw::given::Files for Folder {
    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.0.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// A file of the player's, read: in a page, kept in the browser by its name.
pub fn text(file: &Path) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return crate::web::read(&file.file_name()?.to_string_lossy());
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::read_to_string(file).ok()
}
/// A file of the player's, written.
pub fn keep(file: &Path, text: &str) {
    #[cfg(target_arch = "wasm32")]
    crate::web::write(&file.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(), text);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::write(file, text);
}

/// When any file in it, or in a folder of it, last changed.
pub fn newest(dir: &Path) -> Option<SystemTime> {
    let each = |e: std::fs::DirEntry| {
        let of = e.metadata().ok()?;
        if of.is_dir() { newest(&e.path()) } else { of.modified().ok() }
    };
    std::fs::read_dir(dir).ok()?.flatten().filter_map(each).max()
}

/// rust/, wherever the program is started from.
pub fn root() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let built = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut all = here.ancestors().chain(built.ancestors()).flat_map(|d| [d.to_path_buf(), d.join("rust")]);
    all.find(|d| d.join("draw/shaders").is_dir()).ok_or("rust/ is not found from here".into())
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
