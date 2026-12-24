//! Pictures of the council's voices and of the scenes at the tollhouse, the chapel and the stores, each with
//! the place behind it and the camera the game would use. For the developer's eyes.
//! Usage: `cargo run -p bb-game --example voices_shots -- <out> [720p|phone|small|wide]`
mod offscreen;
use bb_game::app::Campaign;
use bb_game::asset::Model;
use bb_game::cast::{self, Cast, Mark};
use bb_game::render::{Camera, Light};
use bb_game::scene::{Scene, Season};
use bb_game::staging;
use bb_game::store::{Memory, Store};
use bb_game::street::Walker;
use bb_game::ui::input::{Phase, PointerEvent};
use bb_game::ui::plan::Plan;
use bb_game::ui::screens::bridge::Stage;
use bb_game::ui::screens::people;
use bb_game::ui::{Device, Screen, Ui, UiInput, Viewport, gpu::UiRenderer, id};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::{Answer, CouncilMove, Theme};
use bb_sim::world::electors::Office;
use bb_sim::world::promises::Term;
use bb_sim::{Action, Money, Spot};
use glam::Vec3;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

struct Set {
    out: String,
    size: (u32, u32, f32),
    name: &'static str,
    game: Campaign,
    ui: Ui,
    faces: Option<Vec<u8>>,
}

fn read(f: &str) -> Vec<u8> {
    std::fs::read(format!("assets/{f}")).unwrap_or_else(|e| panic!("{f}: {e}"))
}

impl Set {
    fn new_game(&mut self) {
        self.game = Campaign::new(Store::new(Box::new(Memory::default())));
        self.ui = Ui::new();
        self.ui.enter_game();
        if let Some(f) = &self.faces {
            self.ui.set_likenesses(f).expect("the sheet of faces");
        }
        self.place();
    }

    /// Sets the game out for wherever the player now stands.
    fn place(&mut self) {
        let spot = self.game.world.player_spot;
        let file = bb_game::scene::file(spot);
        let scene = Scene::parse(&read(file), Season::of(&self.game.world)).expect("a scene");
        self.game.plan = Plan::new(Some(&scene.place), &scene.layout);
        (self.game.layout, self.game.props) = (scene.layout, scene.props);
        let post = self.game.layout.arrival(None, spot).expect("a way in");
        self.game.walker = Walker::arriving(post.at, post.yaw);
    }

    fn skip(&mut self, action: Action) {
        let me = self.game.world.player;
        self.game
            .world
            .apply(me, action.clone())
            .unwrap_or_else(|e| panic!("{action:?}: {e}"));
    }

    fn to(&mut self, spot: Spot) {
        if self.game.world.player_spot != spot {
            self.skip(Action::Travel { to: spot });
        }
        self.place();
    }

    fn viewport(&self) -> Viewport {
        let (w, h, density) = self.size;
        let mut vp = Viewport::new((w as f32 * density) as u32, (h as f32 * density) as u32, density);
        if self.name == "phone" || self.name == "small" {
            (vp.safe.left, vp.safe.right, vp.safe.bottom) = (47.0, 47.0, 21.0);
        }
        vp
    }

    fn frame(&mut self, pointers: Vec<PointerEvent>) -> bb_game::ui::draw::DrawList {
        self.game.tell(&mut self.ui);
        let vp = self.viewport();
        self.game.point(&mut self.ui, vp);
        let input = UiInput {
            text_scale: 1.0,
            device: if self.name == "720p" || self.name == "wide" {
                Device::Keyboard
            } else {
                Device::Touch
            },
            pointers,
            dt: 1.0 / 30.0,
            ..UiInput::default()
        };
        let out = self.ui.frame(&input, &self.game.world, vp);
        for command in out.commands {
            self.game.obey(&mut self.ui, command);
        }
        out.draw
    }

    fn settle(&mut self) {
        for _ in 0..90 {
            self.frame(Vec::new());
        }
    }

    fn press(&mut self, key: &str) {
        for _ in 0..8 {
            self.frame(Vec::new());
            self.frame(Vec::new());
            let want = id(key);
            let found = |ui: &Ui, k| ui.hits().iter().find(|h| h.id == k).map(|h| h.rect.center());
            let touch = |pos, phase| PointerEvent { id: 1, phase, pos };
            if let Some(at) = found(&self.ui, want) {
                self.frame(vec![touch(at, Phase::Down), touch(at, Phase::Up)]);
                self.frame(Vec::new());
                return;
            }
            let Some(at) = found(&self.ui, id("more")) else {
                break;
            };
            self.frame(vec![touch(at, Phase::Down), touch(at, Phase::Up)]);
        }
        let w = &self.game.world;
        panic!(
            "no control '{key}' on {:?} at {:?} {:?}, Beran at {:?}",
            self.ui.top(),
            w.player_spot,
            w.now.date(),
            w.locate(BERAN)
        );
    }

