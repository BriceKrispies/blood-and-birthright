//! Desktop backend: its own X server on a display number of its choosing, an openbox window manager, and the
//! packaged executable started with a clean HOME. Pixels come from the window; input is sent with XTEST to that
//! display only. The connection is opened on that one display name and nothing else.

use super::{Backend, Focus, Input};
use crate::frame::Frame;
use crate::proc::Group;
use crate::{Res, clock};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, ImageFormat, Window};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

// XTEST event types (core protocol event numbers).
const KEY_PRESS: u8 = 2;
const KEY_RELEASE: u8 = 3;
const BUTTON_PRESS: u8 = 4;
const BUTTON_RELEASE: u8 = 5;
const MOTION_NOTIFY: u8 = 6;

pub struct DesktopOpts {
    pub app: PathBuf,
    pub app_args: Vec<String>,
    /// The window whose WM_NAME contains this text is the game.
    pub window_title: String,
    pub screen: (u32, u32),
    /// A size to resize the game's window to, as a person dragging its corner would; `None` leaves it alone.
    pub window: Option<(u32, u32)>,
    /// A display that is already running, such as the person's own, to play on where they can watch. `None` starts
    /// a hidden one. On a shared display the game takes the pointer and keyboard until the run ends or another
    /// window is focused.
    pub display: Option<String>,
    /// Clean HOME and XDG directories for the child programs live under this folder.
    pub home: PathBuf,
}

pub struct Desktop {
    // Field order is drop order: the app goes first, then the window manager, then the X server.
    app: Option<Group>,
    openbox: Option<Group>,
    xserver: Option<Group>,
    conn: RustConnection,
    root: Window,
    window: Window,
    display: String,
    min_keycode: u8,
    keysyms: Vec<u32>,
    keys_per_code: usize,
    held_keys: BTreeSet<u8>,
    button_down: bool,
    origin: (i32, i32),
    window_size: (u32, u32),
}

/// Picks a display number nobody is using. Only numbers whose socket and lock file are absent are considered.
fn free_display() -> Res<u32> {
    for n in (90..100).rev() {
        if !Path::new(&format!("/tmp/.X11-unix/X{n}")).exists()
            && !Path::new(&format!("/tmp/.X{n}-lock")).exists()
        {
            return Ok(n);
        }
    }
    Err("no free X display number between 90 and 99".into())
}

fn child_env(cmd: &mut Command, home: &Path, display: &str) {
    cmd.env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_CACHE_HOME", home.join("cache"))
        .env("XDG_RUNTIME_DIR", home.join("xdg"))
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("LANG", "C.UTF-8")
        .env("DISPLAY", display)
        .env("NO_AT_BRIDGE", "1")
        .env("GDK_BACKEND", "x11")
        .env("SDL_VIDEODRIVER", "x11")
        .env("WINIT_UNIX_BACKEND", "x11");
    // A person's own display asks for its cookie.
    if let Some(auth) = std::env::var_os("XAUTHORITY") {
        cmd.env("XAUTHORITY", auth);
    }
}

/// Keysyms for the few keys the bot uses.
pub fn keysym(name: &str) -> Option<u32> {
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && c.is_ascii_graphic()
    {
        return Some(c as u32);
    }
    Some(match name {
        "space" => 0x20,
        "Tab" => 0xff09,
        "Return" => 0xff0d,
        "Escape" => 0xff1b,
        "BackSpace" => 0xff08,
        "Left" => 0xff51,
        "Up" => 0xff52,
        "Right" => 0xff53,
        "Down" => 0xff54,
        "Shift_L" => 0xffe1,
        "Control_L" => 0xffe3,
        _ => return None,
    })
}

fn find_window(conn: &RustConnection, from: Window, title: &str, depth: u32) -> Res<Option<Window>> {
    let name = conn
        .get_property(false, from, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 512)?
        .reply()?;
    if String::from_utf8_lossy(&name.value).contains(title) {
        return Ok(Some(from));
    }
    if depth == 0 {
        return Ok(None);
    }
    for child in conn.query_tree(from)?.reply()?.children {
        if let Some(w) = find_window(conn, child, title, depth - 1)? {
            return Ok(Some(w));
        }
    }
    Ok(None)
}

