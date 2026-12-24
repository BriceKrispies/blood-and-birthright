//! bb-bot: the external playtester for Blood & Birthright. It sees rendered pixels and sends pointer, key and
//! motion input through one of two backends. It never reads the game's state, logs, saves or DOM.

mod backend;
mod clock;
mod control;
mod evidence;
mod explore;
mod frame;
mod grade;
mod perceive;
mod proc;
mod selftest;
mod sheet;
mod strategy;

use backend::{Backend, desktop::Desktop, desktop::DesktopOpts, phone::Phone, phone::PhoneOpts};
use evidence::Evidence;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Duration;
use strategy::{Ctx, Outcome, Status};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "usage:
  bb-bot run --scenario <name> --backend phone|desktop [options]
  bb-bot grade <run-folder>
  bb-bot list
  bb-bot explore <command-file> <out-dir> --backend ... [options]   development tool: one command per line
  bb-bot read <png>              print the lines of text the bot reads in a picture, with their places

run options:
  --seed N              seed for human timing (default 1)
  --budget-s N          wall-clock budget for the whole run (default 1800)
  --mem-mb N            memory cap for the browser or game process group (default 4096)
  --out DIR             where run folders go (default ./bot-runs)
  phone:   --url URL (default: the fixture page) --width N --height N (default 844x390)
           --chrome PATH (default /opt/pw-browsers/chromium)
           --graphics webgpu|webgl2 (default webgpu)
  desktop: --app PATH (required) --app-arg ARG (repeatable) --window-title TEXT (default Blood)
           --screen WxH (default 1300x780; it must hold the whole game window)
           --window WxH (resize the game window after it opens, as a person would)
";

struct RunOpts {
    scenario: String,
    backend: String,
    seed: u64,
    budget_s: u64,
    mem_mb: u64,
    out: PathBuf,
    url: String,
    width: u32,
    height: u32,
    chrome: PathBuf,
    app: Option<PathBuf>,
    app_args: Vec<String>,
    window_title: String,
    screen: (u32, u32),
    window: Option<(u32, u32)>,
    graphics: String,
    /// An already running display to play on, where it can be watched.
    display: Option<String>,
}

fn parse_size(s: &str) -> Res<(u32, u32)> {
    let (w, h) = s.split_once('x').ok_or("size must look like 960x640")?;
    Ok((w.parse()?, h.parse()?))
}

fn parse_run(args: &[String]) -> Res<RunOpts> {
    let fixture = format!("file://{}/fixtures/web/index.html", env!("CARGO_MANIFEST_DIR"));
    let mut o = RunOpts {
        display: None,
        scenario: String::new(),
        backend: String::new(),
        seed: 1,
        budget_s: 1800,
        mem_mb: 4096,
        out: PathBuf::from("bot-runs"),
        url: fixture,
        width: 844,
        height: 390,
        chrome: PathBuf::from("/opt/pw-browsers/chromium"),
        app: None,
        app_args: Vec::new(),
        window_title: "Blood".into(),
        screen: (1300, 780),
        window: None,
        graphics: "webgpu".into(),
    };
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let mut val = || -> Res<String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value").into())
        };
        match flag {
            "--scenario" => o.scenario = val()?,
            "--backend" => o.backend = val()?,
            "--seed" => o.seed = val()?.parse()?,
            "--budget-s" => o.budget_s = val()?.parse()?,
            "--mem-mb" => o.mem_mb = val()?.parse()?,
            "--out" => o.out = PathBuf::from(val()?),
            "--url" => o.url = val()?,
            "--width" => o.width = val()?.parse()?,
            "--height" => o.height = val()?.parse()?,
            "--chrome" => o.chrome = PathBuf::from(val()?),
            "--app" => o.app = Some(PathBuf::from(val()?)),
            "--app-arg" => o.app_args.push(val()?),
            "--window-title" => o.window_title = val()?,
            "--screen" => o.screen = parse_size(&val()?)?,
            "--window" => o.window = Some(parse_size(&val()?)?),
            "--graphics" => o.graphics = val()?,
            "--display" => o.display = Some(val()?),
            other => return Err(format!("unknown option {other}\n{USAGE}").into()),
        }
        i += 1;
    }
    if o.scenario.is_empty() || !strategy::SCENARIOS.contains(&o.scenario.as_str()) {
        return Err(format!("--scenario must be one of {:?}", strategy::SCENARIOS).into());
    }
    if o.graphics != "webgpu" && o.graphics != "webgl2" {
        return Err("--graphics must be webgpu or webgl2".into());
    }
    if o.backend != "phone" && o.backend != "desktop" {
        return Err("--backend must be phone or desktop".into());
    }
    Ok(o)
}

