use std::path::PathBuf;
use std::process::Command;

/// Direct3D's code in a folder, a file for each text it was made from.
pub struct Kept {
    folder: PathBuf,
    compiler: PathBuf,
}

impl Kept {
    /// None where DirectX's new compiler is not: wgpu then does it all.
    pub fn new(folder: PathBuf) -> Option<Kept> {
        let compiler = PathBuf::from(crate::files::dxc()?).with_file_name("dxc.exe");
        std::fs::create_dir_all(&folder).ok()?;
        compiler.exists().then_some(Kept { folder, compiler })
    }
    fn file(&self, key: u64, kind: &str) -> PathBuf {
        self.folder.join(format!("{key:016x}.{kind}"))
    }
}

impl draw::dxil::Dxil for Kept {
    fn kept(&self, key: u64) -> Option<Vec<u8>> {
        std::fs::read(self.file(key, "dxil")).ok()
    }

    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Vec<u8>, String> {
        let (from, part, to) = (self.file(key, "hlsl"), self.file(key, "part"), self.file(key, "dxil"));
        std::fs::write(&from, hlsl).map_err(|e| e.to_string())?;
        // (HLSL 2018: what naga writes. As wgpu asks for it.)
        let told = Command::new(&self.compiler)
            .args(["-nologo", "-HV", "2018", "-no-warnings", "-Ges", "-E", entry, "-T", stage, "-Fo"])
            .arg(&part)
            .arg(&from)
            .output()
            .map_err(|e| e.to_string())?;
        if !told.status.success() {
            return Err(String::from_utf8_lossy(&told.stderr).into_owned());
        }
        // (Its name given at the end alone: a file half written is never taken.)
        std::fs::rename(&part, &to).and_then(|()| std::fs::read(&to)).map_err(|e| e.to_string())
    }
}
