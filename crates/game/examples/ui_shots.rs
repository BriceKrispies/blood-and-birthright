//! Renders every interface screen offscreen to PNG, in both layouts, through the installed Vulkan driver
//! (lavapipe, an llvmpipe software renderer, on the test machine).
//!
//! Usage: `cargo run -p bb-game --example ui_shots -- <output directory> [name,name]`
//!
//! Sizes: 844x390 dp at two device pixels per dp (phone landscape), 1180x820 dp (4:3 tablet), 1280x720 and
//! 1920x1080 (desktop). Software rendering shows layout and drawing, not hardware performance.
use bb_game::ui::{Device, Screen, Ui, UiCommand, UiInput, Viewport, gpu::UiRenderer};
use bb_sim::World;
use bb_sim::action::Action;
use bb_sim::ids::{
    item,
    person::{BERAN, EDRIC, YSABEL},
};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// (name, width and height in dp, device pixels per dp).
const SIZES: [(&str, u32, u32, f32); 4] = [
    ("phone", 844, 390, 2.0),
    ("tablet", 1180, 820, 1.0),
    ("720p", 1280, 720, 1.0),
    ("1080p", 1920, 1080, 1.0),
];

/// How far the letter has got when a shot is taken.
#[derive(Clone, Copy, PartialEq)]
enum Letter {
    Offered,
    Held,
    Read,
}

/// Every screen, with the stack that reaches it. Phone shots use touch prompts, the others a keyboard.
/// Street shots lie over a pale field, the worst case for legibility.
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
        ("hud-far", vec![Screen::Hud]),
        ("journal-unread", vec![Screen::Hud, Screen::Journal]),
        ("journal-read", vec![Screen::Hud, Screen::Journal]),
        ("overview-read", vec![Screen::Hud, Screen::Overview]),
        ("council-beran", vec![Screen::Hud, Screen::Council]),
    ]
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "ui-shots".to_string());
    let only = std::env::args().nth(2).unwrap_or_default();
    std::fs::create_dir_all(&out).expect("create output directory");
    pollster::block_on(run(&out, &only));
}

async fn run(out: &str, only: &str) {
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

    for (sname, sz_w, sz_h, ppdp) in SIZES {
        let (w_px, h_px) = ((sz_w as f32 * ppdp) as u32, (sz_h as f32 * ppdp) as u32);
        for (name, stack) in screens() {
            for scale in [1.0f32, 1.3] {
                let suffix = if scale > 1.0 { "-text130" } else { "" };
                let full_name = format!("{name}-{sname}{suffix}");
                let wanted = only.is_empty() && (scale == 1.0 || sname == "phone")
                    || only.split(',').any(|f| !f.is_empty() && full_name == f);
                if !wanted {
                    continue;
                }
                let letter = match name {
                    "journal-read" | "overview-read" => Letter::Read,
                    "journal-unread" | "journal" | "dynasty" => Letter::Held,
                    _ => Letter::Offered,
                };
                let world = story(letter);
                let mut ui = Ui::new();
                if let Ok(faces) = std::fs::read("assets/portraits.png") {
                    ui.set_likenesses(&faces).expect("the sheet of faces");
                }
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
                if name == "council-beran" {
                    ui.sel.person = Some(BERAN);
                }
                ui.reach = (name != "hud-far").then_some(YSABEL);
                let vp = Viewport::new(w_px, h_px, ppdp);
                let input = UiInput {
                    device: if sname == "phone" {
                        Device::Touch
                    } else {
                        Device::Keyboard
                    },
                    text_scale: scale,
                    ..UiInput::default()
                };
                // Two frames: the first records hit regions, the second draws with them in place.
                let _ = ui.frame(&input, &world, vp);
                let out_frame = ui.frame(&input, &world, vp);
                let pale = matches!(stack.last(), Some(Screen::Hud | Screen::Dialogue));
                let pixels = render(&device, &queue, &mut ui, &out_frame.draw, w_px, h_px, pale);
                let file = format!("{out}/{full_name}-{sz_w}x{sz_h}.png");
                image::RgbaImage::from_raw(w_px, h_px, pixels)
                    .expect("image size")
                    .save(&file)
                    .expect("write png");
                eprintln!("wrote {file}");
            }
        }
    }
}

fn story(letter: Letter) -> World {
    let mut world = World::new(1);
    if letter != Letter::Offered {
        let take = Action::TakeOfferedItem {
            item: item::YSABEL_LETTER,
            from: YSABEL,
        };
        world
            .apply(EDRIC, take)
            .expect("the letter is offered at the start");
    }
    if letter == Letter::Read {
        let read = Action::ReadItem {
            item: item::YSABEL_LETTER,
        };
        world.apply(EDRIC, read).expect("the letter is held");
    }
    world
}

fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    ui: &mut Ui,
    list: &bb_game::ui::draw::DrawList,
    w: u32,
    h: u32,
    pale: bool,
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
                    load: wgpu::LoadOp::Clear(if pale {
                        wgpu::Color {
                            r: 0.72,
                            g: 0.70,
                            b: 0.66,
                            a: 1.0,
                        }
                    } else {
                        wgpu::Color {
                            r: 0.04,
                            g: 0.06,
                            b: 0.09,
                            a: 1.0,
                        }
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
