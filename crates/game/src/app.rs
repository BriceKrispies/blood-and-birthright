//! Window, graphics device and frame loop, the same for desktop and the browser.
use crate::ui::screens::bridge::Stage;
use crate::{
    asset::Model,
    audio::{self, Audio},
    cast::{self, Cast, Mark},
    dressing, files,
    input::{Command, Device, Input},
    moving::Moving,
    render::{Instance, Light, Quality, Renderer},
    scene::{self, Layout, Scene, Season, Sky},
    soundscape::Soundscape,
    staging,
    store::Store,
    street::{Place, Walker},
    ui::{self, StartKind, Ui, UiCommand, UiInput, Viewport, gpu::UiRenderer, screens::people},
};
use bb_sim::{Action, ItemId, PersonId, Spot, World};
use glam::camera::rh::{proj::directx as proj, view};
use glam::{Mat4, Vec2, Vec3};
use std::sync::Arc;
use web_time::Instant;
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::PhysicalKey,
    window::{CursorGrabMode, Window, WindowId},
};

/// Work finished outside the event loop.
enum Arrived {
    Graphics(Box<Graphics>),
    File(String, Result<Vec<u8>, String>),
    Failed(String),
    Sound(audio::Clips),
    /// The page was hidden or is being left.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Hidden,
}

struct Graphics {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    interface: UiRenderer,
}

impl Graphics {
    async fn new(window: Arc<Window>) -> Result<Self, String> {
        let descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        // Falls back to WebGL2 when the browser offers WebGPU but has no adapter for it.
        let instance = wgpu::util::new_instance_with_webgpu_detection(descriptor).await;
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = instance
            .request_adapter(&options)
            .await
            .map_err(|e| e.to_string())?;
        log::info!("graphics: {:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
        // A phone may take the graphics back at any time. The page then offers to go on from the saved moment.
        device.set_device_lost_callback(|why, message| {
            if why != wgpu::DeviceLostReason::Destroyed {
                panic!("the graphics device was lost: {message}");
            }
        });
        let size = window.inner_size();
        let short_side = size.width.min(size.height) as f32 / window.scale_factor() as f32;
        let webgl = adapter.get_info().backend == wgpu::Backend::Gl;
        let quality = Quality::start(cfg!(target_arch = "wasm32"), webgl, short_side);
        let limit = device.limits().max_texture_dimension_2d;
        let (w, h) = (size.width.clamp(1, limit), size.height.clamp(1, limit));
        let mut config = surface
            .get_default_config(&adapter, w, h)
            .ok_or("this display cannot be drawn to")?;
        // The interface blends in display space, so the surface must not convert again.
        let plain = config.format.remove_srgb_suffix();
        if surface.get_capabilities(&adapter).formats.contains(&plain) {
            config.format = plain;
        }
        // One frame waiting at most, so the picture answers the hand promptly.
        config.desired_maximum_frame_latency = 1;
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);
        let interface = UiRenderer::new(&device, config.format, 1024);
        let renderer = Renderer::new(device, queue, config.format, (w, h), quality);
        Ok(Graphics {
            surface,
            config,
            renderer,
            interface,
        })
    }

    fn resize(&mut self, w: u32, h: u32) {
        let limit = self.renderer.device.limits().max_texture_dimension_2d;
        (self.config.width, self.config.height) = (w.clamp(1, limit), h.clamp(1, limit));
        self.surface.configure(&self.renderer.device, &self.config);
        self.renderer.resize((self.config.width, self.config.height));
    }
}

/// A person standing in the world, drawn from their model and moved by clips.
/// The running campaign and what the shell keeps beside it. It carries out what the interface asks, so that
/// the same code serves the window and the tests.
pub struct Campaign {
    pub world: World,
    pub walker: Walker,
    /// The ground the player is on. Empty until its scene has been read.
    pub layout: Layout,
    /// The same ground as the small plan and the signs know it, and the objects standing on it.
    pub plan: ui::plan::Plan,
    pub props: Vec<scene::Prop>,
    /// Where the player set out from on foot, while the next scene is on its way.
    came_from: Option<Spot>,
    pub store: Store,
    /// A campaign has been started or loaded, so there is something worth saving.
    started: bool,
    /// Real seconds not yet turned into a minute of the world's day.
    unspent: f32,
    pub quitting: bool,
}

/// Acts after which the game saves itself.
fn worth_saving(action: &Action) -> bool {
    !matches!(
        action,
        Action::Talk { .. } | Action::Inspect { .. } | Action::Compare { .. } | Action::WaitUntil { .. }
    )
}

impl Campaign {
    pub fn new(store: Store) -> Self {
        Campaign {
            world: World::new(1462),
            walker: Walker::opening(),
            layout: Layout::default(),
            plan: ui::plan::Plan::default(),
            props: vec![],
            came_from: None,
            store,
            started: false,
            unspent: 0.0,
            quitting: false,
        }
    }

    /// Gives the interface the settings kept from last time.
    pub fn restore(&self, ui: &mut Ui) {
        if let Some(settings) = self.store.settings() {
            ui.settings = settings;
        }
        self.tell(ui);
    }

