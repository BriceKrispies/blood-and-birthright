//! The bridge as the game draws it, with the interface over it: the table, those round it and each ending, seen
//! by the same camera the game uses. For the developer's eyes.
//! Usage: `cargo run -p bb-game --example bridge_shots -- <out> [720p|phone|small]`
mod offscreen;
use bb_game::app::Campaign;
use bb_game::asset::Model;
use bb_game::cast::{self, Cast, Mark};
use bb_game::dressing;
use bb_game::render::{Camera, Instance, Light};
use bb_game::scene::{Scene, Season};
use bb_game::staging;
use bb_game::store::{Memory, Store};
use bb_game::street::Walker;
use bb_game::ui::screens::bridge::{Stage, Told};
use bb_game::ui::screens::people;
use bb_game::ui::{Device, Screen, Ui, UiInput, Viewport, gpu::UiRenderer};
use bb_sim::ids::person::*;
use bb_sim::world::dialogue::Topic;
use bb_sim::world::succession::{CharterOption, Milestone};
use bb_sim::{Action, Spot, World};
use glam::Mat4;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Hugh, with the claim not yet heard: every matter on the way answered with its last choice.
fn heir(seed: u64) -> World {
    let mut w = World::new(seed);
    for m in Milestone::ALL {
        if w.now < m.time() {
            act(&mut w, Action::AdvanceTo { to: m });
        }
        let open: Vec<_> = w
            .decisions
            .iter()
            .filter(|(_, d)| d.answer.is_none() && w.player == EDRIC)
            .map(|(&id, d)| (id, d.at, d.choices.len() as u8))
            .collect();
        for (id, at, choices) in open {
            if w.player_spot != at {
                act(&mut w, Action::Travel { to: at });
            }
            let option = choices - 1;
            act(&mut w, Action::Decide { id, option });
        }
    }
    w
}

fn act(w: &mut World, action: Action) {
    let who = w.player;
    w.apply(who, action.clone())
        .unwrap_or_else(|e| panic!("{action:?}: {e}"));
}

struct Set<'a> {
    out: &'a str,
    size: (u32, u32, f32),
    name: &'a str,
}

