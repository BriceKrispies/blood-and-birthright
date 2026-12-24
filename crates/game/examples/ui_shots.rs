//! Renders every interface screen offscreen to PNG, in both layouts, through the installed Vulkan driver
//! (lavapipe, an llvmpipe software renderer, on the test machine).
//!
//! Usage: `cargo run -p bb-game --example ui_shots -- <output directory>`
//!
//! Sizes: 844x390 dp at two device pixels per dp (phone landscape), 1180x820 dp (4:3 tablet), 1280x720 and
//! 1920x1080 (desktop). Software rendering shows layout and drawing, not hardware performance.
use bb_game::ui::{Screen, Ui, UiCommand, UiInput, Viewport, gpu::UiRenderer};
use bb_sim::World;
use bb_sim::ids::person::EDRIC;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// (name, width and height in dp, device pixels per dp).
const SIZES: [(&str, u32, u32, f32); 4] = [
    ("phone", 844, 390, 2.0),
    ("tablet", 1180, 820, 1.0),
    ("720p", 1280, 720, 1.0),
    ("1080p", 1920, 1080, 1.0),
];

/// Every screen, with the stack that reaches it.
fn screens() -> Vec<(&'static str, Vec<Screen>)> {
    vec![
        ("title", vec![Screen::Title]),
        ("controls", vec![Screen::Title, Screen::Controls]),
        ("settings", vec![Screen::Title, Screen::Settings]),
        ("hud", vec![Screen::Hud]),
        ("pause", vec![Screen::Hud, Screen::Pause]),
        ("dialogue", vec![Screen::Hud, Screen::Dialogue]),
        ("overview", vec![Screen::Hud, Screen::Overview]),
        ("dynasty", vec![Screen::Hud, Screen::Dynasty]),
        ("council", vec![Screen::Hud, Screen::Council]),
        ("estates", vec![Screen::Hud, Screen::Estates]),
        ("journal", vec![Screen::Hud, Screen::Journal]),
    ]
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "ui-shots".to_string());
    std::fs::create_dir_all(&out).expect("create output directory");
    pollster::block_on(run(&out));
}

async fn run(out: &str) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        })
        .await
        .expect("no Vulkan adapter; is the llvmpipe (lavapipe) driver installed?");
    eprintln!("adapter: {:?}", adapter.get_info().name);
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .expect("device");

    let world = World::new(1);
    for (sname, sz_w, sz_h, ppdp) in SIZES {
        let (w_px, h_px) = ((sz_w as f32 * ppdp) as u32, (sz_h as f32 * ppdp) as u32);
        for (name, stack) in screens() {
            let mut ui = Ui::new();
            // Build the stack as the game would reach it.
            ui.accepted(&UiCommand::Start(bb_game::ui::StartKind::NewGame));
            if stack[0] == Screen::Title {
                ui.accepted(&UiCommand::ToTitle);
            }
            for s in &stack {
                if *s == Screen::Hud && stack[0] == Screen::Hud {
                    continue;
                }
                ui.open(*s);
            }
            let vp = Viewport::new(w_px, h_px, ppdp);
            let input = UiInput::default();
            // Two frames: the first records hit regions, the second draws with them in place.
            let _ = ui.frame(&input, &world, vp);
            let out_frame = ui.frame(&input, &world, vp);

            let pixels = render(&device, &queue, &mut ui, &out_frame.draw, w_px, h_px);
            let file = format!("{out}/{name}-{sname}-{}x{}.png", sz_w, sz_h);
            image::RgbaImage::from_raw(w_px, h_px, pixels)
                .expect("image size")
                .save(&file)
                .expect("write png");
            eprintln!("wrote {file}");
        }
    }
    let _ = EDRIC;
}

fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ui: &mut Ui,
    list: &bb_game::ui::draw::DrawList,
    w: u32,
    h: u32,
) -> Vec<u8> {
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shot"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut renderer = UiRenderer::new(device, FORMAT, 1024);
    renderer.prepare(device, queue, list, ui.atlas_mut(), (w, h));
    // Tone-mapped background: the shot is the interface alone over a dark field.
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("shot") });
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.04,
                        g: 0.06,
                        b: 0.09,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        renderer.draw(&mut pass, list, (w, h));
    }
    let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    enc.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(enc.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    rx.recv().expect("map").expect("map ok");
    let data = slice.get_mapped_range().expect("mapped range");
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        let start = y * row as usize;
        out.extend_from_slice(&data[start..start + (w * 4) as usize]);
    }
    drop(data);
    buf.unmap();
    out
}
