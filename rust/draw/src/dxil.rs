use crate::bound::Bind;

/// Direct3D 12's own code kept between starts: wgpu keeps none there, and compiles each text anew. Who keeps it, and who compiles it, is the program's affair.
pub trait Dxil: Send + Sync {
    fn kept(&self, key: u64) -> Option<Vec<u8>>;
    /// `stage`: `ps_6_0`. None: its compiler can't be run here, wgpu is to do it; an error: what is wrong in the text.
    fn made(&self, key: u64, hlsl: &str, stage: &str, entry: &str) -> Result<Option<Vec<u8>>, String>;
    /// How long a program of this name took its compilers the last time they had it to do, s: for a loading screen to say how long is left.
    fn took(&self, name: &str) -> Option<f64>;
    fn told_took(&self, name: &str, s: f64);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    Corners,
    Pixels,
    Run,
}

/// A text as it is given to the compiler.
pub(crate) struct Text<'a> {
    pub text: &'a str,
    pub stage: Stage,
    pub entry: &'a str,
    pub constants: &'a [(&'static str, f64)],
    /// What its vertices go on to: what it does not read is not handed over.
    pub pixels: Option<&'a str>,
    /// What its first three groups bind, then its fourth.
    pub shared: [&'a [Bind]; 3],
    pub own: &'a [Bind],
    pub unchecked: bool,
}

/// Changed with what is made below, so that nothing kept from before is taken.
const MADE_BY: &str = "wgpu 31.0.1, 1";

impl Text<'_> {
    /// None: as `Dxil::made`.
    pub fn code(&self, of: &dyn Dxil) -> Result<Option<Vec<u8>>, String> {
        let key = self.key();
        if let Some(code) = of.kept(key) {
            return Ok(Some(code));
        }
        let (hlsl, entry) = hlsl::written(self)?;
        let stage = match self.stage {
            Stage::Corners => "vs_6_0",
            Stage::Pixels => "ps_6_0",
            Stage::Run => "cs_6_0",
        };
        of.made(key, &hlsl, stage, &entry)
    }

    fn key(&self) -> u64 {
        let more = format!("{MADE_BY} {:?} {} {:?} {:?} {:?} {}", self.stage, self.entry, self.constants, self.own, self.shared, self.unchecked);
        [self.text, self.pixels.unwrap_or(""), &more]
            .iter()
            .flat_map(|t| t.bytes().chain([0]))
            .fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    }
}

/// The card's text as wgpu would write it (Direct3D is Windows' alone, and so is this part of naga).
#[cfg(windows)]
mod hlsl {
    use wgpu::naga;
    use wgpu::naga::back::hlsl;

    use super::{Stage, Text};
    use crate::bound::{Bind, What};

    pub(super) fn written(t: &Text<'_>) -> Result<(String, String), String> {
        let stage = match t.stage {
            Stage::Corners => naga::ShaderStage::Vertex,
            Stage::Pixels => naga::ShaderStage::Fragment,
            Stage::Run => naga::ShaderStage::Compute,
        };
        let read = |t: &str| naga::front::wgsl::parse_str(t).map_err(|e| e.emit_to_string(t));
        let module = read(t.text)?;
        let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).map_err(|e| format!("{e:?}"))?;
        let constants = t.constants.iter().map(|(n, v)| ((*n).to_string(), *v)).collect();
        let (module, info) = naga::back::pipeline_constants::process_overrides(&module, &info, Some((stage, t.entry)), &constants).map_err(|e| e.to_string())?;
        let pixels = t.pixels.map(read).transpose()?;
        let next = pixels.as_ref().and_then(|m| hlsl::FragmentEntryPoint::new(m, "pixels"));
        let options = registers(t, !t.unchecked);
        let pipeline = hlsl::PipelineOptions { entry_point: Some((stage, t.entry.into())), multisampled: false };
        let mut out = String::new();
        let told = hlsl::Writer::new(&mut out, &options, &pipeline).write(&module, &info, next.as_ref()).map_err(|e| e.to_string())?;
        let entry = told.entry_point_names.into_iter().next().ok_or("no entry")?.map_err(|e| e.to_string())?;
        Ok((out, entry))
    }

    /// Which register each bound thing is in: as wgpu numbers them (wgpu-hal 31, dx12/device.rs `create_pipeline_layout`), which it tells nobody.
    fn registers(t: &Text<'_>, checks: bool) -> hlsl::Options {
        let mut o =
            hlsl::Options { shader_model: hlsl::ShaderModel::V6_0, fake_missing_bindings: false, restrict_indexing: checks, force_loop_bounding: checks, ..Default::default() };
        let target = |register| hlsl::BindTarget { register, ..Default::default() };
        o.sampler_heap_target = hlsl::SamplerHeapBindTargets { standard_samplers: target(0), comparison_samplers: target(2048) };
        let (mut blocks, mut reads, mut writes) = (0, 0, 0);
        let next = |n: &mut u32| {
            *n += 1;
            target(*n - 1)
        };
        for (group, binds) in t.shared.iter().copied().chain([t.own]).enumerate() {
            let group = group as u32;
            let at = |b: &Bind| naga::ResourceBinding { group, binding: b.at };
            for b in binds {
                let t = match b.what {
                    What::Numbers => next(&mut blocks),
                    What::Picture(..) | What::List(false) => next(&mut reads),
                    What::List(true) => next(&mut writes),
                    What::Sampler(_) | What::Draw => continue,
                };
                o.binding_map.insert(at(b), t);
            }
            let samplers = binds.iter().filter(|b| matches!(b.what, What::Sampler(_)));
            for (k, b) in samplers.enumerate() {
                o.binding_map.insert(at(b), hlsl::BindTarget { space: 255, ..target(k as u32) });
            }
            if binds.iter().any(|b| matches!(b.what, What::Sampler(_))) {
                o.sampler_buffer_binding_map.insert(hlsl::SamplerIndexBufferKey { group }, next(&mut reads));
            }
            for b in binds.iter().filter(|b| b.what == What::Draw) {
                o.binding_map.insert(at(b), hlsl::BindTarget { restrict_indexing: true, ..next(&mut blocks) });
            }
        }
        o.special_constants_binding = Some(target(blocks));
        o
    }
}

#[cfg(not(windows))]
mod hlsl {
    pub(super) fn written(_: &super::Text<'_>) -> Result<(String, String), String> {
        Err("no Direct3D here".into())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn code_kept_is_of_this_wgpu() {
        let version = super::MADE_BY.split([' ', ',']).nth(1).unwrap_or("");
        let locked = include_str!("../../Cargo.lock").replace("\r\n", "\n");
        assert!(locked.contains(&format!("name = \"wgpu\"\nversion = \"{version}\"\n")), "another wgpu: MADE_BY is to say which");
    }
}