/// Identifies the build under test: the bot's own commit, and for desktop runs a hash of the executable.
fn build_id(app: Option<&Path>) -> String {
    let git = Command::new("git")
        .args([
            "-C",
            env!("CARGO_MANIFEST_DIR"),
            "rev-parse",
            "--short=12",
            "HEAD",
        ])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into());
    let app_hash = app
        .and_then(|p| std::fs::read(p).ok())
        .map(|bytes| format!("{:016x}", fnv1a(&bytes)))
        .unwrap_or_else(|| "none".into());
    format!(
        "bb-bot {} git {} app-fnv1a {}",
        env!("CARGO_PKG_VERSION"),
        git,
        app_hash
    )
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

fn run(args: &[String]) -> Res<ExitCode> {
    let o = parse_run(args)?;
    let scenario = strategy::by_name(&o.scenario).ok_or("unknown scenario")?;
    let label = format!("{}-{}", o.scenario, o.backend);
    let mut ev = Evidence::create(&o.out, &label)?;
    let started = std::time::SystemTime::now();
    let command: Vec<String> = std::env::args().collect();
    let build = build_id(o.app.as_deref());
    ev.write_json(
        "run.json",
        &json!({
            "command": command.join(" "),
            "build": build,
            "scenario": o.scenario,
            "backend": o.backend,
            "seed": o.seed,
            "budget_s": o.budget_s,
            "mem_mb": o.mem_mb,
            "started_unix": started.duration_since(std::time::UNIX_EPOCH)?.as_secs(),
        }),
    )?;

    let outcome: Outcome;
    let mut settings = json!({});
    let mut frames = 0u64;
    if !strategy::IMPLEMENTED.contains(&scenario.name()) {
        outcome = Outcome::not_implemented(format!(
            "the '{}' run is a skeleton: it is not implemented, so it is not a pass",
            o.scenario
        ));
        ev.event("scenario", json!({"name": o.scenario, "implemented": false}))?;
    } else {
        let launched = launch(&o, &ev.dir);
        match launched {
            Ok(mut backend) => {
                settings = backend.settings();
                ev.event("launched", settings.clone())?;
                let mut ctx = Ctx::new(
                    backend.as_mut(),
                    &mut ev,
                    o.seed,
                    o.out.join(".scratch"),
                    Duration::from_secs(o.budget_s),
                    o.mem_mb,
                );
                outcome = scenario.run(&mut ctx);
                frames = ctx.frames;
                ctx.backend.release_all();
            }
            Err(e) => outcome = Outcome::failed(format!("launch: {e}")),
        }
    }
    let _ = std::fs::remove_dir_all(format!("/tmp/bbot-{}", std::process::id()));
    let video = ev.finish()?;
    // A run that failed gets the sheet of what it reached.
    if ev.dir.join("moments.jsonl").exists()
        && let Err(e) = sheet::make(&ev.dir)
    {
        eprintln!("bb-bot: no contact sheet: {e}");
    }
    let result = json!({
        "scenario": o.scenario,
        "backend": o.backend,
        "status": outcome.status.as_str(),
        "reason": outcome.reason,
        "build": build,
        "seed": o.seed,
        "settings": settings,
        "frames": frames,
        "video": video["video"],
        "video_bytes": video["video_bytes"],
        "video_frames": video["video_frames"],
        "duration_ms": clock::now_ms(),
        "command": command.join(" "),
    });
    ev.write_json("outcome.json", &result)?;
    println!(
        "{} {} {} | {}",
        outcome.status.as_str().to_uppercase(),
        o.scenario,
        o.backend,
        outcome.reason
    );
    println!("evidence: {}", ev.dir.display());
    Ok(if outcome.status == Status::Success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn selftest_cmd(args: &[String]) -> Res<ExitCode> {
    let o = parse_run(&[args, &["--scenario".into(), "opening".into()]].concat())?;
    let mut ev = Evidence::create(&o.out, &format!("selftest-{}", o.backend))?;
    ev.write_json("run.json", &json!({"command": std::env::args().collect::<Vec<_>>().join(" "), "build": build_id(o.app.as_deref()), "seed": o.seed}))?;
    let ok = if o.backend == "phone" {
        let mut phone = Phone::launch(&PhoneOpts {
            chrome: o.chrome.clone(),
            url: o.url.clone(),
            width: o.width,
            height: o.height,
            profile: PathBuf::from(format!("/tmp/bbot-{}", std::process::id())).join("profile"),
            heap_mb: 512,
            graphics: o.graphics.clone(),
        })?;
        let ok = selftest::run_phone(&mut phone, &ev.dir);
        let _ = std::fs::remove_dir_all(format!("/tmp/bbot-{}", std::process::id()));
        ok?
    } else {
        let app = o.app.clone().ok_or("--app is required for the desktop backend")?;
        let mut desk = Desktop::launch(&DesktopOpts {
            app,
            app_args: o.app_args.clone(),
            window_title: o.window_title.clone(),
            screen: o.screen,
            window: o.window,
            display: o.display.clone(),
            home: ev.dir.join("home"),
        })?;
        selftest::run_desktop(&mut desk, &ev.dir)?
    };
    ev.finish()?;
    println!("{} selftest {}", if ok { "PASS" } else { "FAIL" }, o.backend);
    println!("evidence: {}", ev.dir.display());
    Ok(if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn explore_cmd(args: &[String]) -> Res<ExitCode> {
    let [commands, dir, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    let o = parse_run(&[rest, &["--scenario".into(), "opening".into()]].concat())?;
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir)?;
    let mut backend = launch(&o, &dir)?;
    explore::run(
        backend.as_mut(),
        Path::new(commands),
        &dir,
        Duration::from_secs(o.budget_s),
    )?;
    drop(backend);
    let _ = std::fs::remove_dir_all(format!("/tmp/bbot-{}", std::process::id()));
    Ok(ExitCode::SUCCESS)
}

fn launch(o: &RunOpts, home_base: &Path) -> Res<Box<dyn Backend>> {
    if o.backend == "phone" {
        let phone = Phone::launch(&PhoneOpts {
            chrome: o.chrome.clone(),
            url: o.url.clone(),
            width: o.width,
            height: o.height,
            // Chromium's socket path must stay under 108 bytes, so the profile lives in a short folder.
            profile: PathBuf::from(format!("/tmp/bbot-{}", std::process::id())).join("profile"),
            heap_mb: 512,
            graphics: o.graphics.clone(),
        })?;
        Ok(Box::new(phone))
    } else {
        let app = o.app.clone().ok_or("--app is required for the desktop backend")?;
        let desk = Desktop::launch(&DesktopOpts {
            app,
            app_args: o.app_args.clone(),
            window_title: o.window_title.clone(),
            screen: o.screen,
            window: o.window,
            display: o.display.clone(),
            home: home_base.join("home"),
        })?;
        Ok(Box::new(desk))
    }
}

fn read_cmd(png: &Path) -> Res<ExitCode> {
    let frame = frame::Frame::from_png(&std::fs::read(png)?, 0)?;
    let scratch = std::env::temp_dir().join(format!("bb-bot-read-{}", std::process::id()));
    let t = std::time::Instant::now();
    let words = perceive::ocr::read(&frame, None, &scratch)?;
    if std::env::var_os("BB_OCR_KEEP").is_none() {
        let _ = std::fs::remove_dir_all(&scratch);
    }
    for line in perceive::ocr::text_lines(&words) {
        println!(
            "{:4},{:4} {:4}x{:<3} {:3.0} {}",
            line.rect.x, line.rect.y, line.rect.w, line.rect.h, line.conf, line.text
        );
    }
    eprintln!("read in {} ms", t.elapsed().as_millis());
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let _ = clock::now_ms();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result: Res<ExitCode> = match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("explore") => explore_cmd(&args[1..]),
        Some("selftest") => selftest_cmd(&args[1..]),
        Some("grade") => match args.get(1) {
            Some(dir) => grade::grade(Path::new(dir)).map(|(pass, report)| {
                println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
                if pass {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }),
            None => Err(USAGE.into()),
        },
        Some("read") => match args.get(1) {
            Some(png) => read_cmd(Path::new(png)),
            None => Err(USAGE.into()),
        },
        Some("sheet") => match args.get(1) {
            Some(dir) => sheet::make(Path::new(dir)).map(|p| {
                println!("{}", p.display());
                ExitCode::SUCCESS
            }),
            None => Err(USAGE.into()),
        },
        Some("list") => {
            for s in strategy::SCENARIOS {
                let state = if strategy::IMPLEMENTED.contains(s) {
                    "implemented"
                } else {
                    "not implemented"
                };
                println!("{s}\t{state}");
            }
            Ok(ExitCode::SUCCESS)
        }
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("bb-bot: {e}");
            ExitCode::FAILURE
        }
    }
}
