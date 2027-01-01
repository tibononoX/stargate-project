use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// (The frame's passes, the sea's waves', `waves.rs`, the water's near the eye, `ran.rs`, the jumper's hologram's, `holo.rs`, and the glow's, `glow.rs`.)
const PASSES: u32 = crate::list::FRAME.len() as u32 + 5;
/// How many frames' answers are on their way at once.
const AWAY: usize = 4;
/// Where the stretches' marks (`laps.rs`) begin among the times read, after the passes': the card asks for a whole number of 256 bytes.
const LAPS: u64 = (PASSES as u64 * 16).next_multiple_of(256);

struct Reading {
    buffer: wgpu::Buffer,
    names: Vec<&'static str>,
    laps: crate::laps::Told,
    there: Arc<AtomicBool>,
    busy: bool,
}

pub struct Times {
    set: wgpu::QuerySet,
    stretches: wgpu::QuerySet,
    /// The queue's, once a frame's orders were opened by it.
    pub(crate) laps: crate::laps::Laps,
    resolved: wgpu::Buffer,
    away: Vec<Reading>,
    period: f64,
    now: Vec<&'static str>,
    into: Option<usize>,
    /// The last whole frame read: each pass and its time, ms, in their order.
    pub last: Vec<(&'static str, f64)>,
    /// The same, and after them what the rest of its orders took, by stretches (`laps.rs`).
    pub all: Vec<(&'static str, f64)>,
    /// The stretches of that frame that made something: how long each took, ms, and how many it made.
    pub made: Vec<(&'static str, f64, f64)>,
    /// How many frames were read.
    pub read: usize,
}

/// The marks of one of several passes told as one (`Times::several`): none, but for the first and the last.
pub(crate) fn one_of(set: &wgpu::QuerySet, k: u32, [first, last]: [bool; 2]) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
    (first || last).then_some(wgpu::RenderPassTimestampWrites { query_set: set, beginning_of_pass_write_index: first.then_some(k), end_of_pass_write_index: last.then_some(k + 1) })
}

impl Times {
    /// None where the card tells no time.
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue) -> Option<Times> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            return None;
        }
        let bytes = LAPS + u64::from(crate::laps::MOST) * 8;
        let set = |label, count| device.create_query_set(&wgpu::QuerySetDescriptor { label: Some(label), ty: wgpu::QueryType::Timestamp, count });
        Some(Times {
            set: set("times", PASSES * 2),
            stretches: set("stretches' times", crate::laps::MOST),
            laps: Default::default(),
            resolved: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("times"),
                size: bytes,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            away: (0..AWAY)
                .map(|_| Reading {
                    buffer: device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("times read"),
                        size: bytes,
                        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }),
                    names: Vec::with_capacity(PASSES as usize),
                    laps: Vec::with_capacity(crate::laps::MOST as usize),
                    there: Arc::default(),
                    busy: false,
                })
                .collect(),
            period: f64::from(queue.get_timestamp_period()),
            now: Vec::with_capacity(PASSES as usize),
            into: None,
            last: Vec::with_capacity(PASSES as usize),
            all: Vec::with_capacity((PASSES + crate::laps::MOST) as usize),
            made: Vec::with_capacity(crate::laps::MOST as usize),
            read: 0,
        })
    }

    /// A frame's orders begun, before anything is put in them: what they hold besides the passes told is told by stretches from now on (`laps.rs`).
    pub fn opens(&mut self, laps: &crate::laps::Laps, encoder: &mut wgpu::CommandEncoder) {
        self.laps.clone_from(laps);
        laps.open(&self.stretches, encoder);
    }

    /// A pass's two marks.
    fn next(&mut self, name: &'static str) -> u32 {
        let k = (self.now.len() as u32).min(PASSES - 1);
        self.now.push(name);
        k * 2
    }
    pub fn drawing(&mut self, name: &'static str) -> wgpu::RenderPassTimestampWrites<'_> {
        let k = self.next(name);
        wgpu::RenderPassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: Some(k + 1) }
    }
    pub fn computing(&mut self, name: &'static str) -> wgpu::ComputePassTimestampWrites<'_> {
        let k = self.next(name);
        wgpu::ComputePassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: Some(k + 1) }
    }

    /// Several passes, one after the other, told as one: where their marks go (`one_of`).
    pub(crate) fn several(&mut self, name: &'static str) -> (&wgpu::QuerySet, u32) {
        let k = self.next(name);
        (&self.set, k)
    }

    /// The frame's passes all told: their marks copied, before it is sent.
    pub fn end(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let n = self.now.len() as u32;
        self.into = self.away.iter().position(|r| !r.busy);
        if let Some(k) = self.into
            && n > 0
        {
            encoder.resolve_query_set(&self.set, 0..n * 2, &self.resolved, 0);
            encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.away[k].buffer, 0, u64::from(n) * 16);
            std::mem::swap(&mut self.away[k].names, &mut self.now);
            let marks = self.laps.taken(&self.stretches, &mut self.away[k].laps);
            if marks > 0 {
                encoder.resolve_query_set(&self.stretches, 0..marks, &self.resolved, LAPS);
                encoder.copy_buffer_to_buffer(&self.resolved, LAPS, &self.away[k].buffer, LAPS, u64::from(marks) * 8);
            }
        } else {
            self.into = None;
        }
        self.now.clear();
    }

    /// Nothing timed this frame, as nothing was drawn: no figure of an older one left.
    pub fn rests(&mut self) {
        self.last.clear();
        self.all.clear();
        self.made.clear();
    }

    /// Once it is sent: its answer asked for, and those that came since read.
    pub fn sent(&mut self) {
        if let Some(k) = self.into.take() {
            let r = &mut self.away[k];
            r.busy = true;
            let there = r.there.clone();
            r.buffer.slice(..).map_async(wgpu::MapMode::Read, move |ok| there.store(ok.is_ok(), Ordering::Release));
        }
        for r in &mut self.away {
            if !r.busy || !r.there.swap(false, Ordering::AcqRel) {
                continue;
            }
            if let Ok(data) = r.buffer.slice(..).get_mapped_range() {
                let mark = |k: usize| data.get(8 * k..8 * k + 8).and_then(|b| b.try_into().ok()).map_or(0, u64::from_le_bytes);
                let took = |from: usize, to: usize| mark(to).saturating_sub(mark(from)) as f64 * self.period / 1e6;
                self.last.clear();
                self.last.extend(r.names.iter().enumerate().map(|(i, name)| (*name, took(2 * i, 2 * i + 1))));
                self.all.clone_from(&self.last);
                let laps = LAPS as usize / 8;
                let each = r.laps.iter().filter(|l| l.1 > 0).map(|(name, k, many)| (*name, took(laps + *k as usize - 1, laps + *k as usize), *many));
                self.all.extend(each.clone().map(|(name, ms, _)| (name, ms)));
                self.made.clear();
                self.made.extend(each.filter(|m| m.2 > 0.0));
                self.read += 1;
            }
            r.buffer.unmap();
            r.busy = false;
        }
    }
}