    /// What the interface needs to know from outside the world: who is faced, and what is saved.
    pub fn tell(&self, ui: &mut Ui) {
        ui.reach = people::in_reach(&self.world, &self.layout, self.walker.at, self.walker.ahead());
        ui.company = Some(people::within_reach(&self.world, &self.layout, self.walker.at));
        // The compass runs clockwise from north, which lies 25 degrees right of -Z; yaw grows to the left.
        ui.heading = -25f32.to_radians() - self.walker.look_yaw;
        ui.position = Some(Vec2::new(self.walker.at.x, self.walker.at.z));
        if ui.plan != self.plan {
            ui.plan = self.plan.clone();
        }
        ui.near_prop = ui::plan::object_near(&self.props, self.walker.at);
        if ui.sel.saves != self.store.slots() {
            ui.sel.saves = self.store.slots().to_vec();
        }
    }

    /// Where the person on the street's card is in the picture, so that the card can stand beside them.
    pub fn point(&self, ui: &mut Ui, viewport: Viewport) {
        let card = ui::cards::card(&self.world, ui.reach, ui.near_prop, ui.selection().letter_later);
        let standing = card.and_then(|c| c.who).and_then(|who| {
            people::standing(&self.world, &self.layout)
                .into_iter()
                .find(|s| s.who == who && s.spot == self.world.player_spot)
        });
        ui.person_at = standing.and_then(|s| {
            let camera = self.walker.camera();
            let size = viewport.size_dp();
            let aspect = size.x / size.y.max(1.0);
            let see = proj::perspective(camera.fov_y, aspect, 0.08, 1500.0)
                * view::look_at_mat4(camera.eye, camera.target, Vec3::Y);
            let on_screen = |up: f32| {
                let p = see * (s.at + Vec3::Y * up).extend(1.0);
                let n = p.truncate() / p.w;
                (p.w > 0.0 && n.x.abs() <= 1.0 && n.y.abs() <= 1.0)
                    .then(|| Vec2::new(0.5 + 0.5 * n.x, 0.5 - 0.5 * n.y) * size)
            };
            Some([on_screen(HEAD)?, on_screen(CHEST)?])
        });
    }

    /// Saves the moment, for a lost focus, a hidden page or a closing window.
    pub fn suspend(&mut self) {
        // A finished story is kept too: opened again, it opens on its chronicle.
        if self.started
            && let Err(e) = self.store.autosave(&self.world)
        {
            log::error!("autosave: {e}");
        }
    }

    /// The world's day goes on while the player is on the street.
    pub fn pass(&mut self, ui: &Ui, dt: f32) {
        if !ui.on_street() || self.world.session.is_some() {
            return;
        }
        self.unspent += dt;
        while self.unspent >= MINUTE {
            self.unspent -= MINUTE;
            self.world.advance(1);
        }
    }

    /// Stands the player where they arrive. The campaign opens at the exact spot of its first picture.
    pub fn arrive(&mut self) {
        let spot = self.world.player_spot;
        if !self.layout.spots.is_empty() && !self.layout.spots.contains_key(&spot) {
            // Their next scene is still on its way.
            return;
        }
        let from = self.came_from.take();
        self.walker = match self.layout.arrival(from, spot) {
            Some(post) if from.is_some() || spot != Spot::Arcade => Walker::arrived(post.at, post.yaw),
            _ => Walker::opening(),
        };
        if spot != Spot::Arcade {
            let turned = people::greeting(&self.world, &self.layout, self.walker.at);
            if let Some(yaw) = turned {
                self.walker = Walker::arrived(self.walker.at, yaw);
            }
        }
    }

    /// Notices when the player has walked to another spot, or out of this place toward the next.
    fn walk_on(&mut self, ui: &mut Ui) {
        let here = self.world.player_spot;
        if let Some(to) = self.layout.walked_to(here, self.walker.at) {
            self.leave_for(ui, to);
        }
    }

    fn leave_for(&mut self, ui: &mut Ui, to: Spot) {
        let here = self.world.player_spot;
        let player = self.world.player;
        match self.world.apply(player, Action::Travel { to }) {
            Ok(_) => {
                if scene::file(here) != scene::file(to) {
                    self.came_from = Some(here);
                    // The ground here no longer counts, so that nobody leaves twice.
                    self.layout = Layout::default();
                    (self.plan, self.props) = Default::default();
                    self.suspend();
                }
            }
            Err(refusal) => {
                // Turned back at the way out.
                self.came_from = self.layout.exits.iter().any(|e| e.to == to).then_some(to);
                self.arrive();
                ui.refused(refusal.to_string());
            }
        }
        self.tell(ui);
    }

    fn open(&mut self, ui: &mut Ui, world: World) {
        self.world = world;
        self.arrive();
        self.unspent = 0.0;
        self.started = true;
        ui.enter_game();
    }

