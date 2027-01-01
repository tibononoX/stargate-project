use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use base::jobs::{Need, Pool, State};
use web_time::Instant;

use crate::bound::{Bind, Program, made};
use crate::dxil::{self, Dxil, Stage};
use crate::groups;
use crate::list::{Deep, FRAME, Into, Pass, Res};
use crate::making::Making;
use crate::pictures;

#[derive(Clone)]
pub enum Made {
    Draws(wgpu::RenderPipeline),
    Runs(wgpu::ComputePipeline),
}

/// Those that are the same as one before them put last: told of programs of one text laid otherwise, whose code is kept by the time they are come to. The
/// jumper's three were compiled side by side, 18 s each, the longest but two of a start with nothing kept.
fn same_last<T>(all: Vec<T>, same: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let (mut first, mut again): (Vec<T>, Vec<T>) = (Vec::with_capacity(all.len()), Vec::new());
    for t in all {
        if first.iter().any(|f| same(f, &t)) { again.push(t) } else { first.push(t) }
    }
    first.append(&mut again);
    first
}

/// A program's texts, as they were last read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Texts {
    pub corners: Option<Arc<str>>,
    pub pixels: Option<Arc<str>>,
    pub run: Option<Arc<str>>,
}

pub struct Slot {
    pub program: &'static Program,
    /// `colour` of `colour.living.2`, and its tiles' kind.
    pub base: &'static str,
    pub tile: Option<u32>,
    texts: Texts,
    ready: Option<Made>,
    asked: Option<Making>,
    /// Still to be asked for, another drawing for it meanwhile (`stand_in`).
    later: Option<Order>,
    /// How long it took to make, ns.
    pub took: u64,
    /// How long that takes, about, s: as it did the last time its compilers had it to do, else by its text's length; when a thread began it.
    about: f64,
    begun: Arc<OnceLock<Instant>>,
}
impl Texts {
    /// Its longest text, bytes: how long its compilers take goes by it, where nothing better is known (`A_BYTE`).
    fn long(&self) -> usize {
        [&self.corners, &self.pixels, &self.run].into_iter().flatten().map(|t| t.len()).max().unwrap_or(0)
    }
}
/// How long a program's compilers take for each byte of its longest text, s, about, all of them made at once: of the 34 longest (2026-12-23, their
/// lengths and times 0.89 alike), 0.02 to 0.2 ms; the longest, 208 kB, in 22 s.
const A_BYTE: f64 = 1e-4;
/// How much of one is made after so many times what it takes about: in step with it till near its end, then ever slower, never whole.
fn made_of(times: f64) -> f64 {
    if times < 0.8 { times.max(0.0) } else { 1.0 - 0.2 * (-(times - 0.8) / 0.2).exp() }
}

/// The programs a view needs: asked for on the pool, each drawn with once it is there.
/// What the land baked for afar is drawn into, a page at a time (`afar.rs`; farPages.wgsl `Page_`): what lies there and how much of it is water; what
/// stands there and how much of it is seen; its woods' numbers. The first two's colours kept as they are shown, the dark ones finely.
pub const BAKED: [wgpu::TextureFormat; 3] = [wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureFormat::Rgba8Unorm];

/// What a scene's programs lend another's (`Programs::share`): those made, each by its name and the texts it was made from, and what they bind. Its own to
/// keep, on any thread; taking it copies none of them.
#[derive(Clone)]
pub struct Lent {
    screen: wgpu::TextureFormat,
    binds: HashMap<&'static str, Arc<[Bind]>>,
    made: Vec<(&'static str, Texts, Made)>,
}

pub struct Programs {
    pub slots: Vec<Slot>,
    pub shared: [wgpu::BindGroupLayout; 3],
    pub own: HashMap<&'static str, wgpu::BindGroupLayout>,
    /// What each binds of its own: all that any of its kinds does, so that one group serves them all.
    pub binds: HashMap<&'static str, Arc<[Bind]>>,
    screen: wgpu::TextureFormat,
    /// When those now being made were asked for, and how many threads there were for them.
    since: Option<(Instant, usize)>,
}

/// How the texts are given to the compiler.
#[derive(Clone, Default)]
pub struct Trust {
    /// Without the checks a page must have: no index out of its list, no loop without an end, as the checked ones showed.
    pub unchecked: bool,
    /// Where Direct3D's code is kept, if it is.
    pub dxil: Option<Arc<dyn Dxil>>,
    /// Each changed in what it answers, by less than can be seen: no compiler has kept it. What a first start takes.
    pub salt: Option<u32>,
    /// The paint of the walls of rock worked out at every frame, none of it kept from the last (`pass/walls.wgsl`), to compare (`--rock-anew`).
    pub rock_anew: bool,
}

/// The kind of tile whose program draws another kind's until that one's own is made: the same ground, told besides of what none of it has (no volcano,
/// nothing far or sea), so the same picture, for more of the card's work. Six of the eight largest programs there are, two thirds of all their
/// compilers' time, are so waited for by no first view (the owner, 2026-12-23: "it became SUPER long"). Open sea's, 8, is small: waited for. Those past the near
/// ground, 9 and 10, are drawn by the near one's.
fn stand_in(base: &str, tile: Option<u32>) -> Option<u32> {
    tile.filter(|k| base == "colour" && !matches!(k, 3 | 7 | 8)).map(|k| if k > 8 { 7 } else { k | 3 })
}

pub(crate) struct Order {
    device: wgpu::Device,
    name: &'static str,
    base: &'static str,
    entry: &'static str,
    texts: Texts,
    layout: wgpu::PipelineLayout,
    /// What its first group binds, where its groups are its own (`runner`), the next two holding nothing; none: those all share.
    first: Option<Arc<[Bind]>>,
    own: Arc<[Bind]>,
    tile: Option<u32>,
    screen: wgpu::TextureFormat,
    trust: Trust,
}

/// What the names of those begin with that no frame draws with (`weather_map.rs`), and what those end with that only a test asks (`waves.rs`).
const APART: &str = "weather_";
const ASKED: &str = "_asked";

impl Programs {
    pub fn new(device: &wgpu::Device, kind: &str, near: bool, screen: wgpu::TextureFormat) -> Programs {
        let mine = |p: &&'static Program| {
            let mut parts = p.name.split('.');
            let base = parts.next().unwrap_or("");
            let other = parts.next().is_some_and(|w| w != kind && w.parse::<u32>().is_err());
            // (The weather's map is made only by who asks for one.)
            !other && (near || base != "near") && !base.starts_with(APART) && !base.ends_with(ASKED)
        };
        let slots: Vec<Slot> = made::PROGRAMS
            .iter()
            .filter(mine)
            .map(|program| Slot {
                program,
                base: program.name.split('.').next().unwrap_or(program.name),
                tile: program.name.rsplit('.').next().and_then(|t| t.parse().ok()),
                texts: Texts { corners: program.corners.map(Arc::from), pixels: program.pixels.map(Arc::from), run: program.run.map(Arc::from) },
                ready: None,
                asked: None,
                later: None,
                took: 0,
                about: 0.0,
                begun: Arc::default(),
            })
            .collect();
        let shared = core::array::from_fn(|g| groups::layout(device, "shared", made::SHARED[g]));
        let mut binds: HashMap<&'static str, Vec<Bind>> = HashMap::new();
        for s in &slots {
            let all = binds.entry(s.base).or_default();
            all.extend(s.program.own.iter().filter(|b| !all.iter().any(|a| a.at == b.at)).copied().collect::<Vec<_>>());
            all.sort_by_key(|b| b.at);
        }
        let own = binds.iter().map(|(base, all)| (*base, groups::layout(device, base, all))).collect();
        Programs { slots, shared, own, binds: binds.into_iter().map(|(base, all)| (base, all.into())).collect(), screen, since: None }
    }

