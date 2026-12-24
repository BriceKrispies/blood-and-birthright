//! Pictures of the campaign screens, reached by pressing their controls, in the phone (also with large text)
//! and 720p layouts, through the installed Vulkan driver (lavapipe on the test machine). The world is not
//! drawn here: a picture of the opening at 16:9 may be given to lie behind. A directory of scene
//! descriptions adds pictures of the plans, signs and cards of the other places.
//!
//! Usage: `cargo run -p bb-game --example ui_campaign_shots -- <out> [background.png [scenes]]`
use bb_game::app::Campaign;
use bb_game::scene::{Scene, Season};
use bb_game::store::{Memory, Store};
use bb_game::street::Walker;
use bb_game::ui::input::{Phase, PointerEvent};
use bb_game::ui::plan::Plan;
use bb_game::ui::{Device, Nav, Screen, Ui, UiInput, Viewport, gpu::UiRenderer, id};
use bb_sim::ids::{item, person::*};
use bb_sim::world::council::{Answer, CouncilMove, Theme};
use bb_sim::world::dialogue::Topic;
use bb_sim::world::succession::{CharterOption, Milestone};
use bb_sim::{Action, PersonId, Spot, Time};
use glam::Vec3;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

struct Shooter<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    out: &'a str,
    size: (&'a str, u32, u32, f32),
    text_scale: f32,
    background: Option<&'a image::RgbaImage>,
    game: Campaign,
    ui: Ui,
    /// Kept between shots, as the game keeps it, so that the glyphs stay uploaded.
    renderer: UiRenderer,
}