    /// Carries out what the interface asks for. The world decides whether an action is allowed.
    pub fn obey(&mut self, ui: &mut Ui, command: UiCommand) {
        match command {
            UiCommand::Act { actor, action } => match self.world.apply(actor, action.clone()) {
                Ok(_) => {
                    if matches!(action, Action::Travel { .. } | Action::AdvanceTo { .. }) {
                        self.arrive();
                    }
                    if worth_saving(&action) {
                        self.suspend();
                    }
                }
                Err(refusal) => ui.refused(refusal.to_string()),
            },
            UiCommand::Start(StartKind::NewGame) => {
                self.open(ui, World::new(self.world.seed));
            }
            UiCommand::Start(StartKind::Continue) => match self.store.latest() {
                Some(slot) => self.obey(ui, UiCommand::Load(slot)),
                None => ui.say("There is no saved game to continue.".into()),
            },
            UiCommand::Start(StartKind::Load) => {}
            UiCommand::Load(slot) => match self.store.load(slot) {
                Ok(world) => {
                    self.open(ui, world);
                    ui.sel.news = recap(&self.world);
                }
                Err(why) => ui.say(why),
            },
            UiCommand::Save(slot) => match self.store.save(slot, &self.world) {
                Ok(()) => ui.say(format!("Saved as {}.", slot.title())),
                Err(why) => ui.say(format!("Not saved: {why}.")),
            },
            UiCommand::Approach(who) => {
                // Walking up to someone at the next spot takes the player there, as walking does.
                let spot = self.world.locate(who);
                if spot != self.world.player_spot && scene::file(spot) == scene::file(self.world.player_spot)
                {
                    self.leave_for(ui, spot);
                }
                if let Some((at, yaw)) = people::beside(&self.world, &self.layout, who) {
                    self.walker = Walker::arriving(at, yaw);
                }
            }
            UiCommand::Settings(settings) => {
                if let Err(e) = self.store.save_settings(&settings) {
                    log::error!("settings: {e}");
                }
            }
            UiCommand::ToTitle => {
                self.suspend();
                self.started = false;
            }
            UiCommand::Quit => {
                self.suspend();
                self.quitting = true;
            }
            UiCommand::Resume => {}
        }
        self.tell(ui);
    }
}

/// On coming back: the date, the next appointment and what is owed, from what the character knows.
fn recap(world: &World) -> Vec<String> {
    let mut lines = vec![format!("It is {}.", ui::screens::kit::when(world.now))];
    if !world.council_done {
        lines.push(format!(
            "The council votes {}.",
            ui::screens::kit::when(world.vote_at)
        ));
    }
    lines.extend(ui::screens::kit::pending(world));
    lines
}

struct App {
    proxy: EventLoopProxy<Arrived>,
    window: Option<Arc<Window>>,
    graphics: Option<Graphics>,
    input: Input,
    game: Campaign,
    place: Place,
    /// The scene file shown or being fetched.
    scene: &'static str,
    season: Season,
    sky: Sky,
    /// The batches of the present scene, to be freed on leaving.
    scenery: Vec<usize>,
    /// Evidence lying in this scene: its model file, and its batch once loaded.
    evidence: Vec<(String, ItemId, Option<usize>)>,
    /// Doors, sails and the ferry here, each with its batch once loaded.
    moving: Vec<(Moving, Option<usize>)>,
    /// The two states of Goldacre's store in winter: whether this one is the full store, and its batch.
    stores: Vec<(bool, usize)>,
    /// Wherever there is a sky.
    birds: Option<crate::birds::Birds>,
    /// What can be set out at the bridge head.
    dressing: Vec<(dressing::Piece, usize)>,
    /// The next scene, read but not yet shown.
    next: Option<Scene>,
    /// The player came in on foot and has not let go of the stick or keys since.
    through_door: bool,
    /// 1 when the picture is dark between two places.
    veil: f32,
    /// Between leaving one place and having read the next.
    waiting: bool,
    /// Where to put models that are still on their way.
    expected: Vec<(String, Vec<Instance>)>,
    cast: Cast,
    /// Everyone in the picture before the player left for the next place.
    seen: Vec<Mark>,
    /// Who the player last talked with, and where they stood, until the player has walked on from there.
    talked: Option<(PersonId, Vec3)>,
    sound: Soundscape,
    started: Instant,
    last: Instant,
    focused: bool,
    grabbed: bool,
    ui: Ui,
    /// Presses and keys for the interface since the last frame.
    ui_input: UiInput,
    /// Touches that began on a control and stay with the interface.
    claimed: Vec<u64>,
    cursor: Vec2,
    mouse_held: bool,
}

/// The sheet of faces for the interface's portraits.
const LIKENESSES: &str = "portraits.png";
/// Heights of a standing adult's face and chest, in metres.
const HEAD: f32 = 1.62;
const CHEST: f32 = 1.25;

/// Seconds for the picture to go dark, or come back, when the player changes places.
const VEIL: f32 = 0.45;
/// The mouse, among the touch identities.
const MOUSE: u64 = u64::MAX;
/// Real seconds to one minute of the world's day while walking.
const MINUTE: f32 = 2.0;
/// Longest step the game takes at once, so that a pause never throws the player across the street.
const LONGEST_FRAME: f32 = 0.1;

impl App {
    fn request(&self, path: &str) {
        let (proxy, path) = (self.proxy.clone(), path.to_string());
        spawn(async move {
            let data = files::read(&path).await;
            let _ = proxy.send_event(Arrived::File(path, data));
        });
    }