    /// Those another scene has made from the same texts, bound the same, drawn with here too, none of them made again (ticket 34: the world left at a
    /// switch was not drawn beside the new one till all of its own were, some 9 s after a new build): before the rest are asked for.
    pub fn share(&mut self, of: &Lent) {
        if of.screen != self.screen {
            return;
        }
        for s in self.slots.iter_mut().filter(|s| s.ready.is_none() && of.binds.get(s.base) == self.binds.get(s.base)) {
            s.ready = of.made.iter().find(|(name, texts, _)| *name == s.program.name && *texts == s.texts).map(|o| o.2.clone());
        }
    }
    /// What they lend another's.
    pub fn lent(&self) -> Lent {
        // (One asked for again still has the one before it, of another text than its own.)
        let made = self.slots.iter().filter(|s| s.asked.is_none()).filter_map(|s| Some((s.program.name, s.texts.clone(), s.ready.clone()?))).collect();
        Lent { screen: self.screen, binds: self.binds.clone(), made }
    }
    /// Asked for again wherever its text is not the one it was made from: what the land is made with, then the longest first, which take the longest;
    /// those another draws for meanwhile left for later (`more`). Answers how many were asked.
    pub fn ask(&mut self, device: &wgpu::Device, pool: &Pool, trust: &Trust, texts: Option<&dyn Fn(&str) -> Option<Texts>>) -> usize {
        let orders = self.orders(device, trust, (texts, false));
        let asked = orders.len();
        if !self.waiting() {
            self.since = Some((Instant::now(), pool.at_work()));
        }
        for (k, about, order) in orders {
            let (s, begun) = (&mut self.slots[k], Arc::<OnceLock<_>>::default());
            s.about = about;
            s.begun = begun.clone();
            s.asked = Some(Making::of(order, pool, Need::UnderTheFeet, begun));
        }
        asked
    }
    /// All those of a sort of world (`kind`) made by `beside`'s threads, no more than so many at a time, each told in `lent` as it comes and none made
    /// again that is there; till it is wanted no more (`still`). Not in a page: what is on its card stays with the thread that made it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn few_by_few(
        (device, trust): (&wgpu::Device, &Trust),
        (kind, screen): (&str, wgpu::TextureFormat),
        (beside, most): (&Pool, usize),
        lent: &Mutex<Option<Lent>>,
        still: impl Fn() -> bool + Sync,
    ) {
        let told = || lent.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = Programs::new(device, kind, false, screen);
        told().iter().for_each(|l| all.share(l));
        let (orders, next) = (all.orders(device, trust, (None, true)), AtomicUsize::new(0));
        *told() = Some(all.lent());
        beside.each(most, |_| {
            while let Some((_, _, order)) = orders.get(next.fetch_add(1, Relaxed)).filter(|_| still()) {
                // (One that is wrong is told by the scene that asks for it.)
                if let Ok((made, _)) = order.made() {
                    told().iter_mut().for_each(|l| l.made.push((order.name, order.texts.clone(), made.clone())));
                }
            }
        });
    }
    /// Those to be made, in their order, each its place, how long it should take and what makes it; those another draws for meanwhile left for later, or
    /// among them (`all`).
    pub(crate) fn orders(&mut self, device: &wgpu::Device, trust: &Trust, (texts, all): (Option<&dyn Fn(&str) -> Option<Texts>>, bool)) -> Vec<(usize, f64, Order)> {
        let (shared, own, binds, screen) = (&self.shared, &self.own, &self.binds, self.screen);
        let mut orders = Vec::new();
        for (k, s) in self.slots.iter_mut().enumerate() {
            let new = texts.and_then(|f| f(s.program.name)).filter(|t| *t != s.texts);
            if new.is_none() && (s.ready.is_some() || s.asked.is_some() || s.later.is_some()) {
                continue;
            }
            s.texts = new.unwrap_or_else(|| s.texts.clone());
            let layouts = [Some(&shared[0]), Some(&shared[1]), Some(&shared[2]), own.get(s.base)];
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(s.base), bind_group_layouts: &layouts, immediate_size: 0 });
            let order = Order {
                device: device.clone(),
                name: s.program.name,
                base: s.base,
                entry: s.program.entry,
                texts: s.texts.clone(),
                layout,
                first: None,
                own: binds.get(s.base).cloned().unwrap_or_else(|| s.program.own.into()),
                tile: s.tile,
                screen,
                trust: trust.clone(),
            };
            if !all && s.ready.is_none() && stand_in(s.base, s.tile).is_some() {
                (s.asked, s.later) = (None, Some(order));
            } else {
                orders.push((k, order));
            }
        }
        // (What makes the land first, then by how long each took the last time.)
        let about = |o: &Order| trust.dxil.as_ref().and_then(|d| d.took(o.name)).unwrap_or(o.texts.long() as f64 * A_BYTE).max(1e-3);
        orders.sort_by(|(_, a), (_, b)| about(b).total_cmp(&about(a)));
        orders.sort_by_key(|(_, o)| !crate::ground::MADE_WITH.contains(&o.base));
        // (Where nothing of ours is kept, by Vulkan, one is no use to another.)
        let orders = same_last(orders, |(_, a), (_, b)| trust.dxil.is_some() && a.tile == b.tile && a.texts == b.texts);
        orders.into_iter().map(|(k, o)| (k, about(&o), o)).collect()
    }
    /// How many there are to draw with, and of how many.
    pub fn there(&self) -> [usize; 2] {
        [self.slots.iter().filter(|s| s.ready.is_some()).count(), self.slots.len()]
    }
    /// Those left for later asked for, no more than `most` being made at a time. False: none is left, nor being made.
    pub fn more(&mut self, pool: &Pool, most: usize) -> bool {
        let mut busy = self.slots.iter().filter(|s| s.asked.is_some()).count();
        // (The last first: a frozen lake's and clear ice's, the only ones whose stand-in is seen to be one, came after eight others, two minutes on.)
        for s in self.slots.iter_mut().rev().filter(|s| s.asked.is_none()) {
            if busy >= most {
                break;
            }
            if let Some(order) = s.later.take() {
                s.asked = Some(Making::of(order, pool, Need::Idle, Arc::default()));
                busy += 1;
            }
        }
        busy > 0
    }

    /// Those that came taken in. Answers their names, and what was wrong: those are drawn with as they were.
    pub fn take(&mut self) -> (Vec<&'static str>, Vec<(&'static str, String)>) {
        let (mut done, mut wrong) = (Vec::new(), Vec::new());
        for s in &mut self.slots {
            let Some(a) = &mut s.asked else { continue };
            match a.take() {
                State::Waiting => continue,
                State::Done(Ok((made, took))) => {
                    s.ready = Some(made);
                    s.took = took;
                    done.push(s.program.name);
                }
                State::Done(Err(e)) => wrong.push((s.program.name, e)),
                State::Failed => wrong.push((s.program.name, "its compiler gave up".into())),
            }
            s.asked = None;
        }
        (done, wrong)
    }
    /// How far those asked for have come, 0 to 1, for a loading screen: how long it has been, of that and what is left by what each took the last time
    /// (the owner, 2026-12-23: "Building the shaders should contribute to the progression"). Those left for
    /// later apart. It only grows.
    pub fn come(&self) -> f64 {
        let Some((since, hands)) = self.since.filter(|_| self.waiting()) else { return 1.0 };
        let left = self.slots.iter().filter(|s| s.asked.is_some()).map(|s| {
            let begun = s.begun.get().map_or(0.0, |b| b.elapsed().as_secs_f64());
            s.about * (1.0 - made_of(begun / s.about))
        });
        // (The longest of them holds all the others up; or, while there are many, how many are made at a time does.)
        let (longest, all) = left.fold((0.0, 0.0), |(m, all), l| (f64::max(m, l), all + l));
        let been = since.elapsed().as_secs_f64();
        been / (been + f64::max(longest, all / hands.max(1) as f64)).max(1e-9)
    }
    /// Whether some asked for are still being made: those left for later apart.
    pub fn waiting(&self) -> bool {
        self.making() > 0
    }
    /// How many are asked for and not there yet.
    pub fn making(&self) -> usize {
        self.slots.iter().filter(|s| s.asked.is_some()).count()
    }

    /// What a program's kind is drawn with: its own, or the one that draws for it.
    pub fn get(&self, base: &str, tile: Option<u32>) -> Option<&Made> {
        let of = |tile| self.slots.iter().find(|s| s.base == base && s.tile == tile)?.ready.as_ref();
        of(tile).or_else(|| of(Some(stand_in(base, tile)?)))
    }
    /// A program let go of, as before it came: how a page has it till its browser gives it (tried on a computer, `desk/tests/load.rs`).
    pub fn let_go(&mut self, base: &str) {
        self.slots.iter_mut().filter(|s| s.base == base).for_each(|s| s.ready = None);
    }
    /// Whether all that a pass draws with is there.
    pub fn ready(&self, pass: &Pass) -> bool {
        self.slots.iter().filter(|s| pass.programs.contains(&s.base)).all(|s| self.get(s.base, s.tile).is_some())
    }
}

