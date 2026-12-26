//! The icons as they are drawn.
use egui::{Pos2, epaint::Primitive};
use overview::pages::jobs;
use overview::view::Job;

#[test]
fn a_faint_icon_shows_no_shape_through_another() {
    // (The owner, 2026-12-26: "heavy job icon's transparency shows overlap of the two shapes".)
    let ctx = egui::Context::default();
    for job in [Job::Copy, Job::Timing, Job::Pictures, Job::Tests, Job::Build, Job::Merge, Job::Other] {
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            jobs::icon(ui.painter(), job, Pos2::new(100.0, 100.0), 20.0, true);
            jobs::weight(ui.painter(), Pos2::new(200.0, 100.0), 20.0, true);
        });
        let (mut solid, mut through) = (0, 0);
        for p in ctx.tessellate(out.shapes, 1.0) {
            let Primitive::Mesh(mesh) = p.primitive else { continue };
            // (The outermost points of an edge are clear, to smooth it.)
            for v in mesh.vertices {
                match v.color.a() {
                    0 => {}
                    255 => solid += 1,
                    _ => through += 1,
                }
            }
        }
        assert!(solid > 20 && through == 0, "{job:?}: {solid} solid points, {through} seen through");
    }
}
