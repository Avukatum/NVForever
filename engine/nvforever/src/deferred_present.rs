//! Test aid `NVF_TEST_DEFERRED_PRESENT=1` (Neon plan item 5): the window draws into a
//! [`DeferredSwapchain`] stand-in, and a thread of its own takes the window's image, blits
//! the stand-in into it and presents it. The render thread no longer waits for the image in
//! `prepare_windows`; the wait moves to the presenter, which overlaps the next frame's
//! recording. The image is not touched: the blit is a nearest-sampled 1:1 copy of the same
//! size and format (`frame_gen::Blit`), so the window shows the pixels the render target
//! holds.
//!
//! One window, one frame in flight. Off while latency reduction (Reflex/anti-lag) is on:
//! its markers describe the render thread's own present, which this path does not make.
//! Screenshots still read the render target, so they capture the frame itself.

use bevy::prelude::*;
use bevy::render::render_resource::Texture;
use bevy::render::renderer::{render_system, RenderDevice, RenderQueue};
use bevy::render::view::{prepare_windows, DeferredSwapchain, SharedSurface, SurfaceData};
use bevy::render::{Render, RenderApp, RenderSystems};
use std::sync::mpsc;

/// One drawn frame's stand-in, handed to the presenter thread.
struct Frame {
    texture: Texture,
}

/// The presenter thread of the window it was started for.
#[derive(Resource)]
struct Presenter {
    window: Entity,
    jobs: Option<mpsc::SyncSender<Frame>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Presenter {
    /// Close the channel and wait for the thread: it presents what it holds, then ends.
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn install(app: &mut App) {
    if std::env::var("NVF_TEST_DEFERRED_PRESENT").as_deref() != Ok("1") {
        return;
    }
    if app
        .world()
        .get_resource::<crate::anti_lag::LatencyReduction>()
        .is_some_and(|latency| latency.active())
    {
        bevy::log::warn!(
            "deferred present: left off; latency reduction marks the render thread's own presents, which this path replaces"
        );
        return;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .add_systems(Render, attach.in_set(RenderSystems::PrepareViews).before(prepare_windows))
        .add_systems(Render, hand_over.in_set(RenderSystems::Render).after(render_system));
    bevy::log::info!("deferred present: test aid on (the window's image is taken off the render thread)");
}

/// Starts the presenter on the first window and gives that window the deferred swapchain.
fn attach(
    mut commands: Commands,
    windows: Query<(Entity, &SurfaceData), Without<DeferredSwapchain>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    presenter: Option<Res<Presenter>>,
    mut started: Local<bool>,
) {
    if presenter.is_none() && !*started {
        let Some((entity, surface)) = windows.iter().next() else { return };
        // A rendezvous: the render thread waits only until the presenter has taken the frame
        // (before it acquires), so at most one frame is in flight beyond the one drawn.
        let (jobs, received) = mpsc::sync_channel(0);
        let shared = surface.shared();
        let device = device.wgpu_device().clone();
        let queue = (**queue).clone();
        match std::thread::Builder::new()
            .name("nvf-deferred-present".into())
            .spawn(move || run(&received, &shared, &device, &queue))
        {
            Ok(thread) => {
                commands.insert_resource(Presenter { window: entity, jobs: Some(jobs), thread: Some(thread) });
                *started = true;
            }
            Err(e) => {
                bevy::log::warn!("deferred present: the presenter thread could not start ({e}); keeping Bevy's path");
                return;
            }
        }
    }
    let Some(presenter) = presenter else { return };
    for (entity, _) in &windows {
        if entity == presenter.window {
            commands.entity(entity).insert(DeferredSwapchain::default());
        }
    }
}

/// After the frame is recorded and submitted: hand its stand-in to the presenter.
fn hand_over(mut commands: Commands, windows: Query<(Entity, &DeferredSwapchain)>, presenter: Option<Res<Presenter>>) {
    let Some(presenter) = presenter else { return };
    let Some(jobs) = &presenter.jobs else { return };
    for (entity, deferred) in &windows {
        let Some((texture, _view)) = deferred.take_stand_in() else { continue };
        if jobs.send(Frame { texture: texture.clone() }).is_err() {
            // The presenter ended: give the window back to Bevy's path rather than leave it
            // drawing into a stand-in nobody presents.
            commands.entity(entity).remove::<DeferredSwapchain>();
        }
    }
}

fn run(received: &mpsc::Receiver<Frame>, surface: &SharedSurface, device: &wgpu::Device, queue: &wgpu::Queue) {
    let mut blit = crate::frame_gen::Blit::default();
    while let Ok(frame) = received.recv() {
        let guard = surface.lock();
        let (format, view_format) = guard.formats();
        let Some(image) = guard.acquire() else { continue };
        // A frame from before a resize or a format change is not shown (the window keeps its
        // last image); the next frame, prepared for the new surface, is.
        if frame.texture.format() != format || frame.texture.size() != image.texture.size() {
            continue;
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("deferred_present_copy") });
        if image.texture.usage().contains(wgpu::TextureUsages::COPY_DST) {
            // Bit for bit: same format and size, no sampling, no colour conversion, alpha kept.
            encoder.copy_texture_to_texture(frame.texture.as_image_copy(), image.texture.as_image_copy(), frame.texture.size());
        } else {
            // A surface that does not offer COPY_DST: the nearest 1:1 blit (same format).
            let target = image.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(view_format), ..default() });
            let source = frame.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(view_format), ..default() });
            blit.draw(device, &mut encoder, &source, &target, view_format, "deferred_present_blit");
        }
        queue.submit([encoder.finish()]);
        guard.present(queue, image);
    }
}