fn now_there<F: Future>(f: F) -> Option<F::Output> {
    let mut f = core::pin::pin!(f);
    match f.as_mut().poll(&mut core::task::Context::from_waker(core::task::Waker::noop())) {
        core::task::Poll::Ready(v) => Some(v),
        core::task::Poll::Pending => None,
    }
}

/// What lets the card leave a pixel out before it is painted, though it writes its own depth: never nearer than its triangle's (the view's depth
/// grows nearer, the sun's maps' farther).
const EARLY: [&str; 2] = ["@early_depth_test(less_equal)", "@early_depth_test(greater_equal)"];

impl Order {
    /// One that no frame's list has (`alone.rs`): it paints a picture as the ground's own layers are painted.
    pub(crate) fn painter(device: &wgpu::Device, name: &'static str, texts: Texts, layout: wgpu::PipelineLayout, own: Arc<[Bind]>, trust: &Trust) -> Order {
        Order { device: device.clone(), name, base: "paint", entry: "", texts, layout, first: None, own, tile: None, screen: crate::paint::FORMAT, trust: trust.clone() }
    }
    /// One that runs, of no frame's list either, its groups its own: what its first binds and its fourth, by their numbers (the layout's order, by which its registers are
    /// counted: `dxil.rs`), the two between them holding nothing.
    pub(crate) fn runner(device: &wgpu::Device, of: &'static Program, (first, own): (&[Bind], &[Bind]), trust: &Trust) -> Order {
        let nothing = groups::layout(device, "nothing", &[]);
        let (a, d) = (groups::layout(device, of.name, first), groups::layout(device, of.name, own));
        let layouts = [Some(&a), Some(&nothing), Some(&nothing), Some(&d)];
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(of.name), bind_group_layouts: &layouts, immediate_size: 0 });
        let texts = Texts { corners: None, pixels: None, run: of.run.map(Arc::from) };
        let (first, own) = (Some(first.into()), own.into());
        Order { device: device.clone(), name: of.name, base: of.name, entry: of.entry, texts, layout, first, own, tile: None, screen: crate::paint::FORMAT, trust: trust.clone() }
    }
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn device(&self) -> &wgpu::Device {
        &self.device
    }
    pub(crate) fn made(&self) -> Result<(Made, u64), String> {
        let from = Instant::now();
        let scopes = [wgpu::ErrorFilter::Validation, wgpu::ErrorFilter::Internal].map(|f| self.device.push_error_scope(f));
        let made = if let Some(run) = &self.texts.run { self.runs(run) } else { self.draws() };
        // (Each scope closed, the last opened first, whatever came of it: left to close by themselves they do in the other order, which wgpu refuses.)
        let mut said = None;
        for s in scopes.into_iter().rev() {
            if let Some(Some(e)) = now_there(s.pop()) {
                said.get_or_insert(format!("{}: {e}", self.name));
            }
        }
        match (made, said) {
            (Err(e), _) | (Ok(_), Some(e)) => Err(e),
            (Ok(made), None) => {
                // (Kept by us and by the card's driver, it is there in some ms: that says nothing of its compilers.)
                if let Some(d) = self.trust.dxil.as_ref().filter(|_| from.elapsed().as_millis() >= 100) {
                    d.told_took(self.name, from.elapsed().as_secs_f64());
                }
                Ok((made, from.elapsed().as_nanos() as u64))
            }
        }
    }

    /// A text and its own constants made into a module: by the code kept for it if there is some, its constants then in it.
    fn module(&self, text: &str, stage: Stage, entry: &str, pixels: Option<&str>) -> Result<(wgpu::ShaderModule, Vec<(&'static str, f64)>), String> {
        let text: Cow<'_, str> = self.trust.salt.map_or(text.into(), |s| salted(text, s).into());
        if let Some(of) = &self.trust.dxil {
            let constants = self.constants(&text);
            let shared = self.first.as_ref().map_or(made::SHARED, |f| [f, &[], &[]]);
            let code = dxil::Text { text: &text, stage, entry, constants: &constants, pixels, shared, own: &self.own, unchecked: self.trust.unchecked }.code(&**of)?;
            // (None: our compiler can't be run on this computer. wgpu's own, slower and kept nowhere, rather than no game.)
            if let Some(code) = code {
                return Ok((by_code(&self.device, self.name, entry, &code), Vec::new()));
            }
        }
        // (Pixels left out before they are painted where the card can: the same picture where it cannot.)
        let text: Cow<'_, str> = if !self.device.features().contains(wgpu::Features::SHADER_EARLY_DEPTH_TEST) && EARLY.iter().any(|e| text.contains(e)) {
            EARLY.iter().fold(text.into_owned(), |t, e| t.replace(e, "")).into()
        } else {
            text
        };
        let constants = self.constants(&text);
        // (A page's compiler refuses a derivative where pixels of a quad may part, which the others take as drawn: told to take it too.)
        #[cfg(target_arch = "wasm32")]
        let text: Cow<'_, str> = format!("diagnostic(off, derivative_uniformity);\n{text}").into();
        let d = wgpu::ShaderModuleDescriptor { label: Some(self.name), source: wgpu::ShaderSource::Wgsl(text) };
        Ok((if self.trust.unchecked { trusted(&self.device, d) } else { self.device.create_shader_module(d) }, constants))
    }

    fn constants(&self, text: &str) -> Vec<(&'static str, f64)> {
        let brightens = self.screen.remove_srgb_suffix() != self.screen;
        let all = [("KIND", self.tile.map(f64::from)), ("BRIGHTENS", Some(f64::from(u8::from(brightens))))];
        all.into_iter().filter(|(n, _)| text.contains(&format!("override {n}"))).filter_map(|(n, v)| Some((n, v?))).collect()
    }

    fn runs(&self, text: &str) -> Result<Made, String> {
        let entry = self.entry;
        let (module, constants) = self.module(text, Stage::Run, entry, None)?;
        Ok(Made::Runs(self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(self.name),
            layout: Some(&self.layout),
            module: &module,
            entry_point: Some(entry),
            compilation_options: wgpu::PipelineCompilationOptions { constants: &constants, zero_initialize_workgroup_memory: true },
            cache: None,
        })))
    }

    fn draws(&self) -> Result<Made, String> {
        let text = |t: &Option<Arc<str>>| t.clone().unwrap_or_else(|| Arc::from(""));
        let (corners, pixels) = (text(&self.texts.corners), text(&self.texts.pixels));
        let pass = FRAME.iter().find(|p| p.programs.contains(&self.base));
        let (colours, depth) = match pass.map(|p| p.into) {
            Some(Into::Colours { colours, depth, .. }) => (colours, depth),
            _ => (&[][..], None),
        };
        let of = self.screen;
        let mixed = |b| -> Vec<_> { targets(colours, of).into_iter().map(|t| t.map(|t| wgpu::ColorTargetState { blend: Some(b), ..t })).collect() };
        let targets = match self.base {
            "heights" | "fine" | "slopes" => vec![Some(crate::ground::DRAWN)],
            "pages" => crate::pages::targets(),
            "aurora" => vec![Some(crate::aurora::FORMAT.into())],
            "glowFrom" | "glowDown" => vec![Some(crate::glow::FORMAT.into())],
            "glowUp" => vec![Some(wgpu::ColorTargetState { format: crate::glow::FORMAT, blend: Some(crate::glow::LAID), write_mask: wgpu::ColorWrites::COLOR })],
            "over" => mixed(crate::aurora::ADDED),
            "paint" | "halve" => vec![Some(crate::paint::FORMAT.into())],
            "sunseen" => targets(colours, of).into_iter().map(|t| t.map(|t| wgpu::ColorTargetState { write_mask: wgpu::ColorWrites::empty(), ..t })).collect(),
            "globed" => vec![Some(crate::globed::FORMAT.into())],
            "baked" => BAKED.map(|f| Some(f.into())).into(),
            "holoflat" | "hologround" | "holoship" => vec![Some(crate::holo::FORMAT.into())],
            // (The hologram's trees over what is behind them, as much as they cover: the jumper seen a little through one before it.)
            "holocards" => vec![Some(wgpu::ColorTargetState { format: crate::holo::FORMAT, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            base if crate::solids::is(base) => vec![Some(crate::solids::target(base))],
            base if crate::hud::pictured(base).is_some() => vec![crate::hud::pictured(base).map(wgpu::ColorTargetState::from)],
            // (A tree's pictures: its colour and its surface; its twigs where nothing stands.)
            "bake" | "bake_twigs" | "mean4" | "mean2" | "grouper" | "stonePainter" | "sprigged" => vec![Some(crate::pictured::FORMAT.into()); 2],
            "ringed" => vec![Some(crate::rings::FORMAT.into()), Some(crate::rings::FORMAT.into()), Some(crate::rings::MORE.into())],
            "many" | "skylight" | "skyview" => vec![Some(crate::tables::FORMAT.into())],
            // (A line engraved, over the stone it is in: as much of it as it covers, what was told of how far that lies kept.)
            "gateLines" | "under" => mixed(ENGRAVED),
            // (Its panes and its glows over what is there, as much as they cover: today's ONE, ONE_MINUS_SRC_ALPHA.)
            "clouds" | "shipGlass" | "shipGlow" | "onland" | "outlined" | "sped" | "hud" | "beyond" | "beyondHim" | "imprint" => mixed(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            base if crate::horizon::targets(base, &[]).is_some() => crate::horizon::targets(base, &targets(colours, of)).unwrap_or_default(),
            _ => targets(colours, of),
        };
        let targets = crate::frame::kept_swift(self.base, colours, targets);
        let samples = colours.iter().filter_map(|(r, _)| pictures::made(*r)).map(|m| m.samples).next().unwrap_or(1);
        let samples = if matches!(self.base, "puffs0" | "puffs1") { crate::horizon::PLUME_SAMPLES } else if crate::solids::is(self.base) { crate::solids::SAMPLES } else { samples };
        let next = (!pixels.is_empty()).then_some(&*pixels);
        let (of_corners, a) = self.module(&corners, Stage::Corners, "corners", next)?;
        let of_pixels = next.map(|t| self.module(t, Stage::Pixels, "pixels", None)).transpose()?;
        let options = |constants| wgpu::PipelineCompilationOptions { constants, zero_initialize_workgroup_memory: true };
        let strip = matches!(self.base, "mark" | "walls" | "wallsKept" | "sky" | "others" | "clouds" | "cloudCast" | "cloudMarch" | "cloudKept" | "aurora" | "over" | "dots" | "sownFar" | "stoneFar" | "cards" | "under" | "gateLines" | "horizon" | "horizonPhase" | "foam" | "lay" | "sped" | "hud" | "solidWorld" | "imprint") || crate::horizon::strip(self.base);
        Ok(Made::Draws(self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(self.name),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &of_corners,
                entry_point: Some("corners"),
                compilation_options: options(&a),
                buffers: crate::laid::of(self.base),
            },
            primitive: primitive(self.base, strip),
            depth_stencil: if matches!(self.base, "bake" | "bake_twigs" | "grouper" | "stonePainter" | "sprigged") {
                // (Its twigs as far as can be: drawn where the depth is still as it was begun.)
                let solid = self.base != "bake_twigs";
                Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(solid),
                    depth_compare: Some(if solid { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::Equal }),
                    stencil: wgpu::StencilState::default(),
                    bias: Default::default(),
                })
            } else if let Some(own) = crate::hud::pictured_depth(self.base) {
                Some(own)
            } else if matches!(self.base, "puffs0" | "puffs1") {
                // (Its nearest first, then its colour where that is.)
                let first = self.base == "puffs0";
                Some(wgpu::DepthStencilState {
                    format: crate::horizon::PLUME_DEEP,
                    depth_write_enabled: Some(first),
                    depth_compare: Some(if first { wgpu::CompareFunction::GreaterEqual } else { wgpu::CompareFunction::Equal }),
                    stencil: wgpu::StencilState::default(),
                    bias: Default::default(),
                })
            } else if matches!(self.base, "shade" | "shady" | "shadow" | "sownShade" | "stoneShade" | "gateshade" | "dhdshade" | "personshade" | "shipSun" | "shipShade") {
                let stencil = wgpu::StencilState::default();
                Some(wgpu::DepthStencilState {
                    format: crate::shade::FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil,
                    bias: crate::shade::BIAS,
                })
            } else {
                depth.map(|(r, d)| deep(self.base, r, d))
            },
            multisample: wgpu::MultisampleState { count: samples, alpha_to_coverage_enabled: self.base == "puffs0", ..Default::default() },
            fragment: of_pixels.as_ref().map(|(module, b)| wgpu::FragmentState { module, entry_point: Some("pixels"), compilation_options: options(b), targets: &targets }),
            multiview_mask: None,
            cache: None,
        })))
    }
}
fn salted(text: &str, salt: u32) -> String {
    let by = f64::from(salt % 1_000_000 + 7) * 1e-12;
    let other = if text.contains("-> @location(0) vec4f") { format!("  return o + {by:.12};\n}}") } else { format!("  return o + u32(at.x < -{by:.12});\n}}") };
    // (Where its pixels are given alone: in a program that gives them by a structure, another function that ends so has no `at`.)
    let from = text.rfind("fn pixels(").unwrap_or(text.len());
    let to = text[from..].find("\n}").map_or(text.len(), |n| from + n + 2);
    format!("{}{}{}", &text[..from], text[from..to].replace("  return o;\n}", &other), &text[to..])
}

