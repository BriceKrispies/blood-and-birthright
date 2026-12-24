//! Phone backend: the preinstalled Chromium, emulating a landscape touch phone, driven through the DevTools
//! allowlist. Input is touch only; the page is captured as pixels.

use super::cdp::Cdp;
use super::{Backend, Focus, Input};
use crate::frame::Frame;
use crate::proc::Group;
use crate::{Res, clock};
use base64::Engine;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub struct PhoneOpts {
    pub chrome: PathBuf,
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub profile: PathBuf,
    /// Passed to V8 as the old-space limit, in megabytes, so the browser keeps its own heap in check.
    pub heap_mb: u32,
    /// `webgpu` (the default, for the shipping build) or `webgl2`.
    pub graphics: String,
}

/// Graphics flags for each mode. WebGPU canvases come out blank without the Vulkan/ANGLE flags, so all are needed.
pub fn graphics_flags(mode: &str) -> Vec<&'static str> {
    match mode {
        "webgl2" => vec!["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        _ => vec![
            "--enable-unsafe-webgpu",
            "--use-webgpu-adapter=swiftshader",
            "--enable-features=Vulkan",
            "--use-vulkan=swiftshader",
            "--use-angle=vulkan",
        ],
    }
}

pub struct Phone {
    group: Option<Group>,
    cdp: Cdp,
    touches: BTreeMap<u32, (i32, i32)>,
    size: (u32, u32),
    graphics: String,
    graphics_flags: Vec<&'static str>,
}

pub fn free_port() -> Res<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

impl Phone {
    pub fn launch(o: &PhoneOpts) -> Res<Phone> {
        std::fs::create_dir_all(&o.profile)?;
        let port = free_port()?;
        let mut cmd = Command::new(&o.chrome);
        let gfx = graphics_flags(&o.graphics);
        cmd.env_clear()
            .env("HOME", &o.profile)
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .env("LANG", "C.UTF-8")
            .env("TMPDIR", &o.profile)
            .args(["--headless=new"])
            .args(&gfx)
            .args([
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-sync",
                "--disable-extensions",
                "--mute-audio",
                "--hide-scrollbars",
                "--disable-dev-shm-usage",
                "--remote-allow-origins=*",
                &format!("--js-flags=--max-old-space-size={}", o.heap_mb),
                &format!("--user-data-dir={}", o.profile.display()),
                &format!("--remote-debugging-port={port}"),
                "about:blank",
            ]);
        // Chromium refuses to run as root without this; the bot only runs in its own disposable environment.
        if is_root() {
            cmd.arg("--no-sandbox");
        }
        let group = Group::spawn("chromium", cmd)?;
        let url = super::cdp::page_socket_url(port, Duration::from_secs(40))?;
        let mut cdp = Cdp::connect(&url)?;
        cdp.call("Page.enable", json!({}))?;
        cdp.call(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width": o.width, "height": o.height, "deviceScaleFactor": 1, "mobile": true,
                "screenOrientation": {"type": "landscapePrimary", "angle": 90}
            }),
        )?;
        cdp.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled": true, "maxTouchPoints": 5}),
        )?;
        cdp.call("Emulation.setFocusEmulationEnabled", json!({"enabled": true}))?;
        let before = cdp.loaded;
        cdp.call("Page.navigate", json!({"url": o.url}))?;
        cdp.wait_for_load(before, Duration::from_secs(40))?;
        Ok(Phone {
            group: Some(group),
            cdp,
            touches: BTreeMap::new(),
            size: (o.width, o.height),
            graphics: o.graphics.clone(),
            graphics_flags: gfx,
        })
    }

    /// Freezes or thaws the page, as a phone does when the app goes to the background.
    pub fn set_lifecycle(&mut self, state: &str) -> Res<()> {
        self.cdp
            .call("Page.setWebLifecycleState", json!({"state": state}))?;
        Ok(())
    }

    fn touch_event(&mut self, kind: &str) -> Res<()> {
        let points: Vec<Value> = self
            .touches
            .iter()
            .map(|(id, (x, y))| json!({"x": x, "y": y, "id": id}))
            .collect();
        self.cdp.call(
            "Input.dispatchTouchEvent",
            json!({"type": kind, "touchPoints": points}),
        )?;
        Ok(())
    }

    fn pid_list(&self) -> Vec<u32> {
        self.group.as_ref().map(|g| vec![g.pgid()]).unwrap_or_default()
    }
}

fn is_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .map(|s| {
            s.lines()
                .any(|l| l.starts_with("Uid:") && l.split_whitespace().nth(1) == Some("0"))
        })
        .unwrap_or(false)
}

impl Backend for Phone {
    fn kind(&self) -> &'static str {
        "phone-chrome-touch"
    }

    fn settings(&self) -> Value {
        json!({
            "backend": "phone-chrome-touch",
            "viewport": format!("{}x{}", self.size.0, self.size.1),
            "device_scale_factor": 1,
            "orientation": "landscape-primary",
            "touch_points": 5,
            "graphics": self.graphics,
            "graphics_flags": self.graphics_flags,
            "focus_check": "not observable on the phone backend; focus emulation is forced on",
        })
    }

    fn capture(&mut self) -> Res<Frame> {
        let r = self
            .cdp
            .call("Page.captureScreenshot", json!({"format": "png"}))?;
        let data = r["data"].as_str().ok_or("screenshot had no data")?;
        let png = base64::engine::general_purpose::STANDARD.decode(data)?;
        Frame::from_png(&png, clock::now_ms())
    }

    fn send(&mut self, input: Input) -> Res<()> {
        match input {
            Input::PointerDown { id, x, y } => {
                self.touches.insert(id, (x, y));
                self.touch_event("touchStart")
            }
            Input::PointerMove { id, x, y } => {
                if !self.touches.contains_key(&id) {
                    return Err(format!("touch {id} is not down").into());
                }
                self.touches.insert(id, (x, y));
                self.touch_event("touchMove")
            }
            Input::PointerUp { id } => {
                if self.touches.remove(&id).is_none() {
                    return Ok(());
                }
                // touchEnd lists the points still down; the removed one is released by its absence.
                self.touch_event("touchEnd")
            }
            other => Err(format!("the phone backend has no {other:?}").into()),
        }
    }

    fn focus(&mut self) -> Res<Focus> {
        Ok(Focus::Ours)
    }

    fn release_all(&mut self) {
        if !self.touches.is_empty() {
            self.touches.clear();
            let _ = self.touch_event("touchEnd");
        }
    }

    fn process_groups(&self) -> Vec<u32> {
        self.pid_list()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.release_all();
        if let Some(mut g) = self.group.take() {
            g.stop();
        }
    }
}