    fn act(&mut self, action: Action) {
        self.press(&format!("act-{action:?}"));
        if self.ui.top() == Screen::Confirm {
            self.press("confirm-yes");
        }
    }

    fn step(&mut self, step: CouncilMove) {
        self.act(Action::Council { step });
    }

    /// One picture of the place as the game would show it now, with the interface over it.
    fn shot(&mut self, label: &str) {
        self.settle();
        let (w, h, density) = self.size;
        let size = ((w as f32 * density) as u32, (h as f32 * density) as u32);
        let aspect = w as f32 / h as f32;
        let spot = self.game.world.player_spot;
        let scene =
            Scene::parse(&read(bb_game::scene::file(spot)), Season::of(&self.game.world)).expect("a scene");
        let layout = scene.layout;
        let mut r = offscreen::renderer(size);
        for (file, instances) in scene.models {
            let id = r.add_model(&Model::parse(&read(&file)).expect("a model"));
            r.add_batch(id, instances, false);
        }
        let mut drawn = Cast::default();
        for f in cast::FILES {
            drawn.add(&mut r, f, Model::parse(&read(f)).expect("a body"));
        }
        let sitting = self.ui.top() == Screen::Sitting;
        let (speaking, voting) = if sitting {
            staging::floor(&self.game.world).unzip()
        } else {
            match self.ui.stage(&self.game.world) {
                Stage::Speaker(who) => (Some(who), None),
                _ => (None, None),
            }
        };
        if sitting && let Some(p) = layout.seats.get(7) {
            self.game.walker = Walker::arriving(p.at, p.yaw);
        } else if let Some((at, yaw)) =
            speaking.and_then(|who| people::beside(&self.game.world, &layout, who))
        {
            self.game.walker = Walker::arriving(at, yaw);
        }
        let mut marks: Vec<Mark> = people::standing(&self.game.world, &layout)
            .into_iter()
            .map(|s| Mark {
                who: s.who,
                at: s.at,
                yaw: s.yaw,
                seated: s.seated,
                speaking: speaking == Some(s.who),
                voting: speaking == Some(s.who) && voting == Some(true),
            })
            .collect();
        let camera: Camera = if sitting {
            let walker = &self.game.walker;
            let house = Mark {
                who: self.game.world.player,
                at: walker.at,
                yaw: walker.yaw,
                seated: false,
                speaking: false,
                voting: false,
            };
            let chairs = &layout.seats[..layout.seats.len().min(7)];
            let table = chairs.iter().map(|p| p.at).sum::<Vec3>() / chairs.len().max(1) as f32;
            staging::shot(&marks, house, speaking, table, aspect)
        } else {
            let talk = marks
                .iter()
                .find(|m| m.speaking)
                .and_then(|m| staging::talk(*m, aspect, |at, dir, far| scene.place.clear(at, dir, far)));
            if let Some(c) = &talk {
                staging::make_room(&mut marks, c);
            }
            talk.unwrap_or_else(|| self.game.walker.camera())
        };
        drawn.draw(&mut r, &self.game.world, &self.game.walker, &marks, 0.0);
        for f in std::mem::take(&mut drawn.wanted) {
            drawn.add(&mut r, &f, Model::parse(&read(&f)).expect("a body"));
        }
        for t in [0.0, 1.0] {
            drawn.draw(&mut r, &self.game.world, &self.game.walker, &marks, t);
        }
        let path = format!("{}/{label}-{}.png", self.out, self.name);
        let light = if sitting || spot == Spot::CouncilChamber {
            Light::indoors()
        } else {
            Light::outdoors(Season::of(&self.game.world), self.game.world.now.date().month)
        };
        offscreen::save_lit(&mut r, size, &camera, &light, 1.0, &path);
        let behind = image::open(&path).expect("the picture").to_rgba8();
        let mut interface = UiRenderer::new(&r.device, FORMAT, 2048);
        self.frame(Vec::new());
        let list = self.frame(Vec::new());
        let pixels = render(
            &r.device,
            &r.queue,
            (&mut interface, self.ui.atlas_mut()),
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

    /// Goes to them, tomorrow morning if they cannot be found now.
    fn find(&mut self, who: bb_sim::PersonId) {
        for _ in 0..3 {
            let at = self.game.world.locate(who);
            self.to(at);
            if self.game.world.locate(who) == self.game.world.player_spot {
                return;
            }
            let next = self.game.world.now.plus_minutes(24 * 60).date();
            self.skip(Action::WaitUntil {
                at: bb_sim::Time::at(1462, next.month, next.day, 10, 0),
            });
        }
    }

    fn talk_matters(&mut self, who: bb_sim::PersonId) {
        self.find(who);
        self.press("hud-errands");
        self.press("errand-people");
        self.press(&format!("person-{}", who.0));
        self.press("tab-matters");
    }

    fn promise(&mut self, to: bb_sim::PersonId, term: Term) {
        self.talk_matters(to);
        self.act(Action::Promise { to, term });
    }

    fn run(&mut self) {
        self.new_game();
        let letter = item::YSABEL_LETTER;
        self.skip(Action::TakeOfferedItem {
            item: letter,
            from: YSABEL,
        });
        self.skip(Action::ReadItem { item: letter });
        self.to(Spot::FerryLanding);
        self.skip(Action::Obtain {
            item: item::FERRY_BOOK,
        });
        self.skip(Action::Inspect {
            item: item::FERRY_BOOK,
        });
        self.to(Spot::Guildhall);
        self.promise(BERAN, Term::RestoreTolls);
        self.press("leave");
        self.talk_matters(SIR_HUGH);
        self.act(Action::Appoint {
            to: SIR_HUGH,
            office: Office::GuildMaster,
        });
        self.shot("01-hugh-answers");
        self.press("leave");
        // The news reaches the treasurer by the next morning.
        let next = self.game.world.now.plus_minutes(24 * 60);
        let ten = bb_sim::Time::at(1462, next.date().month, next.date().day, 10, 0);
        self.skip(Action::WaitUntil { at: ten });
        self.find(BERAN);
        self.press("hud-errands");
        self.press("errand-people");
        self.press(&format!("person-{}", BERAN.0));
        self.shot("02-beran-later");
        self.press("leave");
        self.to(Spot::Cathedral);
        self.promise(
            OREN,
            Term::ChapelRepair {
                gold: Money::gold(40),
            },
        );
        self.press("leave");
        self.to(Spot::Chapel);
        self.shot("03-chapel-card");
        self.press("interact");
        self.shot("04-chapel-scene");
        self.press("leave");

        let open = self.game.world.vote_at.plus_minutes(-45);
        self.to(Spot::CouncilChamber);
        self.skip(Action::WaitUntil { at: open });
        self.place();
        self.shot("05-chamber-street");
        self.press("interact");
        self.step(CouncilMove::Open);
        self.step(CouncilMove::Speak(Theme::Candour));
        self.shot("06-challenge");
        self.step(CouncilMove::Answer(Answer::Admit));
        self.step(CouncilMove::Show(item::FERRY_BOOK));
        self.shot("07-book-on-table");
        self.step(CouncilMove::Rest);
        let mut n = 0;
        while self.game.world.session.is_some() {
            self.step(CouncilMove::Call);
            n += 1;
            self.shot(&format!("08-vote-{n}"));
        }
        self.press("rise");
        while self.ui.top() != Screen::Hud {
            self.press("leave");
        }
        self.to(Spot::Tollhouse);
        self.shot("10-tollhouse-card");
        if self.game.world.warden == Some(EDRIC) {
            self.press("interact");
            self.shot("11-tolls-scene");
            self.act(Action::EnactTolls { honest: false });
            self.shot("12-tolls-answered");
        }
    }
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "voices-shots".into());
    let only = std::env::args().nth(2);
    std::fs::create_dir_all(&out).expect("an output folder");
    let faces = std::fs::read("assets/portraits.png").ok();
    for (name, size) in [
        ("720p", (1280, 720, 1.0)),
        ("phone", (844, 390, 2.0)),
        ("small", (740, 360, 2.0)),
        ("wide", (960, 540, 1.0)),
    ] {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        let mut set = Set {
            out: out.clone(),
            size,
            name,
            game: Campaign::new(Store::new(Box::new(Memory::default()))),
            ui: Ui::new(),
            faces: faces.clone(),
        };
        set.run();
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