#[allow(unsafe_code)]
fn by_code(device: &wgpu::Device, name: &str, entry: &str, code: &[u8]) -> wgpu::ShaderModule {
    let entries = [wgpu::PassthroughShaderEntryPoint { name: entry.into(), workgroup_size: (1, 1, 1) }];
    let d = wgpu::ShaderModuleDescriptorPassthrough { label: Some(name), entry_points: (&entries[..]).into(), dxil: Some(code.into()), ..Default::default() };
    // SAFETY: made from a text that was checked, for the registers its layout has (dxil.rs); `kept_code_draws_the_same` holds both ways to one picture.
    unsafe { device.create_shader_module_passthrough(d) }
}

#[allow(unsafe_code)]
fn trusted(device: &wgpu::Device, d: wgpu::ShaderModuleDescriptor<'_>) -> wgpu::ShaderModule {
    // SAFETY: as `Trust` says: our own texts, which hold to their bounds.
    unsafe { device.create_shader_module_trusted(d, wgpu::ShaderRuntimeChecks::unchecked()) }
}

/// As much over what is there as it covers; what is there told of itself is kept.
const ENGRAVED: wgpu::BlendState = wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add } };
fn targets(colours: &[(Res, bool)], screen: wgpu::TextureFormat) -> Vec<Option<wgpu::ColorTargetState>> {
    let of = |r: Res| match r {
        Res::Screen => (screen, 1),
        Res::FarAir => (wgpu::TextureFormat::Rgba16Float, crate::data::AIR[2]),
        Res::Dotted => crate::data::DOTTED,
        Res::Beds => (pictures::BEDS_AS, 1),
        _ => pictures::made(r).map_or((pictures::COLOUR, 1), |m| (m.format, m.layers)),
    };
    let one = |format| Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL });
    colours
        .iter()
        .flat_map(|(r, _)| {
            let (format, layers) = of(*r);
            (0..layers).map(move |_| one(format))
        })
        .collect()
}