/// One picture: the place as the game would set it out for this moment, and the interface over it.
fn picture(set: &Set<'_>, game: &mut Campaign, ui: &mut Ui, label: &str) {
    let read = |f: &str| std::fs::read(format!("assets/{f}")).unwrap_or_else(|e| panic!("{f}: {e}"));
    let (w, h, density) = set.size;
    let size = ((w as f32 * density) as u32, (h as f32 * density) as u32);
    let aspect = w as f32 / h as f32;
    let spot = game.world.player_spot;
    let file = bb_game::scene::file(spot);
    let scene = Scene::parse(&read(file), Season::of(&game.world)).expect("a scene");
    let layout = scene.layout;
    let mut r = offscreen::renderer(size);
    for (file, instances) in scene.models {
        let id = r.add_model(&Model::parse(&read(&file)).expect("a model"));
        r.add_batch(id, instances, false);
    }
    if spot == Spot::Tollhouse {
        let at_table = matches!(ui.stage(&game.world), Stage::Table | Stage::AtTable(_));
        for piece in dressing::shown(&game.world, at_table) {
            let id = r.add_model(&dressing::model(*piece));
            r.add_batch(id, vec![Instance::at(Mat4::IDENTITY)], false);
        }
    }
    let mut people_drawn = Cast::default();
    for f in cast::FILES {
        people_drawn.add(&mut r, f, Model::parse(&read(f)).expect("a body"));
    }
    let stage = ui.stage(&game.world);
    let speaking = match stage {
        Stage::Speaker(who) | Stage::AtTable(who) => Some(who),
        _ => None,
    };
    let marks: Vec<Mark> = people::standing(&game.world, &layout)
        .into_iter()
        .map(|s| Mark {
            who: s.who,
            at: s.at,
            yaw: s.yaw,
            seated: s.seated,
            speaking: speaking == Some(s.who),
            voting: false,
        })
        .collect();
    let post = layout.arrival(None, spot).expect("a way in");
    game.walker = Walker::arriving(post.at, post.yaw);
    if let Some(who) = speaking
        && let Some((at, yaw)) = people::beside(&game.world, &layout, who)
    {
        game.walker = Walker::arriving(at, yaw);
    }
    match stage {
        Stage::Table => game.walker = Walker::arriving(dressing::HOUSE.0, dressing::HOUSE.1),
        Stage::Bridge(end) => {
            let house = dressing::view(end).house;
            game.walker = Walker::arriving(house.0, house.1);
        }
        _ => {}
    }
    let camera: Camera = match stage {
        Stage::Table => {
            let house = Mark {
                who: game.world.player,
                at: game.walker.at,
                yaw: game.walker.yaw,
                seated: false,
                speaking: false,
                voting: false,
            };
            staging::shot(&marks, house, None, dressing::TABLE, aspect)
        }
        Stage::Bridge(end) => dressing::camera(end, aspect),
        Stage::AtTable(who) => {
            let m = marks.iter().find(|m| m.who == who).expect("at the table");
            dressing::across(m.at, m.yaw, aspect)
        }
        _ => marks
            .iter()
            .find(|m| m.speaking)
            .and_then(|m| staging::talk(*m, aspect, |at, dir, far| scene.place.clear(at, dir, far)))
            .unwrap_or_else(|| game.walker.camera()),
    };
    people_drawn.draw(&mut r, &game.world, &game.walker, &marks, 0.0);
    for f in std::mem::take(&mut people_drawn.wanted) {
        people_drawn.add(&mut r, &f, Model::parse(&read(&f)).expect("a body"));
    }
    for t in [0.0, 1.0] {
        people_drawn.draw(&mut r, &game.world, &game.walker, &marks, t);
    }
    let path = format!("{}/{label}-{}.png", set.out, set.name);
    let month = game.world.now.date().month;
    let light = Light::outdoors(Season::of(&game.world), month);
    offscreen::save_lit(&mut r, size, &camera, &light, 1.0, &path);
    let behind = image::open(&path).expect("the picture").to_rgba8();

    let mut vp = Viewport::new(size.0, size.1, density);
    if set.name != "720p" {
        (vp.safe.left, vp.safe.right, vp.safe.bottom) = (47.0, 47.0, 21.0);
    }
    let input = UiInput {
        text_scale: 1.0,
        device: if set.name == "720p" {
            Device::Keyboard
        } else {
            Device::Touch
        },
        dt: 1.0 / 30.0,
        ..UiInput::default()
    };
    let mut interface = UiRenderer::new(&r.device, FORMAT, 2048);
    let _ = ui.frame(&input, &game.world, vp);
    let list = ui.frame(&input, &game.world, vp).draw;
    let pixels = render(
        &r.device,
        &r.queue,
        (&mut interface, ui.atlas_mut()),
        &list,
        Some(behind),
        size,
    );
    image::RgbaImage::from_raw(size.0, size.1, pixels)
        .expect("image size")
        .save(&path)
        .expect("write png");
    println!("wrote {path}");
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "bridge-shots".into());
    let only = std::env::args().nth(2);
    std::fs::create_dir_all(&out).expect("an output folder");
    let faces = std::fs::read("assets/portraits.png").ok();
    for (name, size) in [
        ("720p", (1280, 720, 1.0)),
        ("phone", (844, 390, 2.0)),
        ("small", (740, 360, 2.0)),
    ] {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        let set = Set {
            out: &out,
            size,
            name,
        };
        let mut game = Campaign::new(Store::new(Box::new(Memory::default())));
        let fresh = |screen: Screen, told: Option<Told>, step: usize| {
            let mut ui = Ui::new();
            ui.enter_game();
            if let Some(f) = &faces {
                ui.set_likenesses(f).expect("the sheet of faces");
            }
            ui.lay_out(screen, told, step);
            ui
        };
        game.world = heir(1);
        picture(&set, &mut game, &mut fresh(Screen::Heir, None, 0), "1-news");
        let w = &mut game.world;
        act(w, Action::Travel { to: Spot::Tollhouse });
        picture(&set, &mut game, &mut fresh(Screen::Hud, None, 0), "2-card");
        act(
            &mut game.world,
            Action::Talk {
                with: PIERS,
                topic: Topic::Charter,
            },
        );
        let claim = &mut fresh(Screen::Dialogue, Some(Told::Claim), 0);
        picture(&set, &mut game, claim, "3-claim");
        let first = &mut fresh(Screen::Dialogue, Some(Told::Table), 1);
        picture(&set, &mut game, first, "4-table");
        let terms = game.world.at_the_table().len();
        let seal = &mut fresh(Screen::Dialogue, Some(Told::Table), terms);
        picture(&set, &mut game, seal, "5-terms");
        let table = game.world.clone();
        for (n, option) in [
            CharterOption::RenewToHolt,
            CharterOption::ReturnToCrown,
            CharterOption::BuyOut,
            CharterOption::SharedLease,
            CharterOption::FreeBridge,
        ]
        .into_iter()
        .enumerate()
        {
            // The pictures need only the way it ends, so the terms are not earned here.
            game.world = table.clone();
            act(
                &mut game.world,
                Action::SettleCharter {
                    option: CharterOption::RenewToHolt,
                },
            );
            game.world.ending = Some(match option {
                CharterOption::RenewToHolt => bb_sim::world::succession::Ending::HoltCharter,
                CharterOption::ReturnToCrown => bb_sim::world::succession::Ending::LedgerKept,
                CharterOption::BuyOut => bb_sim::world::succession::Ending::BridgeBought,
                CharterOption::SharedLease => bb_sim::world::succession::Ending::SharedBridge,
                CharterOption::FreeBridge => bb_sim::world::succession::Ending::FreeBridge,
            });
            let words = game.world.last_words().len();
            if n == 0 {
                let said = &mut fresh(Screen::Ending, None, 0);
                picture(&set, &mut game, said, "6-words");
            }
            let view = &mut fresh(Screen::Ending, None, words);
            picture(&set, &mut game, view, &format!("7-end{n}"));
        }
        game.world.ending = Some(bb_sim::world::succession::Ending::LongOpposition);
        let words = game.world.last_words().len();
        let view = &mut fresh(Screen::Ending, None, words);
        picture(&set, &mut game, view, "7-end5");
    }
}

fn render(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    (renderer, atlas): (&mut UiRenderer, &mut bb_game::ui::Atlas),
    list: &bb_game::ui::draw::DrawList,
    behind: Option<image::RgbaImage>,
    (w, h): (u32, u32),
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    renderer.prepare(device, queue, list, atlas, (w, h));
    let drawn = behind.is_some();
    if let Some(picture) = behind {
        queue.write_texture(
            target.as_image_copy(),
            &picture,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("shot") });
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: if drawn {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.04,
                            g: 0.06,
                            b: 0.09,
                            a: 1.0,
                        })
                    },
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
