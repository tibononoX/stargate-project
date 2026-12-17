use naga::valid::{Capabilities, ModuleInfo, ValidationFlags, Validator};

pub struct Parsed {
    pub module: naga::Module,
    pub info: ModuleInfo,
}

pub fn parsed(name: &str, text: &str) -> Result<Parsed, String> {
    let module = naga::front::wgsl::parse_str(text).map_err(|e| e.emit_to_string_with_path(text, name))?;
    let info = Validator::new(ValidationFlags::all() & !ValidationFlags::BINDINGS, Capabilities::all())
        .validate(&module)
        .map_err(|e| e.emit_to_string_with_path(text, name))?;
    Ok(Parsed { module, info })
}