impl Shooter<'_> {
    fn viewport(&self) -> Viewport {
        let (_, w, h, p) = self.size;
        let mut vp = Viewport::new((w as f32 * p) as u32, (h as f32 * p) as u32, p);
        // The plain phone is one with a notch.
        if self.size.0 == "phone" || self.size.0 == "small" {
            (vp.safe.left, vp.safe.right, vp.safe.bottom) = (47.0, 47.0, 21.0);
        }
        vp
    }

    /// Time passing with nothing pressed.
    fn linger(&mut self) {
        for _ in 0..60 {
            self.frame(Vec::new());
        }
    }

    fn frame(&mut self, pointers: Vec<PointerEvent>) -> bb_game::ui::draw::DrawList {
        self.game.tell(&mut self.ui);
        let vp = self.viewport();
        self.game.point(&mut self.ui, vp);
        let input = UiInput {
            text_scale: self.text_scale,
            device: if self.size.0 == "720p" {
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

    /// Escape, as the keys do it.
    fn frame_back(&mut self) {
        self.game.tell(&mut self.ui);
        let input = UiInput {
            nav: vec![Nav::Back],
            ..UiInput::default()
        };
        let vp = self.viewport();
        let _ = self.ui.frame(&input, &self.game.world, vp);
    }

    fn shot(&mut self, name: &str) {
        self.frame(Vec::new());
        let list = self.frame(Vec::new());
        let (size, w, h, p) = self.size;
        let (w, h) = ((w as f32 * p) as u32, (h as f32 * p) as u32);
        let behind = self.background.map(|b| fit(b, w, h));
        let pixels = render(
            self.device,
            self.queue,
            (&mut self.renderer, self.ui.atlas_mut()),
            &list,
            behind,
            (w, h),
        );
        let file = format!("{}/{name}-{size}.png", self.out);
        image::RgbaImage::from_raw(w, h, pixels)
            .expect("image size")
            .save(&file)
            .expect("write png");
        eprintln!("wrote {file}");
    }

    /// Whether a control is on the screen.
    fn shows(&mut self, key: &str) -> bool {
        self.frame(Vec::new());
        self.frame(Vec::new());
        self.ui.hits().iter().any(|h| h.id == id(key))
    }

    fn press(&mut self, key: &str) {
        for _ in 0..8 {
            self.frame(Vec::new());
            self.frame(Vec::new());
            let want = id(key);
            if let Some(at) = self
                .ui
                .hits()
                .iter()
                .find(|h| h.id == want)
                .map(|h| h.rect.center())
            {
                let touch = |phase| PointerEvent {
                    id: 1,
                    phase,
                    pos: at,
                };
                self.frame(vec![touch(Phase::Down), touch(Phase::Up)]);
                self.frame(Vec::new());
                return;
            }
            let more = id("more");
            let Some(at) = self
                .ui
                .hits()
                .iter()
                .find(|h| h.id == more)
                .map(|h| h.rect.center())
            else {
                break;
            };
            let touch = |phase| PointerEvent {
                id: 1,
                phase,
                pos: at,
            };
            self.frame(vec![touch(Phase::Down), touch(Phase::Up)]);
        }
        panic!("no control '{key}' on {:?}", self.ui.top());
    }

    fn act(&mut self, action: Action) {
        self.press(&format!("act-{action:?}"));
        if self.ui.top() == Screen::Confirm {
            self.press("confirm-yes");
        }
    }

    /// Does something through the simulation alone, to get on to the next picture.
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
    }

    fn at(&mut self, day: u32, hour: u32) {
        self.skip(Action::WaitUntil {
            at: Time::at(1462, 10, day, hour, 0),
        });
    }

    fn errand(&mut self, which: &str) {
        self.press("hud-errands");
        self.press(&format!("errand-{which}"));
    }

    fn talk(&mut self, who: PersonId) {
        self.errand("people");
        self.press(&format!("person-{}", who.0));
    }

    fn get(&mut self, object: bb_sim::ItemId) {
        self.skip(Action::Obtain { item: object });
        self.skip(Action::Inspect { item: object });
    }

    fn campaign(&mut self) {
        let letter = item::YSABEL_LETTER;
        self.shot("01-title");
        self.press("title-new");
        self.shot("02-street-offer");
        self.press("hud-journal");
        self.shot("02b-journal-new");
        self.frame_back();
        self.press("card-second");
        self.shot("03-talk-ysabel");
        self.act(Action::TakeOfferedItem {
            item: letter,
            from: YSABEL,
        });
        self.shot("04-talk-answer-seal");
        self.press("leave");
        self.shot("05-street-letter-card");
        self.press("hud-errands");
        self.shot("05a-errands");
        self.press("leave");
        self.press("interact");
        self.shot("06-letter");
        self.press("leave");
        self.press("minimap");
        self.press("est-receipts");
        self.shot("06e-receipts");
        self.press("book-treasury");
        self.shot("06f-treasury");
        self.press("leave");
        self.frame_back();
        for (open, name) in [
            ("minimap", "06a-estates"),
            ("vote-tracker", "06b-council"),
            ("hud-dynasty", "06c-dynasty"),
            ("hud-journal", "06d-journal"),
        ] {
            self.press(open);
            self.shot(name);
            self.frame_back();
        }
        self.errand("people");
        self.shot("07-people");
        self.press("leave");
        self.errand("travel");
        self.shot("08-travel");
        self.press("leave");
        self.errand("wait");
        self.shot("09-wait");
        self.press("leave");

        self.to(Spot::FerryLanding);
        self.get(item::FERRY_BOOK);
        self.at(15, 8);
        self.to(Spot::Guildhall);
        self.skip(Action::Talk {
            with: CLERK,
            topic: Topic::Ledger,
        });
        self.get(item::GUILD_REGISTER);
        self.errand("things");
        self.press(&format!("thing-{}", item::FERRY_BOOK.0));
        self.shot("10-things");
        self.act(Action::Compare {
            a: item::FERRY_BOOK,
            b: item::GUILD_REGISTER,
        });
        self.press("thing-case");
        self.shot("11-case");
        self.act(Action::Accuse {
            subject: bb_sim::world::toll::Subject::Beran,
        });
        self.press("leave");
        self.talk(AGNES);
        self.press("tab-matters");
        self.shot("12-matters");
        self.press("leave");
        self.errand("affairs");
        self.press("aff-promises");
        self.shot("13-promises");
        self.press("leave");
        self.press("hud-menu");
        self.press("pause-save");
        self.press("slot-0");
        self.shot("14-pause");
        self.press("pause-save");
        self.press("slot-0");
        self.shot("14a-confirm");
        self.press("confirm-no");
        self.press("leave");
        self.press("pause-settings");
        self.shot("14b-settings");
        self.press("settings-back");
        self.press("pause-controls");
        self.shot("14c-controls");
        self.press("controls-back");
        self.press("pause-load");
        self.shot("15-load");
        self.press("leave");
        self.press("pause-resume");

        self.at(17, 9);
        self.to(Spot::CouncilChamber);
        let open = self.game.world.vote_at.plus_minutes(-45);
        self.skip(Action::WaitUntil { at: open });
        self.shot("16-chamber-street");
        self.press("interact");
        self.shot("17-sitting-arrivals");
        self.act(Action::Council {
            step: CouncilMove::Open,
        });
        self.shot("18-sitting-address");
        self.act(Action::Council {
            step: CouncilMove::Speak(Theme::Candour),
        });
        self.shot("19-sitting-challenge");
        self.act(Action::Council {
            step: CouncilMove::Answer(Answer::Admit),
        });
        self.shot("20-sitting-evidence");
        self.act(Action::Council {
            step: CouncilMove::Rest,
        });
        for _ in 0..3 {
            self.act(Action::Council {
                step: CouncilMove::Call,
            });
        }
        self.shot("21-sitting-voting");
        self.linger();
        self.shot("21b-sitting-sealed");
        self.press(&format!("seat-{}", bb_sim::ids::person::AGNES.0));
        self.shot("21c-sitting-about");
        self.press("seat-back");
        while self.game.world.session.is_some() {
            self.act(Action::Council {
                step: CouncilMove::Call,
            });
        }
        self.linger();
        self.shot("22-sitting-result");
        self.press("rise");
        self.shot("22a-after");
        self.press("leave");
        self.shot("22b-aim");
        self.press("hud-journal");
        self.shot("22c-journal");
        self.press("journal-close");
        self.skip(Action::AdvanceTo {
            to: Milestone::Winter1462,
        });
        self.shot("22d-meanwhile");
        self.press("meanwhile-done");
        let at = self
            .game
            .world
            .decisions
            .values()
            .find(|d| d.answer.is_none())
            .map(|d| d.at);
        if let Some(spot) = at {
            self.to(spot);
            self.shot("22e-matter-card");
            self.press("interact");
            self.shot("22f-matter");
            let (&id, d) = self
                .game
                .world
                .decisions
                .iter()
                .find(|(_, d)| d.answer.is_none())
                .expect("a matter");
            let option = d.choices.len() as u8 - 1;
            self.act(Action::Decide { id, option });
            self.shot("22g-reply");
            self.press("say-leave");
        }
        self.errand("affairs");
        self.shot("23-decision");
        self.press("leave");
        self.shot("23a-aim-winter");
        self.errand("affairs");
        self.press("aff-time");
        self.shot("24-time");
        self.press("leave");
        self.act_until_hugh();
        self.shot("25-heir");
        while self.shows("tell-next") {
            self.press("tell-next");
        }
        self.shot("25a-heir-last");
        self.press("heir-go");
        self.shot("25b-years-after");
        self.press("meanwhile-done");
        self.shot("26-street-hugh");
        for (open, name) in [
            ("hud-dynasty", "26a-dynasty-hugh"),
            ("minimap", "26b-estates-hugh"),
            ("aim-tracker", "26c-aim-hugh"),
            ("hud-journal", "26d-journal-hugh"),
        ] {
            self.press(open);
            self.shot(name);
            if name == "26a-dynasty-hugh" {
                self.press("tab-Overview");
                self.shot("26e-overview-hugh");
            }
            self.frame_back();
        }
        self.errand("affairs");
        self.press("aff-family");
        self.shot("27-family");
        self.press("aff-bridge");
        self.shot("28-bridge");
        self.press("leave");
        self.to(Spot::Tollhouse);
        self.press("interact");
        self.shot("29-claim");
        self.press("tell-next");
        self.shot("29a-claim-next");
        self.press("leave");
        self.press("interact");
        while self.shows("tell-next") {
            self.press("tell-next");
        }
        self.shot("29b-terms");
        self.act(Action::Negotiate {
            option: CharterOption::BuyOut,
        });
        self.shot("29c-answer");
        self.press("tell-done");
        self.act(Action::SettleCharter {
            option: CharterOption::RenewToHolt,
        });
        self.shot("29d-words");
        self.press("tell-next");
        self.press("words-done");
        self.shot("29e-ending");
        self.press("end-credits");
        self.shot("30-credits");
    }

    /// The signs, plans and cards of the places beyond the opening, from their scene descriptions.
    fn places(&mut self, dir: &str) {
        self.game.world = bb_sim::World::new(1462);
        let letter = item::YSABEL_LETTER;
        let from = self.game.world.holder[&letter];
        self.skip(Action::TakeOfferedItem { item: letter, from });
        self.skip(Action::ReadItem { item: letter });
        for (spot, file, name) in [
            (Spot::CouncilChamber, "council", "40-council"),
            (Spot::Tollhouse, "heron_bridge", "41-tollhouse"),
            (Spot::FerryLanding, "heron_bridge", "42-ferry"),
            (Spot::Keep, "keep", "43-keep"),
            (Spot::Guildhall, "crownmarket", "45-guildhall"),
            (Spot::RiverStairs, "crownmarket", "46-stairs"),
            (Spot::Farms, "goldacre", "47-farms"),
            (Spot::Village, "oakwood", "48-village"),
            (Spot::TimberYard, "oakwood", "49-timber"),
        ] {
            let Ok(bytes) = std::fs::read(format!("{dir}/{file}.json")) else {
                continue;
            };
            let scene = Scene::parse(&bytes, Season::of(&self.game.world)).expect("a scene");
            self.game.world.player_spot = spot;
            self.game.plan = Plan::new(Some(&scene.place), &scene.layout);
            (self.game.layout, self.game.props) = (scene.layout, scene.props);
            self.ui = Ui::new();
            self.ui.enter_game();
            self.frame(Vec::new());
            // By the object or a way out if the place has one, else where one arrives.
            let at = match (spot, self.game.props.first(), self.game.plan.exits.first()) {
                (Spot::FerryLanding | Spot::Guildhall | Spot::TimberYard, Some(p), _) => {
                    Vec3::from(p.position) + Vec3::new(0.9, -0.78, 0.0)
                }
                (Spot::Keep, _, Some((_, e, _))) => Vec3::new(e.x, 0.0, e.y - 3.0),
                _ => self.game.layout.spots[&spot].arrive.at,
            };
            let yaw = self.game.layout.spots[&spot].arrive.yaw;
            self.game.walker = Walker::arriving(at, yaw);
            self.shot(name);
        }
        // Walking from one spot to another names it.
        self.game.world.player_spot = Spot::Archive;
        self.shot("44-entered");
        // In the dark between places.
        self.ui.travelling = Some(Spot::Village);
        self.shot("53-on-the-road");
        self.ui.travelling = None;
        // Rents as a holding's own entries, once winter has begun.
        self.game.world.advance(75 * 24 * 60);
        self.ui = Ui::new();
        self.ui.enter_game();
        self.frame(Vec::new());
        self.press("minimap");
        let goldacre = format!("place-{}", bb_sim::ids::place::GOLDACRE.0);
        self.press(&goldacre);
        self.shot("50-goldacre");
        self.press("est-receipts");
        self.shot("51-goldacre-receipts");
        self.press("book-treasury");
        self.shot("52-treasury-winter");
    }

    /// The remaining years, answering whatever must be answered with its last choice.
    fn act_until_hugh(&mut self) {
        for m in Milestone::ALL {
            let waiting: Vec<_> = self
                .game
                .world
                .decisions
                .iter()
                .filter(|(_, d)| d.answer.is_none() && self.game.world.player == EDRIC)
                .map(|(id, d)| (*id, d.at, d.choices.len() as u8))
                .collect();
            for (decision, spot, count) in waiting {
                self.to(spot);
                self.frame(Vec::new());
                if self.ui.top() == Screen::Meanwhile {
                    self.press("meanwhile-done");
                }
                self.press("interact");
                self.shot(&format!("24a-matter-{}", decision.0));
                self.press("leave");
                if self.game.world.decisions[&decision].answer.is_none() {
                    self.skip(Action::Decide {
                        id: decision,
                        option: count - 1,
                    });
                }
            }
            if self.game.world.now < m.time() {
                self.skip(Action::AdvanceTo { to: m });
            }
        }
        self.frame(Vec::new());
    }
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "campaign-shots".to_string());
    let background = std::env::args()
        .nth(2)
        .map(|f| image::open(f).expect("the background picture").to_rgba8());
    std::fs::create_dir_all(&out).expect("create output directory");
    pollster::block_on(run(&out, background.as_ref()));
}

