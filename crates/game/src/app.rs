//! Window, graphics device and frame loop, the same for desktop and the browser.
use crate::{
    anim::{Pose, express},
    asset::Model,
    files,
    input::{Command, Device, Input},
    render::{Instance, Light, Quality, Renderer},
    scene::Scene,
    street::{Place, Walker},
    ui::{self, StartKind, Ui, UiCommand, UiInput, Viewport, gpu::UiRenderer},
};
use bb_sim::{PersonId, World, ids::person::YSABEL};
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
}

struct Graphics {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    interface: UiRenderer,
}

impl Graphics {
    async fn new(window: Arc<Window>, quality: Quality) -> Result<Self, String> {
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
        let size = window.inner_size();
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
struct Actor {
    model: Model,
    batch: usize,
}

struct App {
    proxy: EventLoopProxy<Arrived>,
    window: Option<Arc<Window>>,
    graphics: Option<Graphics>,
    input: Input,
    world: World,
    place: Place,
    /// Where to put models that are still on their way.
    expected: Vec<(String, Vec<Instance>)>,
    walker: Walker,
    player: Option<Actor>,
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
    /// Real seconds not yet turned into a minute of the world's day.
    unspent: f32,
    quitting: bool,
}

/// Where Ysabel waits when the game begins.
const YSABEL_SPOT: Vec3 = Vec3::new(0.85, 0.0, -0.55);
const SCENE: &str = "environment/crownmarket.json";
/// The mouse, among the touch identities.
const MOUSE: u64 = u64::MAX;
/// Real seconds to one minute of the world's day while walking.
const MINUTE: f32 = 2.0;
/// How near a person must be to deal with them, in metres.
const REACH: f32 = 2.2;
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
        if path == "characters/edric.glb" {
            let model = Model::parse(&data)?;
            let id = g.renderer.add_model(&model);
            let batch = g.renderer.add_batch(id, vec![Instance::at(Mat4::IDENTITY)], true);
            self.player = Some(Actor { model, batch });
        } else if path == SCENE {
            let scene = Scene::parse(&data)?;
            self.place = scene.place;
            for (file, _) in &scene.models {
                self.request(file);
            }
            self.expected = scene.models;
        } else if let Some(i) = self.expected.iter().position(|(f, _)| f == path) {
            let (_, instances) = self.expected.swap_remove(i);
            let id = g.renderer.add_model(&Model::parse(&data)?);
            g.renderer.add_batch(id, instances, false);
        }
        Ok(())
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
        let look = self.input.take_look();
        self.walker.look(look);
        self.ui.reach = self.person_in_reach();
        for c in self.input.take_commands() {
            use ui::Nav;
            match c {
                Command::Interact => {
                    if let Some(c) = self.ui.interact(&self.world) {
                        self.obey(c);
                    }
                }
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
        self.unspent += dt;
        while self.unspent >= MINUTE {
            self.unspent -= MINUTE;
            self.world.advance(1);
        }
        let (want, run) = self.input.movement();
        self.walker.update(&self.place, want, run, dt);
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
        if let Some(a) = &self.player {
            let w = &self.walker;
            let mut pose = Pose::rest(&a.model);
            if let Some(c) = a.model.clip("idle") {
                pose.blend(c, seconds, true, 1.0);
            }
            if let Some(c) = a.model.clip("walk") {
                // One walk cycle covers two steps, about 1.4 metres.
                pose.blend(c, w.distance / 1.4 * c.duration, true, (w.speed / 1.2).min(1.0));
            }
            if let Some(c) = a.model.clip("run") {
                pose.blend(
                    c,
                    w.distance / 2.6 * c.duration,
                    true,
                    ((w.speed - 1.8) / 1.8).clamp(0.0, 1.0),
                );
            }
            let at = Mat4::from_translation(w.at) * Mat4::from_rotation_y(w.yaw + std::f32::consts::PI);
            g.renderer.place(a.batch, &[Instance::at(at)]);
            g.renderer.pose(a.batch, &pose.palette(&a.model));
            // A blink every few seconds keeps a still face alive.
            let blink = 1.0 - ((seconds % 4.3) - 0.09).abs() / 0.09;
            for (i, p) in a
                .model
                .primitives
                .iter()
                .enumerate()
                .filter(|(_, p)| !p.morphs.is_empty())
            {
                g.renderer
                    .express(a.batch, i, &express(p, &[("blink", blink.max(0.0))]));
            }
        }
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
        g.renderer
            .render(&view, &self.walker.camera(), &Light::afternoon(), seconds);
        let size = (g.config.width, g.config.height);
        let out = self.ui.frame(&self.ui_input, &self.world, viewport);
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
        Viewport::new(w, h, self.density())
    }

    fn person_in_reach(&self) -> Option<PersonId> {
        let near = |at: Vec3| at.distance(self.walker.at) < REACH;
        near(YSABEL_SPOT).then_some(YSABEL)
    }

    /// Carries out what the interface asks for. The world decides whether an action is allowed.
    fn obey(&mut self, command: UiCommand) {
        match command {
            UiCommand::Act { actor, action } => {
                if let Err(refusal) = self.world.apply(actor, action) {
                    log::warn!("{refusal}");
                }
            }
            UiCommand::Start(StartKind::NewGame) => {
                self.world = World::new(self.world.seed);
                self.walker = Walker::opening();
                self.unspent = 0.0;
                self.input.release_all();
            }
            UiCommand::Quit => self.quitting = true,
            UiCommand::Settings(_) => self.scale_input(),
            UiCommand::Start(_) | UiCommand::Resume | UiCommand::ToTitle => {}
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
        let quality = if cfg!(target_arch = "wasm32") {
            Quality::PHONE
        } else {
            Quality::DESKTOP
        };
        let proxy = self.proxy.clone();
        spawn(async move {
            let _ = proxy.send_event(match Graphics::new(window, quality).await {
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
                self.request("characters/edric.glb");
                self.request(SCENE);
            }
            Arrived::File(path, data) => {
                if let Err(e) = data.and_then(|d| self.file(&path, d)) {
                    log::error!("{path}: {e}");
                }
            }
            Arrived::Failed(e) => report(&e),
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        use ui::input::Phase;
        if self.quitting {
            events.exit();
        }
        match event {
            WindowEvent::CloseRequested => events.exit(),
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
                }
            }
            WindowEvent::Occluded(true) => self.input.release_all(),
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
    let app = App {
        proxy: events.create_proxy(),
        window: None,
        graphics: None,
        input: Input::default(),
        world: World::new(1462),
        place: opening_ground(),
        expected: vec![],
        walker: Walker::opening(),
        player: None,
        started: Instant::now(),
        last: Instant::now(),
        focused: true,
        grabbed: false,
        ui: Ui::new(),
        ui_input: UiInput::default(),
        claimed: vec![],
        cursor: Vec2::ZERO,
        mouse_held: false,
        unspent: 0.0,
        quitting: false,
    };
    log::info!("{}", app.world.now.date());
    start(events, app);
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
