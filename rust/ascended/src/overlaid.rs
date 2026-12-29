//! The game's overlays over the editor's view (docs/ascended-editor-plan/02-the-program.md §5.3): drawn by the game's own screens
//! (`desk::screened`) into a picture of their own, the view's size, cleared to nothing, laid by egui over the world's picture.
use desk::card::Card;
use desk::screened::Screened;

use crate::view::View;

impl View {
    /// The game's overlays, as its screens lay them over its frame, into their own picture.
    pub(crate) fn overlays(&mut self, card: &Card, encoder: &mut wgpu::CommandEncoder) {
        let size = self.scene.size();
        let over = self.over.get_or_insert_with(|| {
            card.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("the game's overlays"),
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: draw::pictures::COLOUR,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        });
        let into = over.create_view(&Default::default());
        let clear = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("the game's overlays cleared"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops: clear })],
            ..Default::default()
        }));
        let cubes: Vec<_> = self.scene.globe().map(|g| (0, g)).into_iter().chain(self.grounds.afar.cubes()).collect();
        let grounds = (self.grounds.afar.told(), cubes.as_slice());
        self.screened.input.pointer = self.pointer;
        let asked = self.screened.draw(card, encoder, &into, size, draw::pictures::COLOUR, Some(&self.flown), grounds);
        Screened::booked(Some(&mut self.flown), asked.book);
        self.screened.placed(Some(&mut self.flown), asked.places);
    }
}