async fn run(out: &str, background: Option<&image::RgbaImage>) {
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
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await
        .expect("device");
    for (size, text_scale) in [
        (("phone", 844, 390, 2.0), 1.0),
        (("phone13", 844, 390, 2.0), 1.3),
        (("small", 740, 360, 2.0), 1.0),
        (("720p", 1280, 720, 1.0), 1.0),
        (("4x3", 960, 720, 1.0667), 1.0),
    ] {
        let mut shooter = Shooter {
            device: &device,
            queue: &queue,
            out,
            size,
            text_scale,
            background,
            game: Campaign::new(Store::new(Box::new(Memory::default()))),
            ui: Ui::new(),
            renderer: UiRenderer::new(&device, FORMAT, 2048),
        };
        if let Ok(faces) = std::fs::read("assets/portraits.png") {
            shooter.ui.set_likenesses(&faces).expect("the sheet of faces");
        }
        shooter.campaign();
        if let Some(dir) = std::env::args().nth(3) {
            shooter.places(&dir);
        }
    }
}

/// The picture scaled to the height of the screen and centred, as the camera's fixed vertical view would show it.
fn fit(picture: &image::RgbaImage, w: u32, h: u32) -> image::RgbaImage {
    let wide = picture.width() * h / picture.height();
    let scaled = image::imageops::resize(picture, wide, h, image::imageops::FilterType::Triangle);
    let mut out = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 15, 23, 255]));
    image::imageops::overlay(&mut out, &scaled, (i64::from(w) - i64::from(wide)) / 2, 0);
    out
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
