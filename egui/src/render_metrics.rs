//! Run with TUNER_RENDER_METRICS=1 cargo test --release -p guitar-tuner-egui render_metrics -- --nocapture
use crate::{state::TunerViewState, visualization::VisualizationHistory};
use eframe::{egui_wgpu, wgpu};
use std::time::Instant;

#[test]
fn render_metrics() {
    let measure = std::env::var("TUNER_RENDER_METRICS").as_deref() == Ok("1");
    let gpu = measure.then(|| {
        let adapter = pollster::block_on(
            wgpu::Instance::default().request_adapter(&wgpu::RequestAdapterOptions::default()),
        )?;
        println!("render adapter: {:?}", adapter.get_info());
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default(), None)).unwrap();
        let renderer = egui_wgpu::Renderer::new(&device, wgpu::TextureFormat::Bgra8Unorm, None, 1);
        Some((device, queue, renderer))
    });
    let mut gpu = gpu.flatten();
    let ctx = egui::Context::default();
    let mut history = VisualizationHistory::default();
    history.show_spectrogram = true;
    let mut state = TunerViewState::prepare(
        pitch_core::DetectionFrame {
            spectrum: (0..512).map(|i| (i as f32 * 0.13).sin().abs()).collect(),
            freq: Some(110.0),
            ..Default::default()
        },
        &[0.25; 8192],
        48000.0,
    );
    let mut times = [Vec::new(), Vec::new(), Vec::new()];
    for frame in 1..=if measure { 180 } else { 3 } {
        state.frame_id = frame;
        let start = Instant::now();
        history.capture(&state, true);
        let output = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                history.draw_primary(ui, &state);
                history.draw_spectrum(ui, &state, state.sample_rate);
                history.draw_spectrogram(ui);
            });
        });
        let paint = start.elapsed();
        let start = Instant::now();
        let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
        let tessellate = start.elapsed();
        assert!(!meshes.is_empty());
        assert!(!output.textures_delta.set.is_empty());
        let start = Instant::now();
        if let Some((device, queue, renderer)) = &mut gpu {
            for (id, delta) in &output.textures_delta.set {
                renderer.update_texture(device, queue, *id, delta);
            }
            queue.submit([]);
            device.poll(wgpu::Maintain::Wait);
            for id in output.textures_delta.free {
                renderer.free_texture(&id);
            }
        }
        if frame > 20 {
            times[0].push(paint.as_nanos());
            times[1].push(tessellate.as_nanos());
            if gpu.is_some() {
                times[2].push(start.elapsed().as_nanos());
            }
        }
    }
    if measure {
        for (label, mut values) in ["paint", "tessellate", "texture_submit_wait"]
            .into_iter()
            .zip(times)
        {
            values.sort_unstable();
            if values.is_empty() {
                println!("{label}: unavailable (no adapter)");
            } else {
                println!(
                    "{label} ns p50={} p95={}",
                    values[values.len() / 2],
                    values[values.len() * 95 / 100]
                );
            }
        }
    }
}