impl Desktop {
    pub fn launch(o: &DesktopOpts) -> Res<Desktop> {
        std::fs::create_dir_all(o.home.join("xdg"))?;
        std::fs::create_dir_all(o.home.join("config"))?;
        std::fs::create_dir_all(o.home.join("cache"))?;
        let (display, xserver) = match &o.display {
            Some(d) => (d.clone(), None),
            None => {
                let n = free_display()?;
                let display = format!(":{n}");
                let (w, h) = o.screen;
                let mut xcmd = Command::new("Xvfb");
                xcmd.arg(&display).args([
                    "-screen",
                    "0",
                    &format!("{w}x{h}x24"),
                    "-nolisten",
                    "tcp",
                    "-noreset",
                ]);
                xcmd.env_clear().env("PATH", "/usr/local/bin:/usr/bin:/bin");
                let xserver = Group::spawn("Xvfb", xcmd)?;
                let sock = PathBuf::from(format!("/tmp/.X11-unix/X{n}"));
                let until = Instant::now() + Duration::from_secs(15);
                while !sock.exists() {
                    if Instant::now() > until {
                        return Err(format!("X server {display} did not start").into());
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                (display, Some(xserver))
            }
        };
        let (conn, screen) = RustConnection::connect(Some(&display))?;
        let root = conn.setup().roots[screen].root;
        conn.xtest_get_version(2, 2)?.reply()?;
        let (min_keycode, max_keycode) = (conn.setup().min_keycode, conn.setup().max_keycode);
        let mapping = conn
            .get_keyboard_mapping(min_keycode, max_keycode - min_keycode + 1)?
            .reply()?;
        let keys_per_code = mapping.keysyms_per_keycode as usize;

        // A person's display has its own window manager.
        let openbox = match o.display {
            Some(_) => None,
            None => {
                let mut ocmd = Command::new("openbox");
                ocmd.arg("--sm-disable");
                child_env(&mut ocmd, &o.home, &display);
                Some(Group::spawn("openbox", ocmd)?)
            }
        };

        let mut acmd = Command::new(&o.app);
        acmd.args(&o.app_args);
        child_env(&mut acmd, &o.home, &display);
        let app = Group::spawn("game", acmd)?;

        let until = Instant::now() + Duration::from_secs(40);
        let window = loop {
            if let Some(w) = find_window(&conn, root, &o.window_title, 4)? {
                break w;
            }
            if Instant::now() > until {
                return Err(format!("no window titled '{}' appeared", o.window_title).into());
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        let mut desk = Desktop {
            app: Some(app),
            openbox,
            xserver,
            conn,
            root,
            window,
            display,
            min_keycode,
            keysyms: mapping.keysyms,
            keys_per_code,
            held_keys: BTreeSet::new(),
            button_down: false,
            origin: (0, 0),
            window_size: (0, 0),
        };
        desk.settle_placement()?;
        if let Some((w, h)) = o.window {
            let size = x11rb::protocol::xproto::ConfigureWindowAux::new()
                .width(w)
                .height(h);
            desk.conn.configure_window(desk.window, &size)?;
            desk.conn.flush()?;
            std::thread::sleep(Duration::from_millis(500));
            desk.settle_placement()?;
        }
        desk.activate()?;
        Ok(desk)
    }

    /// The root-window origin and size of the game window, read again whenever it is needed, because the window
    /// manager may move or resize it.
    fn refresh_geometry(&mut self) -> Res<()> {
        let o = self
            .conn
            .translate_coordinates(self.window, self.root, 0, 0)?
            .reply()?;
        self.origin = (o.dst_x as i32, o.dst_y as i32);
        let g = self.conn.get_geometry(self.window)?.reply()?;
        self.window_size = (g.width as u32, g.height as u32);
        Ok(())
    }

    /// Asks the window manager to make the game the active window, as a taskbar does. If that does not take, a click
    /// inside the client area is tried, which is what a person would do. Gives up after a few seconds.
    fn activate(&mut self) -> Res<()> {
        let atom = self.conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?.reply()?.atom;
        let event = x11rb::protocol::xproto::ClientMessageEvent::new(
            32,
            self.window,
            atom,
            [2u32, 0, self.window, 0, 0],
        );
        let mask = x11rb::protocol::xproto::EventMask::SUBSTRUCTURE_REDIRECT
            | x11rb::protocol::xproto::EventMask::SUBSTRUCTURE_NOTIFY;
        self.conn.send_event(false, self.root, mask, event)?;
        self.conn.flush()?;
        let until = Instant::now() + Duration::from_secs(3);
        let mut clicked = false;
        loop {
            if self.active_client()? == self.window {
                return Ok(());
            }
            if !clicked && Instant::now() > until - Duration::from_secs(2) {
                clicked = true;
                self.send(Input::PointerDown { id: 0, x: 2, y: 2 })?;
                self.send(Input::PointerUp { id: 0 })?;
            }
            if Instant::now() > until {
                return Err("the window manager did not make the game the active window".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Waits until the window manager has finished placing the window: origin and size stop changing.
    fn settle_placement(&mut self) -> Res<()> {
        let until = Instant::now() + Duration::from_secs(5);
        let mut last = None;
        loop {
            self.refresh_geometry()?;
            let now = Some((self.origin, self.window_size));
            if last == now || Instant::now() > until {
                return Ok(());
            }
            last = now;
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn fake(&mut self, kind: u8, detail: u8, root_x: i16, root_y: i16) -> Res<()> {
        let root = self.root;
        self.conn
            .xtest_fake_input(kind, detail, 0, root, root_x, root_y, 0)?;
        self.conn.flush()?;
        Ok(())
    }

    fn move_to(&mut self, x: i32, y: i32) -> Res<()> {
        self.refresh_geometry()?;
        let (rx, ry) = (self.origin.0 + x, self.origin.1 + y);
        self.fake(MOTION_NOTIFY, 0, rx as i16, ry as i16)
    }

    fn keycode(&self, name: &str) -> Res<u8> {
        let target = keysym(name).ok_or_else(|| format!("no keysym for {name}"))?;
        for (i, row) in self.keysyms.chunks(self.keys_per_code.max(1)).enumerate() {
            if row.contains(&target) {
                return Ok(self.min_keycode + i as u8);
            }
        }
        Err(format!("no keycode for {name} on {}", self.display).into())
    }

    /// The window manager names the active client in _NET_ACTIVE_WINDOW on the root; that is checked first.
    fn active_client(&self) -> Res<Window> {
        let atom = self.conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?.reply()?.atom;
        let reply = self
            .conn
            .get_property(false, self.root, atom, AtomEnum::WINDOW, 0, 1)?
            .reply()?;
        Ok(reply.value32().and_then(|mut v| v.next()).unwrap_or(0))
    }

    fn window_is_focused(&self) -> Res<bool> {
        if self.active_client()? == self.window {
            return Ok(true);
        }
        let focus = self.conn.get_input_focus()?.reply()?.focus;
        let mut cur = focus;
        for _ in 0..16 {
            if cur == self.window {
                return Ok(true);
            }
            if cur == 0 || cur == 1 || cur == self.root {
                return Ok(false);
            }
            cur = self.conn.query_tree(cur)?.reply()?.parent;
        }
        Ok(false)
    }
}

impl Backend for Desktop {
    fn kind(&self) -> &'static str {
        "desktop-x11"
    }

    fn settings(&self) -> Value {
        json!({
            "backend": "desktop-x11",
            "display": self.display,
            "screen": format!("{}x{}x24", self.window_size.0, self.window_size.1),
            "window_size": format!("{}x{}", self.window_size.0, self.window_size.1),
            "input": "XTEST on the bot's own display",
            "window_manager": "openbox",
        })
    }

    fn capture(&mut self) -> Res<Frame> {
        self.refresh_geometry()?;
        let (w, h) = self.window_size;
        // The picture is the game's rectangle on the bot's own screen, as a person would see it.
        let (ox, oy) = self.origin;
        let reply = self
            .conn
            .get_image(
                ImageFormat::Z_PIXMAP,
                self.root,
                ox as i16,
                oy as i16,
                w as u16,
                h as u16,
                !0,
            )?
            .reply()
            .map_err(|e| format!("cannot capture the game window at {ox},{oy} size {w}x{h}: {e}"))?;
        if reply.depth != 24 && reply.depth != 32 {
            return Err(format!("unexpected window depth {}", reply.depth).into());
        }
        let px = (w * h) as usize;
        if reply.data.len() < px * 4 {
            return Err("short image from X server".into());
        }
        // X delivers blue, green, red, unused for each pixel on little-endian servers.
        let mut rgb = Vec::with_capacity(px * 3);
        for p in reply.data[..px * 4].chunks_exact(4) {
            rgb.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        Frame::new(w, h, rgb, clock::now_ms())
    }

    fn send(&mut self, input: Input) -> Res<()> {
        match input {
            Input::PointerDown { id, x, y } => {
                if id != 0 && self.button_down {
                    return Err("the desktop backend has one pointer".into());
                }
                self.move_to(x, y)?;
                if !self.button_down {
                    self.fake(BUTTON_PRESS, 1, 0, 0)?;
                    self.button_down = true;
                }
                Ok(())
            }
            Input::PointerMove { x, y, .. } => self.move_to(x, y),
            Input::PointerUp { .. } => {
                if self.button_down {
                    self.fake(BUTTON_RELEASE, 1, 0, 0)?;
                    self.button_down = false;
                }
                Ok(())
            }
            Input::MouseRelative { dx, dy } => self.fake(MOTION_NOTIFY, 1, dx as i16, dy as i16),
            Input::Wheel { notches } => {
                let button = if notches >= 0 { 5 } else { 4 };
                for _ in 0..notches.unsigned_abs() {
                    self.fake(BUTTON_PRESS, button, 0, 0)?;
                    self.fake(BUTTON_RELEASE, button, 0, 0)?;
                }
                Ok(())
            }
            Input::Key { name, down } => {
                let code = self.keycode(&name)?;
                if down {
                    self.fake(KEY_PRESS, code, 0, 0)?;
                    self.held_keys.insert(code);
                } else {
                    self.fake(KEY_RELEASE, code, 0, 0)?;
                    self.held_keys.remove(&code);
                }
                Ok(())
            }
        }
    }

    fn focus(&mut self) -> Res<Focus> {
        if self.window_is_focused()? {
            return Ok(Focus::Ours);
        }
        let focus = self.conn.get_input_focus()?.reply()?.focus;
        Ok(Focus::Lost(format!(
            "the game window {:#x} does not have keyboard focus; the focus is {focus:#x}",
            self.window
        )))
    }

    fn release_all(&mut self) {
        if self.button_down {
            let _ = self.fake(BUTTON_RELEASE, 1, 0, 0);
            self.button_down = false;
        }
        for code in std::mem::take(&mut self.held_keys) {
            let _ = self.fake(KEY_RELEASE, code, 0, 0);
        }
    }

    fn process_groups(&self) -> Vec<u32> {
        [&self.app, &self.openbox, &self.xserver]
            .iter()
            .filter_map(|g| g.as_ref().map(|g| g.pgid()))
            .collect()
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        self.release_all();
        let _ = self.conn.flush();
        for g in [&mut self.app, &mut self.openbox, &mut self.xserver] {
            if let Some(mut g) = g.take() {
                g.stop();
            }
        }
    }
}