    fn file(&mut self, path: &str, data: Vec<u8>) -> Result<(), String> {
        let Some(g) = &mut self.graphics else {
            return Ok(());
        };
        if path == LIKENESSES {
            self.ui.set_likenesses(&data)?;
        } else if cast::owns(path) {
            self.cast.add(&mut g.renderer, path, Model::parse(&data)?);
        } else if path == self.scene {
            self.next = Some(Scene::parse(&data, self.season)?);
        } else if let Some(i) = self.expected.iter().position(|(f, _)| f == path) {
            let (_, instances) = self.expected.swap_remove(i);
            let model = Model::parse(&data)?;
            // What is drawn counts for the lens, so that a look is not taken through a shutter or a cupboard.
            self.place.drawn.add(&model, &instances);
            let id = g.renderer.add_model(&model);
            let batch = g.renderer.add_batch(id, instances, false);
            self.scenery.push(batch);
            if let Some(e) = self.evidence.iter_mut().find(|(f, ..)| f == path) {
                e.2 = Some(batch);
            }
            if let Some(m) = self.moving.iter_mut().find(|(m, _)| m.file == path) {
                m.1 = Some(batch);
            }
            if path.contains("_store_") {
                self.stores.push((path.contains("full"), batch));
            }
        }
        Ok(())
    }

    /// Goes from one place to the next: dark, exchange, light again. True while the player must wait.
    fn change_place(&mut self, dt: f32) -> bool {
        let wanted = scene::file(self.game.world.player_spot);
        let season = Season::of(&self.game.world);
        if self.graphics.is_some() && (self.scene, self.season) != (wanted, season) {
            (self.scene, self.season) = (wanted, season);
            (self.next, self.expected) = (None, vec![]);
            self.waiting = true;
            self.request(wanted);
        }
        if self.waiting {
            self.veil = (self.veil + dt / VEIL).min(1.0);
            if self.veil == 1.0
                && let Some(scene) = self.next.take()
                && let Some(g) = &mut self.graphics
            {
                self.scenery.drain(..).for_each(|b| g.renderer.remove(b));
                self.game.plan = ui::plan::Plan::new(Some(&scene.place), &scene.layout);
                self.game.props = scene.props.clone();
                (self.place, self.sky) = (scene.place, scene.sky);
                self.evidence = scene
                    .props
                    .iter()
                    .filter_map(|p| Some((p.file.trim_start_matches("assets/").into(), p.item()?, None)))
                    .collect();
                self.game.layout = scene.layout;
                self.moving = scene.moving.into_iter().map(|m| (m, None)).collect();
                self.stores.clear();
                self.dressing.clear();
                self.birds =
                    (self.sky == Sky::Open).then(|| crate::birds::Birds::new(&mut g.renderer, wanted));
                self.scenery.extend(self.birds.iter().flat_map(|b| b.batches()));
                if wanted == scene::file(Spot::Tollhouse) {
                    for piece in dressing::PIECES {
                        let id = g.renderer.add_model(&dressing::model(piece));
                        let batch = g
                            .renderer
                            .add_batch(id, vec![Instance::at(Mat4::IDENTITY)], false);
                        g.renderer.batches[batch].visible = false;
                        self.scenery.push(batch);
                        self.dressing.push((piece, batch));
                    }
                }
                self.game.arrive();
                scene.models.iter().for_each(|(file, _)| self.request(file));
                self.expected = scene.models;
                self.waiting = false;
            }
            return true;
        }
        if !self.expected.is_empty() {
            return true;
        }
        self.veil = (self.veil - dt / VEIL).max(0.0);
        false
    }