/// How a program's triangles are laid. The ships' glass from both sides: from within only what lies on it is drawn
/// (`ship_glass.wgsl`), what is out there as it is outside.
fn primitive(base: &str, strip: bool) -> wgpu::PrimitiveState {
    wgpu::PrimitiveState { topology: crate::shafts::topology(base, strip), ..Default::default() }
}

/// Whether a program draws before the land's colour, which is then left out where it drew.
fn before_the_land(base: &str) -> bool {
    FRAME.iter().take_while(|p| p.name != "colour").any(|p| p.programs.contains(&base))
}

/// Whether a program lights what another (`_early`) laid the depth of first.
fn lit_after(base: &str) -> bool {
    matches!(base, "trees" | "sown" | "gate" | "dhd" | "ship" | "water")
}

/// How each program meets the depth and the marks already there.
fn deep(base: &str, r: Res, d: Deep) -> wgpu::DepthStencilState {
    use wgpu::{CompareFunction as C, StencilOperation as S};
    let face = |compare, pass_op| wgpu::StencilFaceState { compare, fail_op: S::Keep, depth_fail_op: S::Keep, pass_op };
    let marks = |compare, pass_op, read_mask, write_mask| wgpu::StencilState { front: face(compare, pass_op), back: face(compare, pass_op), read_mask, write_mask };
    // (What lies over the land is told at no depth: it is drawn where something is nearer.)
    let writes = matches!(d, Deep::New | Deep::On) && !lit_after(base) && !matches!(base, "over" | "caveLid" | "gateLines" | "sheet" | "lay" | "shipGlass" | "shipGlow" | "sunseen" | "beyond" | "beyondHim" | "imprint");
    let stencil = match base {
        "pack" => marks(C::Always, S::Replace, 0xff, 0xff),
        // (A tile's own pixels, 1 in their two lowest bits, given their kind above them.)
        "mark" => marks(C::Equal, S::Replace, 3, 0xff),
        "coarse" => marks(C::Equal, S::Keep, 0x80, 0),
        "colour" => marks(C::Equal, S::Keep, 0xff, 0),
        // (Its own mark, so that its lines go no farther than it and the land beside it: over the trees behind, not.)
        // (By the one that lays its depth: a program that marks and may leave a pixel out is run where it is hidden too, and its light was a third dearer.)
        "gate_early" => marks(C::Always, S::Replace, 0, 0xff),
        // (On the land alone, whatever its tiles' kinds: 1 in its two lowest bits.)
        "under" | "walls" | "wallsKept" => marks(C::Equal, S::Keep, 3, 0),
        "gateLines" => marks(C::NotEqual, S::Keep, 3, 0),
        // (Himself: the place behind the gate's water is laid round him, not over him.)
        // (And the ship he is in, while it is in there: `frame.rs`.)
        "person" | "ship_early" => marks(C::Always, S::Replace, 0, 0xff),
        // (The land over a cave's mouth, where it is the nearest; then that land gone: caves.rs.)
        "caveLid" => marks(C::Always, S::Replace, 0, 0xff),
        "caveHole" => marks(C::Equal, S::Zero, 0xff, 0x80),
        // (Whatever of it is drawn there, its two lowest bits aside: nearer land over farther too.)
        "cavePack" => marks(C::Equal, S::Replace, 0xfc, 0x01),
        "beyond" => marks(C::NotEqual, S::Keep, crate::frame::OF_HIM, 0),
        "beyondHim" => marks(C::Equal, S::Keep, crate::frame::OF_HIM, 0),
        // (Where it is the nearest, no land to work out under it.)
        _ if writes && before_the_land(base) => marks(C::Always, S::Zero, 0, 0xff),
        _ => wgpu::StencilState::default(),
    };
    wgpu::DepthStencilState {
        format: pictures::made(r).map_or(pictures::DEEP, |m| m.format),
        depth_write_enabled: Some(writes),
        depth_compare: Some(if base == "over" {
            C::Less
        } else if matches!(base, "beyond" | "beyondHim" | "caveHole") {
            C::Always
        } else if lit_after(base) {
            // (Lit where its own depth, drawn first, is the nearest.)
            C::Equal
        } else if matches!(d, Deep::New | Deep::On) || matches!(base, "sped" | "hud" | "gateLines") {
            C::GreaterEqual
        } else {
            C::Always
        }),
        stencil,
        bias: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bound::What;

    /// The kind that draws for another has all that one has, and what that one's stand-ins (`no_fire`, `no_planet`) leave out: programs.txt's kinds.
    #[test]
    fn a_kind_that_stands_in_has_all_of_the_other_s() {
        let kinds: Vec<Vec<(&str, &str)>> = include_str!("../shaders/programs.txt")
            .lines()
            .filter_map(|l| l.strip_prefix("tile ")?.split_once(' ').map(|k| k.1).or(Some("")))
            .map(|l| l.split_whitespace().filter_map(|w| w.split_once('=')).collect())
            .collect();
        assert_eq!(kinds.len() as u32, crate::pictures::KINDS);
        for (k, own) in kinds.iter().enumerate() {
            let Some(by) = stand_in("colour", Some(k as u32)).map(|b| &kinds[b as usize]) else { continue };
            assert!(by.iter().all(|m| own.contains(m)), "kind {k} is drawn by one of another ground");
            // (But the depth of clear ice, 11's, and of a frozen lake, 12's: flat till its own program is there, no first view waiting for it.)
            assert!(own.iter().filter(|m| !by.contains(m)).all(|(_, m)| m.starts_with("no_") || matches!((k, *m), (11, "ground/ice_deep") | (12, "ground/lake_deep"))), "kind {k} has what the one that draws for it has not");
        }
        assert_eq!((stand_in("mark", Some(0)), stand_in("colour", Some(7)), stand_in("colour", None)), (None, None, None));
    }

    /// One text is compiled once: those that say it again wait till all others are begun, in the order they had.
    #[test]
    fn a_text_said_again_is_come_to_last() {
        let all = vec![("sky", 1), ("ship", 2), ("shipGlass", 2), ("trees", 3), ("shipGlow", 2)];
        assert_eq!(same_last(all, |a, b| a.1 == b.1).iter().map(|a| a.0).collect::<Vec<_>>(), ["sky", "ship", "trees", "shipGlass", "shipGlow"]);
    }

    /// Whatever is drawn before the land takes the place of what is there, and clears the land's mark: laid over it, it would be laid over nothing.
    #[test]
    fn the_land_is_left_out_under_what_stands_on_it() {
        let colour = FRAME.iter().take_while(|p| p.name != "colour").count();
        let standing: Vec<_> = FRAME[..colour].iter().filter(|p| p.writes().any(|r| r == Res::Colour) || p.name == "early").collect();
        assert_eq!(standing.iter().map(|p| p.name).collect::<Vec<_>>(), ["early", "things", "trees", "afar", "dots"]);
        for (base, p) in standing.iter().flat_map(|p| p.programs.iter().map(move |b| (*b, *p))).filter(|(b, _)| *b != "sunseen") {
            let Into::Colours { depth: Some((r, d)), .. } = p.into else { panic!("{base}: no depth") };
            assert!(!matches!(base, "gateLines" | "shipGlass" | "shipGlow" | "onland" | "outlined" | "sped" | "hud" | "over") && crate::horizon::targets(base, &[]).is_none(), "{base} is laid over what is there");
            let of = deep(base, r, d);
            let clears = of.stencil.front.pass_op == (if matches!(base, "gate_early" | "person" | "ship_early") { wgpu::StencilOperation::Replace } else { wgpu::StencilOperation::Zero }) && of.stencil.write_mask == 0xff;
            // (Lit where their depth, drawn first, is the nearest: that one cleared it.)
            assert_eq!(clears, !lit_after(base), "{base}");
        }
        assert_eq!(deep("sunseen", Res::Depth, Deep::On).stencil, wgpu::StencilState::default(), "the sun's points stand before nothing");
    }

    /// Whatever stands on a world with no air is drawn by a program with none in it: a stone's, made once for all worlds, had each one's air, and the farther
    /// off a moon's stones stood the blacker they were (ticket 143). Its trees' alone, since it has none.
    #[test]
    fn what_stands_with_no_air_has_none_in_its_program() {
        for base in FRAME.iter().filter(|p| p.name == "things").flat_map(|p| p.programs) {
            assert!(made::PROGRAMS.iter().any(|p| p.name == format!("{base}.airless")), "{base}: programs.txt has no `world` after it");
        }
    }

    #[test]
    fn one_being_made_is_told_ever_nearer_its_end() {
        let told: Vec<f64> = (0..400).map(|k| made_of(f64::from(k) * 0.01)).collect();
        assert!(told.windows(2).all(|t| t[0] < t[1] && t[1] - t[0] < 0.011), "no step back, no leap");
        assert!(told[0] == 0.0 && told[50] == 0.5 && told[399] > 0.99 && told[399] < 1.0);
    }

    /// A tile told to have none of the planet as it is from afar has none of its rules in its program: unused, they made it slower by up to a third.
    #[test]
    fn a_tile_with_no_far_land_holds_none_of_its_rules() {
        let far = |kind: u32| {
            let name = format!("colour.living.{kind}");
            made::PROGRAMS.iter().find(|p| p.name == name).and_then(|p| p.pixels).expect("each kind has its program").contains("fn litGround")
        };
        assert_eq!([0, 2, 4, 6, 9].map(far), [false; 5]);
        assert_eq!([1, 3, 5, 7, 10, 11].map(far), [true; 6]);
    }

    /// A browser refuses `a && b || c` with no brackets, and the page stops at its first refused shader; naga, by which the desktop reads them, takes it.
    #[test]
    fn and_beside_or_is_in_brackets() {
        fn mixed(line: &str) -> bool {
            let mut within = vec![(false, false)];
            for (i, c) in line.char_indices() {
                match c {
                    '(' | '[' | '{' => within.push((false, false)),
                    ')' | ']' | '}' if within.len() > 1 => drop(within.pop()),
                    ',' | ';' => *within.last_mut().unwrap() = (false, false),
                    '&' if line[i..].starts_with("&&") => within.last_mut().unwrap().0 = true,
                    '|' if line[i..].starts_with("||") => within.last_mut().unwrap().1 = true,
                    _ => {}
                }
                if within.last() == Some(&(true, true)) {
                    return true;
                }
            }
            false
        }
        assert!(mixed("let a = f(x > 1 && x < 2 || x > 3, 4);") && !mixed("let a = (b && c) || (d && e), f = g && h;"));
        for p in made::PROGRAMS {
            for text in [p.corners, p.pixels, p.run].into_iter().flatten() {
                let wrong: Vec<&str> = text.lines().map(|l| l.split("//").next().unwrap_or("")).filter(|l| mixed(l)).collect();
                assert!(wrong.is_empty(), "{}: {wrong:?}", p.name);
            }
        }
    }

    #[test]
    fn a_salted_shader_is_another() {
        for p in made::PROGRAMS.iter().filter(|p| ["colour", "sky"].contains(&p.name.split('.').next().unwrap_or(""))) {
            let text = p.pixels.unwrap_or("");
            assert!(salted(text, 1) != text && salted(text, 1) != salted(text, 2), "{}", p.name);
        }
        // (`fireShares`, in a program whose pixels are a structure: --salt made no program at all, till 2026-12-23.)
        let whole = "fn shares() -> vec3f {\n  return o;\n}\nfn pixels(b: Seen) -> Out {\n  return Out(b);\n}";
        assert_eq!(salted(whole, 1), whole);
    }

    /// Whatever a ship's programs, or those of the one who sits in it, wait for goes with it to another world: a picture left behind (its nooks', 2026-12-29) was still the flat
    /// point a scene begins with as its draws were got ready there, and the card refused them: the game closed.
    #[test]
    fn all_a_ship_waits_for_goes_with_it() {
        let mut seen = 0;
        for p in made::PROGRAMS.iter().filter(|p| ["ship", "person"].iter().any(|of| p.name.starts_with(of))) {
            for b in p.own.iter().filter(|b| crate::scene::WAITED.contains(&b.name)) {
                assert!(crate::carried::BUFFERS.contains(&b.name) || crate::carried::PICTURES.contains(&b.name), "{}: {} stays in the world left", p.name, b.name);
                seen += 1;
            }
        }
        assert!(seen > 4, "it reads some: {seen}");
    }

    /// No program asks for another thing's numbers: a name in one shader that is another's function's brings in all that one reads, and what draws with it
    /// has none to give (2026-12-22: `rubbed`, the bamboo's and the ship's: the ship's numbers in every tree's pictures, never made, and no world came).
    #[test]
    fn a_thing_s_numbers_are_asked_by_its_own_programs() {
        // (The jumper's, who sits in it too: he is lit as its cabin is.)
        let own = [("shp", "ship"), ("prs", "person"), ("dh", "dhd"), ("gatesOf", "gate"), ("trp", "trip"), ("hzn", "horizon"), ("fom", "foam"), ("hud", "hud"), ("sped", "sped"), ("onland", "onland"), ("outlined", "outlined"), ("solidOf", "solid"), ("cut", "cut"), ("cavesOf", "cave")];
        for p in made::PROGRAMS {
            for (block, of) in own.iter().filter(|(block, _)| p.own.iter().any(|b| b.name == *block)) {
                assert!(p.name.starts_with(of) || (*block == "shp" && p.name.starts_with("person")), "{} asks for {block}", p.name);
            }
            if ["bake", "bake_twigs", "mean4", "mean2", "grouper"].contains(&p.name) {
                assert!(p.own.iter().all(|b| b.what != What::Numbers), "{}: a tree's pictures are given no numbers", p.name);
            }
        }
    }
}
