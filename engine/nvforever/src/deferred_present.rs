//! Test aid `NVF_TEST_DEFERRED_PRESENT=1` (Neon plan item 5's prototype): the window draws
//! into a [`DeferredSwapchain`] stand-in, and a thread of its own takes the window's image,
//! blits the stand-in into it and presents it. The render thread no longer waits for the
//! image in `prepare_windows`; the wait moves to the presenter, which overlaps the next
//! frame's recording.
//!
//! Measurement only: a resize makes the wait skip frames until the surface is
//! reconfigured, screenshots capture the stand-in, and the latency hooks (Reflex's present
//! markers) do not see these presents. Never set in a shipped run.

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

/// The presenter thread of the window that started it.
#[derive(Resource)]
struct Presenter {
    jobs: mpsc::SyncSender<Frame>,
    _thread: std::thread::JoinHandle<()>,
}

pub fn install(app: &mut App) {
    if std::env::var("NVF_TEST_DEFERRED_PRESENT").is_err() {
        return;
    }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    render
        .add_systems(Render, attach.in_set(RenderSystems::PrepareViews).before(prepare_windows))
        .add_systems(Render, hand_over.in_set(RenderSystems::Render).after(render_system));
    bevy::log::info!("deferred present: test aid on (the window's image is taken off the render thread)");
}

/// Starts the presenter on the first window and gives every window the deferred swapchain.
fn attach(
    mut commands: Commands,
    windows: Query<(Entity, &SurfaceData), Without<DeferredSwapchain>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    presenter: Option<Res<Presenter>>,
    mut started: Local<bool>,
) {
    if presenter.is_none() && !*started {
        let Some((_, surface)) = windows.iter().next() else { return };
        let (jobs, received) = mpsc::sync_channel(1);
        let shared = surface.shared();
        let device = device.wgpu_device().clone();
        let queue = (**queue).clone();
        match std::thread::Builder::new()
            .name("nvf-deferred-present".into())
            .spawn(move || run(&received, &shared, &device, &queue))
        {
            Ok(thread) => {
                commands.insert_resource(Presenter { jobs, _thread: thread });
                *started = true;
            }
            Err(e) => {
                bevy::log::warn!("deferred present: the presenter thread could not start ({e}); keeping Bevy's path");
                return;
            }
        }
    }
    for (entity, _) in &windows {
        commands.entity(entity).insert(DeferredSwapchain::default());
    }
}

/// After the frame is recorded and submitted: hand its stand-in to the presenter. A full
/// queue holds the render thread here, after its submit, until the presenter has taken the
/// frame before (never while it records).
fn hand_over(windows: Query<&DeferredSwapchain>, presenter: Option<Res<Presenter>>) {
    let Some(presenter) = presenter else { return };
    for deferred in &windows {
        if let Some((texture, _view)) = deferred.take_stand_in() {
            if presenter.jobs.send(Frame { texture: texture.clone() }).is_err() {
                break;
            }
        }
    }
}

fn run(received: &mpsc::Receiver<Frame>, surface: &SharedSurface, device: &wgpu::Device, queue: &wgpu::Queue) {
    let mut blit = crate::frame_gen::Blit::default();
    while let Ok(frame) = received.recv() {
        let guard = surface.lock();
        let (_, view_format) = guard.formats();
        let Some(image) = guard.acquire() else { continue };
        let target = image.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(view_format), ..default() });
        let source = frame.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(view_format), ..default() });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("deferred_present_blit") });
        blit.draw(device, &mut encoder, &source, &target, view_format, "deferred_present_blit");
        queue.submit([encoder.finish()]);
        guard.present(queue, image);
    }
}