    fn grab(&mut self, on: bool) {
        let Some(w) = &self.window else { return };
        let mode = if on {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
        let done = w
            .set_cursor_grab(mode)
            .or_else(|_| w.set_cursor_grab(CursorGrabMode::Confined));
        self.grabbed = on && done.is_ok();
        w.set_cursor_visible(!self.grabbed);
    }

    fn update(&mut self, dt: f32) {
        self.sound.update(
            &self.game.world,
            &self.game.walker,
            self.ui.top(),
            &self.ui.settings,
            self.focused,
            self.sky,
        );
        let waiting = self.change_place(dt);
        self.ui.travelling = waiting.then_some(self.game.world.player_spot);
        let look = self.input.take_look();
        self.game.walker.look(look);
        self.game.tell(&mut self.ui);
        for c in self.input.take_commands() {
            use ui::Nav;
            match c {
                Command::Interact => {
                    for c in self.ui.interact(&self.game.world) {
                        self.obey(c);
                    }
                }
                Command::Second => {
                    for c in self.ui.interact_second(&self.game.world) {
                        self.obey(c);
                    }
                }
                Command::Errands => self.ui_input.nav.push(Nav::Errands),
                Command::Management => self.ui_input.nav.push(Nav::Tab),
                Command::Journal => self.ui_input.nav.push(Nav::Journal),
                Command::Map => self.ui_input.nav.push(Nav::Map),
                Command::Back => self.ui_input.nav.push(Nav::Back),
                Command::Up => self.ui_input.nav.push(Nav::Up),
                Command::Down => self.ui_input.nav.push(Nav::Down),
                Command::Confirm => self.ui_input.nav.push(Nav::Confirm),
            }
        }
        if !self.ui.on_street() {
            if self.grabbed {
                self.grab(false);
            }
            return;
        }
        if waiting {
            return;
        }
        // The models of the place are all in by now, so the way they face can be looked at.
        self.game.walker.settle(&self.place);
        self.game.pass(&self.ui, dt);
        for (m, _) in &mut self.moving {
            let ride = m.update(&mut self.place, self.game.walker.at, dt);
            self.game.walker.at += ride.carried;
            if ride.crossed {
                self.game.leave_for(&mut self.ui, Spot::RiverStairs);
                if scene::file(self.game.world.player_spot) == self.scene {
                    // Not let across: the place is set out afresh, with the ferry at its mooring.
                    self.scene = "";
                }
                return;
            }
        }
        let (mut want, run) = self.input.movement();
        if want == Vec2::ZERO {
            self.through_door = false;
        } else if self.through_door && want.y < 0.5 {
            // Still holding the way they came: that would lead straight back out.
            want = Vec2::ZERO;
        }
        self.game.walker.update(&self.place, want, run, dt);
        self.game.walk_on(&mut self.ui);
        self.through_door |= self.game.came_from.is_some();
    }

    fn draw(&mut self, dt: f32) {
        let seconds = self.started.elapsed().as_secs_f32();
        let viewport = self.viewport();
        self.ui_input.dt = dt;
        self.ui_input.wheel += self.input.take_wheel();
        self.ui_input.wheel_at = self.cursor / self.density();
        self.ui_input.text_scale = self.ui.settings.text_scale;
        self.ui_input.device = if self.input.device == Device::Touch {
            ui::Device::Touch
        } else {
            ui::Device::Keyboard
        };
        let Some(g) = &mut self.graphics else { return };
        let sitting = self.ui.top() == ui::Screen::Sitting && self.sky == Sky::Indoors;
        // After the vote someone of the house comes up to the player.
        let comes = (self.ui.top() == ui::Screen::Aftermath && !self.waiting)
            .then(|| bb_sim::world::outlook::aftermath(&self.game.world))
            .flatten()
            .map(|a| a.speaker);
        let (speaking, voting) = if let Some(who) = comes {
            (Some(who), None)
        } else if sitting {
            staging::floor(&self.game.world).unzip()
        } else {
            match self.ui.stage(&self.game.world) {
                Stage::Speaker(who) | Stage::AtTable(who) => (Some(who), None),
                _ => (None, None),
            }
        };
        let scene_of = self.ui.stage(&self.game.world);
        match scene_of {
            // The house sits to the table, or stands in the picture the charter left.
            Stage::Table => self.game.walker = Walker::arriving(dressing::HOUSE.0, dressing::HOUSE.1),
            Stage::Bridge(end) if !self.waiting => {
                let house = dressing::view(end).house;
                self.game.walker = Walker::arriving(house.0, house.1);
            }
            _ => {}
        }
        for (piece, batch) in &self.dressing {
            let at_table = matches!(scene_of, Stage::Table | Stage::AtTable(_));
            g.renderer.batches[*batch].visible = dressing::shown(&self.game.world, at_table).contains(piece);
        }
        if sitting && let Some(p) = self.game.layout.seats.get(7) {
            // The house stands to be heard, before the table.
            self.game.walker = Walker::arriving(p.at, p.yaw);
        }
        let mut marks: Vec<Mark> = ui::screens::people::standing(&self.game.world, &self.game.layout)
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
        marks.extend(cast::watch(self.scene));
        if let Some(who) = comes
            && !marks.iter().any(|m| m.who == who)
        {
            marks.push(staging::beside(who, self.game.walker.at, self.game.walker.yaw));
        }
        // Where a place is full, whoever is spoken to steps up to the player. Someone asked after from afar does not.
        if let (Some(who), Stage::Speaker(_), false) = (speaking, scene_of, sitting)
            && !marks.iter().any(|m| m.who == who)
            && self.game.world.locate(who) == self.game.world.player_spot
        {
            marks.push(staging::beside(who, self.game.walker.at, self.game.walker.yaw));
        }
        // The council stays seated until the player has read the result and risen.
        let risen = sitting && self.game.world.session.is_none();
        if self.waiting || risen {
            // The clock is already at the next place, the picture not yet.
            marks.clone_from(&self.seen);
        } else {
            self.seen.clone_from(&marks);
        }
        for (_, item, batch) in &self.evidence {
            if let Some(b) = batch {
                // What the player carries no longer lies there.
                let world = &self.game.world;
                g.renderer.batches[*b].visible = world.holder.get(item) != Some(&world.player);
            }
        }
        for (m, batch) in &self.moving {
            if let Some(b) = batch {
                g.renderer.place(*b, &[m.instance()]);
            }
        }
        if let Some(birds) = &mut self.birds {
            // Under a menu or a talk the sky goes on.
            let day = Light::outdoors(self.season, 10).at(self.game.world.now).day > 0.4;
            birds.update(&mut g.renderer, dt, &[self.game.walker.at], day);
        }
        for (full, batch) in &self.stores {
            g.renderer.batches[*batch].visible = *full == (self.game.world.grain.reserve > 0);
        }
        let aspect = g.config.width as f32 / g.config.height.max(1) as f32;
        let talk = marks
            .iter()
            // At the table everyone stays, and the camera is the table's.
            .find(|m| {
                let at_table = matches!(scene_of, Stage::AtTable(_));
                m.speaking && !self.waiting && !sitting && !at_table
            })
            .and_then(|m| staging::talk(*m, aspect, &self.place));
        let speaker = marks.iter().find(|m| m.speaking).map(|m| m.at);
        self.cast.unseen = talk
            .as_ref()
            .zip(speaker)
            .is_some_and(|(c, s)| staging::covers(c, s, self.game.walker.at));
        match &talk {
            Some(camera) => {
                if let Some(who) = marks.iter().find(|m| m.speaking).map(|m| m.who) {
                    self.talked = Some((who, self.game.walker.at));
                }
                staging::make_room(&mut marks, camera);
            }
            None if !sitting && matches!(scene_of, Stage::Street) => {
                // Whoever has just talked with the player does not stay in the way they walk on.
                if let Some((who, from)) = self.talked {
                    if self.game.walker.at.distance(from) > staging::TALK_REACH {
                        self.talked = None;
                    } else {
                        staging::clear_the_way(
                            &mut marks,
                            who,
                            self.game.walker.at,
                            self.game.walker.ahead(),
                        );
                    }
                }
                staging::clear_the_lens(&mut marks, self.game.walker.camera().eye, self.game.walker.at);
            }
            None => {}
        }
        self.cast.draw(
            &mut g.renderer,
            &self.game.world,
            &self.game.walker,
            &marks,
            seconds,
        );
        let wanted = std::mem::take(&mut self.cast.wanted);
        wanted.iter().for_each(|f| self.request(f));
        let Some(g) = &mut self.graphics else { return };
        use wgpu::CurrentSurfaceTexture as T;
        let texture = match g.surface.get_current_texture() {
            T::Success(t) => t,
            T::Suboptimal(_) | T::Outdated | T::Lost => {
                g.surface.configure(&g.renderer.device, &g.config);
                return;
            }
            T::Timeout | T::Occluded => return,
            T::Validation => {
                log::error!("the window surface was refused");
                return;
            }
        };
        let view = texture.texture.create_view(&Default::default());
        let now = self.game.world.now;
        let mut light = match self.sky {
            Sky::Open => Light::outdoors(self.season, now.date().month).at(now),
            Sky::Indoors => Light::indoors(),
        };
        light.exposure *= 1.0 - self.veil;
        let camera = if sitting {
            let w = &self.game.walker;
            let house = Mark {
                who: self.game.world.player,
                at: w.at,
                yaw: w.yaw,
                seated: false,
                speaking: false,
                voting: false,
            };
            let chairs = &self.game.layout.seats[..self.game.layout.seats.len().min(7)];
            let table = chairs.iter().map(|p| p.at).sum::<Vec3>() / chairs.len().max(1) as f32;
            staging::shot(&marks, house, speaking, table, aspect)
        } else if let Stage::Table = scene_of {
            let w = &self.game.walker;
            let house = Mark {
                who: self.game.world.player,
                at: w.at,
                yaw: w.yaw,
                seated: false,
                speaking: false,
                voting: false,
            };
            let aspect = g.config.width as f32 / g.config.height.max(1) as f32;
            staging::shot(&marks, house, None, dressing::TABLE, aspect)
        } else if let Stage::AtTable(who) = scene_of
            && let Some(m) = marks.iter().find(|m| m.who == who)
        {
            dressing::across(m.at, m.yaw, g.config.width as f32 / g.config.height.max(1) as f32)
        } else if let Stage::Bridge(end) = scene_of {
            dressing::camera(end, g.config.width as f32 / g.config.height.max(1) as f32)
        } else {
            talk.unwrap_or_else(|| self.game.walker.camera())
        };
        g.renderer.render(&view, &camera, &light, seconds);
        let size = (g.config.width, g.config.height);
        self.game.point(&mut self.ui, viewport);
        let out = self.ui.frame(&self.ui_input, &self.game.world, viewport);
        g.interface.prepare(
            &g.renderer.device,
            &g.renderer.queue,
            &out.draw,
            self.ui.atlas_mut(),
            size,
        );
        let mut encoder = g.renderer.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("interface"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            g.interface.draw(&mut pass, &out.draw, size);
        }
        g.renderer.queue.submit([encoder.finish()]);
        g.renderer.queue.present(texture);
        self.ui_input.pointers.clear();
        self.ui_input.nav.clear();
        self.ui_input.wheel = 0.0;
        for c in out.commands {
            self.obey(c);
        }
    }

    /// Pixels to a dp. A desktop window shows the references' composition at any size.
    fn density(&self) -> f32 {
        let Some(w) = &self.window else { return 1.0 };
        let (dp, height) = (w.scale_factor() as f32, w.inner_size().height as f32);
        if cfg!(target_arch = "wasm32") {
            dp
        } else {
            dp.max(height / 720.0)
        }
    }

    fn viewport(&self) -> Viewport {
        let (w, h) = self
            .graphics
            .as_ref()
            .map_or((1, 1), |g| (g.config.width, g.config.height));
        let mut viewport = Viewport::new(w, h, self.density());
        viewport.safe = safe_insets();
        viewport
    }

    fn obey(&mut self, command: UiCommand) {
        match &command {
            UiCommand::Start(StartKind::NewGame | StartKind::Continue) | UiCommand::Load(_) => {
                self.input.release_all();
                // The place on the screen is not the one in the save.
                self.veil = 1.0;
            }
            _ => {}
        }
        let settings = matches!(command, UiCommand::Settings(_));
        self.game.obey(&mut self.ui, command);
        if settings {
            self.scale_input();
        }
    }

    fn press(&mut self, id: u64, phase: ui::input::Phase, pixels: Vec2) {
        let pos = pixels / self.density();
        self.ui_input
            .pointers
            .push(ui::input::PointerEvent { id, phase, pos });
    }

    fn scale_input(&mut self) {
        let (dp, s) = (self.density(), &self.ui.settings);
        self.input.stick_radius = 56.0 * dp * s.stick_size;
        self.input.touch_look = 0.0065 / dp * s.sensitivity;
        self.input.mouse_look = 0.0022 * s.sensitivity;
        self.input.left_handed = s.left_handed;
    }
}

impl ApplicationHandler<Arrived> for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = match events.create_window(attributes()) {
            Ok(w) => Arc::new(w),
            Err(e) => return report(&format!("no window: {e}")),
        };
        self.window = Some(window.clone());
        self.scale_input();
        let proxy = self.proxy.clone();
        spawn(async move {
            let _ = proxy.send_event(match Graphics::new(window).await {
                Ok(g) => Arrived::Graphics(Box::new(g)),
                Err(e) => Arrived::Failed(e),
            });
        });
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: Arrived) {
        match event {
            Arrived::Graphics(g) => {
                self.graphics = Some(*g);
                if let Some(w) = &self.window {
                    // The window may have changed size while the device was being made.
                    let s = w.inner_size();
                    self.graphics.as_mut().unwrap().resize(s.width, s.height);
                    w.request_redraw();
                }
                cast::FILES.iter().for_each(|f| self.request(f));
                self.request(LIKENESSES);
                let proxy = self.proxy.clone();
                let decode = async move {
                    let _ = proxy.send_event(Arrived::Sound(audio::load_clips().await));
                };
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::spawn(move || pollster::block_on(decode));
                #[cfg(target_arch = "wasm32")]
                spawn(decode);
            }
            Arrived::File(path, data) => {
                if let Err(e) = data.and_then(|d| self.file(&path, d)) {
                    log::error!("{path}: {e}");
                    self.expected.retain(|(f, _)| *f != path);
                    if path == self.scene {
                        // Without this place the campaign goes on where the player already stands.
                        self.waiting = false;
                        self.game.layout = Layout::default();
                        self.game.arrive();
                    }
                }
            }
            Arrived::Failed(e) => report(&e),
            Arrived::Sound(clips) => self.sound.arrived(Audio::with_clips(clips)),
            Arrived::Hidden => {
                self.input.release_all();
                self.sound.suspend();
                self.game.suspend();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        use ui::input::Phase;
        if self.game.quitting {
            events.exit();
        }
        match event {
            WindowEvent::CloseRequested => {
                self.game.suspend();
                events.exit();
            }
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.graphics {
                    g.resize(s.width, s.height);
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => self.scale_input(),
            WindowEvent::Focused(on) => {
                self.focused = on;
                if !on {
                    self.input.release_all();
                    self.grab(false);
                    self.sound.suspend();
                    self.game.suspend();
                }
            }
            WindowEvent::Occluded(true) => {
                self.input.release_all();
                self.sound.suspend();
                self.game.suspend();
            }
            WindowEvent::Touch(t) => {
                let width = self.graphics.as_ref().map_or(1.0, |g| g.config.width as f32);
                let at = Vec2::new(t.location.x as f32, t.location.y as f32);
                if t.phase == TouchPhase::Started && self.ui.claims(at / self.density()) {
                    self.claimed.push(t.id);
                }
                let claimed = self.claimed.contains(&t.id);
                self.input.touch(&t, width, |_| claimed);
                if claimed {
                    let phase = match t.phase {
                        TouchPhase::Started => Phase::Down,
                        TouchPhase::Moved => Phase::Move,
                        TouchPhase::Ended => Phase::Up,
                        TouchPhase::Cancelled => Phase::Cancel,
                    };
                    self.press(t.id, phase, at);
                    if matches!(phase, Phase::Up | Phase::Cancel) {
                        self.claimed.retain(|id| *id != t.id);
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.input.key(code, event.state, event.repeat);
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                self.input.mouse_button(button, state);
                self.mouse_held = button == MouseButton::Left && state.is_pressed();
                if button != MouseButton::Left || self.grabbed {
                    return;
                }
                if !state.is_pressed() {
                    self.press(MOUSE, Phase::Up, self.cursor);
                } else if self.ui.claims(self.cursor / self.density()) {
                    self.press(MOUSE, Phase::Down, self.cursor);
                } else {
                    self.grab(true);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Vec2::new(position.x as f32, position.y as f32);
                let phase = if self.mouse_held {
                    Phase::Move
                } else {
                    Phase::Hover
                };
                if !self.grabbed {
                    self.press(MOUSE, phase, self.cursor);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => self.input.scroll(delta),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last).as_secs_f32().min(LONGEST_FRAME);
                self.last = now;
                self.update(dt);
                self.draw(dt);
                if let Some(g) = &mut self.graphics {
                    g.renderer.pace(dt);
                }
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta: (x, y) } = event
            && self.grabbed
            && self.focused
        {
            self.input.mouse_motion(x, y);
        }
    }
}

pub fn run() {
    let events = EventLoop::with_user_event().build().expect("an event loop");
    let game = Campaign::new(Store::platform());
    let mut interface = Ui::new();
    game.restore(&mut interface);
    watch_page(events.create_proxy());
    let app = App {
        proxy: events.create_proxy(),
        window: None,
        graphics: None,
        input: Input::default(),
        game,
        place: opening_ground(),
        scene: "",
        season: Season::default(),
        sky: Sky::Open,
        scenery: vec![],
        evidence: vec![],
        moving: vec![],
        stores: vec![],
        birds: None,
        dressing: Vec::new(),
        next: None,
        veil: 1.0,
        through_door: false,
        waiting: false,
        expected: vec![],
        cast: Cast::default(),
        seen: vec![],
        talked: None,
        sound: Soundscape::default(),
        started: Instant::now(),
        last: Instant::now(),
        focused: true,
        grabbed: false,
        ui: interface,
        ui_input: UiInput::default(),
        claimed: vec![],
        cursor: Vec2::ZERO,
        mouse_held: false,
    };
    log::info!("{}", app.game.world.now.date());
    start(events, app);
}

/// In the browser, a page that is hidden or left must save: the system may close it without another word.
#[cfg(target_arch = "wasm32")]
fn watch_page(proxy: EventLoopProxy<Arrived>) {
    use wasm_bindgen::{JsCast, closure::Closure};
    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let page = document.clone();
    let tell = proxy.clone();
    let hidden = Closure::<dyn FnMut()>::new(move || {
        if page.visibility_state() == web_sys::VisibilityState::Hidden {
            let _ = tell.send_event(Arrived::Hidden);
        }
    });
    let left = Closure::<dyn FnMut()>::new(move || {
        let _ = proxy.send_event(Arrived::Hidden);
    });
    let _ = document.add_event_listener_with_callback("visibilitychange", hidden.as_ref().unchecked_ref());
    let _ = window.add_event_listener_with_callback("pagehide", left.as_ref().unchecked_ref());
    hidden.forget();
    left.forget();
}
#[cfg(not(target_arch = "wasm32"))]
fn watch_page(_: EventLoopProxy<Arrived>) {}

/// The browser's notches and gesture bars, as the page's `safe` element is padded by them, in CSS pixels, which
/// are the game's dp there.
#[cfg(target_arch = "wasm32")]
fn safe_insets() -> ui::Insets {
    let read = || {
        let window = web_sys::window()?;
        let element = window.document()?.get_element_by_id("safe")?;
        let style = window.get_computed_style(&element).ok()??;
        let side = |name| {
            let value = style.get_property_value(name).ok()?;
            value.trim_end_matches("px").parse::<f32>().ok()
        };
        Some(ui::Insets {
            left: side("padding-left")?,
            right: side("padding-right")?,
            top: side("padding-top")?,
            bottom: side("padding-bottom")?,
        })
    };
    read().unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
fn safe_insets() -> ui::Insets {
    ui::Insets::default()
}

/// Floor of the arcade until the environment's own description is loaded.
fn opening_ground() -> Place {
    use crate::street::{Block, Ground};
    Place {
        blocks: vec![Block {
            min: Vec3::new(-7.5, 0.0, -1.75),
            max: Vec3::new(7.5, 1.05, -1.45),
        }],
        grounds: vec![Ground {
            min: Vec3::new(-7.5, 0.0, -1.75),
            max: Vec3::new(7.5, 0.0, 4.0),
        }],
        ..Place::default()
    }
}

fn report(message: &str) {
    log::error!("{message}");
    #[cfg(target_arch = "wasm32")]
    if let Some(e) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("notice"))
    {
        e.set_text_content(Some(&format!("The game could not start: {message}")));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn start(events: EventLoop<Arrived>, mut app: App) {
    events.run_app(&mut app).expect("the event loop ends normally");
}
#[cfg(target_arch = "wasm32")]
fn start(events: EventLoop<Arrived>, app: App) {
    use winit::platform::web::EventLoopExtWebSys;
    events.spawn_app(app);
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn(work: impl Future<Output = ()> + 'static) {
    pollster::block_on(work);
}
#[cfg(target_arch = "wasm32")]
fn spawn(work: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(work);
}

#[cfg(not(target_arch = "wasm32"))]
fn attributes() -> winit::window::WindowAttributes {
    Window::default_attributes()
        .with_title("Blood & Birthright")
        .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
        .with_min_inner_size(winit::dpi::LogicalSize::new(640.0, 360.0))
}
#[cfg(target_arch = "wasm32")]
fn attributes() -> winit::window::WindowAttributes {
    use wasm_bindgen::JsCast;
    use winit::platform::web::WindowAttributesExtWebSys;
    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("game"))
        .and_then(|c| c.dyn_into().ok());
    Window::default_attributes()
        .with_canvas(canvas)
        .with_prevent_default(true)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start_in_browser() {
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    run();
}
