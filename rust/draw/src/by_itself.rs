//! What runs on the card by itself, with no scene: for what a test asks of a shader (`waves::asked`, `ran::asked`), never in a frame. Of the frame's own group it has the one sampler
//! those read by and the shaders' lists of numbers.
use crate::bound::{Program, made};

pub(crate) struct Alone<'a> {
    device: &'a wgpu::Device,
    first: wgpu::BindGroupLayout,
    nothing: wgpu::BindGroupLayout,
    pub shared: [wgpu::BindGroup; 3],
}
impl<'a> Alone<'a> {
    pub fn new(device: &'a wgpu::Device) -> Alone<'a> {
        let sampler = crate::data::sampler_of(device, "paint");
        let nothing = crate::groups::layout(device, "nothing", &[]);
        let none = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &nothing, entries: &[] });
        let tables = wgpu::util::DeviceExt::create_buffer_init(device, &wgpu::util::BufferInitDescriptor { label: Some("tables"), contents: made::TABLES, usage: wgpu::BufferUsages::UNIFORM });
        let shares: Vec<_> = made::SHARED[0].iter().filter(|b| ["paint", "tables"].contains(&b.name)).copied().collect();
        let first = crate::groups::layout(device, "the paint", &shares);
        let resource = |name: &str| if name == "paint" { wgpu::BindingResource::Sampler(&sampler) } else { tables.as_entire_binding() };
        let entries: Vec<_> = shares.iter().map(|b| wgpu::BindGroupEntry { binding: b.at, resource: resource(b.name) }).collect();
        let first_ = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &first, entries: &entries });
        Alone { device, first, nothing, shared: [first_, none.clone(), none] }
    }
    /// A program that runs, with what is bound to it by its names.
    pub fn runs<'b>(&self, name: &str, resource: impl Fn(&str) -> Option<wgpu::BindingResource<'b>>) -> Result<(wgpu::ComputePipeline, wgpu::BindGroup), String> {
        let of: &Program = made::PROGRAMS.iter().find(|p| p.name == name).ok_or(name)?;
        let fourth = crate::groups::layout(self.device, name, of.own);
        let module = self.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(of.run.ok_or("it does not run")?.into()) });
        let groups = [Some(&self.first), Some(&self.nothing), Some(&self.nothing), Some(&fourth)];
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &groups, immediate_size: 0 });
        let run = self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(name), layout: Some(&layout), module: &module, entry_point: Some(of.entry), compilation_options: Default::default(), cache: None });
        let entries = of.own.iter().map(|b| Ok(wgpu::BindGroupEntry { binding: b.at, resource: resource(b.name).ok_or(b.name)? })).collect::<Result<Vec<_>, &str>>()?;
        Ok((run, self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(name), layout: &fourth, entries: &entries })))
    }
    /// What a list holds, waited for.
    pub fn read<T: base::bytemuck::Pod>(&self, queue: &crate::writes::Queue, mut encoder: wgpu::CommandEncoder, list: &wgpu::Buffer, size: u64) -> Result<Vec<T>, String> {
        let back = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("read back"), size, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        encoder.copy_buffer_to_buffer(list, 0, &back, 0, size);
        queue.send(encoder.finish());
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let data = back.slice(..).get_mapped_range().map_err(|e| format!("{e:?}"))?;
        Ok(base::bytemuck::pod_collect_to_vec(&data))
    }
}
